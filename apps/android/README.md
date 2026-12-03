# Ollo Android

From this directory, run `./gradlew testDebugUnitTest lintDebug assembleDebug` (or `gradlew.bat` on Windows) with JDK 17 or newer and Android SDK 35. The Gradle build uses the checked-in Kotlin bindings and native libraries.

After updating `ollo-ffi` or `ollo-core`, rebuild the Android libraries and bindings together from the repository root. Install Python 3.10 or newer, `cargo-ndk`, and Android NDK r28 or newer. Set `ANDROID_HOME` and select the NDK with `ANDROID_NDK_HOME` if needed.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
python apps/android/sync-rust-jni.py
```

Commit the refreshed `app/src/main/jniLibs` and `app/src/main/generated` outputs together so the APK and bindings share the same UniFFI contract.
