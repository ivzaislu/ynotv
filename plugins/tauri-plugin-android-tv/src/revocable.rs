//! Synchronous resource ownership for Surface callbacks: close waits for active calls.
use std::sync::Mutex;

pub struct Revocable<T>(Mutex<Option<T>>);

impl<T> Revocable<T> {
    pub fn new(value: T) -> Self {
        Self(Mutex::new(Some(value)))
    }

    pub fn with<R>(&self, action: impl FnOnce(&T) -> R) -> Option<R> {
        let guard = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.as_ref().map(action)
    }

    pub fn close(&self) -> bool {
        self.close_with(|| {})
    }

    pub fn close_with(&self, on_closed: impl FnOnce()) -> bool {
        let mut guard = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(value) = guard.take() {
            // Destroy under the gate: another close cannot return before destruction finishes.
            drop(value);
            on_closed();
            true
        } else {
            false
        }
    }
}

/// Rust drops fields in declaration order. The player must die before its Surface lease.
pub struct BoundResource<P, S> {
    pub player: P,
    pub surface: S,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Arc};

    struct Tracked(&'static str, Arc<Mutex<Vec<&'static str>>>);
    impl Drop for Tracked {
        fn drop(&mut self) {
            self.1.lock().unwrap().push(self.0);
        }
    }

    #[test]
    fn closes_player_before_surface_once_and_rejects_later_calls() {
        let drops = Arc::new(Mutex::new(Vec::new()));
        let resource = Revocable::new(BoundResource {
            player: Tracked("player", drops.clone()),
            surface: Tracked("surface", drops.clone()),
        });
        assert!(resource.with(|_| ()).is_some());
        assert!(resource.close());
        assert!(!resource.close());
        assert!(resource
            .with(|_| panic!("closed resources must not be accessed"))
            .is_none());
        assert_eq!(*drops.lock().unwrap(), vec!["player", "surface"]);
    }

    #[test]
    fn close_waits_for_inflight_calls_and_drop_before_returning() {
        let drops = Arc::new(Mutex::new(Vec::new()));
        let resource = Arc::new(Revocable::new(Tracked("player", drops.clone())));
        let worker_resource = resource.clone();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            worker_resource.with(|_| {
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
            });
        });
        entered_rx.recv().unwrap();
        let closer_resource = resource.clone();
        let (started_tx, started_rx) = mpsc::channel();
        let (closed_tx, closed_rx) = mpsc::channel();
        let closer = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            assert!(closer_resource.close());
            closed_tx.send(()).unwrap();
        });
        started_rx.recv().unwrap();
        assert!(closed_rx.try_recv().is_err());
        assert!(drops.lock().unwrap().is_empty());
        release_tx.send(()).unwrap();
        closed_rx.recv().unwrap();
        assert_eq!(*drops.lock().unwrap(), vec!["player"]);
        worker.join().unwrap();
        closer.join().unwrap();
    }

    #[test]
    fn a_panicking_call_does_not_prevent_later_teardown() {
        let resource = Revocable::new(42);
        let _ = std::panic::catch_unwind(|| resource.with(|_| panic!("test")));
        assert!(resource.close());
        assert!(resource.with(|_| ()).is_none());
    }

    #[test]
    fn simultaneous_close_waits_for_the_same_destructor() {
        struct BlockingDrop(mpsc::Sender<()>, mpsc::Receiver<()>);
        impl Drop for BlockingDrop {
            fn drop(&mut self) {
                self.0.send(()).unwrap();
                self.1.recv().unwrap();
            }
        }
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let resource = Arc::new(Revocable::new(BlockingDrop(entered_tx, release_rx)));
        let first = resource.clone();
        let first = std::thread::spawn(move || assert!(first.close()));
        entered_rx.recv().unwrap();
        let second = resource.clone();
        let (started_tx, started_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let second = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            assert!(!second.close());
            done_tx.send(()).unwrap();
        });
        started_rx.recv().unwrap();
        assert!(done_rx.try_recv().is_err());
        release_tx.send(()).unwrap();
        done_rx.recv().unwrap();
        first.join().unwrap();
        second.join().unwrap();
    }

    #[test]
    fn close_acknowledgement_waits_for_the_closed_notification() {
        let resource = Arc::new(Revocable::new(42));
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let first = resource.clone();
        let first = std::thread::spawn(move || {
            assert!(first.close_with(|| {
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
            }));
        });
        entered_rx.recv().unwrap();
        let second = resource.clone();
        let (started_tx, started_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let second = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            assert!(!second.close());
            done_tx.send(()).unwrap();
        });
        started_rx.recv().unwrap();
        assert!(done_rx.try_recv().is_err());
        release_tx.send(()).unwrap();
        done_rx.recv().unwrap();
        first.join().unwrap();
        second.join().unwrap();
    }
}
