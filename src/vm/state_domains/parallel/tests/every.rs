use super::*;

// Holding the first automatic write grant at worker entry forces the second
// instance to arrive on another worker or time out. No clock-speed comparison.
#[cfg(unix)]
#[test]
fn direct_parallel_every_ticks_overlap_on_three_backends() {
    use crate::backends::aot::tests::linked_task_entries;
    use crate::runtime::cps::CpsEntry;
    let _serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let source = match std::env::var_os("JOKY_TEST_EVERY_SOURCE") {
        Some(path) => std::fs::read_to_string(path).unwrap(),
        None => include_str!("../../../../../tests/fixtures/parallel_every.jk").to_owned(),
    };
    let (_scratch, entries, library) = linked_task_entries(&source, &["main"], "parallel-every");
    for mode in [Some(VmMode::Interpreter), Some(VmMode::Jit), None] {
        let budget = TaskBudget::new(64 << 20);
        let root = if let Some(mode) = mode {
            let mut vm = VmEngine::with_mode(mode);
            vm.set_prelude_enabled(false);
            vm.load_source(&source).unwrap();
            vm.prepare_parallel_task("main", vec![], vec![budget.clone()])
                .unwrap()
        } else {
            let entry = &entries[0];
            // The shared library retains the compiler-emitted entry and all domain adapters.
            unsafe {
                entry.prepare(
                    *library.get::<CpsEntry>(entry.symbol().as_bytes()).unwrap(),
                    library.clone(),
                    vec![],
                    vec![budget.clone()],
                )
            }
            .unwrap()
        };
        // The root and both constructors are assigned workers before the first two
        // ticks. Leave the pinned root runnable while both tick workers are held.
        let mut pool = ParallelExecutor::new(8, 128).unwrap();
        let probe = Probe::start(Some(root.test_storage()));
        let reset = Reset(probe.clone());
        let task = root.submit(&pool).unwrap();
        probe.wait(2);
        probe.wait_for(
            |s| s.waiting_writer,
            "a same-domain writer must queue behind a held tick",
        );
        {
            let state = probe.state.lock().unwrap();
            assert_ne!(state.threads[0], state.threads[1], "{mode:?}");
        }
        drop(reset);
        task.wait().unwrap();
        task.take_result().unwrap();
        drop(task);
        pool.wait_closed();
        assert_eq!(budget.used(), 0, "{mode:?}");
    }
}

#[test]
fn parallel_every_skips_missed_beats_and_closes_with_contended_grants() {
    use crate::runtime::executor::Clock;
    use std::cell::Cell;
    struct ManualClock(Cell<Instant>);
    impl Clock for ManualClock {
        fn now(&self) -> Instant {
            self.0.get()
        }
    }
    // One executor batch polls the timer, the next delivers its queued turn.
    fn dispatch_due(vm: &VmEngine) {
        vm.poll_tasks(128).unwrap();
        vm.poll_tasks(128).unwrap();
        drive();
    }
    const ROOMS: &str = r#"import joky/domain
        #state struct Room { hp: Int32 }
        impl Room { #every(10ms) fn tick(&mut self) { self.hp += 1 } }
        struct Player { damage: Int32 }
        fn room(hp: Int32) -> Room { Room { hp } }
        fn player(damage: Int32) -> Player { Player { damage } }
        fn operation(a: domain.WriteHandle<Room>, b: domain.ReadHandle<Player>, n: Int32) @suspends -> Int32 {
            when "r8probe" (mut a, b) { a.hp -= n + b.damage; a.hp }
        }
    "#;
    let _serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for mode in [VmMode::Jit, VmMode::Interpreter] {
        let storage = Storage::new(vec![]).unwrap();
        let _guard = Guard::enter(&storage);
        let pool = ParallelExecutor::new(3, 32).unwrap();
        let parent = pool
            .submitter()
            .publish(
                storage.clone(),
                Arc::new(()),
                Box::new(|| Ok(Box::new(Park))),
            )
            .unwrap();
        let context = BlockingContext::new().unwrap();
        let _scope = Scope::enter(parent.domain_spawner(), context.waker());
        let mut vm = VmEngine::with_mode(mode);
        let epoch = Instant::now();
        let clock = Rc::new(ManualClock(Cell::new(epoch)));
        vm.configure_tasks(clock.clone(), 64).unwrap();
        vm.load_source(ROOMS).unwrap();
        let room = vm
            .create_domain("room", &[InstanceValue::Int32(48)])
            .unwrap();
        let player = vm
            .create_domain("player", &[InstanceValue::Int32(4)])
            .unwrap();
        let handles = [room.write_handle(), player.read_handle()];

        // Three deadlines have passed. Hold the single admitted tick, then queue a player write.
        clock.0.set(epoch + Duration::from_millis(35));
        let tick = Probe::start(Some(&storage));
        let reset = Reset(tick.clone());
        dispatch_due(&vm);
        tick.wait(1);
        let (mut hit, result) = queue(&vm, &handles, WRITE);
        clock.0.set(epoch + Duration::from_millis(99));
        dispatch_due(&vm);
        assert_eq!(vm.domains.borrow().parallel.flights.len(), 1);
        assert_eq!(vm.domains.borrow().parallel.pending.len(), 1);
        drop(reset);
        drain(&mut vm);
        vm.poll_tasks(128).unwrap();
        assert!(matches!(hit.take_result(), Some(DomainOutcome::Value(_))));
        assert_eq!(*result.borrow(), vec![44]);
        assert_eq!(vm.domain_revision(handles[0]).unwrap(), 2);

        // At 100 ms the next aligned beat fires. Close with this tick in flight.
        clock.0.set(epoch + Duration::from_millis(100));
        let tick = Probe::start(Some(&storage));
        let reset = Reset(tick.clone());
        dispatch_due(&vm);
        tick.wait(1);
        let (mut hit, _) = queue(&vm, &handles, WRITE);
        dispatch_due(&vm);
        assert_eq!(vm.domains.borrow().parallel.pending.len(), 1);
        room.close();
        drop(reset);
        drain(&mut vm);
        assert!(matches!(hit.take_result(), Some(DomainOutcome::Closed)));
        assert_eq!(
            vm.domain_periodic_status(handles[0], "tick"),
            PeriodicStatus::Closed
        );

        // Also close in the reverse order: player already holds the grant, tick still queued.
        let room = vm
            .create_domain("room", &[InstanceValue::Int32(20)])
            .unwrap();
        let handles = [room.write_handle(), player.read_handle()];
        let writer = Probe::install();
        let reset = Reset(writer.clone());
        let (mut hit, _) = queue(&vm, &handles, WRITE);
        vm.poll_tasks(128).unwrap();
        drive();
        writer.wait(1);
        clock.0.set(epoch + Duration::from_millis(200));
        dispatch_due(&vm);
        assert_eq!(vm.domains.borrow().parallel.pending.len(), 1);
        room.close();
        drop(reset);
        drain(&mut vm);
        assert!(matches!(hit.take_result(), Some(DomainOutcome::Closed)));
        player.close();
        clock.0.set(epoch + Duration::from_secs(1));
        drain(&mut vm);
        assert_eq!(vm.task_count(), 0);
        assert_eq!(vm.domains.borrow().usage(), (0, 0, 0, 0));
        parent.cancel();
        parent.wait().unwrap();
    }
}
