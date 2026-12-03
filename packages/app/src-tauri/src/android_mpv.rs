//! Android owner for the shared libmpv command/event core.
//! All raw handle access is gated; Surface callbacks can synchronously destroy the player.
use libmpv2::{GetData, Mpv, MpvInitializer, SetData};
use std::ffi::c_void;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use tauri_plugin_android_tv::{
    native_surface::{self, JavaSurface, SurfaceConsumer},
    revocable::{BoundResource, Revocable},
    surface_slot::SurfaceLease,
};

#[link(name = "avcodec")]
extern "C" {
    fn av_jni_set_java_vm(vm: *mut c_void, log_context: *mut c_void) -> i32;
}

type ActivePlayer = BoundResource<Mpv, SurfaceLease<JavaSurface>>;

pub struct AndroidMpv {
    player: Revocable<ActivePlayer>,
    shutdown: Arc<AtomicBool>,
    on_close: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl AndroidMpv {
    pub fn create(
        configure: impl FnOnce(&MpvInitializer) -> Result<(), String>,
        on_close: impl FnOnce() + Send + 'static,
    ) -> Result<Arc<Self>, String> {
        native_surface::bind(move |surface| {
            let vm = surface.resource().java_vm().get_java_vm_pointer();
            let result = unsafe { av_jni_set_java_vm(vm.cast(), std::ptr::null_mut()) };
            if result < 0 {
                return Err(format!("FFmpeg JavaVM registration failed: {result}"));
            }
            // mpv's Android VO expects a global jobject, not an ANativeWindow pointer.
            let wid = surface.resource().surface().as_raw() as isize as i64;
            let mut configure_error = None;
            let mpv = Mpv::with_initializer(|init| {
                // libmpv2 4.1.0 leaks mpv_create's handle if this closure returns Err.
                // Record option errors, finish construction, then drop via Mpv's destructor.
                let configure_result = (|| {
                    init.set_option("hwdec", "mediacodec-copy")
                        .map_err(|e| e.to_string())?;
                    configure(&init)
                })();
                let platform_result = (|| {
                    // Reassert only embedding-critical options after original custom params.
                    init.set_option("force-window", "no")
                        .map_err(|e| e.to_string())?;
                    init.set_option("vo", "gpu").map_err(|e| e.to_string())?;
                    init.set_option("gpu-api", "opengl")
                        .map_err(|e| e.to_string())?;
                    init.set_option("gpu-context", "android")
                        .map_err(|e| e.to_string())?;
                    init.set_option("wid", wid).map_err(|e| e.to_string())
                })();
                configure_error = configure_result.err().or(platform_result.err());
                Ok(())
            })
            .map_err(|e| format!("Android libmpv init: {e}"))?;
            if let Some(error) = configure_error {
                drop(mpv);
                return Err(format!("Android libmpv options: {error}"));
            }
            Ok(Arc::new(Self {
                player: Revocable::new(BoundResource {
                    player: mpv,
                    surface,
                }),
                shutdown: Arc::new(AtomicBool::new(false)),
                on_close: Mutex::new(Some(Box::new(on_close))),
            }))
        })
    }

    pub fn with_raw<T>(&self, action: impl FnOnce(&Mpv) -> T) -> Option<T> {
        if self.shutdown.load(Ordering::Acquire) {
            return None;
        }
        self.player
            .with(|active| {
                if self.shutdown.load(Ordering::Acquire) || !active.surface.is_valid() {
                    None
                } else {
                    Some(action(&active.player))
                }
            })
            .flatten()
    }

    pub fn shutdown_signal(&self) -> Arc<AtomicBool> {
        self.shutdown.clone()
    }
    pub fn is_active(&self) -> bool {
        self.with_raw(|_| ()).is_some()
    }

    pub fn get_property<T: GetData>(&self, name: &str) -> libmpv2::Result<T> {
        self.with_raw(|mpv| mpv.get_property(name))
            .unwrap_or_else(uninitialized)
    }

    pub fn set_property<T: SetData>(&self, name: &str, data: T) -> libmpv2::Result<()> {
        if crate::android_options::is_embedding_option(name) {
            return Err(libmpv2::Error::Raw(libmpv2::mpv_error::Unsupported));
        }
        self.with_raw(|mpv| mpv.set_property(name, data))
            .unwrap_or_else(uninitialized)
    }

    pub fn command(&self, name: &str, args: &[&str]) -> libmpv2::Result<()> {
        self.with_raw(|mpv| mpv.command(name, args))
            .unwrap_or_else(uninitialized)
    }

    pub fn close(&self) {
        self.shutdown.store(true, Ordering::Release);
        self.player.close_with(|| {
            let callback = self
                .on_close
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .take();
            if let Some(callback) = callback {
                callback();
            }
        });
    }
}

fn uninitialized<T>() -> libmpv2::Result<T> {
    Err(libmpv2::Error::Raw(libmpv2::mpv_error::Uninitialized))
}

impl SurfaceConsumer for AndroidMpv {
    fn close(&self) {
        self.close();
    }
    fn is_active(&self) -> bool {
        self.is_active()
    }
    fn resize(&self, width: u32, height: u32) -> Result<(), String> {
        let size = format!("{width}x{height}");
        self.with_raw(|mpv| mpv.set_property("android-surface-size", size.as_str()))
            .ok_or("Android libmpv session is closed")?
            .map_err(|e| format!("Android libmpv surface resize: {e}"))
    }
}

impl Drop for AndroidMpv {
    fn drop(&mut self) {
        self.close();
    }
}
