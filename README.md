# Navpoint

Ein sektorbasierter 3D-Space-Sandbox-Prototyp in Rust mit Bevy. Der aktuelle Stand umfasst **modulare Schiffe und Stationen mit direkter Massen-/Energiewirkung, sichtbaren Hardpoints, fester und drehbarer Feuerlogik, Fracht- und Flottenregeln, Stationswirtschaft sowie SQLite-Save/Load**. Der reale Game-Sektor startet mit dem **Holk** (`HAULER_SHIP_CLASS`). Das M1-Flugverhalten bleibt als Regression erhalten; dies ist keine vollständige Neuimplementierung von Interstellar Pilot. Für die jüngsten Änderungen steht ein Android-Gerätetest noch aus.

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
- **FIRE / Space:** Abzug für feste Waffen, Werfer, Minenleger und Bergbaustrahlen; Türme und Punktverteidigung arbeiten selbst
- **TUR / Q:** Turmmodus durchschalten (Verteidigen, Mein Ziel, Feuer frei, Aus)
- **1 bis 6 (angedockt):** Fassung oder Reaktor, Waffe, Variante und Größe oder Stufe wählen, montieren, abbauen ([docs/m2.md](docs/m2.md), [docs/reactors.md](docs/reactors.md))
- **TARGET / T:** manuell zwischen NPCs und Stationen als explizites Ziel wechseln; ausgejectete Kapseln werden übersprungen
- **EJECT / X oder EJECT X:** beim ausgewählten NPC die Prototyp-Kapsel-Ejection auslösen
- **ARCS / G:** individuelle Hardpoint-Arcs ein- oder ausblenden
- **MOUNT / M, LOAD 5 / L, UNL 5 / U, REPAIR / H, PROD / P:** angedockte Modul-, Fracht-, Reparatur- und Produktionsaktionen; Hardpoint 1 wird klassensensitiv bestückt
- **MENU:** Einstellungsfenster mit UI-Größe, optionaler FPS-Anzeige und Log-Export öffnen; beim Öffnen werden Waffen-Trigger disarmt
- **Esc:** Einstellungsfenster schließen beziehungsweise Anwendung beenden

Android verwendet `sensorLandscape`: Porträt ist gesperrt, die Drehung zwischen beiden Querformaten bleibt erlaubt.

## Kapsel-Ejection und -Bergung

Mit **T** ein NPC auswählen und anschließend **X** oder den Touch-Button **EJECT X** drücken. Der Request wird erst im festen 60-Hz-Simulationsschritt verarbeitet. Bei Erfolg bleibt die bisherige NPC-Entität als inerte Sektor-Referenz erhalten: Hull wird null, Module und Hardpoints werden deaktiviert und alle bisherigen Simulationskommandos für dieses NPC einschließlich neuer Zielzuweisungen werden zentral abgelehnt. Spieler und andere Schiffe bleiben steuerbar.

Die App blendet Rumpf und Hardpoints sofort aus; die Kapsel-GLBs bleiben sichtbar und driften mit 6 World Units/s nach `+Y`, begrenzt durch die Sektorgrenzen. Alle vorhandenen Schiffs- und Stationswaffen-Ziele auf das NPC werden im selben Simulationsschritt entfernt; die App leert zusätzlich ihre eigene Zielauswahl. Der Eingriff ist derzeit ein Debug-/Prototyp ohne Reichweiten-, Berechtigungs- oder Cooldown-Prüfung. Die Bergung mit dem Scout über **B**/Touch, die Mitnahme montierter Kapseln an Jumpgates und SQLite-Kapselzustände sind vorhanden. Offen bleiben die allgemeine Bergung, die vollständige Zustandsmaschine `attached → separating → free → recovered`, NPC-Kapseln über Sektorwechsel hinweg und ein aktueller Android-Gerätenachweis.

## Startmenü und Modellviewer

Beim Anwendungsstart öffnet jetzt zunächst das **Hauptmenü**, nicht sofort der Sektor. **Start** initialisiert den vorhandenen M2-Sektor beim ersten Aufruf und pausiert ihn beim Verlassen, ohne ihn zurückzusetzen. **Einstellungen** öffnet dasselbe Einstellungsfenster wie im Sektor; der deaktivierte Platzhalter kennzeichnet einen späteren Bereich.

**Modellviewer** zeigt nur freigegebene GLB-Modelle: die Katalogschiffe und -türme mit Modell sowie Stationen, Kapseln, Container, Drohnen, Bauteile, alle Waffen und ihre Geschosse. `Concept` kennzeichnet Modelle ohne installierbare Module oder neue Spielmechanik.

- **< / > an den Bildschirmrändern:** vorheriges/nächstes Modell, jeweils mit Wrap am Katalogende
- **<< / >> oder Bild auf/ab:** zur vorigen oder nächsten Gruppe (zum Beispiel je Waffenfamilie)
- **Maus oder Touch ziehen:** Orbit um das ausgewählte Modell; beim Stationsbau um Polier und Wachstation gemeinsam
- **Pinch, +/- Buttons oder Tastatur +/-:** Zoom
- **WASD oder Pfeiltasten:** Orbit über die Tastatur
- **HAUPTMENUE oder Esc:** zurück zum Hauptmenü
- **X / G / B / T:** Drohnen, Fahrwerk, Bauanimation und Täuschkörper; kontextabhängige Touch-Knöpfe steuern zusätzlich Container, Kapseln, Schiffsbucht und Düsen

Der **Polier** ist **Modell 29** mit der Asset-ID `ship.concept.39.polier`. Sein Knopf **„Wachstation bauen“** oder **B** lässt ihn eine **`DockKind::Guard`-Wachstation** vor dem Bug bauen. Nach erfolgreichem Laden dauert die Bauanimation 20 Sekunden; Lade- und Settling-Phase kommen hinzu; fehlerhafte oder leere Assets werden währenddessen gemeldet, und nur ein hängender Ladevorgang läuft in den 30-Sekunden-Timeout. Die Animation verwendet drei kleine und zwei große Baudrohnen an den echten Klappen und verbraucht keine Materialien; sie erzeugt keinen Simulationsauftrag und keine Persistenz. Andere Schiffe behalten ihre bestehende Selbstbau-Animation.

Die kanonischen Katalognamen bleiben unverändert; nur die Viewer-Anzeige transliteriert nicht darstellbare Unicode-Zeichen der Standardschrift zu ASCII. Startmenü, Einstellungen und die grundlegende Viewer-Navigation wurden in früheren Ständen auf dem Desktop visuell geprüft. Die neue Polier-Wachstationsdemo, ihre fünf Baudrohnen, die Knopflayouts bei 75–125 % und die übrigen Schiffsfunktionen sind noch nicht manuell abgenommen; der offene Umfang steht in `STATUS.md`. Touch/Pinch ist implementiert, aber noch nicht auf einem Android-Gerät laufzeit-verifiziert.

## Logging und Export

`MENU` öffnet das modale Einstellungsfenster. **LOG EXPORTIEREN** schreibt die aktuell gespeicherten Ereignisse in eine `.log`-Datei mit Zeitstempel. Navpoint-eigene Ereignisse werden mit `TRACE` erfasst. Externe Ziele verwenden standardmäßig `INFO` sowie die spezifischen Ausnahmen aus Bevys `DEFAULT_FILTER`, damit wgpu/Naga nicht den Puffer und die Laufzeit dominieren. Die Konsole zeigt `INFO`, der Export enthält auch die erfassten detaillierteren Ereignisse. Der Ringpuffer ist auf 50.000 Einträge beziehungsweise 16 MiB begrenzt und weist verworfene Einträge im Exportkopf aus. Im Einstellungsfenster skaliert **UI GROESSE** Joystick, Gas/Bremse, Docking-Button sowie das M2-HUD, die Aktionsbuttons und den Modellviewer einschließlich Schrift und absoluter Abstände zur Laufzeit zwischen 75 % und 125 %; das Einstellungsfenster selbst und Bevys globales `UiScale` bleiben unverändert. MENU und FPS bleiben bis 100 % links/rechts und rücken bei größeren Controls in die freie obere Mitte. **FPS: AUS/AN** schaltet die Einblendung oben rechts um; unabhängig davon werden aktuelle FPS, geglättete FPS und Framezeit höchstens einmal pro Sekunde unter `navpoint::performance` protokolliert.

Unter Android liegt der Export in `Android/data/dev.navpoint.prototype/files/logs`, auf Linux unter `$XDG_STATE_HOME/navpoint/logs` oder `~/.local/state/navpoint/logs`. `NAVPOINT_LOG_DIR` überschreibt das Verzeichnis für Tests und Diagnose.

## Persistente Einstellungen

UI-Größe und FPS-Anzeige werden 0,5 Sekunden nach der letzten Änderung sowie beim regulären Beenden in `settings.cfg` gespeichert und beim nächsten Start wieder geladen. Unter Android liegt die Datei im internen App-Datenverzeichnis, unter Linux unter `$XDG_CONFIG_HOME/navpoint/` oder `~/.config/navpoint/`. `NAVPOINT_SETTINGS_PATH` überschreibt den Dateipfad für Tests und Diagnose. Geöffnetes Menü und Exportstatus werden nicht gespeichert.

**M1-Geräte-Nachweis Version 13:** `0.1.0-local-settings-track` (versionCode 13) wurde auf einem Samsung Galaxy A15 als Update ohne Deinstallation getestet. Mehrere Kaltstarts stellten `scale=1.25` und `show_fps=true` wieder her. Skalierung und FPS-Schalter, Schubregler einschließlich Neutralpunkt, Joystick-Rückstellung, Menü, Docking/Undocking und echte Log-Exporte liefen ohne Crash. Details stehen im [Testsektor](docs/testsektor.md).

## SQLite-Persistenzfoundation

`navpoint-persistence` besitzt reale lokale SQLite-Dateien für Content, Save-Slots und Infrastruktur sowie headless mit temporären Dateien geprüfte Save/Load-Roundtrips. Das Schema legt die 98 Fachtabellen des ER-Modells an; dazu kommen die in der Persistenzdokumentation aufgeführten Zusatztabellen für inzwischen integrierte Systeme. Nicht nachgewiesene Funktionen bleiben Foundation oder leer. PostgreSQL ist ausschließlich ein optionales, standardmäßig deaktiviertes Cargo-Feature; Server und Multiplayer sind nicht implementiert.

**F5 speichert und F9 lädt** über `game/src/save_load.rs`; die Game-Crate ist damit mit Save/Load und SQL verbunden. Die Persistenz-Crate registriert kein Simulationssystem und schreibt nicht pro 60-Hz-Tick. **Achtung:** Bei `PersistenceError::Migration` löscht der derzeitige F5-Pfad Content-, Save- und Infrastruktur-Datenbanken samt Sidecars, bevor er neu öffnet. Vor dem Speichern ist daher ein externes Backup nötig; eine datenerhaltende Migration ist offen. Umsetzungsstand, Grenzen und Integrationsregeln stehen in [SQLite-Persistenzfoundation](docs/persistence.md).

## Dokumentation

- [MVP-Zielbild und Meilensteine](mvp.MD)
- [M2-Implementierung, Balancewerte, Steuerung und Gerätetest](docs/m2.md)
- [Verbindlicher M2-Umsetzungsplan](m2plan.md)
- [Schiffskonzepte: 30 Schiffe in 12 Klassen (Konzeptsammlung)](docs/ship-concepts.md)
- [Universelle Module, Waffen und Loadouts (Konzept)](docs/universal-loadouts.md)
- [Schiffs-, Hardpoint- und Waffenkatalog](docs/procedural-model-catalog.md)
- [Schiffs-Designvorschläge und Stilfamilien](docs/ship-design-proposals.md)
- [Hardpoint-Empfehlung für Ober- und Unterseite](docs/ship-hardpoint-surface-recommendation.md)
- [Rettungskapseln: Design, Graybox-Pilot und Prototyp-Ejection](docs/escape-capsules.md)
- [Handels- und Produktionskonzept (Konzept)](docs/trade-concept.md)
- [Stationskatalog: 22 Rollen mit Passagier- und Militärnutzung (Konzept)](docs/station-catalog.md)
- [Stationsdesign: Modelle, Docks, Türme und Waffenherstellung (Konzept)](docs/station-design.md)
- [Jumpgates und Sektorverbindungen (Konzept)](docs/jumpgates.md)
- [SQLite-Persistenzfoundation und geprüfter M2-Roundtrip](docs/persistence.md)
- [ER-Modell und Persistenzarchitektur (Zielbild)](docs/er-model.md)
- [Rust-, Server- und Multiplayer-Empfehlung (Zielbild)](docs/rust-server-recommendation.md)
- [Architektur und Simulationsgrenze](docs/architecture.md)
- [3D-Testsektor, Mechaniken und Steuerung](docs/testsektor.md)
- [Performance-Messungen und A15-Baseline](docs/performance.md)
- [Android-APK lokal bauen und installieren](docs/android-apk.md)
- [CI und versionierte Prereleases](docs/ci-release.md)
- [Analyse-Roadmap](docs/roadmap.md)
- [Statische Interstellar-Pilot-Analyse als Wissensgrundlage](docs/analysis/README.md)
- [Regeln für Agentinnen, Agenten und Contributor](AGENTS.md)

## CI und Prereleases

Der CI-Workflow prüft Formatierung, `cargo build`, `cargo test` und Clippy. Der manuelle Prerelease-Workflow vergibt eine SemVer-Version automatisch, baut ein debug-signiertes APK für `arm64-v8a` ab Android 12/API 31 und lädt es samt SHA-256-Datei hoch. Pushes und Tags allein lösen keine Veröffentlichung aus.
