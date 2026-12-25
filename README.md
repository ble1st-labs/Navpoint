# Navpoint

Ein sektorbasierter Space-Sandbox-Prototyp in Rust mit Bevy. Der aktuelle Stand ist ein kleiner technischer Testsektor, noch keine vollständige Neuimplementierung von Interstellar Pilot.

## Schnellstart

Vorausgesetzt werden Rust 1.100.1 gemäß `rust-toolchain.toml` sowie unter Linux ein X11-Desktop und ein von Bevy/wgpu unterstützter Grafiktreiber.

```bash
cargo build --workspace --locked
cargo test --workspace --locked
cargo run -p navpoint --locked
```

Steuerung im Testsektor:

- **WASD oder Pfeiltasten:** Schub
- **E:** in Reichweite der Station docken oder wieder ablegen
- **Esc:** Fenster schließen

## Dokumentation

- [Architektur und Simulationsgrenze](docs/architecture.md)
- [Testsektor, Mechaniken und Steuerung](docs/testsektor.md)
- [CI und versionierte Prereleases](docs/ci-release.md)
- [Roadmap](docs/roadmap.md)
- [Statische Interstellar-Pilot-Analyse als Wissensgrundlage](docs/analysis/README.md)
- [Regeln für Agentinnen, Agenten und Contributor](AGENTS.md)

## CI und Prereleases

Der CI-Workflow prüft Formatierung, `cargo build`, `cargo test` und Clippy. Der Prerelease-Workflow wird manuell über GitHub Actions gestartet, vergibt eine SemVer-Prerelease-Version automatisch und lädt ein Linux-x86_64-Archiv samt SHA-256-Datei in einem GitHub-Prerelease hoch. Pushes und Tags allein lösen keine Veröffentlichung aus.
