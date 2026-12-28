# Android

Needs the Android SDK and NDK, a JDK, and the Rust target (`rustup target add aarch64-linux-android`). Set
`ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME`.

## On a phone, with hot reload

Connect it with USB debugging on. With the desktop dev app running (`npm run app`), in a second terminal:

```
npx tauri android dev --host 127.0.0.1 --config '{"build":{"beforeDevCommand":""}}'
```

This installs **Reckoner Dev** (`dev.reckoner.app.dev`, orange icon), an app of its own next to the release one.

## Building an APK

```
npx tauri android build --apk --target aarch64
```

For a signed release, put `keystore.properties` (git-ignored) in `src-tauri/gen/android`:

```
storeFile=C:/path/to/keystore.jks
storePassword=...
keyAlias=...
keyPassword=...
```

Without it the release APK is unsigned.
