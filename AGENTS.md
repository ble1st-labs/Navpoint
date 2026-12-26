# AGENTS.md

## Projektzuschnitt

Navpoint ist ein Rust-/Bevy-Prototyp für einen sektorbasierten 3D-Space-Sandbox. Die Dokumente unter `docs/analysis/` beschreiben das analysierte Originalspiel und sind Wissensgrundlage, aber kein Beweis dafür, dass Navpoint diese Mechaniken bereits implementiert.

## Verbindliche Architektur

- `crates/simulation` enthält Spielzustand und Regeln mit Bevy ECS, aber ohne Fenster, Renderer oder Eingabe-Backend.
- Die aktive Sektorlogik verwendet `Vec3`; Y ist die Höhe. Docking und Reichweiten prüfen den vollen 3D-Abstand.
- `crates/game` enthält App-Setup, Tastatur- und Touch-Eingabe, Kamera, UI sowie Mesh- und Gizmo-Darstellung.
- Die öffentliche Funktion `navpoint_simulation::step` ist die gemeinsame Simulationsgrenze für App und Tests.
- Der feste Simulationsschritt beträgt 60 Hz. `Time<Fixed>` und `SimulationConfig::fixed_delta_seconds` müssen zusammenpassen.
- Neue Mechaniken werden zuerst in der Simulations-Crate mit Headless-Tests umgesetzt und danach dargestellt.
- Zufall, Zeiten und Eingaben müssen für Tests kontrollierbar sein. Aus gleichem Anfangszustand und gleicher Eingabesequenz muss derselbe Zustand folgen; plattformübergreifende Bit-Identität wird nicht ohne gesonderte Prüfung zugesagt.

## Kommandos

```bash
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run -p navpoint --locked
```

Nach Änderungen an Abhängigkeiten oder Features `Cargo.lock` aktualisieren und mit committen. Build-Artefakte unter `target/`, `dist/` und `android/**/build/` sowie erzeugte `jniLibs`, `local.properties` und Keystores nicht committen.

Für Android-Änderungen zusätzlich `bash -n scripts/build-apk.sh` ausführen und die Desktop-Tests bestehen lassen. Der APK-Bau erfolgt mit `./scripts/build-apk.sh` nach den Voraussetzungen in `docs/android-apk.md`. Nach Änderungen an Gradle-Abhängigkeiten `gradle -p android --no-daemon :app:dependencies --write-locks` und `gradle -p android --no-daemon --write-verification-metadata sha256 :app:assembleRelease` ausführen. `android/app/gradle.lockfile` und `android/gradle/verification-metadata.xml` mit committen; der APK-Bau verwendet `--dependency-verification strict`. Die erzeugte Debug-Signatur ist nur für Sideload-Prereleases gedacht und niemals als Produktions- oder Store-Signatur behandeln. Ein erfolgreicher Build ist kein Nachweis für das Laufzeitverhalten auf einem Android-Gerät.

## Stil und Scope

- Rust 2024, `rustfmt` und Clippy ohne Warnungen.
- Dokumente auf Deutsch, Bezeichner im Code auf Englisch.
- Kleine, fokussierte Änderungen; keine neuen Abhängigkeiten ohne technischen Grund.
- Binäre Game-Assets sind nur unter `assets/` erlaubt; dazu gehören editierbare Blender-Quellen (`.blend`), optimierte Runtime-Meshes (`.glb`/`.gltf`), Texturen und Audio. Binärdateien außerhalb dieses Bereichs bleiben verboten.
- `assets/blender/` enthält editierbare Quellen, `assets/runtime/` die freigegebenen, für das Spiel optimierten Exporte. Details und Manifestpflichten stehen in `design.md`.
- Jedes Binär-Asset benötigt eine stabile ID, Quellen-/Lizenzangabe und einen Manifesteintrag mit Prüfsumme. Vor dem Commit sind Dateityp, Größe, Verwendungszweck und reproduzierbare Herkunft zu prüfen.
- Blender-Backups und Tempdateien (`.blend1`, `.blend2`, `.blend@` usw.), Caches sowie ungeprüfte Rohdateien nicht committen.
- Weiter nicht committen: APKs, dekompilierte Rohdateien, Keystores und generierte Build-Artefakte unter `target/`, `dist/` und `android/**/build/` einschließlich erzeugter `jniLibs` und `local.properties`. Freigegebene Runtime-Assets unter `assets/runtime/` sind davon als geprüfte Spiel-Assets unterschieden.
- Bestehende Analyseaussagen nicht stillschweigend zu `runtime_verified` oder zu implementierten Navpoint-Features umdeuten.

## Analyse-Docs

`docs/analysis/interstellar-pilot/` enthält Kopien aus `ble1st-labs/Docs-findings-projektr`. Die maschinenlesbaren Nachweise bleiben dort; die Links in den Kopien zeigen auf das Quellrepository. Neue Analyse-Läufe brauchen einen eigenen Runlog-Eintrag, eindeutige Eingaben und eine Trennung zwischen `inventory`, `partial`, `static_verified`, `runtime_verified`, `excluded` und `blocked`.

## Delivery und Releases

- Änderungen über einen fokussierten Branch und Pull Request liefern, nicht direkt auf `main`.
- Vor dem Commit Diff und Status auf fremde oder generierte Dateien prüfen.
- Keine Tags, stabilen Releases oder Prereleases ohne ausdrückliche Freigabe veröffentlichen.
- `.github/workflows/prerelease.yml` ist absichtlich nur manuell auslösbar und benötigt für den Upload `contents: write`.
