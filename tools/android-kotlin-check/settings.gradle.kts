// Library compilation only; this project intentionally has no Android application module.
pluginManagement {
    repositories { google(); mavenCentral(); gradlePluginPortal() }
    plugins {
        id("com.android.library") version "8.13.2"
        id("org.jetbrains.kotlin.android") version "2.2.21"
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories { google(); mavenCentral() }
}
rootProject.name = "ynotv-android-kotlin-check"

val tauriAndroid = System.getenv("YNOTV_TAURI_ANDROID")
    ?: error("Set YNOTV_TAURI_ANDROID to the mobile/android directory of the Cargo.lock Tauri version")
require(file(tauriAndroid).resolve("build.gradle.kts").isFile) { "Invalid Tauri Android source directory" }
include(":tauri-android", ":android-tv")
project(":tauri-android").projectDir = file(tauriAndroid)
project(":android-tv").projectDir = file("../../plugins/tauri-plugin-android-tv/android")
