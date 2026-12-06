#[derive(Debug)]
pub(super) struct PendingTransition<T> {
    source_epoch: u64,
    value: Option<T>,
}

impl<T> Default for PendingTransition<T> {
    fn default() -> Self {
        Self {
            source_epoch: 0,
            value: None,
        }
    }
}

impl<T> PendingTransition<T> {
    pub fn update(&mut self, source_epoch: u64, value: Option<T>) {
        if self.source_epoch != source_epoch {
            self.source_epoch = source_epoch;
            self.value = None;
        }
        if value.is_some() {
            self.value = value;
        }
    }

    pub fn take(&mut self) -> Option<T> {
        self.value.take()
    }
}

#[cfg(test)]
mod tests {
    use super::PendingTransition;

    #[test]
    fn same_source_transport_delivers_transition_once() {
        for command in ["pause", "seek", "resume"] {
            let mut pending = PendingTransition::default();
            let mut queue_cursor = 0;
            pending.update(0, Some(1));
            pending.update(0, None);
            if let Some(index) = pending.take() {
                queue_cursor = index;
            }
            assert_eq!(queue_cursor, 1, "transition lost across {command}");
            assert!(pending.take().is_none(), "transition delivered twice");
        }
    }

    #[test]
    fn source_replacement_discards_the_old_transition() {
        let mut pending = PendingTransition::default();
        pending.update(0, Some(1));
        pending.update(1, None);
        assert!(pending.take().is_none());
        pending.update(1, Some(2));
        assert_eq!(pending.take(), Some(2));
    }
}
