# Android TV: первый этап портирования

База: main, коммит 6ebb41cb755fc1ecfd47fe4ef54369469429e8c8. Работа ведётся в android-tv.
Это исходники первого этапа, а не работающий Android-порт. APK не собирался;
команды сборки APK, Gradle assemble и tauri android build/dev не запускались.

## Неизменяемые требования

- Полный функциональный и визуальный паритет оригинального ynoTV — критерий завершения, пока не достигнут.
- Общие React, TypeScript, CSS, темы, локализации и расположение элементов остаются эталоном.
- libmpv сохраняется; никакого ExoPlayer/Media3 или подмены на HTML video.
- Windows продолжает использовать прежние платформенные пути. Его работоспособность после изменений отдельно не проверена.
- Функции не удаляются ради компиляции. Неадаптированные места перечисляются явно.

## Реальные изменения

1. Атрибут mobile_entry_point перенесён со структуры ExternalPlayerState на функцию run.
2. Android получает только libmpv-путь выбора движка, независимо от сохранённой desktop-настройки sidecar.
   Это выбор будущего пути, не подключение воспроизведения.
3. Android-конфигурация исключает desktop externalBin (mpv/ffmpeg/yt-dlp) и артефакты updater.
   Это предотвращает упаковку desktop-бинарников; Android-реализации FFmpeg и yt-dlp ещё нужны.
4. Добавлен отдельный Android-only Tauri plugin с Kotlin-мостом:
   environment, prepare_surface, release_surface. Он зарегистрирован только на Android.
   Capability ограничена Android и окном main.
5. SurfaceView создаётся под существующим WebView, не перехватывает фокус/клики,
   проверяет физические координаты, отслеживает готовность Surface и освобождает view.
   environment всегда возвращает playbackConnected=false до реализации libmpv-соединения.
   Интерфейс пока не вызывает эти команды автоматически.
6. Manifest библиотеки предназначен для merger в будущий generated app:
   INTERNET, LEANBACK_LAUNCHER, leanback required, touchscreen optional,
   com.ynotv.app.MainActivity и предварительный launcher banner из оригинальной иконки.
   Результат manifest merger не проверен.
7. Rust link search и Gradle jniLibs используют один каталог Android-библиотек.
   При отсутствии libmpv.so Android build script выдаёт явную ошибку.
8. Добавлены генератор исходников android:init, ELF preflight и его тесты.

## Зависимости и границы переносимости

| Область | Текущие зависимости/код | Следующий необходимый шаг |
|---|---|---|
| UI | React 19, TypeScript, Zustand, Vite, CSS, i18next | Проверить WebView, D-pad, фокус, Back, IME; без редизайна |
| Tauri | Tauri 2; fs, dialog, store, http, shell, sql, updater, process | Разделить desktop/mobile bootstrap и permissions; проверить поддержку каждого API |
| Видео | libmpv2/libmpv2-sys 4, mpv_core.rs, Win32 HWND, AppKit render API | Подключить Android Surface к тому же Rust player core |
| Multiview/PiP | mpv_canvas.rs, mpv_popout.rs, desktop окна | Несколько Surface/контекстов, исходные команды и геометрия; Android PiP/lifecycle |
| Хранение | SQLx, rusqlite bundled, SQLite, r2d2 | App-private каталоги, миграции, импорт/экспорт через Android document APIs |
| Сеть/провайдеры/EPG | reqwest rustls, axum, XMLTV, M3U/Xtream/Stalker, интеграции | Проверить Android TLS, cleartext IPTV, LAN и фоновые ограничения |
| DVR/TimeShift/probe | FFmpeg и дочерние процессы, filesystem | Android libav/JNI или иной Android-допустимый путь с теми же возможностями; scoped storage и background service |
| Внешние инструменты | shell, mpv/ffmpeg/yt-dlp sidecars, which | Нельзя переносить Windows EXE; Android-адаптация без удаления функций |
| Контроллеры | gilrs XInput, hidapi, raw_hid_gamepad.rs | Android KeyEvent/InputDevice и D-pad, сохранение исходной семантики команд |
| Системные функции | tray, updater, Discord IPC, audio_capture, отдельные окна | Платформенные адаптеры и Android lifecycle; не заглушки с ложным успехом |
| Cast/remote | rust_cast (локальная patch), mdns-sd, Axum/WebSocket | LAN permissions/multicast, foreground/background lifecycle |

Известные исходные блокеры компиляции Android: MpvState импортируется только для
Windows/macOS, но используется безусловно; desktop window/tray команды присутствуют
в общей регистрации; updater и desktop-oriented зависимости/модули ещё не изолированы.
Этот этап не решает их подстановкой пустых реализаций. Перенос всего bootstrap и команд
нужен перед первой полноценной проверкой Android Rust-кода.

## Генерация Android app без APK

На этой машине отсутствуют Cargo/rustc/rustup и Java в PATH; Tauri также не обнаружил
Windows MSVC Build Tools. Штатный android init остановился на cargo metadata.
Поэтому packages/app/src-tauri/gen/android пока не сгенерирован. Проверенный в Git
Android scaffolding сейчас состоит из настоящего Tauri library plugin, manifest,
resources, Gradle-конфигурации и app config; полного generated app ещё нет.

После установки Rust, JDK и Android SDK/NDK:

1. Установить зависимости проекта с отключёнными install scripts, если desktop-загрузчики не нужны.
2. Указать JAVA_HOME, ANDROID_HOME и NDK_HOME.
3. Выполнить node scripts/android-init.mjs (или pnpm android:init).
   Скрипт вызывает только tauri android init --ci --skip-targets-install.
4. Проверить и зафиксировать generated app, applicationId, MainActivity и результат manifest merger.
   Plugin manifest рассчитан на текущий identifier com.ynotv.app.

Этот скрипт не устанавливает Rust targets и не запускает сборку или установку приложения.
Запуск APK build требует отдельного последующего этапа.

## libmpv: снабжение и следующий этап реализации

Нужны Android NDK-сборки libmpv.so, соответствующие libmpv2 v4 C API, и все их
DT_NEEDED-зависимости, включая FFmpeg и libc++_shared.so при соответствующей линковке.
Windows mpv.lib/DLL и desktop FFmpeg не подходят. Бинарники не скачивались и не включались
без проверяемого происхождения, версий, лицензий и контрольных сумм.

Размещение по умолчанию:

    plugins/tauri-plugin-android-tv/android/src/main/jniLibs/arm64-v8a/libmpv.so
    plugins/tauri-plugin-android-tv/android/src/main/jniLibs/arm64-v8a/<зависимости>.so

Альтернатива: абсолютный YNOTV_ANDROID_JNI_LIBS с теми же ABI-подкаталогами;
одна переменная используется Cargo и Gradle. Поддержано отображение arm64-v8a,
armeabi-v7a, x86_64, x86; это не подтверждает наличие работающих сборок для всех ABI.

    node scripts/android-native.mjs arm64-v8a
    node --test scripts/android-native.test.mjs

Preflight проверяет только ELF class/endian/type/machine всех .so в выбранном ABI.
Он не проверяет экспорт API, DT_NEEDED closure, минимальный API, 16 KB page alignment,
поддержку кодеков, аппаратное декодирование и воспроизведение. Это обязательные будущие проверки.

Реализация после получения проверенных библиотек:

1. JNI передаёт Surface в Rust; ANativeWindow_fromSurface получает собственную ссылку.
   Указатель не передаётся через JavaScript/JSON. На surfaceDestroyed playback/VO останавливается
   до ANativeWindow_release. Recreate и Activity teardown должны быть сериализованы.
2. Проверить поддерживаемый Android output libmpv, связать surface с общим MpvCoreState,
   защитить платформенные vo/gpu-context/wid от desktop custom args.
   Не создавать второй независимый Kotlin-плеер.
3. Перенаправить существующие mpv команды и события на общий backend:
   загрузка, pause/resume, seek, audio/subtitle tracks, свойства, статистика, логи.
4. Подключить исходную геометрию UI, преобразовав CSS pixels в physical pixels;
   добавить подтверждения surface creation/destruction, lifecycle, audio focus и MediaSession.
5. Реализовать multiview/PiP/DVR и остальные функции; проверить все настройки mpv и интеграции.
6. После разрешения на APK-сборку проверить на Android TV устройствах и отдельно Windows.
   Сверить экраны и поведение с оригиналом; одни unit-тесты паритет не доказывают.

## Выполненные проверки

- TypeScript: node node_modules/typescript/bin/tsc --noEmit -p packages/ui/tsconfig.json — успешно.
- Исходный Vitest набор UI: 90 файлов, 1233 теста — успешно.
- Android ELF preflight: 3 теста — успешно, включая ошибки ABI и чужой .so-зависимости.
- android:init — ожидаемый отказ из-за отсутствия Cargo.
- android:check-native — ожидаемый отказ из-за отсутствия Android libmpv.
- Rust/Kotlin compile, Gradle, manifest merger, Android runtime, визуальный паритет
  и Windows runtime не проверены. Cargo.lock дополнен локальной зависимостью вручную:
  разрешение Cargo --locked ещё нужно проверить на машине с Rust.

## Официальные ориентиры

- [Tauri mobile plugins](https://v2.tauri.app/develop/plugins/develop-mobile/)
- [Tauri Plugin lifecycle API, v2.10.0](https://github.com/tauri-apps/tauri/blob/tauri-v2.10.0/crates/tauri/mobile/android/src/main/java/app/tauri/plugin/Plugin.kt)
- [Android TV manifest](https://developer.android.com/training/tv/get-started/create)
