use crate::surface_slot::{SurfaceLease, SurfaceSlot};
use std::sync::{Arc, Weak};

/// close must finish all native use of the Surface before returning.
pub trait SurfaceConsumer: Send + Sync {
    fn close(&self);
    fn is_active(&self) -> bool;
    fn resize(&self, width: u32, height: u32) -> Result<(), String>;
}

/// Callers serialize access. Lock order is registry -> consumer, never the reverse.
pub struct SurfaceRegistry<T> {
    surfaces: SurfaceSlot<T>,
    consumer: Option<(i64, Weak<dyn SurfaceConsumer>)>,
    size: Option<(u32, u32)>,
}

impl<T> Default for SurfaceRegistry<T> {
    fn default() -> Self {
        Self {
            surfaces: SurfaceSlot::default(),
            consumer: None,
            size: None,
        }
    }
}

impl<T> SurfaceRegistry<T> {
    fn close_consumer(&mut self) {
        if let Some((_, consumer)) = self.consumer.take() {
            if let Some(consumer) = consumer.upgrade() {
                consumer.close();
            }
        }
    }

    pub fn attach(&mut self, resource: T) -> Result<i64, &'static str> {
        self.close_consumer();
        self.size = None;
        self.surfaces.attach(resource)
    }

    pub fn detach(&mut self, generation: i64) -> bool {
        if self.surfaces.lease().as_ref().map(SurfaceLease::generation) != Some(generation) {
            return false;
        }
        self.close_consumer();
        self.size = None;
        self.surfaces.detach(generation)
    }

    pub fn current(&self) -> Option<SurfaceLease<T>> {
        self.surfaces.lease()
    }

    /// Factory runs under the caller's registry gate: detach cannot race player creation.
    pub fn bind<C: SurfaceConsumer + 'static>(
        &mut self,
        factory: impl FnOnce(SurfaceLease<T>) -> Result<Arc<C>, String>,
    ) -> Result<Arc<C>, String> {
        let surface = self
            .surfaces
            .lease()
            .filter(SurfaceLease::is_valid)
            .ok_or("Android Surface is not ready")?;
        let generation = surface.generation();
        self.close_consumer();
        let consumer = factory(surface)?;
        if let Some((width, height)) = self.size {
            if let Err(error) = consumer.resize(width, height) {
                consumer.close();
                return Err(error);
            }
        }
        let erased: Arc<dyn SurfaceConsumer> = consumer.clone();
        self.consumer = Some((generation, Arc::downgrade(&erased)));
        Ok(consumer)
    }

    pub fn is_bound(&self, generation: i64) -> bool {
        self.consumer
            .as_ref()
            .filter(|(token, _)| *token == generation)
            .and_then(|(_, consumer)| consumer.upgrade())
            .is_some_and(|consumer| consumer.is_active())
    }

    pub fn resize(&mut self, generation: i64, width: u32, height: u32) -> Result<bool, String> {
        if self.surfaces.lease().as_ref().map(SurfaceLease::generation) != Some(generation) {
            return Ok(false);
        }
        if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 {
            return Err("Invalid Android Surface size".into());
        }
        self.size = Some((width, height));
        if let Some(consumer) = self.consumer.as_ref().and_then(|(_, weak)| weak.upgrade()) {
            if consumer.is_active() {
                if let Err(error) = consumer.resize(width, height) {
                    // Closing through the application can race this callback.
                    if consumer.is_active() {
                        return Err(error);
                    }
                }
            }
        }
        Ok(true)
    }
}

impl<T> Drop for SurfaceRegistry<T> {
    fn drop(&mut self) {
        self.close_consumer();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    };

    struct Consumer {
        surface: SurfaceLease<&'static str>,
        active: AtomicBool,
        closed_while_surface_valid: AtomicBool,
        size: Mutex<Option<(u32, u32)>>,
    }
    impl Consumer {
        fn new(surface: SurfaceLease<&'static str>) -> Arc<Self> {
            Arc::new(Self {
                surface,
                active: AtomicBool::new(true),
                closed_while_surface_valid: AtomicBool::new(false),
                size: Mutex::new(None),
            })
        }
    }
    impl SurfaceConsumer for Consumer {
        fn close(&self) {
            self.closed_while_surface_valid
                .store(self.surface.is_valid(), Ordering::SeqCst);
            self.active.store(false, Ordering::SeqCst);
        }
        fn is_active(&self) -> bool {
            self.active.load(Ordering::SeqCst)
        }
        fn resize(&self, width: u32, height: u32) -> Result<(), String> {
            *self.size.lock().unwrap() = Some((width, height));
            Ok(())
        }
    }

    #[test]
    fn detaches_consumer_before_revoking_surface() {
        let mut registry = SurfaceRegistry::default();
        let token = registry.attach("first").unwrap();
        let consumer = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        assert!(registry.is_bound(token));
        assert!(registry.detach(token));
        assert!(consumer.closed_while_surface_valid.load(Ordering::SeqCst));
        assert!(!consumer.surface.is_valid());
        assert!(!registry.is_bound(token));
    }

    #[test]
    fn replacement_closes_old_player_and_ignores_stale_detach() {
        let mut registry = SurfaceRegistry::default();
        let old_token = registry.attach("old").unwrap();
        let old = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        let new_token = registry.attach("new").unwrap();
        assert!(!old.is_active());
        assert!(old.closed_while_surface_valid.load(Ordering::SeqCst));
        let new = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        assert!(!registry.detach(old_token));
        assert!(new.is_active());
        assert!(registry.is_bound(new_token));
        assert_eq!(*new.surface.resource(), "new");
    }

    #[test]
    fn failed_factory_leaves_no_binding_and_allows_retry() {
        let mut registry = SurfaceRegistry::default();
        let token = registry.attach("surface").unwrap();
        assert!(registry
            .bind::<Consumer>(|_| Err("failed init".into()))
            .is_err());
        assert!(!registry.is_bound(token));
        let consumer = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        assert!(consumer.is_active());
        assert!(registry.is_bound(token));
    }

    #[test]
    fn dropping_registry_closes_player_before_surface_fields() {
        let mut registry = SurfaceRegistry::default();
        registry.attach("surface").unwrap();
        let consumer = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        drop(registry);
        assert!(!consumer.is_active());
        assert!(consumer.closed_while_surface_valid.load(Ordering::SeqCst));
        assert!(!consumer.surface.is_valid());
    }

    #[test]
    fn requires_surface_and_does_not_keep_player_alive() {
        let mut registry = SurfaceRegistry::default();
        assert!(registry.bind(|surface| Ok(Consumer::new(surface))).is_err());
        let token = registry.attach("surface").unwrap();
        let consumer = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        drop(consumer);
        assert!(!registry.is_bound(token));
        assert!(registry.detach(token));
    }

    #[test]
    fn caches_surface_size_before_binding_and_forwards_later_resizes() {
        let mut registry = SurfaceRegistry::default();
        let token = registry.attach("surface").unwrap();
        assert!(registry.resize(token, 1920, 1080).unwrap());
        let consumer = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        assert_eq!(*consumer.size.lock().unwrap(), Some((1920, 1080)));
        assert!(registry.resize(token, 720, 480).unwrap());
        assert_eq!(*consumer.size.lock().unwrap(), Some((720, 480)));
        assert!(registry.resize(token, 0, 480).is_err());
        assert_eq!(*consumer.size.lock().unwrap(), Some((720, 480)));
    }

    #[test]
    fn replacement_does_not_inherit_old_size_or_accept_old_resize() {
        let mut registry = SurfaceRegistry::default();
        let old_token = registry.attach("old").unwrap();
        registry.resize(old_token, 1920, 1080).unwrap();
        let new_token = registry.attach("new").unwrap();
        let consumer = registry.bind(|surface| Ok(Consumer::new(surface))).unwrap();
        assert!(!registry.resize(old_token, 123, 456).unwrap());
        assert_eq!(*consumer.size.lock().unwrap(), None);
        assert!(registry.resize(new_token, 640, 360).unwrap());
        assert_eq!(*consumer.size.lock().unwrap(), Some((640, 360)));
    }
}
