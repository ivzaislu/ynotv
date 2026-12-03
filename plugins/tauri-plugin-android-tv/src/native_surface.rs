//! JNI resources stay in Rust. No native pointers cross the web IPC boundary.
pub use crate::surface_registry::SurfaceConsumer;
use crate::surface_registry::SurfaceRegistry;
use crate::surface_slot::SurfaceLease;
use jni::{
    objects::{GlobalRef, JObject},
    JNIEnv, JavaVM,
};
use std::sync::{Arc, Mutex, OnceLock};

pub struct JavaSurface {
    surface: GlobalRef,
    vm: JavaVM,
}

impl JavaSurface {
    pub fn surface(&self) -> &JObject<'static> {
        self.surface.as_obj()
    }
    pub fn java_vm(&self) -> &JavaVM {
        &self.vm
    }
}

fn slot() -> &'static Mutex<SurfaceRegistry<JavaSurface>> {
    static SLOT: OnceLock<Mutex<SurfaceRegistry<JavaSurface>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(SurfaceRegistry::default()))
}

pub fn attach(env: &mut JNIEnv<'_>, surface: JObject<'_>) -> Result<i64, String> {
    if surface.is_null()
        || !env
            .is_instance_of(&surface, "android/view/Surface")
            .map_err(|e| e.to_string())?
    {
        return Err("Expected android.view.Surface".into());
    }
    let valid = env
        .call_method(&surface, "isValid", "()Z", &[])
        .and_then(|value| value.z())
        .map_err(|e| e.to_string())?;
    if !valid {
        return Err("Android Surface is not valid".into());
    }
    let resource = JavaSurface {
        surface: env.new_global_ref(&surface).map_err(|e| e.to_string())?,
        vm: env.get_java_vm().map_err(|e| e.to_string())?,
    };
    slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .attach(resource)
        .map_err(str::to_string)
}

/// Returns only after the bound player has stopped using this Surface.
pub fn detach(generation: i64) -> Result<bool, String> {
    Ok(slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .detach(generation))
}

/// A snapshot for readiness checks; construction must use bind(), not this lease.
pub fn current() -> Result<Option<SurfaceLease<JavaSurface>>, String> {
    Ok(slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .current())
}

/// Factory is serialized with Surface callbacks. Lock order: registry -> consumer.
pub fn bind<C: SurfaceConsumer + 'static>(
    factory: impl FnOnce(SurfaceLease<JavaSurface>) -> Result<Arc<C>, String>,
) -> Result<Arc<C>, String> {
    slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .bind(factory)
}

pub fn is_bound(generation: i64) -> Result<bool, String> {
    Ok(slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .is_bound(generation))
}

pub fn resize(generation: i64, width: u32, height: u32) -> Result<bool, String> {
    slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .resize(generation, width, height)
}
