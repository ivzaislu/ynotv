//! Platform-independent ownership for JNI Surface references.
//! Revocation keeps borrowed references alive; it does not keep an Android Surface valid.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

pub struct SurfaceLease<T> {
    resource: Arc<T>,
    valid: Arc<AtomicBool>,
    generation: i64,
}

impl<T> Clone for SurfaceLease<T> {
    fn clone(&self) -> Self {
        Self {
            resource: self.resource.clone(),
            valid: self.valid.clone(),
            generation: self.generation,
        }
    }
}

impl<T> SurfaceLease<T> {
    pub fn resource(&self) -> &T {
        &self.resource
    }
    pub fn is_valid(&self) -> bool {
        self.valid.load(Ordering::Acquire)
    }
    pub fn generation(&self) -> i64 {
        self.generation
    }
}

pub struct SurfaceSlot<T> {
    generation: i64,
    current: Option<SurfaceLease<T>>,
}

impl<T> Default for SurfaceSlot<T> {
    fn default() -> Self {
        Self {
            generation: 0,
            current: None,
        }
    }
}

impl<T> SurfaceSlot<T> {
    pub fn attach(&mut self, resource: T) -> Result<i64, &'static str> {
        let generation = self
            .generation
            .checked_add(1)
            .ok_or("Surface generation exhausted")?;
        if let Some(previous) = self.current.take() {
            previous.valid.store(false, Ordering::Release);
        }
        self.generation = generation;
        self.current = Some(SurfaceLease {
            resource: Arc::new(resource),
            valid: Arc::new(AtomicBool::new(true)),
            generation,
        });
        Ok(generation)
    }

    pub fn lease(&self) -> Option<SurfaceLease<T>> {
        self.current.clone()
    }

    /// An old Activity callback must never invalidate a newer Surface.
    pub fn detach(&mut self, generation: i64) -> bool {
        if self.current.as_ref().map(SurfaceLease::generation) != Some(generation) {
            return false;
        }
        if let Some(previous) = self.current.take() {
            previous.valid.store(false, Ordering::Release);
        }
        true
    }
}

impl<T> Drop for SurfaceSlot<T> {
    fn drop(&mut self) {
        if let Some(lease) = self.current.take() {
            lease.valid.store(false, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    struct Counted(Arc<AtomicUsize>);
    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn stale_activity_cannot_detach_replacement() {
        let mut slot = SurfaceSlot::default();
        let first = slot.attach("first").unwrap();
        let old = slot.lease().unwrap();
        let second = slot.attach("second").unwrap();
        assert!(!old.is_valid());
        assert!(!slot.detach(first));
        let new = slot.lease().unwrap();
        assert!(new.is_valid());
        assert_eq!(*new.resource(), "second");
        assert!(slot.detach(second));
        assert!(!new.is_valid());
        assert!(!slot.detach(second));
        assert!(slot.lease().is_none());
    }

    #[test]
    fn revoked_resource_lives_until_last_lease_is_dropped() {
        let drops = Arc::new(AtomicUsize::new(0));
        let mut slot = SurfaceSlot::default();
        let generation = slot.attach(Counted(drops.clone())).unwrap();
        let lease = slot.lease().unwrap();
        let worker_lease = lease.clone();
        assert!(slot.detach(generation));
        assert!(!worker_lease.is_valid());
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        drop(lease);
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        drop(worker_lease);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn dropping_registry_revokes_outstanding_leases() {
        let mut slot = SurfaceSlot::default();
        slot.attach(42).unwrap();
        let lease = slot.lease().unwrap();
        drop(slot);
        assert!(!lease.is_valid());
        assert_eq!(*lease.resource(), 42);
    }

    #[test]
    fn generation_exhaustion_preserves_existing_surface() {
        let mut slot = SurfaceSlot::default();
        let generation = slot.attach("original").unwrap();
        slot.generation = i64::MAX;
        assert!(slot.attach("replacement").is_err());
        assert_eq!(slot.lease().unwrap().generation(), generation);
        assert!(slot.lease().unwrap().is_valid());
    }

    #[test]
    fn worker_observes_revocation_without_losing_its_resource() {
        let drops = Arc::new(AtomicUsize::new(0));
        let mut slot = SurfaceSlot::default();
        let generation = slot.attach(Counted(drops.clone())).unwrap();
        let worker_lease = slot.lease().unwrap();
        let (notify, wait) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            wait.recv().unwrap();
            assert!(!worker_lease.is_valid());
            assert_eq!(worker_lease.resource().0.load(Ordering::SeqCst), 0);
        });
        assert!(slot.detach(generation));
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        notify.send(()).unwrap();
        worker.join().unwrap();
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }
}
