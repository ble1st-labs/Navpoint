# CI und Prereleases

## CI

`.github/workflows/ci.yml` läuft bei Pull Requests, Pushes auf `main` und manueller Auslösung. Ein Job führt nacheinander aus:

```bash
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Die Workflow-Berechtigung ist auf `contents: read` begrenzt. Rust 1.101.0 ist über `rust-toolchain.toml` gepinnt; `Cargo.lock` macht die Abhängigkeitsauflösung reproduzierbar.

## Manuelles APK-Prerelease

`.github/workflows/prerelease.yml` hat ausschließlich `workflow_dispatch` als Auslöser. Ein Push oder Tag allein veröffentlicht daher nichts.

Bedienung:

1. In GitHub **Actions → Prerelease → Run workflow** öffnen.
2. Den gewünschten Branch beziehungsweise Commit als Ref auswählen.
3. Den Lauf starten und Version, Tests, Android-Build, Signaturprüfung und Release-Protokoll kontrollieren.

Der Workflow verwendet `actions/checkout` 7.0.1 und `actions/setup-java` 6.3.0 und installiert JDK 17, Android CLI 1.1.17205650, Android SDK Platform 37.0, Build Tools 37.0.0, NDK 30.0.16248370, Rust 1.101.0 mit Ziel `aarch64-linux-android`, `cargo-ndk` 4.1.2 und Gradle 9.9.4. Android CLI und Gradle werden gegen METADATA beziehungsweise hinterlegte SHA-256-Werte geprüft. Die SDK-Installation erfolgt über `android-cli --no-metrics sdk install` mit isoliertem `ANDROID_USER_HOME`, nicht über den veralteten `sdkmanager`-Wrapper. Nach den Workspace-Tests ruft der Workflow `scripts/build-apk.sh` auf; der Gradle-Bau verwendet `dependencyLocking` mit der committed `android/app/gradle.lockfile` und prüft im strikten Modus alle Abhängigkeiten gegen die SHA-256-Werte in `android/gradle/verification-metadata.xml`. Veröffentlicht wird erst bei Erfolg. Die Berechtigung `contents: write` wird nur für diesen manuellen Workflow benötigt.

AGP 9.5.3 ist der verwendete Stable-Stand. AGP 9.6.0 war am 25.12.2026 laut Google-Maven-Metadaten noch als RC verfügbar; ein finales `9.6.0`-Artefakt existierte nicht und wird deshalb nicht als stabile Abhängigkeit übernommen.

## Autoversionierung

Die Version wird im Workflow aus dem Commit und den vorhandenen stabilen Basistags berechnet:

- Maßgeblich sind nur Tags der Form `vX.Y.Z`; vorhandene Prerelease-Tags werden nicht als Basis verwendet.
- Ohne stabilen Basistag lautet das Präfix `0.1.0`.
- Liegt der stabile Basistag genau auf HEAD, wird dessen Version mit Prerelease-Zähler 0 verwendet.
- Bei weiteren Commits nach dem Basistag wird die Patch-Version um 1 erhöht.
- Angehängt werden Commit-Abstand, GitHub-Run-Nummer, Attempt-Nummer und der kurze Commit-Hash.

Schema:

```text
X.Y.Z-pre.<commit-abstand>.<run>.<attempt>+<short-sha>
```

Beispiel: `0.1.1-pre.3.12.1+a1b2c3d4e5f6`. `NAVPOINT_BUILD_VERSION` setzt diesen Wert als Android-`versionName` und in den Fenstertitel. Android-`versionCode` verwendet die GitHub-Run-Nummer.

## APK-Artefakt und Signatur

Das Prerelease enthält:

- `navpoint-<version>-arm64-v8a.apk`
- die zugehörige `.apk.sha256`-Datei

Das APK richtet sich an 64-bit-ARM-Geräte ab Android 12/API 31, verwendet `GameActivity` 4.4.2 und wird mit `compileSdk`/`targetSdk` 37 gebaut. Vor dem Upload prüft das Build-Skript die Signatur mit `apksigner verify` und das Alignment mit `zipalign -c`.

Jeder Lauf erzeugt einen neuen lokalen Debug-Keystore. Das APK ist dadurch für direktes Sideloading signiert, aber **nicht** für den Play Store oder Produktion freigegeben. Die Signatur wechselt zwischen Läufen; bei einer Installationskonfliktmeldung muss die vorherige Debug-Version deinstalliert werden. Dabei gehen ihre lokalen App-Daten verloren. Keystores werden nicht committed.

Der Release-Tag zeigt auf den geprüften Workflow-Commit. Release-Notes werden von GitHub generiert. Ein Android-Emulator oder physisches Gerät ist nicht Teil der CI; Laufzeitverhalten und Touch-Bedienung sind daher nicht durch den Build nachgewiesen.

## Lokale Kontrolle ohne Veröffentlichung

```bash
cargo test --workspace --locked
./scripts/build-apk.sh
```

Die Voraussetzungen und optionale Installationsbefehle stehen in [Android-APK lokal bauen](android-apk.md). Diese Kommandos erzeugen kein Git-Tag und kein GitHub-Release.
