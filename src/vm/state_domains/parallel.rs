//! Control-thread grants and publication; workers own checked computation only.
pub(crate) mod create;
use super::*;
use crate::runtime::parallel::pool;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    task::Poll,
};
use storage::parallel::{Computation, Creation, InputRoot};

pub(super) enum Code {
    Native(crate::backends::jit::FrozenEntry),
    Interpreted {
        entry: crate::backends::interp::FrozenEntry,
        name: String,
    },
}
impl Code {
    fn freeze(module: &LoadedModule, name: &str) -> Result<Self, Error> {
        match module {
            LoadedModule::Jit(module) => Ok(Self::Native(module.freeze_domain(name)?)),
            LoadedModule::Interpreter(module) => Ok(Self::Interpreted {
                entry: module.freeze_domain(name)?,
                name: name.into(),
            }),
        }
    }
    pub(super) fn invoke(
        &self,
        input: &[u64],
        limits: InterpreterLimits,
        arena: &mut Arena,
    ) -> Result<Vec<u64>, Error> {
        match self {
            Self::Interpreted { entry, name } => {
                let module = entry.instantiate()?;
                crate::backends::interp::call_instance(&module, name, input, limits, arena)
            }
            Self::Native(entry) => {
                let mut output = vec![0; entry.info.signature.ret.scalar_types().len().max(1)];
                let call: unsafe extern "C" fn(*const u64, *mut u64, *mut Arena) =
                    unsafe { std::mem::transmute(entry.entry) };
                crate::runtime::error::checked(|| unsafe {
                    call(input.as_ptr(), output.as_mut_ptr(), arena)
                })
                .map_err(|error| error.with_sources(&entry.sources))?;
                if entry.info.signature.ret.is_aggregate() {
                    output.truncate(entry.info.signature.ret.scalar_types().len());
                }
                Ok(output)
            }
        }
    }
}
struct Context {
    spawner: pool::DomainSpawner,
    wake: TaskWaker,
    registries: Vec<Rc<RefCell<Domains>>>,
    barriers: usize,
    waiters: Vec<TaskWaker>,
}
thread_local! { static CONTEXT: RefCell<Option<Context>> = const { RefCell::new(None) }; }
pub(super) fn active() -> bool {
    CONTEXT.with(|slot| slot.borrow().is_some())
}
pub(crate) struct Scope;
impl Scope {
    pub(crate) fn enter(spawner: pool::DomainSpawner, wake: TaskWaker) -> Self {
        CONTEXT.with(|slot| {
            assert!(slot.borrow().is_none());
            *slot.borrow_mut() = Some(Context {
                spawner,
                wake,
                registries: Vec::new(),
                barriers: 0,
                waiters: Vec::new(),
            });
        });
        Self
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        let context = CONTEXT.with(|slot| slot.borrow_mut().take().unwrap());
        // Normal shutdown drains asynchronously. If the control driver unwinds,
        // cancel pure computations and retain their code until worker cleanup.
        for registry in &context.registries {
            for flight in registry.borrow().parallel.flights.values() {
                flight.handle.cancel();
            }
        }
        for registry in &context.registries {
            let mut domains = registry.borrow_mut();
            let flights = std::mem::take(&mut domains.parallel.flights);
            for mut flight in flights.into_values() {
                let result = flight.handle.wait();
                let (_, jobs, groups) = finish(&mut domains, None, &mut flight, result);
                let mut jobs = jobs;
                if let Some(staged) = flight.staged.take() {
                    jobs.extend(staged.discard(&mut domains));
                }
                if let Some(executor) = domains.executor.upgrade() {
                    drop(domains);
                    for group in groups {
                        executor.cancel_group(&group);
                    }
                    for job in jobs {
                        executor.cancel(job);
                    }
                    domains = registry.borrow_mut();
                }
            }
        }
    }
}
#[derive(Default)]
pub(super) struct Coordinator {
    pending: BTreeMap<u64, Attempt>,
    next_attempt: u64,
    flights: BTreeMap<u64, Flight>,
}
struct Attempt {
    order: u64,
    retries: usize,
}
pub(super) type Access = Vec<(u64, bool, bool)>;
struct Flight {
    grant: Arc<Mutex<Grant>>,
    access: Access,
    writes: Vec<DomainHandle>,
    handle: pool::Handle,
    staged: Option<pairs::paths::Staged>,
    // Includes local dependencies of statically embedded/AOT module entries.
    _module: LoadedModule,
    _charge: reads::Charge,
}
// A grant owns the live write roots until the worker has stopped, including
// when its waiter disappears or the pool cancels the job before its first poll.
struct Grant {
    compute: Computation,
    entered: bool,
    completed: Option<Result<Computed, Error>>,
}
struct Computed {
    charge: reads::Charge,
    output: Vec<u64>,
    batch: Option<outbox::PendingBatch>,
}
struct Job {
    grant: Arc<Mutex<Grant>>,
    identity: u64,
    limits: DomainLimits,
    #[cfg(test)]
    method: String,
}
impl pool::Job for Job {
    fn poll(&mut self) -> Poll<Result<pool::Output, Error>> {
        let mut grant = self.grant.lock().unwrap();
        let Grant {
            compute,
            entered,
            completed,
        } = &mut *grant;
        #[cfg(test)]
        if compute.info.every.is_some() {
            tests::enter_periodic()?;
        }
        let session =
            outbox::Session::enter_worker(self.identity, compute.budget.clone(), self.limits);
        *completed = Some(compute.invoke(entered).and_then(|output| {
            let output = values::result_words(&compute.info.signature.ret, output)?;
            let charge = reads::Charge::new(compute.budget.clone(), output.capacity() * 8)?;
            Ok(Computed {
                charge,
                output,
                batch: session.finish_worker(),
            })
        }));
        #[cfg(test)]
        tests::completed_computation(&self.method)?;
        Poll::Ready(Ok(Box::new(())))
    }
}
fn accesses(domains: &Domains, request: &Request) -> Result<Option<Access>, access::Rejection> {
    match &request.work {
        Work::Pair(pair) if pair.runs_on_worker() => {
            if let Some(paths) = &pair.paths {
                return paths.accesses(domains);
            }
            Ok(Some(
                pair.handles
                    .iter()
                    .zip(&pair.info.signature.params)
                    .map(|(h, t)| (h.sequence, false, t.reference_type().unwrap().mutable))
                    .collect(),
            ))
        }
        // Legacy turns, snapshots and proposals share a conservative global gate.
        _ => Ok(Some(vec![(0, false, true)])),
    }
}
fn conflicts(a: &Access, b: &Access) -> bool {
    a.iter().any(|&(id, dir, write)| {
        b.iter().any(|&(other, other_dir, other_write)| {
            id == 0 || other == 0 || (id == other && dir == other_dir && (write || other_write))
        })
    })
}
pub(super) fn dispatch(registry: &Rc<RefCell<Domains>>, sequence: u64) -> bool {
    let enabled = CONTEXT.with(|slot| {
        let mut context = slot.borrow_mut();
        let Some(context) = context.as_mut() else {
            return false;
        };
        if !context.registries.iter().any(|r| Rc::ptr_eq(r, registry)) {
            context.registries.push(registry.clone());
        }
        true
    });
    if !enabled {
        return false;
    }
    let mut domains = registry.borrow_mut();
    if let Some(request) = domains.requests.get_mut(&sequence) {
        request.job = None;
        if request.outcome.is_none() {
            match domains.parallel.next_attempt.checked_add(1) {
                Some(order) => {
                    domains.parallel.next_attempt = order;
                    domains
                        .parallel
                        .pending
                        .insert(sequence, Attempt { order, retries: 0 });
                }
                None => domains
                    .requests
                    .get_mut(&sequence)
                    .unwrap()
                    .finish(DomainOutcome::Failed(limited(
                        "Domain attempt identities exhausted",
                    ))),
            }
        }
    }
    drop(domains);
    CONTEXT.with(|slot| slot.borrow().as_ref().unwrap().wake.wake());
    true
}
/// Synchronous host APIs cannot suspend for a grant. Reject before changing
/// anything; the asynchronous Script source path drains through gate().
pub(super) fn ensure_idle(domains: &Domains) -> Result<(), Error> {
    if domains.parallel.flights.is_empty() {
        Ok(())
    } else {
        Err(error(ErrorCode::InvalidState, "Domain computations must drain before synchronous publication, migration or limit changes"))
    }
}
pub(crate) fn busy() -> bool {
    CONTEXT.with(|slot| {
        slot.borrow().as_ref().is_some_and(|c| {
            c.registries
                .iter()
                .any(|r| !r.borrow().parallel.flights.is_empty())
        })
    })
}
pub(crate) fn drive() {
    let registries = CONTEXT.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|c| c.registries.clone())
            .unwrap_or_default()
    });
    for registry in &registries {
        drive_registry(registry);
    }
    if !busy() {
        let waiters = CONTEXT.with(|slot| {
            slot.borrow_mut()
                .as_mut()
                .map(|c| std::mem::take(&mut c.waiters))
                .unwrap_or_default()
        });
        for waker in waiters {
            waker.wake();
        }
    }
    CONTEXT.with(|slot| {
        if let Some(c) = slot.borrow_mut().as_mut() {
            c.registries.retain(|r| {
                let d = r.borrow();
                !d.parallel.flights.is_empty() || !d.parallel.pending.is_empty()
            });
        }
    });
}
fn drive_registry(registry: &Rc<RefCell<Domains>>) {
    let (spawner, wake, barrier) = CONTEXT.with(|slot| {
        let c = slot.borrow();
        let c = c.as_ref().unwrap();
        (c.spawner.clone(), c.wake.clone(), c.barriers != 0)
    });
    let executor = { registry.borrow().executor.upgrade() };
    let now = executor.map(|executor| executor.now());
    let mut domains = registry.borrow_mut();
    let cancelled = spawner.cancelled();
    let completed: Vec<_> = domains
        .parallel
        .flights
        .iter()
        .filter_map(|(&id, flight)| {
            if domains
                .requests
                .get(&id)
                .is_none_or(|r| r.outcome.is_some())
                || domains.shutting_down
                || cancelled
            {
                flight.handle.cancel();
            }
            flight.handle.cleaned().then_some(id)
        })
        .collect();
    let mut cancel_jobs = Vec::new();
    let mut cancel_groups = Vec::new();
    for id in completed {
        let mut flight = domains.parallel.flights.remove(&id).unwrap();
        let worker = flight.handle.take().unwrap().map(|_| ());
        let mut request = domains.requests.remove(&id);
        let mut active = request.as_mut().filter(|r| r.outcome.is_none());
        let (outcome, jobs, groups) =
            finish(&mut domains, active.as_deref_mut(), &mut flight, worker);
        cancel_jobs.extend(jobs);
        cancel_groups.extend(groups);
        if let Some(request) = active {
            request.finish(outcome);
        }
        if let Some(request) = request {
            domains.requests.insert(id, request);
        }
        if let Some(staged) = flight.staged.take() {
            cancel_jobs.extend(staged.discard(&mut domains));
        }
    }
    let mut pending: Vec<_> = domains
        .parallel
        .pending
        .iter()
        .map(|(&id, attempt)| (attempt.order, id))
        .collect();
    pending.sort_unstable();
    let mut older = Vec::new();
    let mut local = Vec::new();
    for (_, id) in pending {
        let Some(mut request) = domains.requests.remove(&id) else {
            domains.parallel.pending.remove(&id);
            continue;
        };
        if request.outcome.is_some() || domains.shutting_down || cancelled {
            domains.parallel.pending.remove(&id);
            if request.outcome.is_none() {
                request.finish(if cancelled {
                    DomainOutcome::Cancelled
                } else {
                    DomainOutcome::Closed
                });
            }
            domains.requests.insert(id, request);
            continue;
        }
        let access = match accesses(&domains, &request) {
            Ok(Some(access)) => access,
            Ok(None) => {
                // An earlier grant owns the state used as a directory key.
                domains.requests.insert(id, request);
                break;
            }
            Err(reason) => {
                request.access_error = Some(reason);
                request.finish(DomainOutcome::Failed(invalid(
                    "Dynamic domain path rejected",
                )));
                domains.parallel.pending.remove(&id);
                domains.requests.insert(id, request);
                continue;
            }
        };
        if let Work::Pair(pair) = &mut request.work {
            if let Some(paths) = &mut pair.paths {
                if paths.changed(&domains).unwrap_or(false) {
                    let attempt = &domains.parallel.pending[&id];
                    if attempt.retries >= domains.limits.max_path_retries {
                        request.access_error = Some(access::Rejection::RetryLimit);
                        request.finish(DomainOutcome::Failed(invalid(
                            "Domain path retry limit exceeded",
                        )));
                        domains.parallel.pending.remove(&id);
                    } else if let Some(order) = domains.parallel.next_attempt.checked_add(1) {
                        paths
                            .retry(&domains)
                            .expect("path resolution is stable inside the control turn");
                        domains.parallel.next_attempt = order;
                        let attempt = domains.parallel.pending.get_mut(&id).unwrap();
                        attempt.order = order;
                        attempt.retries += 1;
                        wake.wake();
                    } else {
                        request.access_error = Some(access::Rejection::ResourceLimit);
                        request.finish(DomainOutcome::Failed(limited(
                            "Domain attempt identities exhausted",
                        )));
                        domains.parallel.pending.remove(&id);
                    }
                    domains.requests.insert(id, request);
                    continue;
                }
            }
        }
        if barrier
            || older.iter().any(|a| conflicts(a, &access))
            || domains
                .parallel
                .flights
                .values()
                .any(|f| conflicts(&f.access, &access))
        {
            #[cfg(test)]
            tests::observe_waiting_writer(&domains, &request, &access);
            older.push(access);
            domains.requests.insert(id, request);
            continue;
        }
        domains.parallel.pending.remove(&id);
        if !matches!(&request.work, Work::Pair(pair) if pair.runs_on_worker()) {
            // Do not pass later work across an admitted legacy operation.
            domains.requests.insert(id, request);
            local.push(id);
            break;
        }
        let Work::Pair(pair) = &mut request.work else {
            unreachable!()
        };
        match prepare(&mut domains, pair, access, &spawner, &wake, now) {
            Ok(flight) => {
                domains.parallel.flights.insert(id, flight);
            }
            Err((error, reason, jobs)) => {
                cancel_jobs.extend(jobs);
                request.access_error = reason;
                request.finish(DomainOutcome::Failed(*error));
            }
        }
        domains.requests.insert(id, request);
    }
    let executor = domains.executor.upgrade();
    drop(domains);
    if let Some(executor) = executor {
        for group in cancel_groups {
            executor.cancel_group(&group);
        }
        for job in cancel_jobs {
            executor.cancel(job);
        }
    }
    for id in local {
        super::execute_local(registry, id);
    }
}
type PreparationFailure = (Box<Error>, Option<access::Rejection>, Vec<TaskId>);

fn prepare(
    domains: &mut Domains,
    pair: &mut pairs::Pair,
    access: Access,
    spawner: &pool::DomainSpawner,
    wake: &TaskWaker,
    now: Option<std::time::Instant>,
) -> Result<Flight, PreparationFailure> {
    let mut staged = None;
    let mut rejection = None;
    let mut creations = Vec::new();
    let result = (|| {
        if pair.paths.is_some() {
            staged = Some(
                pairs::paths::refresh_with(domains, pair, |id, module, info, name, input, _, _| {
                    creations.push(Creation {
                        id,
                        code: Code::freeze(module, name)?,
                        info: info.clone(),
                        words: input.to_vec(),
                    });
                    Ok(None)
                })
                .map_err(|failure| match failure {
                    pairs::paths::Failure::Constructor(error) => error,
                    pairs::paths::Failure::Rejected(reason) => {
                        rejection = Some(reason);
                        invalid("Domain path rejected")
                    }
                })?,
            );
            // Clock sampling and automatic registrations are prepared before worker entry.
            staged.as_ref().unwrap().prepare_automatic(domains, now)?;
        }
        let module = pairs::resolve(domains, &pair.handles, &pair.method, &pair.info)?;
        if pair
            .anonymous_module
            .is_some_and(|key| key != code::module_key(&module))
        {
            return Err(error(
                ErrorCode::TypeMismatch,
                "Anonymous when module was replaced",
            ));
        }
        let code = Code::freeze(&module, &pair.method)?;
        #[cfg(test)]
        for handle in &pair.handles {
            if let Some(root) = domains
                .entries
                .get_mut(&handle.sequence)
                .and_then(|d| d.root.as_mut())
                .and_then(Arc::get_mut)
            {
                root.untrack();
            }
        }
        let mut writes = Vec::new();
        let mut roots = Vec::new();
        for (handle, ty) in pair.handles.iter().zip(&pair.info.signature.params) {
            let domain = domains.get(*handle)?;
            let write = ty.reference_type().unwrap().mutable;
            domain
                .revision
                .checked_add(u64::from(write))
                .ok_or_else(|| limited("Domain revision exhausted"))?;
            if write {
                writes.push(*handle);
            }
            let Some(root) = domain.root.as_ref() else {
                roots.push((handle.sequence, domain.ty.clone(), InputRoot::New));
                continue;
            };
            roots.push((
                handle.sequence,
                domain.ty.clone(),
                if write {
                    // Fill this slot only after fallible preparation succeeds.
                    InputRoot::New
                } else {
                    InputRoot::Read(root.clone())
                },
            ));
        }
        let packet_bytes = std::mem::size_of::<Computation>()
            + roots.capacity() * std::mem::size_of::<(u64, Type, InputRoot)>()
            + pair.words.len() * 8
            + creations
                .iter()
                .map(|c| std::mem::size_of::<Creation>() + c.words.capacity() * 8)
                .sum::<usize>();
        let packet_charge = reads::Charge::new(domains.budget.clone(), packet_bytes)?;
        let flight_charge = reads::Charge::new(
            domains.budget.clone(),
            std::mem::size_of::<Flight>()
                + writes.capacity() * std::mem::size_of::<DomainHandle>()
                + access.capacity() * std::mem::size_of::<(u64, bool, bool)>(),
        )?;
        let mut compute = Computation {
            _charge: packet_charge,
            creations,
            roots,
            words: pair.words.clone(),
            info: pair.info.clone(),
            limits: pair.limits,
            code,
            budget: domains.budget.clone(),
        };
        let identity = domains.identity;
        let limits = domains.limits;
        #[cfg(test)]
        let method = pair.method.clone();
        for (id, _, slot) in &mut compute.roots {
            if matches!(slot, InputRoot::New) {
                if let Some(root) = domains.entries.get_mut(id).unwrap().root.take() {
                    *slot = InputRoot::Write(root);
                }
            }
        }
        let grant = Arc::new(Mutex::new(Grant {
            compute,
            entered: false,
            completed: None,
        }));
        let worker_grant = grant.clone();
        let submitted = spawner.submit(Box::new(move || {
            Ok(Box::new(Job {
                grant: worker_grant,
                identity,
                limits,
                #[cfg(test)]
                method,
            }))
        }));
        let handle = match submitted {
            Ok(handle) => handle,
            Err(error) => {
                restore_roots(domains, &mut grant.lock().unwrap().compute);
                return Err(error);
            }
        };
        handle.observe(wake.clone());
        Ok((handle, module, writes, flight_charge, grant))
    })();
    match result {
        Ok((handle, module, writes, flight_charge, grant)) => Ok(Flight {
            grant,
            access,
            writes,
            handle,
            staged,
            _module: module,
            _charge: flight_charge,
        }),
        Err(error) => {
            let reason =
                rejection.or_else(|| Some(access::classify(domains, &pair.handles, &error)));
            let jobs = staged.map_or_else(Vec::new, |staged| staged.discard(domains));
            Err((Box::new(error), reason, jobs))
        }
    }
}
fn restore_roots(domains: &mut Domains, compute: &mut Computation) {
    for (id, _, slot) in &mut compute.roots {
        if let InputRoot::Write(root) = std::mem::replace(slot, InputRoot::New) {
            if let Some(domain) = domains.entries.get_mut(id) {
                domain.root = Some(root);
            }
        }
    }
}

fn finish(
    domains: &mut Domains,
    mut request: Option<&mut Request>,
    flight: &mut Flight,
    worker: Result<(), Error>,
) -> (DomainOutcome, Vec<TaskId>, Vec<TaskGroup>) {
    let mut grant = flight.grant.lock().unwrap();
    // An owner can be dropped while a tick holds the root. Retire its private
    // graph with the grant instead of publishing to a closing or removed domain.
    if grant.compute.info.every.is_some()
        && flight
            .writes
            .iter()
            .any(|handle| domains.get(*handle).is_err())
    {
        return (DomainOutcome::Closed, Vec::new(), Vec::new());
    }
    let completed = grant.completed.take();
    restore_roots(domains, &mut grant.compute);
    let result = (|| {
        let computed = match completed {
            Some(result) => result?,
            None => {
                worker?;
                return Err(invalid("Domain worker stopped before execution"));
            }
        };
        if let Some(staged) = &flight.staged {
            staged.validate(domains).map_err(|reason| {
                if let Some(r) = request.as_deref_mut() {
                    r.access_error = Some(reason);
                }
                reason.when_error()
            })?;
        }
        let mut batch = computed.batch.map(outbox::PendingBatch::into_local);
        if let Some(batch) = &mut batch {
            batch.prepare(domains).map_err(|status| {
                let token = batch.failed_target.unwrap_or(0);
                match status {
                    commits::Status::OutboxFull => access::Rejection::OutboxFull(token),
                    commits::Status::OutboxClosed => access::Rejection::OutboxClosed(token),
                    _ => access::Rejection::InvalidAccess,
                }
                .when_error()
            })?;
        }
        let mut value = InstanceValue::Unit;
        if let Some(request) = request {
            let Work::Pair(pair) = &request.work else {
                unreachable!()
            };
            if pair.readonly() && pair.output.as_ref().is_none_or(|o| o.snapshot) {
                request.observed_reads =
                    Some(reads::ReadSet::capture_many(domains, &pair.handles)?);
            }
            if let Some(output) = &pair.output {
                let extra = computed
                    .output
                    .capacity()
                    .saturating_sub(output.words.borrow().capacity())
                    .checked_mul(8)
                    .ok_or_else(|| limited("Domain result size overflow"))?;
                let bytes = domains
                    .request_bytes
                    .checked_add(extra)
                    .filter(|n| *n <= domains.limits.max_request_bytes)
                    .ok_or_else(|| limited("Domain request byte limit exceeded"))?;
                domains.request_bytes = bytes;
                request.charge += extra;
                request.parallel_output = Some(computed.charge);
                *output.words.borrow_mut() = computed.output;
            } else {
                value = InstanceValue::from_bits(
                    &pair.info.signature.ret,
                    computed.output.first().copied().unwrap_or(0),
                )
                .ok_or_else(|| invalid("Invalid domain scalar result"))?;
            }
        }
        for handle in &flight.writes {
            if let Some(domain) = domains.entries.get_mut(&handle.sequence) {
                domain.revision += 1;
            }
        }
        if let Some(staged) = &mut flight.staged {
            staged.publish(domains);
        }
        if let Some(batch) = &mut batch {
            batch.publish();
            batch.wake();
        }
        Ok(value)
    })();
    let mut jobs = Vec::new();
    let mut groups = Vec::new();
    let outcome = match result {
        Ok(value) => DomainOutcome::Value(value),
        Err(error) => {
            if grant.entered {
                for handle in &flight.writes {
                    pairs::isolate_write(domains, handle.sequence, &error, &mut jobs, &mut groups);
                }
            }
            DomainOutcome::Failed(error)
        }
    };
    (outcome, jobs, groups)
}

struct Gate;
impl Drop for Gate {
    fn drop(&mut self) {
        CONTEXT.with(|slot| {
            if let Some(c) = slot.borrow_mut().as_mut() {
                c.barriers -= 1;
                c.wake.wake();
            }
        });
    }
}
unsafe extern "C" fn stop_gate(frame: *mut CpsFrame, _: u32) {
    let pointer = (*frame).host_context.cast::<Gate>();
    (*frame).host_context = std::ptr::null_mut();
    (*frame).host_stop = None;
    if !pointer.is_null() {
        drop(Box::from_raw(pointer));
    }
}
/// A publication/migration or legacy storage operation drains granted attempts,
/// without waiting for ordinary VM flows. Cancellation drops its gate as well.
pub(crate) unsafe fn gate(frame: &mut CpsFrame) -> bool {
    if !active() {
        return true;
    }
    if frame.host_context.is_null() {
        CONTEXT.with(|slot| slot.borrow_mut().as_mut().unwrap().barriers += 1);
        frame.host_context = Box::into_raw(Box::new(Gate)).cast();
        frame.host_stop = Some(stop_gate);
    }
    if busy() {
        if let Some(waker) = current_waker() {
            CONTEXT.with(|slot| {
                let mut c = slot.borrow_mut();
                let c = c.as_mut().unwrap();
                if !c.waiters.iter().any(|w| w.same_task(&waker)) {
                    c.waiters.push(waker);
                }
            });
        }
        frame.wake = None;
        false
    } else {
        stop_gate(frame, 0);
        true
    }
}

#[cfg(test)]
mod tests;
