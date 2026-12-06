use std::path::PathBuf;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct PrequeueKey {
    pub queue_index: usize,
    pub track_index: usize,
    pub current: PathBuf,
    pub next: PathBuf,
}

#[derive(Default)]
pub(super) struct GaplessPrequeue {
    queued: Option<PrequeueKey>,
}

impl GaplessPrequeue {
    pub fn submit<E>(
        &mut self,
        key: PrequeueKey,
        send: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), E> {
        if self.queued.as_ref() == Some(&key) {
            return Ok(());
        }
        send()?;
        self.queued = Some(key);
        Ok(())
    }

    pub fn clear(&mut self) {
        self.queued = None;
    }

    pub fn clear_if(&mut self, key: &PrequeueKey) {
        if self.queued.as_ref() == Some(key) {
            self.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(track: usize, current: &str, next: &str) -> PrequeueKey {
        PrequeueKey {
            queue_index: 0,
            track_index: track,
            current: current.into(),
            next: next.into(),
        }
    }

    #[test]
    fn stale_ticks_cannot_queue_a_consumed_track_again() {
        let mut pending = GaplessPrequeue::default();
        let mut commands = Vec::new();
        let first = key(0, "01", "02");
        let second = key(1, "02", "03");
        for entry in [first.clone(), first, second.clone(), second] {
            pending
                .submit(entry.clone(), || {
                    commands.push(entry.next);
                    Ok::<_, ()>(())
                })
                .unwrap();
        }
        assert_eq!(commands, [PathBuf::from("02"), PathBuf::from("03")]);
    }

    #[test]
    fn queue_edits_and_transport_reset_allow_a_new_submission() {
        let mut pending = GaplessPrequeue::default();
        let first = key(0, "01", "02");
        let changed = key(0, "01", "03");
        let mut count = 0;
        for entry in [first.clone(), changed.clone()] {
            pending
                .submit(entry, || {
                    count += 1;
                    Ok::<_, ()>(())
                })
                .unwrap();
        }
        pending.clear_if(&first);
        pending
            .submit(changed.clone(), || {
                count += 1;
                Ok::<_, ()>(())
            })
            .unwrap();
        assert_eq!(count, 2);
        pending.clear();
        pending
            .submit(changed, || {
                count += 1;
                Ok::<_, ()>(())
            })
            .unwrap();
        assert_eq!(count, 3);
    }

    #[test]
    fn consecutive_queue_entries_may_repeat_the_same_file() {
        let mut pending = GaplessPrequeue::default();
        let mut commands = Vec::new();
        for track_index in 0..2 {
            let entry = key(track_index, "same", "same");
            pending
                .submit(entry.clone(), || {
                    commands.push(entry.next);
                    Ok::<_, ()>(())
                })
                .unwrap();
        }
        assert_eq!(commands.len(), 2);
    }

    #[test]
    fn failed_submission_can_be_retried() {
        let mut pending = GaplessPrequeue::default();
        let entry = key(0, "01", "02");
        assert!(pending.submit(entry.clone(), || Err::<(), _>(())).is_err());
        let mut sent = false;
        pending
            .submit(entry, || {
                sent = true;
                Ok::<_, ()>(())
            })
            .unwrap();
        assert!(sent);
    }
}
