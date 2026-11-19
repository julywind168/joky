//! Local child registration shared by native and interpreted task scopes.
//!
//! A caller prepares captures before publication and retains responsibility on
//! publication failure. Published children belong to this scope until completion
//! hands them back for backend-specific cleanup. Tokens survive compaction and
//! are never reused; storage positions and frame pointers are not task identities.
//! This is the local policy, not a cross-thread execution or wake protocol.
mod concurrent;
pub(crate) mod layout;
mod lifecycle;
pub(crate) use concurrent::{CompletionPolicy, GroupPoll, LocalTaskGroup, ScopeKind};

use crate::{Error, ErrorCode, ErrorPhase};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ChildId(u64);

impl ChildId {
    fn allocate(counter: &AtomicU64, count: u64) -> Result<Self, Error> {
        counter
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(count)
            })
            .map(Self)
            .map_err(|_| {
                Error::new_with_code(
                    ErrorPhase::Runtime,
                    ErrorCode::ResourceLimit,
                    "Task identity space exhausted",
                )
            })
    }
}

static NEXT_CHILD: AtomicU64 = AtomicU64::new(1);

pub(crate) fn fresh_identity() -> Result<u64, Error> {
    ChildId::allocate(&NEXT_CHILD, 1).map(|id| id.0)
}

/// Per parent frame, across all open Local scopes. Completed children free a slot.
pub(crate) const MAX_DYNAMIC_TASK_CHILDREN: usize = 65_536;

pub(crate) fn check_dynamic_child_capacity<T>(
    scopes: &[LocalTaskScope<T>],
    prepared: usize,
) -> Result<(), Error> {
    let live: usize = scopes.iter().map(LocalTaskScope::live_len).sum();
    if live >= MAX_DYNAMIC_TASK_CHILDREN.saturating_sub(prepared) {
        return Err(Error::new_with_code(
            ErrorPhase::Runtime,
            ErrorCode::ResourceLimit,
            "Dynamic task quota exceeded",
        ));
    }
    Ok(())
}

struct Child<T> {
    id: ChildId,
    value: Option<T>,
}

pub(crate) struct LocalTaskScope<T> {
    charge: Option<super::parallel::Lease>,
    children: Vec<Child<T>>,
    cursor: usize,
    joining: bool,
    live: usize,
    lifecycle: lifecycle::Lifecycle,
}

impl<T> Default for LocalTaskScope<T> {
    fn default() -> Self {
        Self {
            charge: None,
            children: Vec::new(),
            cursor: 0,
            joining: false,
            live: 0,
            lifecycle: Default::default(),
        }
    }
}

impl<T> LocalTaskScope<T> {
    fn reserve(&mut self, count: usize) -> Result<ChildId, Error> {
        if self.joining || self.lifecycle.selected() {
            return Err(Error::new_with_code(
                ErrorPhase::Runtime,
                ErrorCode::InvalidState,
                "Cannot publish a child into a joining task scope",
            ));
        }
        let capacity = self.children.len().checked_add(count).ok_or_else(|| {
            Error::new_with_code(
                ErrorPhase::Runtime,
                ErrorCode::ResourceLimit,
                "Task capacity overflow",
            )
        })?;
        let bytes = capacity
            .checked_mul(std::mem::size_of::<Child<T>>())
            .and_then(|n| n.checked_add(std::mem::size_of::<Self>()))
            .ok_or_else(|| {
                Error::new_with_code(
                    ErrorPhase::Runtime,
                    ErrorCode::ResourceLimit,
                    "Task capacity overflow",
                )
            })?;
        if let Some(charge) = &mut self.charge {
            charge.resize(bytes)?;
        } else {
            self.charge = super::parallel::reserve_current(bytes)?;
        }
        self.children.try_reserve_exact(count).map_err(|_| {
            Error::new_with_code(
                ErrorPhase::Runtime,
                ErrorCode::ResourceLimit,
                "Task registration capacity exhausted",
            )
        })?;
        ChildId::allocate(&NEXT_CHILD, count as u64)
    }

    pub(crate) fn publish(&mut self, child: T) -> Result<ChildId, (Error, T)> {
        let id = match self.reserve(1) {
            Ok(id) => id,
            Err(error) => return Err((error, child)),
        };
        self.children.push(Child {
            id,
            value: Some(child),
        });
        self.live += 1;
        Ok(id)
    }

    /// Reserve the complete batch before transferring any capture ownership.
    /// No callback or fallible operation occurs during the publication itself.
    pub(crate) fn publish_batch(&mut self, children: Vec<T>) -> Result<(), (Error, Vec<T>)> {
        let first = match self.reserve(children.len()) {
            Ok(id) => id,
            Err(error) => return Err((error, children)),
        };
        self.live += children.len();
        self.children.extend(
            children
                .into_iter()
                .enumerate()
                .map(|(offset, child)| Child {
                    id: ChildId(first.0 + offset as u64),
                    value: Some(child),
                }),
        );
        Ok(())
    }

    pub(crate) fn close(&mut self) {
        self.joining = true;
        if self.is_empty() {
            self.lifecycle.complete();
        }
    }

    pub(crate) fn cancel(&mut self) {
        self.joining = true;
        self.lifecycle.cancel();
    }

    pub(crate) fn fail(&mut self, error: Error) {
        self.joining = true;
        self.lifecycle.fail(error);
    }

    pub(crate) fn begin_drain(&mut self) -> Result<bool, Error> {
        self.lifecycle.begin_drain()
    }

    pub(crate) fn terminal(&self) -> bool {
        self.lifecycle.selected()
    }

    pub(crate) fn draining(&self) -> bool {
        self.lifecycle.draining()
    }

    pub(crate) fn finish_drain(&mut self, cleanup: Result<(), Error>) -> Result<(), Error> {
        self.lifecycle.finish_drain(cleanup)
    }

    /// Detach cleanup ownership after entering drain. No registry borrow spans callbacks.
    pub(crate) fn take_children(&mut self) -> Vec<T> {
        self.live = 0;
        self.cursor = 0;
        std::mem::take(&mut self.children)
            .into_iter()
            .filter_map(|child| child.value)
            .collect()
    }

    /// Detach one child in registration order after entering drain. The caller
    /// owns the cursor so polling state cannot skip a pending child's cleanup.
    pub(crate) fn take_next_child(&mut self, cursor: &mut usize) -> Option<T> {
        while let Some(child) = self.children.get_mut(*cursor) {
            *cursor += 1;
            if let Some(value) = child.value.take() {
                self.live -= 1;
                return Some(value);
            }
        }
        self.children.clear();
        self.cursor = 0;
        None
    }

    pub(crate) fn live_len(&self) -> usize {
        self.live
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.live == 0
    }

    /// Registration order, with eligibility for the body's scheduling round.
    /// Joining scopes are advanced by their join site instead of that round.
    pub(crate) fn entries(&self) -> impl DoubleEndedIterator<Item = (ChildId, &T, bool)> {
        self.children
            .iter()
            .enumerate()
            .filter_map(|(index, child)| {
                child
                    .value
                    .as_ref()
                    .map(|value| (child.id, value, !self.joining && index >= self.cursor))
            })
    }

    pub(crate) fn entries_mut(
        &mut self,
    ) -> impl DoubleEndedIterator<Item = (ChildId, &mut T, bool)> {
        let cursor = self.cursor;
        let joining = self.joining;
        self.children
            .iter_mut()
            .enumerate()
            .filter_map(move |(index, child)| {
                child
                    .value
                    .as_mut()
                    .map(|value| (child.id, value, !joining && index >= cursor))
            })
    }

    fn index(&self, id: ChildId) -> Option<usize> {
        self.children
            .binary_search_by_key(&id, |child| child.id)
            .ok()
    }

    pub(crate) fn get(&self, id: ChildId) -> Option<&T> {
        self.children.get(self.index(id)?)?.value.as_ref()
    }

    pub(crate) fn get_mut(&mut self, id: ChildId) -> Option<&mut T> {
        let index = self.index(id)?;
        self.children[index].value.as_mut()
    }

    pub(crate) fn next(&mut self) -> Option<ChildId> {
        if self.terminal() {
            return None;
        }
        while self.cursor < self.children.len() && self.children[self.cursor].value.is_none() {
            self.cursor += 1;
        }
        self.children.get(self.cursor).map(|child| child.id)
    }

    /// Record a poll once. Completion returns ownership for cleanup; a stale
    /// token cannot remove a different child after compaction or registration.
    pub(crate) fn polled(&mut self, id: ChildId, complete: bool) -> Result<Option<T>, Error> {
        let index = self
            .index(id)
            .filter(|&index| index >= self.cursor && self.children[index].value.is_some())
            .ok_or_else(|| {
                Error::new_with_code(
                    ErrorPhase::Runtime,
                    ErrorCode::InvalidState,
                    "Unknown, completed, or already polled task child",
                )
            })?;
        self.cursor = self.cursor.max(index + 1);
        Ok(if complete {
            self.live -= 1;
            self.children[index].value.take()
        } else {
            None
        })
    }

    fn compact(&mut self) {
        self.cursor = self.children[..self.cursor]
            .iter()
            .filter(|child| child.value.is_some())
            .count();
        self.children.retain(|child| child.value.is_some());
        if self.children.capacity() > self.children.len().saturating_mul(4).max(16) {
            self.children.shrink_to(self.children.len().max(8));
        }
    }

    /// Finish a body round without restarting a join interrupted by slicing.
    pub(crate) fn finish_round(&mut self) {
        self.compact();
        if !self.joining {
            self.cursor = 0;
        }
    }

    pub(crate) fn restart_join_round(&mut self) {
        self.compact();
        self.cursor = 0;
    }

    #[cfg(test)]
    pub(crate) fn storage(&self) -> (usize, usize) {
        (self.children.len(), self.children.capacity())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_child_quota_counts_live_and_prepared_children_across_scopes() {
        let mut scopes = [LocalTaskScope::default(), LocalTaskScope::default()];
        scopes[0]
            .publish_batch(vec![(); MAX_DYNAMIC_TASK_CHILDREN - 1])
            .unwrap();
        check_dynamic_child_capacity(&scopes, 0).unwrap();
        assert_eq!(
            check_dynamic_child_capacity(&scopes, 1).unwrap_err().code(),
            ErrorCode::ResourceLimit
        );
        let last = scopes[1].publish(()).unwrap();
        assert!(check_dynamic_child_capacity(&scopes, 0).is_err());
        scopes[1].polled(last, true).unwrap();
        check_dynamic_child_capacity(&scopes, 0).unwrap();
    }

    #[test]
    fn task_scope_tokens_survive_compaction_and_reject_late_completion() {
        let mut scope = LocalTaskScope::default();
        let first = scope.publish(10).unwrap();
        let second = scope.publish(20).unwrap();
        scope.polled(first, false).unwrap();
        assert!(scope.polled(first, false).is_err());
        assert_eq!(scope.polled(second, true).unwrap(), Some(20));
        scope.finish_round();
        let third = scope.publish(30).unwrap();
        assert_eq!(scope.get(first), Some(&10));
        assert!(scope.polled(second, true).is_err());
        assert_eq!(scope.get(third), Some(&30));
        assert_eq!(scope.next(), Some(first));
        scope.polled(first, false).unwrap();
        assert_eq!(scope.next(), Some(third));
        let mut other = LocalTaskScope::default();
        let other_id = other.publish(40).unwrap();
        assert_ne!(other_id, first);
        assert_eq!(other.get(first), None);
        assert_eq!(scope.get(other_id), None);
    }

    #[test]
    fn task_scope_close_preserves_cursor_and_returns_rejected_ownership() {
        use std::cell::Cell;
        struct Owner<'a>(&'a Cell<usize>);
        impl Drop for Owner<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let drops = Cell::new(0);
        let mut scope = LocalTaskScope::default();
        let first = scope.publish(Owner(&drops)).unwrap_or_else(|_| panic!());
        let second = scope.publish(Owner(&drops)).unwrap_or_else(|_| panic!());
        scope.close();
        drop(scope.polled(first, true).unwrap());
        assert_eq!(drops.get(), 1);
        scope.finish_round();
        assert_eq!(scope.next(), Some(second));
        assert!(scope.entries().all(|(_, _, ready)| !ready));
        let (_, rejected) = scope
            .publish_batch(vec![Owner(&drops), Owner(&drops)])
            .err()
            .unwrap();
        assert_eq!(drops.get(), 1);
        drop(rejected);
        scope.polled(second, false).unwrap();
        assert_eq!(scope.next(), None);
        assert!(!scope.is_empty());
        scope.restart_join_round();
        assert_eq!(scope.next(), Some(second));
        drop(scope);
        assert_eq!(drops.get(), 4);
    }

    #[test]
    fn task_scope_identity_exhaustion_does_not_wrap() {
        let counter = AtomicU64::new(u64::MAX - 1);
        assert!(ChildId::allocate(&counter, 2).is_err());
        assert_eq!(counter.load(Ordering::Relaxed), u64::MAX - 1);
        assert_eq!(
            ChildId::allocate(&counter, 1).unwrap(),
            ChildId(u64::MAX - 1)
        );
        assert!(ChildId::allocate(&counter, 1).is_err());
        assert_eq!(counter.load(Ordering::Relaxed), u64::MAX);
    }
}
