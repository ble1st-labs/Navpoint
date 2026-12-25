# Navpoint

Ein sektorbasierter 3D-Space-Sandbox-Prototyp in Rust mit Bevy. Der aktuelle Stand ist **M1: ein spielbarer 3D-Sektor mit prozeduralen Low-poly-Modellen und Stationen auf verschiedenen Höhen**, noch keine vollständige Neuimplementierung von Interstellar Pilot.

## Schnellstart

Vorausgesetzt werden Rust 1.101.0 gemäß `rust-toolchain.toml` sowie unter Linux ein X11-Desktop und ein von Bevy/wgpu unterstützter Grafiktreiber.

```bash
cargo build --workspace --locked
cargo test --workspace --locked
cargo run -p navpoint --locked
```

Steuerung über Touch-UI oder Hardware-Tastatur:

- **Schieberegler oben / W oder Pfeil hoch:** Vorwärtsschub
- **Schieberegler Mitte:** automatische Bremsung bis zum Stillstand
- **Schieberegler unten / S oder Pfeil runter:** verstärkte Bremse, kein Rückwärtsgang
- **Joystick horizontal / A/D:** Gier und Kurskorrektur
- **Joystick vertikal / R/F:** Nick und Höhenkurs
- **DOCKEN / UNDOCKEN oder E:** nächste Station im vollen 3D-Radius anfliegen beziehungsweise verlassen
- **MENU:** Einstellungsfenster mit Log-Export öffnen
- **Esc:** Einstellungsfenster schließen beziehungsweise Anwendung beenden

Android verwendet `sensorLandscape`: Porträt ist gesperrt, die Drehung zwischen beiden Querformaten bleibt erlaubt.

## Logging und Export

`MENU` öffnet das modale Einstellungsfenster. **LOG EXPORTIEREN** schreibt die aktuell gespeicherten Ereignisse in eine `.log`-Datei mit Zeitstempel. Navpoint-eigene Ereignisse werden mit `TRACE` erfasst. Externe Ziele verwenden standardmäßig `INFO` sowie die spezifischen Ausnahmen aus Bevys `DEFAULT_FILTER`, damit wgpu/Naga nicht den Puffer und die Laufzeit dominieren. Die Konsole zeigt `INFO`, der Export enthält auch die erfassten detaillierteren Ereignisse. Der Ringpuffer ist auf 50.000 Einträge beziehungsweise 16 MiB begrenzt und weist verworfene Einträge im Exportkopf aus.

Unter Android liegt der Export in `Android/data/dev.navpoint.prototype/files/logs`, auf Linux unter `$XDG_STATE_HOME/navpoint/logs` oder `~/.local/state/navpoint/logs`. `NAVPOINT_LOG_DIR` überschreibt das Verzeichnis für Tests und Diagnose.

## Dokumentation

- [MVP-Zielbild, Meilensteine und M1-Umfang](mvp.MD)
- [Architektur und Simulationsgrenze](docs/architecture.md)
- [3D-Testsektor, Mechaniken und Steuerung](docs/testsektor.md)
- [Android-APK lokal bauen und installieren](docs/android-apk.md)
- [CI und versionierte Prereleases](docs/ci-release.md)
- [Analyse-Roadmap](docs/roadmap.md)
- [Statische Interstellar-Pilot-Analyse als Wissensgrundlage](docs/analysis/README.md)
- [Regeln für Agentinnen, Agenten und Contributor](AGENTS.md)

## CI und Prereleases

Der CI-Workflow prüft Formatierung, `cargo build`, `cargo test` und Clippy. Der manuelle Prerelease-Workflow vergibt eine SemVer-Version automatisch, baut ein debug-signiertes APK für `arm64-v8a` ab Android 12/API 31 und lädt es samt SHA-256-Datei hoch. Pushes und Tags allein lösen keine Veröffentlichung aus.
