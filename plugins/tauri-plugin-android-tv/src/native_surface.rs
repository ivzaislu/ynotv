//! JNI resources stay in Rust. No native pointers cross the web IPC boundary.
use crate::surface_slot::{SurfaceLease, SurfaceSlot};
use jni::{
    objects::{GlobalRef, JObject},
    JNIEnv, JavaVM,
};
use std::sync::{Mutex, OnceLock};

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

fn slot() -> &'static Mutex<SurfaceSlot<JavaSurface>> {
    static SLOT: OnceLock<Mutex<SurfaceSlot<JavaSurface>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(SurfaceSlot::default()))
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

pub fn detach(generation: i64) -> Result<bool, String> {
    Ok(slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .detach(generation))
}

/// A lease retains the jobject; validity can change immediately after this call.
/// A future player binding must synchronize VO teardown with Surface callbacks.
pub fn current() -> Result<Option<SurfaceLease<JavaSurface>>, String> {
    Ok(slot()
        .lock()
        .map_err(|_| "Android Surface registry is poisoned".to_string())?
        .lease())
}
