//! In-memory tracker for long-running or integrity-sensitive operations.
//!
//! The updater must not install while a backup, restore, finalization, or
//! payment is in flight. Commands that perform those operations hold an
//! activity token for their whole duration; the install path refuses to run
//! while any token is active.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default, Debug)]
pub struct ActivityTracker {
    active: Arc<Mutex<BTreeMap<&'static str, u32>>>,
}

impl ActivityTracker {
    pub fn begin(&self, kind: &'static str) -> ActivityToken {
        let mut guard = self
            .active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard.entry(kind).or_insert(0) += 1;
        drop(guard);
        ActivityToken {
            tracker: self.clone(),
            kind,
        }
    }

    pub fn is_idle(&self) -> bool {
        self.active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .is_empty()
    }

    pub fn active_kinds(&self) -> Vec<&'static str> {
        self.active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .keys()
            .copied()
            .collect()
    }

    fn end(&self, kind: &'static str) {
        let mut guard = self
            .active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(count) = guard.get_mut(kind) {
            if *count <= 1 {
                guard.remove(kind);
            } else {
                *count -= 1;
            }
        }
    }
}

#[derive(Debug)]
pub struct ActivityToken {
    tracker: ActivityTracker,
    kind: &'static str,
}

impl Drop for ActivityToken {
    fn drop(&mut self) {
        self.tracker.end(self.kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_mark_activity_until_dropped() {
        let tracker = ActivityTracker::default();
        assert!(tracker.is_idle());
        let first = tracker.begin("backup");
        let second = tracker.begin("backup");
        assert!(!tracker.is_idle());
        assert_eq!(tracker.active_kinds(), vec!["backup"]);
        drop(first);
        assert!(!tracker.is_idle());
        drop(second);
        assert!(tracker.is_idle());
    }
}
