# Android TV: состояние портирования

База: main, коммит 6ebb41cb755fc1ecfd47fe4ef54369469429e8c8. Работа ведётся в android-tv.
Это исходники незавершённого порта. APK не собирался;
команды сборки APK, Gradle assemble и tauri android build/dev не запускались.
Третий этап добавил исходный путь инициализации Android libmpv и синхронное владение
сессией. Реальное воспроизведение и работоспособность всего приложения не подтверждены.

## Третий этап: основная сессия libmpv

- Добавлен AndroidMpv, использующий тот же libmpv2 4.1.0/libmpv2-sys 4.0.1 и общий
  mpv_core. Отдельный Kotlin-плеер не создаётся. Android-вызовы load/play/pause/seek,
  свойства, треки, субтитры, логи и события остаются в исходном общем коде.
- Перед инициализацией передаётся JavaVM в FFmpeg av_jni_set_java_vm. В wid передаётся
  GlobalRef android.view.Surface; выбран GPU/OpenGL Android/EGL output. Субтитры/OSD
  не отключаются ради прямого decoder output. Базовый hwdec=mediacodec-copy допускает
  переопределение исходными пользовательскими параметрами.
- vo/gpu-api/gpu-context/wid/force-window задаются после пользовательских параметров.
  Их изменение через generic set_property, включая options/ и file-local-options/,
  блокируется только на Android. android-surface-size принадлежит нативной геометрии.
  Остальные mpv-свойства не блокируются этой политикой.
- Инициализация запрашивает SurfaceView без сброса существующего preview rectangle,
  затем ждёт callback Surface максимум две секунды. Одновременные init/kill на Android
  сериализованы отдельным mutex. Прежняя desktop-регистрация и выбор движка сохранены.
- Android владеет Mpv через Revocable<BoundResource<Mpv, SurfaceLease>>.
  SurfaceDestroyed/замена Surface ждут завершения активного native-вызова,
  синхронного Mpv::drop (mpv_terminate_destroy) и сообщения mpv-ready=false.
  Затем отзывается Surface lease. Одновременные close ждут одного завершения.
  Callback закрытия вызывается один раз и освобождает захваченный AppHandle.
- В Android-мониторах отдельный постоянный shutdown-флаг каждой сессии. Raw event
  context и C API используются только под gate; после закрытия старой сессии их
  нельзя возобновить сбросом общего флага. Drain ограничен 128 событиями на проход,
  чтобы непрерывные логи не удерживали gate бесконечно; события за лимитом не извлекаются.
- surfaceChanged передаёт размер через JNI в android-surface-size. Размер кешируется
  до bind; устаревшие callbacks не меняют новую сессию. environment.playbackConnected
  сообщает наличие активного native binding, а не факт декодирования или показа кадра.
- Ошибки критических опций не дают mpv-ready=true. Учтена особенность libmpv2 4.1.0:
  Err из initializer closure не освобождает созданный handle. В Android option errors
  записываются, после завершения construction объект сразу уничтожается без публикации.

### Проверки третьего этапа и пределы результата

- 19 Rust-тестов production-модулей владения/registry/option policy прошли, включая
  concurrent close, callback acknowledgement, stale detach/resize и ошибку factory.
  Это тесты протокола владения с обычными Rust-ресурсами; реальный libmpv не запускался.
- Android target cargo check tools/android-jni-check --locked прошёл с реальными
  JNI exports, AndroidMpv, native registry и libmpv2 API. Проверка не выполняет native
  linking, Tauri bootstrap и компиляцию всего mpv_core внутри приложения.
- Kotlin plugin скомпилирован против Android/Tauri API; 4 JVM-теста и библиотечный
  manifest task прошли. JVM descriptors новых native-методов проверены через javap.
- 3 ELF preflight-теста прошли; теперь обязательно наличие libmpv.so и libavcodec.so.
- React/CSS/темы и core/local-adapter TypeScript не менялись. Windows runtime,
  декодирование, рендеринг, аппаратное ускорение, звук, настоящий EGL resize и lifecycle
  на устройстве ещё не проверены. APK-команды не запускались.

Текущий supply contract требует libmpv, собранный с Android/EGL и использующий ту же
shared libavcodec.so, в которой вызывается av_jni_set_java_vm. Набор из libmpv со
статическим FFmpeg и посторонней libavcodec этому контракту не соответствует.
Нужны экспорт av_jni_set_java_vm, все DT_NEEDED зависимости, совместимые версии/API,
лицензии и проверяемое происхождение. ELF preflight пока не доказывает эти свойства.

Оставшиеся ограничения: NDK/native-библиотек нет; полной Android-компиляции приложения
нет; bootstrap содержит desktop API и зависимости; multiview/PiP/DVR/audio focus/
MediaSession/контроллеры ещё не адаптированы полностью. Автовосстановление текущего URL
после OS Surface recreation отдельно не реализовано: закрытая сессия пересоздаётся при
следующем load через общий путь. Синхронный mpv_terminate_destroy в Surface callback
нужно измерить на реальном устройстве на задержки/ANR. Полный паритет пока не достигнут.

## Второй этап: JNI и платформенные границы

- Добавлены настоящие JNI exports в application cdylib и Kotlin NativeSurface.
  Java Surface проверяется на тип/isValid и сохраняется как GlobalRef вместе с JavaVM.
  Через JNI передаётся только номер поколения; указатели не попадают в JavaScript.
- SurfaceSlot отзывает lease при замене/уничтожении поверхности. Запоздалый detach
  старой Activity не затрагивает новую Surface. GlobalRef остаётся живой до удаления
  последней Rust lease. Это владение Java-ссылкой, а не гарантия действительности
  Android Surface. На третьем этапе добавлен синхронный consumer teardown, описанный выше.
- Существующие mpv_set_geometry/mpv_sync_window на Android вызывают нативное
  изменение SurfaceView, включая исходный fullscreen sentinel width=height=0.
  Проверяются границы WebView и переполнение. React/CSS не менялись.
- MpvState регистрируется только на Windows/macOS. Updater dependency, feature
  tray-icon, updater permission и tray commands изолированы от мобильной платформы.
  Desktop updater остаётся зарегистрированным в исходном порядке.
  Android-обновления и фоновые сервисы ещё требуют собственной реализации.
- Общая mpv_sync_window больше не требует desktop outer_position/outer_size:
  эти координаты запрашиваются только Windows sidecar-путём.
- Consumer ProGuard rules сохраняют JNI-имена и классы, используемые через reflection.
- Добавлены независимые проверочные проекты без Android application module:
  tools/android-kotlin-check и tools/android-jni-check.

### Проверки второго этапа

1. Cargo fetch --locked для Android — успешно. Основной Cargo.lock обновлён самим
   Cargo только для прямых JNI-зависимостей; версии библиотек не обновлялись.
2. Реальный Kotlin plugin с Android SDK 36 и исходниками Tauri 2.10.2 из Cargo.lock
   скомпилирован (compileDebugKotlin). Библиотечный processDebugManifest прошёл.
   Это manifest библиотеки, не итоговый manifest приложения.
3. tools/android-jni-check: cargo check --target aarch64-linux-android --locked —
   успешно. Проверяются настоящие native_surface.rs, surface_slot.rs и android_jni.rs,
   без копирования их реализации. Проверка не включает Tauri bootstrap и libmpv.
4. Пять Rust-тестов SurfaceSlot прошли: stale detach, отложенное освобождение,
   отзыв при удалении реестра, переполнение поколения и передача lease другому потоку.
5. Четыре Kotlin/JVM-теста геометрии прошли (testDebugUnitTest): fullscreen/resize,
   preview coordinates, нулевой размер/отсутствие layout, выход за границы/переполнение.
   Суммарные desktop permissions после разделения capabilities совпадают с main.
6. Kotlin/JNI runtime, загрузка native symbols, R8, плеер, Windows runtime,
   Android app manifest merger и визуальный паритет ещё не проверены.

Полный cargo check Tauri plugin на этой Windows-среде остановился на host-инструментах
GNU linking/dlltool. Это ограничение проверки, а не доказанная ошибка Android-кода.
NDK и проверенные Android libmpv/FFmpeg по-прежнему отсутствуют.
JDK 17, Android Studio и SDK найдены вне PATH; Rust 1.93 установлен локально в рабочий
каталог без изменения системного PATH. Глобальные настройки toolchain не менялись.

## Неизменяемые требования

- Полный функциональный и визуальный паритет оригинального ynoTV — критерий завершения, пока не достигнут.
- Общие React, TypeScript, CSS, темы, локализации и расположение элементов остаются эталоном.
- libmpv сохраняется; никакого ExoPlayer/Media3 или подмены на HTML video.
- Windows продолжает использовать прежние платформенные пути. Его работоспособность после изменений отдельно не проверена.
- Функции не удаляются ради компиляции. Неадаптированные места перечисляются явно.

## Реальные изменения

1. Атрибут mobile_entry_point перенесён со структуры ExternalPlayerState на функцию run.
2. Android получает только libmpv-путь выбора движка, независимо от сохранённой desktop-настройки sidecar.
   На третьем этапе добавлен путь AndroidMpv, без подтверждения воспроизведения.
3. Android-конфигурация исключает desktop externalBin (mpv/ffmpeg/yt-dlp) и артефакты updater.
   Это предотвращает упаковку desktop-бинарников; Android-реализации FFmpeg и yt-dlp ещё нужны.
4. Добавлен отдельный Android-only Tauri plugin с Kotlin-мостом:
   environment, prepare_surface, release_surface. Он зарегистрирован только на Android.
   Capability ограничена Android и окном main.
5. SurfaceView создаётся под существующим WebView, не перехватывает фокус/клики,
   проверяет физические координаты, отслеживает готовность Surface и освобождает view.
   На третьем этапе environment сообщает состояние native binding; это не подтверждение показа кадра.
   На втором этапе штатные geometry-команды подключены к этому мосту.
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

Оставшиеся блокеры полного Android backend: desktop window API в общем bootstrap,
gilrs/XInput и raw HID, отдельные окна плеера/Jellyfin, Discord и другие desktop-oriented
модули. State/tray/updater-границы исправлены на втором этапе, но весь bootstrap
ещё не перенесён. Ошибки не скрываются подстановкой пустых успешных реализаций.

## Генерация Android app без APK

Первоначально Cargo/rustc/rustup и Java не были доступны в PATH; Tauri также не обнаружил
Windows MSVC Build Tools. На втором этапе установлен локальный Rust, найдены JDK/SDK.
Повторный штатный android init остановился на отсутствии NDK.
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

Дальнейшая проверка и работа после получения проверенных библиотек:

1. JNI transport Surface -> Rust GlobalRef уже реализован. libmpv принимает в wid именно
   jobject android.view.Surface, а не ANativeWindow*. По upstream mpv 0.41.0
   ANativeWindow_fromSurface/release выполняет сам Android VO внутри mpv.
   Регистрация JavaVM через FFmpeg av_jni_set_java_vm и синхронный teardown уже есть
   в исходниках третьего этапа; проверить их на реальных библиотеках. Дополнить app context,
   если его требует выбранная версия FFmpeg.
2. Проверить реализованные Android/EGL output и binding к общему MpvCoreState,
   включая защиту embedding options от desktop custom args.
3. Проверить перенаправление команд и событий общего backend на Android:
   загрузка, pause/resume, seek, audio/subtitle tracks, свойства, статистика, логи.
4. Проверить исходную физическую геометрию UI и EGL resize на устройстве;
   добавить восстановление текущего URL при Surface recreation, audio focus и MediaSession.
5. Реализовать multiview/PiP/DVR и остальные функции; проверить все настройки mpv и интеграции.
6. После разрешения на APK-сборку проверить на Android TV устройствах и отдельно Windows.
   Сверить экраны и поведение с оригиналом; одни unit-тесты паритет не доказывают.

## Проверки первого этапа

- TypeScript: node node_modules/typescript/bin/tsc --noEmit -p packages/ui/tsconfig.json — успешно.
- Исходный Vitest набор UI: 90 файлов, 1233 теста — успешно.
- Android ELF preflight: 3 теста — успешно, включая ошибки ABI и чужой .so-зависимости.
- android:init — ожидаемый отказ из-за отсутствия Cargo.
- android:check-native — ожидаемый отказ из-за отсутствия Android libmpv.
- Rust/Kotlin compile, Gradle, manifest merger, Android runtime, визуальный паритет
  и Windows runtime на первом этапе не проверялись. Последующие проверки Rust/Kotlin
  и Cargo --locked описаны выше; полноценная компиляция приложения пока не подтверждена.

## Официальные ориентиры

- [Tauri mobile plugins](https://v2.tauri.app/develop/plugins/develop-mobile/)
- [Tauri Plugin lifecycle API, v2.10.0](https://github.com/tauri-apps/tauri/blob/tauri-v2.10.0/crates/tauri/mobile/android/src/main/java/app/tauri/plugin/Plugin.kt)
- [Android TV manifest](https://developer.android.com/training/tv/get-started/create)
- [mpv 0.41.0 Android VO: wid = jobject Surface](https://github.com/mpv-player/mpv/blob/v0.41.0/video/out/android_common.c)
- [mpv 0.41.0 JavaVM integration](https://github.com/mpv-player/mpv/blob/v0.41.0/misc/jni.c)
- [mpv-android JavaVM registration](https://github.com/mpv-android/mpv-android/blob/master/app/src/main/jni/main.cpp)
