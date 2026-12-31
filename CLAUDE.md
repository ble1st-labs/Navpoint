# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Verbindliche Regeln zu Architektur, Stil, Assets und Delivery sowie die Standardkommandos (fmt, build, test, clippy, run, APK) stehen in AGENTS.md:

@AGENTS.md

## Weitere Kommandos

```bash
# Eine Testdatei / ein einzelner Test
cargo test -p navpoint-simulation --locked --test m2_turrets
cargo test -p navpoint --locked --lib save_load::tests::game_save_and_reload_roundtrip_preserves_blue_and_inactive_home_sector

# Optionales PostgreSQL-Feature (default aus, nicht in der CI)
cargo clippy -p navpoint-persistence --all-targets --features postgresql --locked -- -D warnings
```

Umgebungsvariablen für isolierte Läufe: `NAVPOINT_SETTINGS_PATH`, `NAVPOINT_LOG_DIR`; Saves liegen unter `$XDG_DATA_HOME/navpoint/saves`.

## Aktueller Asset-Stand

Die alten Assets (`assets/assets-old/`, `assets/oldv2/`), die Code-Platzhaltermodelle für Schiffe und Kapseln und die frühere Job-Pipeline sind entfernt. Schiffe, Stationen, Kapseln, Container und Drohnen sind v3-Modelle; ohne GLB sind noch die drei M1-Stationen, Jumpgates, Asteroiden, Waffen, Stationstürme, Emitter, Dockklammern und Luftschleuse aus Code gezeichnet. Die Turm-GLBs unter `assets/runtime/reference/` haben keinen Generator mehr.

v3-Modelle baut ein eigenes Skript (Design: `design.md` §3, Ablauf: `docs/blender-asset-pipeline.md`):

```bash
blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --ship scout   # miner, hauler, container_light, container_rust, capsule_scout, capsule_medium, capsule_large, werft, station_salvage, blast_door
blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --merge
python3 scripts/generate_skyboxes.py --jobs 4   # --only <datei.png> für einzelne
```

## Architektur im Überblick

`game` → `persistence` → `simulation`; `game` nutzt `simulation` auch direkt.

### Simulation (`crates/simulation`)

- `step(world)` in `lib.rs` ist kein Bevy-Schedule, sondern eine exklusive Funktion mit nummerierten Phasen. Die Reihenfolge ist Teil der Regeln: Kapsel-Requests → Docking und Kommandos → Timer → Energie → Flug → Waffen → Stationsmodule → nachgelagerter Cargo → NPCs, Mining und inaktive Sektoren → Input-Reset → Jumpgates. Neue Mechaniken in die passende Phase einhängen.
- Zustandsänderungen von außen laufen über die FIFO-`CommandQueue`. `CommandResults`, `CombatEvents` und `SimulationEvents` sind append-only und müssen vom Aufrufer geleert werden; `save_m2` lehnt nicht geleerte Streams ab.
- Die Ressource `ControlInput` steuert nur `TestSector.player`; andere Schiffe verwenden die Komponente `ShipControlInput`.
- Es ist immer genau ein Sektor als ECS-Entitäten geladen (`sectors.rs`). Beim Wechsel wird er in `SectorStore` verpackt und despawnt, der Spieler bleibt bestehen. Inaktive Sektoren laufen in `advance_npc_traders_and_inactive_sectors` auf den gespeicherten Daten weiter. NPC-, Händler- und Mining-Logik existiert deshalb in einer Live- und einer Offscreen-Variante, die gemeinsam zu ändern sind.
- `spawn_test_sector` ist der inerte Regressionssektor für Tests, `spawn_game_sector` der echte Spielstart mit Lagerbeständen.

### Persistenz (`crates/persistence`)

- Content, Save-Slot und Infrastruktur liegen in drei getrennten SQLite-Dateien. Ein Save pinnt Version und Hash des Contents, der aus den Simulationsdefinitionen erzeugt wird.
- Neuer persistenter Simulationszustand betrifft mehrere Stellen: Migrationen, `snapshot.rs`, `sqlite/{read,write}.rs`, `restore.rs`, für inaktive Sektoren `inactive.rs` und in der Game-Crate `apply_loaded_simulation` (`crates/game/src/save_load.rs`).
- Speichern und Laden sind in der App über F5/F9 verdrahtet. README, `docs/architecture.md` und `docs/persistence.md` bezeichnen das teils noch als nicht verdrahtet; hier gilt der Code.

### App (`crates/game`)

- `InputPipelinePlugin` in `lib.rs` ordnet die gesamte Eingabeverarbeitung als eine Kette in `PreUpdate` nach dem Picking. Neue Eingabe-Reader dort einreihen. `step_simulation` läuft in `FixedUpdate` nur im Bildschirm `Sector`; Ergebnis- und Event-Drains laufen in `Update`.
- `AppScreen` wechselt zwischen Hauptmenü, Sektor und Modellviewer; der Sektor pausiert dabei und bleibt erhalten.
- Bevys globales `UiScale` bleibt 1,0; die Bedienelemente werden lokal skaliert, weil Hit-Tests sonst nicht zuverlässig passen.
- GLB-Modelle hängt die App nur mit `AssetServer` an; Headless-Tests ohne ihn haben keine Schiffsmodelle. Asset-Pfade sind relativ zu `assets/runtime`, das auch ins APK gepackt wird.
- `crates/game/tests/model_catalog.rs` bindet `docs/ship-concepts.md` und `docs/universal-loadouts.md` per `include_str!` ein. Änderungen an diesen Dokumenten können Tests brechen.

### Generierter Code

`crates/simulation/src/station_data.rs` (aus `scripts/blender/v3/stations/*.py` über `python3 scripts/blender/export_station_layouts.py`; gebaut mit `--ship station_<name>`), `crates/game/src/ship_layout_data.rs` (`python3 scripts/blender/v3/export_ship_layouts.py`) und `crates/simulation/src/container_rig_data.rs` nicht von Hand ändern. Liegeplätze und Projektoren stehen in `assets/container_rigs.json`; danach `python3 scripts/blender/export_container_rigs.py` ausführen und die Schiffe neu bauen. `crates/game/src/fleet_manifest_data.rs` und `crates/simulation/src/showroom_data.rs` stammen aus der entfernten Pipeline und werden jetzt von Hand gepflegt.

### wgpu-Patch

`[patch.crates-io]` in `Cargo.toml` pinnt die gesamte wgpu/naga-Familie auf einen Fork (Fix für einen Absturz auf Mali-GPUs). Die Einträge nur gemeinsam ändern.

## Weiterführende Dokumente

- `docs/architecture.md`: Schrittfolge, Bildschirmfluss, Logging
- `docs/persistence.md`: Schemaabdeckung und Integrationsregeln
- `docs/blender-asset-pipeline.md`: v3-Bauablauf und Koordinatenkonventionen (+Y oben, −Z vorn)
- `design.md`: verbindliche Form-, Maßstabs- und Hardpoint-Regeln für Assets
- `docs/m2.md`: Balancewerte und Steuerung
