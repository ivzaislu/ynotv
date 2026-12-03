use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    if target_os == "android" {
        println!("cargo:rerun-if-env-changed=YNOTV_ANDROID_JNI_LIBS");
        let abi = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
            Ok("aarch64") => "arm64-v8a",
            Ok("arm") => "armeabi-v7a",
            Ok("x86_64") => "x86_64",
            Ok("x86") => "x86",
            arch => panic!("Unsupported Android architecture: {:?}", arch),
        };
        let root = std::env::var_os("YNOTV_ANDROID_JNI_LIBS")
            .map(PathBuf::from)
            .unwrap_or_else(|| manifest.join("../../../plugins/tauri-plugin-android-tv/android/src/main/jniLibs"));
        let dir = root.join(abi);
        assert!(dir.join("libmpv.so").is_file(),
            "Missing Android libmpv: {}. See docs/android-tv.md; desktop DLLs cannot be used.",
            dir.join("libmpv.so").display());
        assert!(dir.join("libavcodec.so").is_file(),
            "Missing {}: Android JavaVM registration requires shared FFmpeg libavcodec.",
            dir.join("libavcodec.so").display());
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rerun-if-changed={}", dir.display());
    }

    if target_os == "windows" {
        let libmpv = manifest.join("libmpv");
        if libmpv.join("mpv.lib").exists() {
            println!("cargo:rustc-link-search=native={}", libmpv.display());
            println!("cargo:rerun-if-changed={}", libmpv.join("mpv.lib").display());
        }
    }

    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");


    if target_os == "macos" {
        let mut prefixes: Vec<String> = Vec::new();
        if let Ok(p) = std::env::var("HOMEBREW_PREFIX") {
            if !p.is_empty() {
                prefixes.push(p);
            }
        }
        for p in ["/opt/homebrew", "/usr/local", "/opt/local"] {
            prefixes.push(p.to_string());
        }
        for prefix in &prefixes {
            for sub in ["lib", "opt/mpv/lib", "opt/libmpv/lib"] {
                let dir = std::path::Path::new(prefix).join(sub);
                if dir.exists() {
                    println!("cargo:rustc-link-search=native={}", dir.display());
                }
            }
        }
        println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Frameworks");
        println!("cargo:rustc-link-arg=-Wl,-rpath,@loader_path/../Frameworks");
        #[cfg(target_arch = "aarch64")]
        {
            println!("cargo:rustc-link-arg=-Wl,-rpath,/opt/homebrew/lib");
            println!("cargo:rustc-link-arg=-Wl,-rpath,/opt/homebrew/opt/mpv/lib");
        }
        #[cfg(target_arch = "x86_64")]
        {
            println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/local/lib");
            println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/local/opt/mpv/lib");
        }
    }

    tauri_build::build()
}

