# Проверки Android без APK

Здесь нет application module, установки на устройство или APK build.
Не используйте assemble, tauri android build/dev или Gradle-задачи приложения на этом этапе.

## Kotlin и manifest библиотеки

Нужны JDK 17, Gradle 8.14.3, Android SDK Platform 36; NDK для этой проверки не нужен.
Для YNOTV_TAURI_ANDROID используйте mobile/android именно Tauri 2.10.2, зафиксированного
основным Cargo.lock (исходники доступны после cargo fetch --locked).

В PowerShell, из корня репозитория:

    $env:JAVA_HOME = '<каталог JDK 17>'
    $env:ANDROID_HOME = '<каталог Android SDK>'
    $env:YNOTV_TAURI_ANDROID = '<Cargo registry>/tauri-2.10.2/mobile/android'
    gradle -p tools/android-kotlin-check --no-daemon :android-tv:testDebugUnitTest :android-tv:processDebugManifest

Это компилирует настоящие plugin/Tauri Kotlin-классы, выполняет JVM-тесты геометрии
и обрабатывает manifest библиотеки. Итоговый app manifest этим не проверяется.
Указанный YNOTV_TAURI_ANDROID должен быть доступен для Gradle build intermediates.
При желании GRADLE_USER_HOME/ANDROID_USER_HOME можно направить в локальный рабочий каталог.

## JNI Rust для Android target

    rustup target add aarch64-linux-android
    cargo check --manifest-path tools/android-jni-check/Cargo.toml --target aarch64-linux-android --locked

Проект импортирует production JNI exports, AndroidMpv и реестр Surface через path,
проверяя типы с настоящим libmpv2 API. Tauri bootstrap, весь mpv_core, native libmpv
linking и JVM runtime сюда не входят. Это проверка Rust-типов Android-кода.
На Windows нужен исправный host Rust linker для proc macros даже при Android target.
Полный backend проверяется отдельно после подготовки toolchain/native dependencies.

## Тесты владения Surface без Android/JVM

    rustc --edition 2021 --test tools/android-lifecycle-check.rs -o <рабочий каталог>/android-lifecycle-tests.exe
    <рабочий каталог>/android-lifecycle-tests.exe

На Linux/macOS расширение .exe не требуется. 19 тестов проверяют освобождение ссылок,
отзыв lease, закрытие во время активных вызовов, concurrent close, callback acknowledgement,
изменение размеров и защиту embedding options. Действительные Android Surface/libmpv
здесь не создаются; модули production подключаются без копирования реализации.
