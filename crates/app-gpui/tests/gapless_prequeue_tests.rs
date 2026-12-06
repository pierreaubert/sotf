#[path = "../app/gapless_prequeue.rs"]
mod gapless_prequeue;

#[path = "../app/pending_transition.rs"]
mod pending_transition;

#[cfg(feature = "dev-api")]
mod actor_transition {
    use sotf_audio_player::{Album, Player, Queue, Track};
    use sotf_audio_player_gpui::app::player_handle::{
        PlayerCommandReceipt, PlayerHandle, PlayerSnapshotRead, PlayerSnapshotRequest,
    };
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    fn wait_for(receipt: &PlayerCommandReceipt) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while receipt.poll().is_none() {
            assert!(Instant::now() < deadline, "actor command timed out");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn snapshot(handle: &PlayerHandle) -> PlayerSnapshotRead {
        handle
            .request_snapshot(PlayerSnapshotRequest::default())
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(snapshot) = handle.read_snapshot() {
                return snapshot;
            }
            assert!(Instant::now() < deadline, "snapshot timed out");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn queue() -> Queue {
        let mut queue = Queue::new();
        queue.add(Album {
            tracks: ["01.flac", "02.flac", "03.flac"]
                .into_iter()
                .map(|name| Track {
                    path: PathBuf::from(name),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        });
        queue.start().unwrap();
        queue
    }

    #[test]
    fn same_source_commands_preserve_pending_queue_advance() {
        for command in ["pause", "seek", "resume"] {
            let handle = PlayerHandle::new(Player::new());
            snapshot(&handle);
            wait_for(&handle.qa_seed_gapless_transition("02.flac".into()).unwrap());
            match command {
                "pause" => handle.pause().unwrap(),
                "seek" => handle.seek(1.0).unwrap(),
                "resume" => handle.resume().unwrap(),
                _ => unreachable!(),
            }
            wait_for(&handle.last_transport_receipt().unwrap());
            let state = snapshot(&handle);
            let mut queue = queue();
            if state.playback_state.gapless_transition.is_some() {
                queue.next_track();
            }
            assert_eq!(
                queue[0].current_track_index, 1,
                "lost transition after {command}"
            );
            assert!(
                snapshot(&handle)
                    .playback_state
                    .gapless_transition
                    .is_none()
            );
        }
    }

    #[test]
    fn source_replacement_discards_pending_queue_advance() {
        let handle = PlayerHandle::new(Player::new());
        snapshot(&handle);
        wait_for(&handle.qa_seed_gapless_transition("02.flac".into()).unwrap());
        wait_for(&handle.qa_source_replacement_barrier().unwrap());
        let state = snapshot(&handle);
        let mut queue = queue();
        if state.playback_state.gapless_transition.is_some() {
            queue.next_track();
        }
        assert_eq!(queue[0].current_track_index, 0);
    }
}
