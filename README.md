# Navpoint

Ein sektorbasierter Space-Sandbox-Prototyp in Rust mit Bevy. Der aktuelle Stand ist ein kleiner technischer Testsektor, noch keine vollständige Neuimplementierung von Interstellar Pilot.

## Schnellstart

Vorausgesetzt werden Rust 1.100.1 gemäß `rust-toolchain.toml` sowie unter Linux ein X11-Desktop und ein von Bevy/wgpu unterstützter Grafiktreiber.

```bash
cargo build --workspace --locked
cargo test --workspace --locked
cargo run -p navpoint --locked
```

Steuerung im Testsektor über Touch-UI oder Hardware-Tastatur:

- **Schieberegler links:** Vorwärts- und Rückwärtsschub; Rückwärts ist auf 35 % begrenzt
- **LINKS / RECHTS:** Schiff drehen
- **W/S oder Auf/Ab:** Schub, **A/D oder Links/Rechts:** Drehen
- **DOCKEN / UNDOCKEN oder E:** in Reichweite der Station docken oder wieder ablegen
- **Esc:** Fenster schließen

Android verwendet `sensorLandscape`: Porträt ist gesperrt, die Drehung zwischen beiden Querformaten bleibt erlaubt.

## Dokumentation

- [Architektur und Simulationsgrenze](docs/architecture.md)
- [Testsektor, Mechaniken und Steuerung](docs/testsektor.md)
- [Android-APK lokal bauen und installieren](docs/android-apk.md)
- [CI und versionierte Prereleases](docs/ci-release.md)
- [Roadmap](docs/roadmap.md)
- [Statische Interstellar-Pilot-Analyse als Wissensgrundlage](docs/analysis/README.md)
- [Regeln für Agentinnen, Agenten und Contributor](AGENTS.md)

## CI und Prereleases

Der CI-Workflow prüft Formatierung, `cargo build`, `cargo test` und Clippy. Der manuelle Prerelease-Workflow vergibt eine SemVer-Version automatisch, baut ein debug-signiertes APK für `arm64-v8a` ab Android 12/API 31 und lädt es samt SHA-256-Datei hoch. Pushes und Tags allein lösen keine Veröffentlichung aus.
