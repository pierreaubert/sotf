# SOTF for Android

The Android app runs the shared GPUI player on arm64 devices with Android 10 (API 29) or later. The player uses the native Android MIDI library introduced in API 29.

## Build and install

Install the `aarch64-linux-android` Rust target, `cargo-ndk`, Android SDK Platform 36 and NDK `27.2.12479018`. Use Android Studio’s bundled JDK and set `ANDROID_HOME` to the SDK directory. Keep the SOTF sibling workspaces in their usual checkout locations.

From this directory, run the Gradle wrapper. It builds the Rust native library and packages the Java bridge from the GPUI Android revision selected by Cargo.

```sh
cd android/gradle
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n org.spinorama.sotf/.SotfActivity
```

The debug APK embeds the player assets so its controls render on the device. It also uses wgpu's release instance flags on Android. The API 36 emulator's Vulkan driver crashed when debug object labels were enabled with either host or software rendering.

For an optimized build, run `./gradlew :app:assembleRelease :app:bundleRelease` in the same Gradle directory. It writes the APK to `app/build/outputs/apk/release/` and the app bundle to `app/build/outputs/bundle/release/`. Sign the intended artifact with your release key before distribution.

## Import music

Open **Settings → Local Library → Add Directory** and select a folder or individual audio files in the Android system picker. The app copies the selection into private storage. Tap **Scan** to index the music, then open the album in **Library**. The import survives an app restart. Import again to include subsequent source changes. Removing a library entry preserves the copied audio files.
