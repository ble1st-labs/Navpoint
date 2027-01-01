# Architektur

## Workspace

```text
Navpoint
├── crates/simulation
│   ├── ECS-Komponenten und Ressourcen
│   ├── 3D-Testsektor-Erzeugung
│   └── feste Regelschritte ohne Rendering
├── crates/persistence
│   ├── SQLite-Migrationen und Content-/Save-Repositories
│   ├── stabile Text-IDs und geprüfte M2-ECS-Snapshots
│   └── optionales, default-ausgeschaltetes PostgreSQL-Adapterfeature
└── crates/game
    ├── Bevy-App und Fenster
    ├── Tastatur-, Touch-UI- und Kamera-Systeme
    ├── 3D-Darstellung aus GLB-Modellen, wenigen Code-Meshes und Gizmos
    ├── Startmenü, Bildschirm-Barriere und Modellviewer
    ├── Logging-Capture, FPS-Diagnose und Log-Export
    └── modales Einstellungsfenster, persistente Benutzerwerte und FPS-Anzeige
```

Die Simulations-Crate hängt nur von `bevy_ecs` und `bevy_math` ab. Positionen, Geschwindigkeiten, Wegpunkte und Sektorgrenzen verwenden `Vec3`; Y bildet die Höhe ab. Die Game-Crate nutzt die Bevy-Core-Pipeline mit `Camera3d`, freigegebenen GLB-Modellen aus `assets/runtime/`, prozeduralen Code-Meshes mit `StandardMaterial` und 3D-Gizmos. Die GLB-Pipeline ist damit realer Runtime-Bestandteil; Headless-Tests und einzelne Fallbacks verwenden weiterhin Code-Meshes. Bevy UI, UI-Widgets, Picking und die Standardschrift bleiben für die Touch-Steuerung aktiviert. Audio, Wayland und Gamepad sind nicht aktiviert.

`crates/game/src/lib.rs` enthält den gemeinsamen Entry Point mit `#[bevy_main]` und wird als `lib` sowie `cdylib` gebaut. `src/main.rs` nutzt denselben Entry Point für den Desktop. Das Android-Projekt unter `android/` paketiert die von `cargo-ndk` erzeugte `libnavpoint.so`; `scripts/build-apk.sh` verbindet Rust-, Gradle-, Alignment- und Signierschritte.

SQL, SHA-256 und Datenbankclients liegen ausschließlich in `crates/persistence`; die Abhängigkeiten von `simulation` bleiben unverändert. Der dokumentierte Umfang, die physische Content-/Save-Trennung und offene Zukunftstabellen sind in [SQLite-Persistenzfoundation](persistence.md) aufgeführt. Die Game-Crate ist über `save_load.rs` sowie **F5** (Speichern) und **F9** (Laden) damit verdrahtet; UI-Systeme erhalten keine eigene SQL-Verbindung, und die Persistenz schreibt nicht pro Simulations-Tick.

## Zustand (M1-Basisslice)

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

## Schrittfolge (M1-Regressionspfad)

Die folgende ursprüngliche M1-Abfolge bleibt als Regression dokumentiert; der erweiterte aktuelle M2-Ablauf steht weiter unten in „M2-Erweiterung“. `navpoint_simulation::step(world)` führt pro festem Schritt unter anderem aus:

1. Kopplungen prüfen, dann die Taste `E` auswerten: zuerst eine Kopplung lösen, sonst Dock oder Station (voller 3D-Radius), sonst das nächste Schiff anfragen (`coupling.rs`). Gekoppelte oder anfliegende Schiffe führt die Kopplung, nicht die Steuerung (Phasen Anflug, Heranfahren, Brücke aus, gekoppelt, Brücke ein, Ablegen; die letzte nur mit S-Schiff, `design.md` §4.17); ein NPC-Partner hält still.
2. Gier und Nick aktualisieren, Geschwindigkeit als nichtnegativen Skalar berechnen und die Position entlang der Schiffsnase bewegen.
3. Bei neutralem Schub automatisch bremsen; bei negativem Schubwert stärker bremsen, jedoch niemals rückwärts beschleunigen.
4. NPC-Aktivität anhand der 3D-Distanz zum Spieler neu bestimmen.
5. Aktive NPCs zu 3D-Wegpunkten steuern; inaktive NPCs nur abgeschwächt mit ihrer letzten Geschwindigkeit driften lassen.
6. Sektorgrenzen auf allen drei Achsen durchsetzen und die einmalige Docking-Anfrage zurücksetzen.

Die Game-App ruft dieselbe Funktion aus `FixedUpdate` auf. `Time<Fixed>` und `FIXED_DELTA_SECONDS` sind auf 60 Hz ausgelegt. Die Integrationstests rufen `step` direkt auf und benötigen deshalb weder Fenster noch GPU.

## Stationswirtschaft

`industry.rs` läuft nach dem Bauen in Phase 6, einmal je 60 Schritte, und nur mit der Ressource `Industry`. Die App legt sie beim Start an; die Testsektoren haben sie nicht. Teil nimmt jede stehende Station (`Installation`) mit Bestandsregel aus `economy.rs`, in allen Sektoren gleich: Es gibt keinen zweiten Pfad für Sektoren ohne den Spieler. Je Station und Sekunde: fertige Läufe einlagern, Rohstoffzufluss, Verbrauch, freie Linien starten. Güter sind ganze Einheiten in `TerminalStocks` (Sektor, Stationsart); die laufenden Aufträge je Linie stehen in `Industry`. `advance_industry_second` führt eine Sekunde direkt aus und meldet alle Buchungen.

Nach der Produktion derselben Sekunde führt `orders.rs` das Auftragsbrett (`OrderBook`, `docs/trade-concept.md` §5.8). `haulers.rs` bewegt die Frachter (`Haulers`) einmal je Schritt, direkt nach dem Leeren der `TractorHolds`; ohne Brett ruht beides. Frachter liegen in `SectorRegistry::npcs` statt im Inhalt des geladenen Sektors und sind außerhalb ihres Sektors `Disabled`. Ihr Weg hängt nicht von den Strahlen ab (`HaulBeams` ist nur Darstellung). Halteplatz und Zellenwege je Stationsart und Schiffsklasse findet `haul_plan.rs` beim ersten Bedarf und merkt sie sich; die Suche dauert bis zu einer halben Sekunde, deshalb rechnet die App sie beim Start in einem eigenen Thread vor (`prepare_haul_plans`).

`player_orders.rs` führt einmal je Sekunde, direkt nach dem Brett, die Aufträge des gesteuerten Schiffs ([orders.md](orders.md) §7): Container füllen und ausgeben, beim Empfänger buchen. Gespeichert ist davon nur der Auftrag selbst (`Carrier::Player` mit Frist und Containernummer). Annehmen und Zurückgeben kommen als `AcceptOrder` und `ReturnOrder` über die `CommandQueue`, eine Lieferung meldet `SimulationEvent::OrderDelivered`. In der App ist `order_panel.rs` das Brett; offen ersetzt es das Baufeld an derselben Stelle.

Schürfer mit `NpcMiner::deliver` fliegen statt zum Verkauf zu einer Station ihres Heimatsektors und buchen dort in den Bestand, im geladenen wie im verpackten Sektor (`mining::step_delivery`). Ein Handelszentrum lässt sich nur in Sektoren mit Planet bestellen (`ConstructionError::NotPlanetSector`).

## Befehle

`commands_fleet/` führt die Befehle der NPCs und der eigenen geparkten Schiffe ([orders.md](orders.md)) einmal je Schritt, direkt nach den Händlern, Schürfern und den nicht geladenen Sektoren. Der Zustand hängt als `ShipOrders` am Schiff (in einem verpackten Sektor als `StoredNpc::fleet`) und nennt Ziele über Schiffsnummern (`FleetCounter`) und `StationRef`, nie über Entitäten. Geladene und verpackte Sektoren rechnen mit demselben Flug; Waffen, Treffer und die Leitführung der Docks gibt es nur im geladenen. Was die Befehle fliegen, überspringen Pilot, Patrouille, Händler und Schürfer. Frachter nehmen keine Befehle an. `commands_fleet/economy.rs` führt Frachtfahrt, Handel, Schürfen und Gas; Frachtfahrten nutzen die Rechnung aus `haulers.rs`, ihre Strahlen setzt `advance_exchanges` direkt nach den Frachtern. `traffic_control.rs` vergibt Anflugpunkt, Liege- und Halteplätze, `combat_orders.rs` Haltungen, Reaktionen und Feuer. Befehle kommen über `SimulationCommand::Fleet`; die App hat dafür noch keine Bedienung.

## Nicht geladene Sektoren

Jeder verpackte Sektor rechnet mit seinen eigenen Grenzen, so wie er sie beim Laden bekommt (`installation::sector_bounds_of`: Grundmaß, vergrößert um seine Stationen), nie mit denen des geladenen. NPC-Kapseln werden beim Sektorwechsel nicht verpackt und fliegen deshalb nirgends weiter; die Kapsel des Spielers geht mit ihm.

## Darstellung und Eingabe

Tastatureingaben, der Touch-Schieberegler, der virtuelle Joystick für Gier und Nick sowie die Docking-Taste werden in einer geordneten `PreUpdate`-Kette nach `PickingSystems::Last` und den Observer-Flushes, aber vor `RunFixedMainLoop`, in `ControlInput` geschrieben. Die Bevy-UI-Widgets und Pointer-Capture-Verarbeitung verarbeiten Maus und Touch über Picking. Die Aktionsbuttons für Docking und Settings verwenden Bevys Standard-Click beim Loslassen statt `ActivateOnPress`, damit Overlay- oder Labeländerungen nicht vor dem Pointer-Release erfolgen und den `Pressed`-Zustand hängen lassen. Eine perspektivische `Camera3d` folgt hinter und über dem Spielerschiff. `models.rs` erzeugt die Low-poly-Meshes und synchronisiert Position, Flugrichtung und Materialfarben mit dem Simulationszustand. Gizmos zeichnen Bodenraster, Sektorwürfel, Reichweitenkugeln, Höhenlinien und NPC-Wegpunkte.

## Bildschirmfluss und Modellviewer

`AppScreen` startet mit `MainMenu`. `Sector` wird erst beim ersten **Start** über `spawn_game_sector` initialisiert; ein vorhandener Sektor bleibt beim Wechsel in Menü oder Viewer erhalten und pausiert. `ModelViewer` ersetzt genau eine Katalog-Hierarchie über `spawn_catalog_model` und entfernt sie beim Wechsel wieder über `despawn_catalog_model`. Eine gemeinsame `AppCamera` wird pro Bildschirm neu ausgerichtet.

Die feste Simulation läuft ausschließlich mit `screens::in_sector`; `step_simulation` besitzt zusätzlich eine defensive Screen- und Sektor-Prüfung. Bildschirmwechsel neutralisieren Flug-, Docking-, Pointer- und Waffen-Arming-Eingaben. Legitime FIFO-Kommandos, Ergebnisse und Ereignisse werden nicht pauschal gelöscht. Angehängte Disarm-Kommandos laufen vor der nächsten Waffenberechnung; ein Regressionstest bestätigt erhaltene Kommando-Reihenfolge ohne Schuss bei der Rückkehr in den Sektor.

Der Viewer umkreist standardmäßig `Vec3::ZERO`; eine laufende oder fertige Polier-Wachstationsdemo rahmt stattdessen Erbauer und Produkt gemeinsam ein, ohne manuellen Zoom beim bloßen Animationsende zu verwerfen. Bildschirmrand-Buttons wechseln deterministisch mit Wrap zwischen den Katalogeinträgen mit GLB und den Modellen ohne Katalogeintrag. Maus-/Touch-Drag und WASD/Pfeiltasten steuern den Orbit; Pinch, +/- Buttons und Tastatur +/- skalieren den Abstand. Yaw und Pitch bleiben beim Modellwechsel erhalten, der Abstand wird aus den Modellmaßen abgeleitet. Schiffe tragen ihre Türme an den Sockeln, Waffenmodelle bleiben separate Hierarchien mit Mount- und Muzzle-Frames. Waffen und Geschosse sind nach Art und Familie gruppiert; `<<`/`>>` und `Bild auf`/`Bild ab` springen zwischen den Gruppen. `Concept` ist sichtbar von `Implemented` unterschieden und erzeugt keine Simulationsregeln oder Modulfreigaben. Für die Standardschrift werden ausschließlich die angezeigten Viewer-Texte zu ASCII transliteriert; Katalog-IDs und Dokumentnamen bleiben kanonisch. Der Polier (`ship.concept.39.polier`, Modell 29) baut auf Knopf oder **B** eine `DockKind::Guard`-Wachstation mit seinen fünf echten Bauklappen. Diese Bauanimation läuft nach erfolgreichem Laden 20 Sekunden; Lade- und Settling-Phase kommen hinzu und haben einen eigenen 30-Sekunden-Timeout. Die Viewer-Demo erzeugt weder Materialverbrauch noch `Construction`- oder Persistenzzustand; fehlende oder leere Produkt-Meshes werden gemeldet und aufgeräumt.

## Logging und Export

`logging.rs` ergänzt Bevys `LogPlugin` um eine eigene Capture-Schicht. Sie speichert strukturierte Ereignisse mit Unix-Zeitstempel, Level, Target, Span, Feldern und Quellort in einem Ringpuffer aus maximal 50.000 Einträgen und 16 MiB. Navpoint-Ziele verwenden `TRACE`. Externe Ziele verwenden standardmäßig `INFO` sowie die spezifischen Ausnahmen aus Bevys `DEFAULT_FILTER`, weil ungefilterte wgpu-/Naga- und Android-Traces sonst binnen weniger Sekunden den Puffer füllen und die Anwendung ausbremsen. Die Konsole ist separat auf `INFO` begrenzt. Ein Panic-Hook ergänzt Panikmeldung und Quellort vor dem bisherigen Hook.

Eingabeänderungen, Docking, Settings- und Export-Ereignisse werden ereignisgesteuert protokolliert. Spieler- und NPC-Snapshots schreibt die Game-Crate höchstens einmal pro Sekunde in `Update`, nicht in `FixedUpdate`; dadurch bleibt die Simulations-Crate unabhängig vom Logging und ein Catch-up-Lauf kann keine Logging-Spirale auslösen. `FrameTimeDiagnosticsPlugin` liefert die FPS-Diagnose. `log_fps` schreibt aktuelle FPS, geglättete FPS und Framezeit unter `navpoint::performance` ebenfalls höchstens einmal pro Sekunde, unabhängig davon, ob die FPS-Einblendung aktiviert ist.

`settings.rs` öffnet ein modales Fenster über `MENU` in einer oberen Leiste. Bis 100 % Control-Skalierung stehen MENU und FPS links/rechts; bei größeren Controls rückt die Leiste in die freie obere Mitte, damit keine Überlappung entsteht. Während das Fenster geöffnet ist, werden Flug-Eingaben neutralisiert und `Esc` schließt es. Der Slider **UI GROESSE** skaliert zwischen 0,75 und 1,25 die Node-Maße, Schriften und Abstände der Flight-Controls in `controls.rs` sowie des M2-HUD und seiner Aktionsbuttons. Bevys globales `UiScale` bleibt bewusst bei 1,0, weil die globale Skalierung in Bevy 0.20.1 keine konsistenten Pointer-Hit-Tests gewährleistet; das Einstellungsfenster bleibt daher unskaliert und bedienbar. Das Schubantriebs-Panel behält eine feste Breite; der absolute Spur-Inset entspricht der Daumenhöhe, damit sichtbare Daumenposition und Bevy-Drag-Strecke übereinstimmen. **FPS: AUS/AN** blendet oben rechts die geglätteten FPS ein oder aus. `settings_store.rs` speichert nur diese beiden Benutzerwerte validiert und atomar in `settings.cfg`, 0,5 Sekunden nach der letzten Änderung sowie beim regulären Beenden; Menü- und Exportstatus bleiben flüchtig. Unter Android liegt die Datei im internen App-Datenverzeichnis, auf Desktop in den in der README genannten Konfigurationspfaden. `NAVPOINT_SETTINGS_PATH` überschreibt sie. **LOG EXPORTIEREN** schreibt einen Snapshot mit Informationen zu Version, Plattform, Zählern und verworfenen Einträgen in eine neue `.log`-Datei. Unter Android wird dafür das app-eigene externe Datenverzeichnis über `bevy::android::ANDROID_APP` verwendet; `NAVPOINT_LOG_DIR` überschreibt das Ziel. Die Reglergeometrie, die persistente Wiederherstellung und die Bedienbarkeit bei 125 % wurden mit Version 13 auf dem Galaxy A15 laufzeit-verifiziert; die Messwerte stehen im [Testsektor](testsektor.md).

## M2-Erweiterung

Die Simulations-Crate ist seit M2 in fachliche Module getrennt: `definitions.rs` enthält unveränderliche Klassen-, Modul-, Hardpoint-, Waffen- und Frachtdefinitionen; `modules.rs` und `state.rs` verwalten Instanzen, Stowed Modules, Hull und abgeleitete Masse/Kapazitäten; `energy.rs` und `flight.rs` implementieren die priorisierte Energie- und Massenwirkung; `cargo.rs` und `commands.rs` behandeln atomare Transfers und FIFO-Kommandos; `hardpoints.rs` und `turrets.rs` enthalten die gemeinsame 3D-/Feuerlogik; `station_modules.rs` enthält Handelsdaten, Reparatur, Produktion und Verteidigung. Die Abhängigkeiten bleiben auf `bevy_ecs` und `bevy_math` beschränkt.

`SectorRegistry` hält die dynamischen Schiffs-, Stations- und NPC-Zugehörigkeiten zusammen, während `TestSector` für die bestehenden M1-Tests und die manuelle Zielreihenfolge erhalten bleibt. Die Legacy-`ControlInput`-Ressource wirkt ausschließlich auf `sector.player`; dynamische Schiffe verwenden ihre eigene `ShipControlInput`-Komponente für Flug, Energie, Docking und Reset. `spawn_test_sector` erzeugt einen leeren, inerten Regressionsektor. `spawn_game_sector` liefert die Simulationsbasis zunächst mit dem Scout; die App ersetzt die Runtime des Spielerschiffs in `screens::initialize_sector` anschließend durch den **Holk** und richtet dort die aktuellen Stations-, Fracht- und Wirtschaftsdaten ein.

Die feste Schrittfolge ist: Docking und Pre-Station-Kommandos einschließlich explizit markierter `CargoTransferBeforeStation` → abgeleitete Masse/Kapazitäten → Cooldowns → Ziel-/Energieanforderungen und priorisierte Allokation → Flug → Zielprüfung, arc-begrenzte Rotation von Schiffs- und Stationstürmen (`station_turrets.rs`, mit eigener Zielwahl und Ladung) und stabile Salve → Stationsmodule → Standard-`CargoTransfer` nach Stationsmodulen und erneute Massenberechnung → NPC-Aktivität/-Bewegung → Reset der Eingaben pro Schiff. Waffenladung wird genau einmal über die priorisierte Energiezuweisung bezahlt. CommandResults und CombatEvents besitzen explizite Drain-APIs; die Game-Crate leert beide Streams in `Update`, ohne Einträge still zu verwerfen.

`game/src/hardpoint_view.rs` erzeugt Marker und Modul-Meshes aus denselben Definitionen und synchronisiert drehende Pivots ausschließlich aus `aim_direction`. `game/src/actions.rs` wandelt ausdrückliche Touch-/Tastaturaktionen in Simulationskommandos um; `game/src/hud.rs` zeigt den Simulationszustand mit 8 Hz. Arc-Gizmos haben ein festes Linienbudget. Die vorhandenen M1-Controls, persistenten Settings und der Log-Export bleiben bestehen; neues UI wird lokal skaliert, Bevys globales `UiScale` bleibt 1,0.

## Mehrere eigene Schiffe

Gesteuert wird immer genau ein Schiff: `TestSector.player`, als einziges mit `PlayerShip`. Weitere eigene Schiffe tragen `Moored { sector }` und stehen wie das gesteuerte in `SectorRegistry.ships` (`moorings.rs`). In fremden Sektoren sind sie samt Kindern `Disabled` und damit für alle Abfragen unsichtbar; `load_sector` und das Laden rufen dafür `sync_moorings`. Container an einem verlassenen Schiff behalten dessen Sektor. Schiffe wechselt die Simulation mit den Befehlen `TakeOverShip` und `BoardShip` und meldet `SimulationEvent::ShipChanged`; die App hebt darauf Zielwahl und Steuerstellungen auf. Die Taste `E` nimmt ein eigenes Schiff in Kopplungsreichweite vor jedem Dock ([station-design.md](station-design.md) §11.9).

## Determinismus und Grenzen

Zufall ist kontrolliert und testbar: Trefferwürfe verwenden SplitMix64, `NpcRandomNav` einen eigenen deterministischen Navigationszufall. Gleicher Anfangszustand und gleiche Eingabesequenz liefern in den Tests denselben Folgezustand. Das ist keine Zusage für bitidentische Float-Ergebnisse über verschiedene Ziele, Compiler oder Bevy-Versionen hinweg. Save/Load ist über `navpoint-persistence` und `game/src/save_load.rs` integriert; die ursprünglichen M2-RNG-Metadaten und die späteren Trefferzufallstabellen sind in [SQLite-Persistenzfoundation](persistence.md) getrennt beschrieben. Netzwerk, prozedurale Universumgenerierung und ein vollständiges Aktiv-/Offscreen-Budget sind weiterhin nicht implementiert.

Weitere Mechaniken sollen diese Grenze beibehalten: Regelzustand und Formeln in `simulation`, Darstellung und physische Eingabegeräte in `game`. Die zukünftigen MVP-Schritte sind in [mvp.MD](../mvp.MD) definiert.
