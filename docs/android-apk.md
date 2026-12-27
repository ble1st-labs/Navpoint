# Android-APK lokal bauen

## Ziel und Grenzen

Das Skript erzeugt ein debug-signiertes APK für `arm64-v8a` mit Android 12/API 31 oder neuer. Es paketiert den aktuellen 3D-Sektor mit `GameActivity`, Touch-Schieberegler, virtuellem Joystick, Docking, M2-HUD/Aktionsbuttons, sichtbaren Hardpoints und Turrets, Energie-/Massen-/Frachtlogik sowie einem Einstellungsfenster mit dynamischer und persistent gespeicherter UI-Skalierung, optionaler FPS-Anzeige und Log-Export. Stationen liegen auf verschiedenen Höhen und werden über den vollen 3D-Abstand angedockt. `sensorLandscape` sperrt Porträt, erlaubt aber die Drehung zwischen beiden Querformaten. Docking ist zusätzlich über die Hardware-Taste `E` möglich. Der reale Sektor startet mit dem Scout und alle Schiffe verwenden das Scout-Runtime-GLB; **T** wählt ein NPC und **X** oder **EJECT X** löst dessen Prototyp-Kapsel-Ejection aus. Zwei Sektoren (Startsektor und Blausektor mit einer blauen Station) sind über je ein Jumpgate (lila Raute) verbunden; beim Sprung wird der vorherige Sektor entladen und nur der neue Sektor simuliert. Das freigegebene Scout-Runtime-GLB (`assets/runtime/scout_capsule/ship.m2.scout.lod0.glb`) wird aus den APK-Assets geladen und ersetzt die prozedurale Scout-Darstellung; fehlt oder fehlt das Asset, bleibt die prozedurale Fallback-Darstellung sichtbar. Die Zoom-Buttons unten rechts ändern den Abstand der Sektor-Kamera. Bergung und Save/Load des Kapselzustands bleiben offen. Ein Bau auf dem Entwicklungsrechner ist kein Ersatz für einen Test auf einem unterstützten Gerät.

## Voraussetzungen

- Linux mit JDK 25 (`java`, `keytool`)
- Android SDK Platform 37.0, Build Tools 37.0.0 und aktuelle Platform Tools
- Android NDK 30.0.16248370
- Rust 1.101.0 und Ziel `aarch64-linux-android`
- `cargo-ndk` 4.1.2
- Gradle 9.9.4
- Android CLI 1.1.17205650 für die SDK-Installation
- `zipalign` und `apksigner` aus den Android Build Tools

Zuerst die Pfade an die eigene Installation anpassen:

```bash
export ANDROID_SDK_ROOT="/pfad/zum/android-sdk"
export ANDROID_NDK_ROOT="$ANDROID_SDK_ROOT/ndk/30.0.16248370"
export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
export PATH="$ANDROID_SDK_ROOT/build-tools/37.0.0:$PATH"

rustup target add --toolchain 1.101.0 aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
```

Danach die Lizenzbestimmungen lesen und die erforderlichen Lizenzen akzeptieren. Mit der aktuellen Android CLI werden die SDK-Pakete anschließend mit deaktivierter Metrics-Erfassung installiert:

```bash
android-cli --no-metrics --sdk="$ANDROID_SDK_ROOT" sdk install \
  platform-tools platforms/android-37.0 build-tools/37.0.0 ndk/30.0.16248370
```

Der Prerelease-Workflow lädt das CLI-Binary in Version 1.1.17205650 direkt von Google und prüft METADATA sowie SHA-256, statt den veralteten `sdkmanager`-Wrapper zu verwenden.

Gradle 9.9.4 muss ebenfalls auf `PATH` liegen. Der Prerelease-Workflow lädt dieselbe Version und prüft sie gegen diesen SHA-256-Wert:

```text
b2e9488498a2495d12f499d55c9a16fc48b1961ef051d384e13276e333de9f9b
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
2. Gradle baut das unsignierte APK mit Application ID `dev.navpoint.prototype`. `dependencyLocking` verwendet `android/app/gradle.lockfile`; der strikte Dependency-Verification-Modus prüft alle Artefakte gegen die SHA-256-Werte in `android/gradle/verification-metadata.xml`. Der `assets`-Source-Set in `android/app/build.gradle` paketiert `assets/runtime/` unverändert in den APK-Assets-Root, sodass die Bevy-Load-Pfade (z. B. `scout_capsule/ship.m2.scout.lod0.glb`) identisch zu Desktop sind.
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

Jeder Skript-Build erzeugt zunächst einen neuen Debug-Keystore. Für ein Update ohne Datenverlust muss das APK mit demselben Schlüssel wie die installierte Version neu signiert und mit `adb install -r` installiert werden. Eine Deinstallation ist dabei nicht erforderlich und würde `settings.cfg` sowie exportierte Logs löschen. Nur bei einem bewussten Schlüsselwechsel ist ein Signaturkonflikt durch eine Deinstallation zu beheben. Der Update-Schlüssel muss geschützt verwaltet werden und darf nicht ins Repository.

## Geräte-Nachweis Version 13

`0.1.0-local-settings-track` (versionCode 13, targetSdk 37) wurde am 25.12.2026 mit dem vorhandenen Debug-Schlüssel neu signiert und auf einem Samsung Galaxy A15 (SM-A156B, Android 16/API 36) mit `adb install -r` aktualisiert. Die App-Daten blieben erhalten; mehrere Kaltstarts stellten `scale=1.25` und `show_fps=true` wieder her. APK-SHA-256: `288415e632ee76f48824b6cdb8c9295383d463ebee1ee05e6093e0371baced6d`. Die funktionalen Nachweise stehen im [Testsektor](testsektor.md).
