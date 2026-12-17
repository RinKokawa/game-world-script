//! Each key denotes one instant in a single world's clock.
use std::collections::BTreeMap;

pub struct Timeline<E> {
    pending: BTreeMap<u64, Vec<E>>,
    committed: Option<u64>,
}

impl<E> Default for Timeline<E> {
    fn default() -> Self {
        Self { pending: BTreeMap::new(), committed: None }
    }
}

impl<E> Timeline<E> {
    /// Return the original event if this instant has already been drained.
    pub fn schedule(&mut self, at: u64, event: E) -> Result<(), E> {
        if self.committed.is_some_and(|t| at <= t) {
            return Err(event);
        }
        self.pending.entry(at).or_default().push(event);
        Ok(())
    }

    /// Evaluate the whole batch against one snapshot before applying changes.
    pub fn next_batch(&mut self) -> Option<(u64, Vec<E>)> {
        let batch = self.pending.pop_first()?;
        self.committed = Some(batch.0);
        Some(batch)
    }
}

#[test]
fn groups_instants_and_rejects_late_events() {
    let mut queue = Timeline::default();
    for t in [1303, 1300, 1300] {
        queue.schedule(t, t).unwrap();
    }
    assert_eq!(queue.next_batch(), Some((1300, vec![1300, 1300])));
    assert!(queue.schedule(1299, 0).is_err());
    assert_eq!(queue.next_batch(), Some((1303, vec![1303])));
    assert!(queue.next_batch().is_none());
}
