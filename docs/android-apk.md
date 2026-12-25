# Android-APK lokal bauen

## Ziel und Grenzen

Das Skript erzeugt ein debug-signiertes APK für `arm64-v8a` mit Android 12/API 31 oder neuer. Es paketiert den aktuellen 3D-Testsektor mit `GameActivity`, einem Touch-Schieberegler für Schub und Bremse sowie Touch-Tasten für Gier, Nick und Docking/Undocking. Stationen liegen auf verschiedenen Höhen und werden über den vollen 3D-Abstand angedockt. `sensorLandscape` sperrt Porträt, erlaubt aber die Drehung zwischen beiden Querformaten. Docking ist zusätzlich über die Hardware-Taste `E` möglich. Ein Bau auf dem Entwicklungsrechner ist kein Ersatz für einen Test auf einem unterstützten Gerät.

## Voraussetzungen

- Linux mit JDK 17 (`java`, `keytool`)
- Android SDK Platform 35, Build Tools 35.0.0 und Platform Tools
- Android NDK 27.0.12077973
- Rust 1.100.1 und Ziel `aarch64-linux-android`
- `cargo-ndk` 4.1.2
- Gradle 8.10.2
- `zipalign` und `apksigner` aus den Android Build Tools

Die Lizenzbestimmungen zuerst lesen und mit dem vorhandenen `sdkmanager` akzeptieren, danach die SDK-Pakete installieren:

```bash
sdkmanager --licenses
sdkmanager "platform-tools" "platforms;android-35" "build-tools;35.0.0" "ndk;27.0.12077973"
```

Danach die Pfade an die eigene Installation anpassen:

```bash
export ANDROID_SDK_ROOT="/pfad/zum/android-sdk"
export ANDROID_NDK_ROOT="$ANDROID_SDK_ROOT/ndk/27.0.12077973"
export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
export PATH="$ANDROID_SDK_ROOT/build-tools/35.0.0:$PATH"

rustup target add --toolchain 1.100.1 aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
```

Gradle 8.10.2 muss ebenfalls auf `PATH` liegen. Der Prerelease-Workflow lädt dieselbe Version und prüft sie gegen diesen SHA-256-Wert:

```text
31c55713e40233a8303827ceb42ca48a47267a0ad4bab9177123121e71524c26
```

## Bauen

```bash
NAVPOINT_BUILD_VERSION=0.1.0-local ./scripts/build-apk.sh
```

Nach Änderungen an Gradle-Abhängigkeiten die Lockdatei und die Verifikationsmetadaten aktualisieren und mit committen:

```bash
gradle -p android --no-daemon :app:dependencies --write-locks
gradle -p android --no-daemon --write-verification-metadata sha256 :app:assembleRelease
gradle -p android --no-daemon --dependency-verification strict :app:assembleRelease
```

Das Skript führt diese Schritte aus:

1. `cargo ndk` baut `libnavpoint.so` für `arm64-v8a` und API 31.
2. Gradle baut das unsignierte APK mit Application ID `dev.navpoint.prototype`. `dependencyLocking` verwendet `android/app/gradle.lockfile`; der strikte Dependency-Verification-Modus prüft alle Artefakte gegen die SHA-256-Werte in `android/gradle/verification-metadata.xml`.
3. Ein neuer lokaler Debug-Keystore wird erzeugt.
4. `zipalign` richtet das APK aus, `apksigner` signiert es.
5. `apksigner verify` und `zipalign -c` prüfen das Ergebnis.
6. Eine SHA-256-Datei wird neben dem APK erzeugt.

Ausgaben liegen unter `dist/` und werden nicht ins Repository committed:

```text
dist/navpoint-0.1.0-local-arm64-v8a.apk
dist/navpoint-0.1.0-local-arm64-v8a.apk.sha256
```

## Prüfen und installieren

```bash
cd dist
sha256sum -c navpoint-0.1.0-local-arm64-v8a.apk.sha256
apksigner verify navpoint-0.1.0-local-arm64-v8a.apk
adb install navpoint-0.1.0-local-arm64-v8a.apk
```

Jeder Build erzeugt eine neue Debug-Signatur. Wenn Android beim Update einen Signaturkonflikt meldet, muss die alte Debug-Version zuerst deinstalliert werden:

```bash
adb uninstall dev.navpoint.prototype
adb install dist/navpoint-0.1.0-local-arm64-v8a.apk
```

Die Deinstallation löscht die lokalen Daten dieser App. Für spätere updatefähige oder öffentliche Releases wird ein geschützt verwalteter, stabiler Signaturschlüssel benötigt; dieser ist nicht Teil des Repositories.
