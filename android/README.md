# Android build

UnderRust uses Macroquad, whose Android runtime is Miniquad's Java activity. The project is packaged with Crossbundle using its Gradle strategy.

## Automated APK build

GitHub Actions builds an ARM64 APK when the Rust source, Cargo manifest, or Android workflow changes on `main`. A build can also be started manually from the **Build Android APK** workflow.

The generated APK is uploaded as the `UnderRust-Android-APK` artifact. Open the successful workflow run, select **Artifacts**, and download it.

## Local build prerequisites

- Rust stable
- Java 17
- Android SDK and NDK
- Gradle 8.13
- Crossbundle

Build from the repository root with:

```sh
crossbundle build android --release
```

The APK is generated under `target/android/`.

## Device testing

Install the APK on an ARM64 Android device. Test launch, rendering, touch controls, pause/resume, and returning from background. If the app closes on launch, collect Android logs with `adb logcat`.

The repository contains original placeholder content and does not include Undertale's copyrighted game assets, dialogue, or music.
