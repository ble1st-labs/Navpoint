# Architektur

## Workspace

```text
Navpoint
├── crates/simulation
│   ├── ECS-Komponenten und Ressourcen
│   ├── Testsektor-Erzeugung
│   └── feste Regelschritte ohne Rendering
└── crates/game
    ├── Bevy-App und Fenster
    ├── Tastatur- und Kamera-Systeme
    └── Gizmo-Darstellung ohne externe Assets
```

Die Simulations-Crate hängt nur von `bevy_ecs` und `bevy_math` ab. Die Game-Crate aktiviert den benötigten Bevy-2D-Renderpfad mit X11 für den Desktop und `GameActivity` für Android. Audio, Wayland, Gamepad, Bevy UI und 3D sind in diesem Slice nicht aktiviert.

`crates/game/src/lib.rs` enthält den gemeinsamen Entry Point mit `#[bevy_main]` und wird als `lib` sowie `cdylib` gebaut. `src/main.rs` nutzt denselben Entry Point für den Desktop. Das Android-Projekt unter `android/` paketiert die von `cargo-ndk` erzeugte `libnavpoint.so`; `scripts/build-apk.sh` verbindet Rust-, Gradle-, Alignment- und Signierschritte.

## Zustand

| Typ | Aufgabe |
| --- | --- |
| `Position`, `Velocity` | Bewegung und Sektorposition |
| `PlayerShip`, `Station`, `NpcShip` | Einheitenarten |
| `Activity` | `Active` oder `Inactive` für NPCs |
| `DockedTo` | Aktuelle Docking-Beziehung des Spielers |
| `TestSector` | Entity-Referenzen des kleinen Szenarios |
| `SectorBounds` | Halbachsen des rechteckigen Sektors |
| `SimulationConfig` | Festwerte für Schrittweite, Tempo und Reichweiten |
| `ControlInput` | Vom Rendering entkoppelte Eingabe |
| `SimulationEvents` | Docking-Ereignisse für Logging und Tests |

## Schrittfolge

`navpoint_simulation::step(world)` führt pro festem Schritt aus:

1. Docking- oder Undocking-Anfrage auswerten.
2. Spieler-Schub, Geschwindigkeit, Position und Sektorgrenzen aktualisieren.
3. NPC-Aktivität anhand der Distanz zum Spieler neu bestimmen.
4. Aktive NPCs zu Wegpunkten steuern; inaktive NPCs nur abgeschwächt mit ihrer letzten Geschwindigkeit driften lassen.
5. Die einmalige Docking-Anfrage zurücksetzen.

Die Game-App ruft dieselbe Funktion aus `FixedUpdate` auf. `Time<Fixed>` und `FIXED_DELTA_SECONDS` sind auf 60 Hz ausgelegt. Die Integrationstests rufen `step` direkt auf und benötigen deshalb weder Fenster noch GPU.

## Darstellung und Eingabe

Tastatureingaben werden im normalen `Update` in `ControlInput` geschrieben. Gizmos lesen ausschließlich den Simulationszustand und zeichnen Sektorraster, Station, Dockingradius, Spieler und NPCs. Die Kamera folgt der Spielerposition. Es gibt noch keine Transform-Synchronisation für Sprite-Entities, keine Asset-Pipeline und kein UI-Framework.

## Determinismus und Grenzen

Der aktuelle Slice enthält keine Zufallsquelle und wird mit identischen Eingaben auf Gleichheit getestet. Das ist keine Zusage für bitidentische Float-Ergebnisse über verschiedene Ziele, Compiler oder Bevy-Versionen hinweg. Netzwerk, Savegames, prozedurale Generierung und ein vollständiges Aktiv-/Offscreen-Budget wie im Original sind noch nicht implementiert.

Weitere Mechaniken sollen diese Grenze beibehalten: Regelzustand und Formeln in `simulation`, Darstellung und physische Eingabegeräte in `game`.
