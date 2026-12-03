//! Export JNI symbols from the application cdylib loaded by Tauri.
//! The plugin crate owns the resources; these exports must live in the final cdylib.
use jni::{
    objects::JObject,
    sys::{jboolean, jint, jlong},
    JNIEnv,
};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn report_error(env: &mut JNIEnv<'_>, message: String) {
    if !env.exception_check().unwrap_or(true) {
        let _ = env.throw_new("java/lang/IllegalStateException", message);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_ynotv_androidtv_NativeSurface_resize(
    mut env: JNIEnv<'_>,
    _object: JObject<'_>,
    generation: jlong,
    width: jint,
    height: jint,
) -> jboolean {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let width =
            u32::try_from(width).map_err(|_| "Negative Android Surface width".to_string())?;
        let height =
            u32::try_from(height).map_err(|_| "Negative Android Surface height".to_string())?;
        tauri_plugin_android_tv::native_surface::resize(generation, width, height)
    }));
    match result {
        Ok(Ok(applied)) => u8::from(applied),
        Ok(Err(message)) => {
            report_error(&mut env, message);
            0
        }
        Err(_) => {
            report_error(&mut env, "Panic resizing Android Surface".into());
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_ynotv_androidtv_NativeSurface_isPlaybackBound(
    mut env: JNIEnv<'_>,
    _object: JObject<'_>,
    generation: jlong,
) -> jboolean {
    match catch_unwind(AssertUnwindSafe(|| {
        tauri_plugin_android_tv::native_surface::is_bound(generation)
    })) {
        Ok(Ok(bound)) => u8::from(bound),
        Ok(Err(message)) => {
            report_error(&mut env, message);
            0
        }
        Err(_) => {
            report_error(&mut env, "Panic checking Android playback binding".into());
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_ynotv_androidtv_NativeSurface_attach(
    mut env: JNIEnv<'_>,
    _object: JObject<'_>,
    surface: JObject<'_>,
) -> jlong {
    let result = catch_unwind(AssertUnwindSafe(|| {
        tauri_plugin_android_tv::native_surface::attach(&mut env, surface)
    }));
    match result {
        Ok(Ok(generation)) => generation,
        Ok(Err(message)) => {
            report_error(&mut env, message);
            0
        }
        Err(_) => {
            report_error(&mut env, "Panic in Android Surface attachment".into());
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_ynotv_androidtv_NativeSurface_detach(
    mut env: JNIEnv<'_>,
    _object: JObject<'_>,
    generation: jlong,
) {
    let result = catch_unwind(AssertUnwindSafe(|| {
        tauri_plugin_android_tv::native_surface::detach(generation)
    }));
    match result {
        Ok(Ok(_)) => {}
        Ok(Err(message)) => report_error(&mut env, message),
        Err(_) => report_error(&mut env, "Panic in Android Surface detachment".into()),
    }
}
