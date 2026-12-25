# Architektur

## Workspace

```text
Navpoint
├── crates/simulation
│   ├── ECS-Komponenten und Ressourcen
│   ├── 3D-Testsektor-Erzeugung
│   └── feste Regelschritte ohne Rendering
└── crates/game
    ├── Bevy-App und Fenster
    ├── Tastatur-, Touch-UI- und Kamera-Systeme
    ├── 3D-Mesh- und Gizmo-Darstellung ohne externe Assets
    ├── Logging-Capture und Log-Export
    └── modales Einstellungsfenster
```

Die Simulations-Crate hängt nur von `bevy_ecs` und `bevy_math` ab. Positionen, Geschwindigkeiten, Wegpunkte und Sektorgrenzen verwenden `Vec3`; Y bildet die Höhe ab. Die Game-Crate nutzt die vorhandene Bevy-Core-Pipeline mit `Camera3d`, prozeduralen Low-poly-Meshes mit `StandardMaterial` und 3D-Gizmos. Externe GLTF-Modelle sind nicht erforderlich. Bevy UI, UI-Widgets, Picking und die Standardschrift bleiben für die Touch-Steuerung aktiviert. Audio, Wayland und Gamepad sind nicht aktiviert.

`crates/game/src/lib.rs` enthält den gemeinsamen Entry Point mit `#[bevy_main]` und wird als `lib` sowie `cdylib` gebaut. `src/main.rs` nutzt denselben Entry Point für den Desktop. Das Android-Projekt unter `android/` paketiert die von `cargo-ndk` erzeugte `libnavpoint.so`; `scripts/build-apk.sh` verbindet Rust-, Gradle-, Alignment- und Signierschritte.

## Zustand

| Typ | Aufgabe |
| --- | --- |
| `Position`, `Velocity` | 3D-Bewegung und Sektorposition |
| `Heading` | Gier- und Nickwinkel des Spielerschiffs |
| `PlayerShip`, `Station`, `NpcShip` | Einheitenarten |
| `Activity` | `Active` oder `Inactive` für NPCs |
| `DockedTo` | Aktuelle Docking-Beziehung des Spielers |
| `TestSector` | Entity-Referenzen für Spieler, drei Stationen und zwei NPCs |
| `SectorBounds` | 3D-Halbachsen des Sektors |
| `SimulationConfig` | Festwerte für Schrittweite, Tempo, Bremsung und Reichweiten |
| `ControlInput` | Schub/Bremse, Gier, Nick und Docking-Anfrage ohne Rendering-Abhängigkeit |
| `SimulationEvents` | Docking-Ereignisse für Logging und Tests |

## Schrittfolge

`navpoint_simulation::step(world)` führt pro festem Schritt aus:

1. Docking- oder Undocking-Anfrage gegen die nächste Station im vollen 3D-Radius auswerten.
2. Gier und Nick aktualisieren, Geschwindigkeit als nichtnegativen Skalar berechnen und die Position entlang der Schiffsnase bewegen.
3. Bei neutralem Schub automatisch bremsen; bei negativem Schubwert stärker bremsen, jedoch niemals rückwärts beschleunigen.
4. NPC-Aktivität anhand der 3D-Distanz zum Spieler neu bestimmen.
5. Aktive NPCs zu 3D-Wegpunkten steuern; inaktive NPCs nur abgeschwächt mit ihrer letzten Geschwindigkeit driften lassen.
6. Sektorgrenzen auf allen drei Achsen durchsetzen und die einmalige Docking-Anfrage zurücksetzen.

Die Game-App ruft dieselbe Funktion aus `FixedUpdate` auf. `Time<Fixed>` und `FIXED_DELTA_SECONDS` sind auf 60 Hz ausgelegt. Die Integrationstests rufen `step` direkt auf und benötigen deshalb weder Fenster noch GPU.

## Darstellung und Eingabe

Tastatureingaben, der Touch-Schieberegler, der virtuelle Joystick für Gier und Nick sowie die Docking-Taste werden im normalen `Update` in `ControlInput` geschrieben. Die Bevy-UI-Widgets und Pointer-Capture-Verarbeitung verarbeiten Maus und Touch über Picking. Die Aktionsbuttons für Docking und Settings verwenden Bevys Standard-Click beim Loslassen statt `ActivateOnPress`, damit Overlay- oder Labeländerungen nicht vor dem Pointer-Release erfolgen und den `Pressed`-Zustand hängen lassen. Eine perspektivische `Camera3d` folgt hinter und über dem Spielerschiff. `models.rs` erzeugt die Low-poly-Meshes und synchronisiert Position, Flugrichtung und Materialfarben mit dem Simulationszustand. Gizmos zeichnen Bodenraster, Sektorwürfel, Reichweitenkugeln, Höhenlinien und NPC-Wegpunkte.

## Logging und Export

`logging.rs` ergänzt Bevys `LogPlugin` um eine eigene Capture-Schicht. Sie speichert strukturierte Ereignisse mit Unix-Zeitstempel, Level, Target, Span, Feldern und Quellort in einem Ringpuffer aus maximal 50.000 Einträgen und 16 MiB. Navpoint-Ziele verwenden `TRACE`. Externe Ziele verwenden standardmäßig `INFO` sowie die spezifischen Ausnahmen aus Bevys `DEFAULT_FILTER`, weil ungefilterte wgpu-/Naga- und Android-Traces sonst binnen weniger Sekunden den Puffer füllen und die Anwendung ausbremsen. Die Konsole ist separat auf `INFO` begrenzt. Ein Panic-Hook ergänzt Panikmeldung und Quellort vor dem bisherigen Hook.

Eingabeänderungen, Docking, Settings- und Export-Ereignisse werden ereignisgesteuert protokolliert. Spieler- und NPC-Snapshots schreibt die Game-Crate höchstens einmal pro Sekunde in `Update`, nicht in `FixedUpdate`; dadurch bleibt die Simulations-Crate unabhängig vom Logging und ein Catch-up-Lauf kann keine Logging-Spirale auslösen.

`settings.rs` öffnet ein modales Fenster über `MENU` oben links, damit die Taste auf schmalen Querformaten nicht mit Docking und Joystick überlappt. Während das Fenster geöffnet ist, werden Flug-Eingaben neutralisiert und `Esc` schließt es. **LOG EXPORTIEREN** schreibt einen Snapshot mit Informationen zu Version, Plattform, Zählern und verworfenen Einträgen in eine neue `.log`-Datei. Unter Android wird das app-eigene externe Datenverzeichnis über `bevy::android::ANDROID_APP` verwendet; auf Desktop gelten die in der README genannten Benutzerpfade. `NAVPOINT_LOG_DIR` überschreibt das Ziel.

## Determinismus und Grenzen

Der aktuelle Slice enthält keine Zufallsquelle und wird mit identischen Eingaben auf Gleichheit getestet. Das ist keine Zusage für bitidentische Float-Ergebnisse über verschiedene Ziele, Compiler oder Bevy-Versionen hinweg. Netzwerk, Savegames, prozedurale Universumgenerierung und ein vollständiges Aktiv-/Offscreen-Budget wie im Original sind noch nicht implementiert.

Weitere Mechaniken sollen diese Grenze beibehalten: Regelzustand und Formeln in `simulation`, Darstellung und physische Eingabegeräte in `game`. Die zukünftigen MVP-Schritte sind in [mvp.MD](../mvp.MD) definiert.
