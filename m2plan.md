# M2-Plan – Modulare Schiffe und Stationen

**Historischer M2-Abnahmestand:** M2.1–M2.6 waren mit 160 Workspace-Tests, Desktop-Laufzeittests und einem geprüften APK-Build verifiziert; M2.7 blieb für die Nutzerabnahme offen. Diese Zahlen und APK-Aussagen sind an diesen M2-Stand gebunden, nicht an das aktuelle Workspace. Der aktuelle Stand steht in `STATUS.md` und `README.md`; die damaligen M2-Werte und Grenzen sind in [docs/m2.md](docs/m2.md) dokumentiert.

**Grundlage:** `mvp.MD`, `docs/roadmap.md`, die Komponentenantalyse und die aktuellen Simulations- und Rendering-Grenzen.

## 1. Verbindliche Entscheidungen

| Thema | Festlegung für M2 |
| --- | --- |
| Reichweite und Firing Arc | Vollständig in 3D einschließlich Y; keine 2D-X/Z-Abkürzung |
| Energie für den Antrieb | **Ab dem ersten energieführenden Slice sofort aktiv**, nicht auf einen späteren Meilenstein verschoben |
| Massenwirkung | **Direkt aktiv:** Schiffsmasse, installierte Module und Fracht verändern Flugwerte sofort |
| Modulwechsel | Nur angedockt; im Flug bleiben Bestückung und Module unverändert |
| Externe Hardpoints | Auf dem Schiff sichtbar, jeweils mit eigener Reichweite und eigenem Firing Arc |
| Fest verbaute Waffen | Keine Rotation; sie feuern ausschließlich nach vorne innerhalb ihres eigenen Vorwärts-Arcs |
| Drehbare Turrets | Endliche, sichtbare Rotation zum Ziel; Feuer erst nach ausreichender Ausrichtung |
| Schadenzufall | Zunächst deterministische feste Schadenwerte |
| Definitionsdaten | Zunächst statische Rust-Tabellen; externe Dateiformate erst bei bestehender Content-Pipeline |
| Zielverfolgung | Zunächst aktuelle Zielposition; ballistischer Vorhalt ist nicht Bestandteil des ersten Turret-Slice |

## 2. Umfang von M2

| Bereich | Umfassender M2-Umfang |
| --- | --- |
| Schiffsklassen | Unveränderliche Definitionen für Hull, Trockenmasse, Referenzmasse, Flugwerte, Energie, Frachtkapazität und Hardpoints |
| Module | Getrennte Definition und Instanz mit Masse, Hull, Energiebedarf/-erzeugung, Aktivierung und Zustand |
| Hardpoints | Sichtbare lokale Position/Ausrichtung, kompatible Modultypen und -größen, Belegung, eigener Arc und eigener Waffentyp |
| Turrets | Zielzuweisung, 3D-Reichweite, individueller Firing Arc, endliche Rotation, Charge, Cooldown, Munition und Feuerbereitschaft |
| Energie | Generator, Capacitor/Speicher, Verbraucher, Prioritäten und sofortige Kopplung an Antrieb, Bremse und Steuerung |
| Frachtraum | Frachtklassen, Mengen, Volumen/Masse, Kapazität, Beladung und atomare Transfers mit direkter Massenwirkung |
| Stationsmodule | Handelsschnittstelle, Reparatur, Produktion und Verteidigung mit eigenem Zustand und Energiebedarf |

### Nicht Bestandteil von M2

- Dynamische Preise, Passagieraufträge und Fraktionswirtschaft → M3
- Flottenformationen, komplexe KI und Gefechtsführung → M4
- Strategiekarte, Forschung und Diplomatie → M5
- Savegames und persistentes Universum → M6
- Vollständige Hangar-Bays, Docking-Permissions und komplexe `DockUI`
- Shield, Cloak, Hyperdrive, Mining, Tractor und das vollständige Original-Komponenteninventar
- Vollständige Projektile, Explosionen und visuelle Gefechtseffekte
- Ballistischer Vorhalt und zufallsbasierte Schadenwerte im ersten Turret-Slice

## 3. Datenmodell und Architektur

### 3.1 Definitionen und Instanzen

Unveränderliche Definitionen beschreiben Klassen und Module. Veränderliche Zustände gehören ausschließlich zur jeweiligen Instanz:

```text
ShipClassDefinition
├── hull_max
├── mass_dry
├── reference_mass
├── cargo_capacity
├── energy_capacity
├── acceleration
├── max_speed
├── brake_deceleration
├── brake_input_deceleration
├── turn_speed
├── pitch_speed
├── max_pitch
├── engine_definition
└── hardpoint_definitions[]

ModuleDefinition
├── module_type
├── mass
├── hull_max
├── energy_demand
├── energy_production
├── activation_rules
└── compatible_hardpoint_types[]

HardpointDefinition
├── hardpoint_type
├── local_position
├── local_direction
├── accepted_module_types
├── accepted_sizes
├── min_range
├── max_range
├── yaw_half_angle
├── pitch_half_angle
└── rotation_speed
```

`Entity`-Referenzen und veränderliche Werte wie Hull, Energie, Fracht, Belegung, Ziel und Ausrichtung gehören nicht in die Definitionen.

### 3.2 Crate-Grenzen

- `crates/simulation`: Definitionen, Instanzzustand und Regeln; weiterhin nur `bevy_ecs` und `bevy_math`.
- `crates/game`: Meshes, sichtbare Hardpoints und Arcs, Turret-Rotation, Gizmos, HUD, Touch-Eingaben und Logging.
- Fester Simulationsschritt weiterhin **60 Hz**.
- Keine Renderer-, Fenster- oder physische Eingabeabhängigkeit in der Simulation.

Vorgeschlagene Struktur:

```text
crates/simulation/src/
├── lib.rs              # Schrittfolge und öffentliche Re-Exports
├── definitions.rs      # unveränderliche Klassen- und Moduldaten
├── energy.rs           # Generator, Capacitor und Verbraucher
├── flight.rs           # Massen- und energieabhängige Flugwerte
├── cargo.rs            # Frachtkapazität und Transfers
├── hardpoints.rs       # Belegung, Arcs und Kompatibilität
├── turrets.rs          # Ziele, Rotation, Charge und Feuerbereitschaft
└── station_modules.rs  # Reparatur, Produktion, Handel und Verteidigung
```

## 4. Direkte Massenwirkung

Die Referenzmasse ist die Masse der Standardbestückung mit leerem Frachtraum. Dadurch besitzt die bisherige M1-Konfiguration den Massenfaktor 1 und behält ihre Flugwerte.

```text
total_mass = mass_dry
           + sum(installed_module.mass)
           + cargo_mass

mass_factor = reference_mass / total_mass
```

`total_mass` muss positiv sein. Der Faktor wird nach jedem Mount, Unmount und Frachttransfer neu berechnet, spätestens vor dem Undocken.

Für den ersten deterministischen Flugmodell-Slice skalieren alle genannten Werte linear:

```text
effective_acceleration            = class_acceleration            * mass_factor
effective_max_speed               = class_max_speed               * mass_factor
effective_brake_deceleration      = class_brake_deceleration      * mass_factor
effective_brake_input_deceleration = class_brake_input_deceleration * mass_factor
effective_turn_speed              = class_turn_speed              * mass_factor
effective_pitch_speed             = class_pitch_speed             * mass_factor
```

Damit gilt unmittelbar:

- Mehr Modul- oder Frachtmasse reduziert Beschleunigung, Höchstgeschwindigkeit, Bremsung und Agilität.
- Weniger Masse erhöht diese Werte entsprechend.
- Die Standardbestückung mit leerem Frachtraum ergibt `mass_factor=1` und damit genau die bisherigen M1-Werte.
- Eine andere Skalierung oder Gewichtung ist erst ein späterer, separat zu messender Balancing-Schritt.

## 5. Sofortige Energiekopplung des Antriebs

Die Energiekopplung ist ab dem ersten energieführenden Slice verbindlich. Sie wird nicht auf M3 oder einen späteren Optimierungs-Slice verschoben.

### 5.1 Bedarf

```text
propulsion_demand = engine_idle_demand
                  + abs(throttle) * engine_thrust_demand
                  + (abs(turn) + abs(pitch_input)) * engine_maneuver_demand
```

Antrieb, Bremsung und Steuerung verbrauchen damit sofort Energie. Auch die automatische Bremsung bei neutralem Schub ist ein energieverbrauchender Vorgang.

### 5.2 Verteilung bei Unterversorgung

Die Priorität ist fest festgelegt:

1. Antrieb, Bremsung und Steuerung
2. Schiffsturrets und Stationsverteidigung
3. Reparatur und Produktion
4. Übrige Module

Innerhalb derselben Priorität entscheidet eine dokumentierte, stabile Definitionsreihenfolge. Für jeden Verbraucher wird ein Versorgungsgrad zwischen 0 und 1 berechnet:

```text
supply_ratio = clamp(allocated_energy / requested_energy, 0.0, 1.0)
```

Schub, Lenkung und Bremswirkung werden mit diesem Grad skaliert. Bei `supply_ratio=0` gibt es keine energiebetriebene Beschleunigung, Lenkung oder Bremsung; das Schiff driftet mit seiner vorhandenen Geschwindigkeit weiter. Sektorgrenzen bleiben trotzdem aktiv.

Die Standardbestückung muss so ausgelegt und getestet werden, dass der dokumentierte A15-Baseline-Kurs ohne unbeabsichtigte Energieabschaltung gefahren werden kann. Energieerschöpfung wird in eigenen Tests provoziert.

## 6. Hardpoints und Waffen

### 6.1 Hardpoint-Typen

| Typ | Sichtbarkeit und Bewegung | Feuerregel |
| --- | --- | --- |
| `External` | Sichtbarer Hardpoint und sichtbares Modul-Mesh; jeder Punkt besitzt einen eigenen Arc und eigene Reichweite | Je nach montiertem Modul als feste Waffe oder drehbare Turret |
| `FixedForward` | Fest verbaut, keine rotierende Bauteilbewegung | Ausschließlich entlang der Schiffsvorwärtsrichtung innerhalb des eigenen Vorwärts-Arcs |
| `RotatingTurret` | Sichtbare Basis sowie Yaw-/Pitch-Bewegung mit endlicher Rotationsgeschwindigkeit | Zielverfolgung und Feuer erst nach ausreichender Ausrichtung |

Leere externe Hardpoints werden als kleine Marker dargestellt. Montierte Module erscheinen zusätzlich als Mesh. Hardpoint und zugehöriger Firing Arc werden als Gizmo sichtbar gemacht. Die Darstellung wird aus demselben Simulationszustand gespeist und besitzt keine eigene abweichende Ziel- oder Feuerlogik.

### 6.2 Arc und Reichweite

Jeder Hardpoint besitzt einen eigenen Arc in seinem lokalen Koordinatensystem:

```text
FiringArc
├── yaw_half_angle
├── pitch_half_angle
├── min_range
└── max_range
```

- Die Distanz ist der volle euklidische 3D-Abstand einschließlich Y.
- Zielrichtung wird in das lokale Hardpoint-System transformiert.
- Yaw und Pitch werden gegen die jeweiligen halben Winkel geprüft.
- Die Grenzen sind einschließlich: `min_range <= distance <= max_range` und entsprechenden Winkelgrenzen.
- Zwei Hardpoints am selben Schiff dürfen unterschiedliche Arcs und Reichweiten besitzen; eine schiffweite Arc-Prüfung ersetzt die Einzelprüfung nicht.

### 6.3 Fest verbaute Vorwärtswaffen

- `rotation_speed=0`; es gibt keinen Yaw- oder Pitch-Zielzustand.
- Die Feuerrichtung ist immer die aktuelle Schiffsvorwärtsrichtung.
- Das Ziel muss innerhalb des eigenen Vorwärts-Arcs und der eigenen Reichweite liegen.
- Außerhalb dieses Arcs wird nicht gefeuert; die Waffe dreht sich nicht zum Ziel.
- Muzzle-Position und sichtbare Waffe bleiben fest mit dem Schiff verbunden.

### 6.4 Drehbare Turrets

Jede drehbare Turret besitzt einen eigenen Ausrichtungszustand und eine endliche Rotationsgeschwindigkeit. Das Ziel wird nicht durch sofortiges Einrasten getroffen.

Pro festem Simulationsschritt:

```text
desired_direction = normalize(target_position - muzzle_position)
local_desired = world_to_hardpoint_local(desired_direction)
clamped_desired = clamp_to_own_firing_arc(local_desired)

aim_direction = rotate_towards(
    aim_direction,
    clamped_desired,
    rotation_speed * fixed_delta_seconds
)

aim_error = angle_between(aim_direction, desired_direction)
```

- Die Rotation verwendet den kürzesten deterministischen Winkelweg.
- Liegt das Ziel außerhalb des Arcs, bewegt sich die Turret höchstens bis zur nächsten zulässigen Arc-Grenze und feuert nicht.
- Gefeuert wird erst, wenn `aim_error <= aim_tolerance` und zusätzlich Reichweite, Arc, Energie, Aktivierung, Munition, Charge, Cooldown und Undock-Bedingungen erfüllt sind.
- `game` synchronisiert die sichtbaren Yaw-/Pitch-Bauteile exakt mit `aim_direction`. Die Turret bewegt sich dadurch sichtbar und Star-Wars-artig zum Ziel, statt nur eine abstrakte Feuerberechtigung zu ändern.
- Vorerst wird die aktuelle Zielposition anvisiert. Ein ballistischer Vorhalt für bewegte Ziele ist ein separater späterer Slice.

## 7. Fracht und Stationsmodule

### Frachtraum

- Beladung darf weder negativ noch über der Kapazität liegen.
- Transfers sind atomar: Bei ungenügend Platz oder Bestand findet kein teilweiser Transfer statt.
- Be- und Entladung sind nur angedockt und mit entsprechender Berechtigung möglich.
- Jede anerkannte Massenänderung wird sofort in `total_mass` und damit in den Flugwerten wirksam.
- Reservierte Fracht und Preise bleiben M3 vorbehalten.

### Stationsmodule

| Modul | M2-Verantwortung |
| --- | --- |
| Handel | Bestände und Angebote als Datenstruktur/Schnittstelle; Preisbildung und Transaktionen bleiben M3 |
| Reparatur | Hull und Module nur angedockt, energieabhängig und höchstens bis zum Maximum reparieren |
| Produktion | Rezepte mit Eingaben, Ausgaben, Dauer, Fortschritt und Energiebedarf; keine Duplikate an Tick-Grenzen |
| Verteidigung | Stations-Turret mit denselben 3D-, Arc-, Rotations-, Charge- und Munitionsregeln wie Schiffsturrets |

## 8. Deterministische Schrittfolge

```text
Kommandos und Docking
→ Masse und Modulbestückung neu berechnen
→ Modulaktivierung
→ Energieerzeugung, Bedarf und priorisierte Verteilung
→ Flugbewegung mit Massen- und Energiefaktoren
→ Zielauswahl
→ Turret-Rotation und Feuerprüfung
→ Stationsmodule
→ Frachttransfers und erneute Massenberechnung
→ NPC-Aktivität und -Bewegung
→ Ereignisse
→ Einmalige Eingaben zurücksetzen
```

Alle Systeme laufen mit festem `fixed_delta_seconds=1/60`. Gleicher Anfangszustand und gleiche Eingabesequenz müssen denselben Endzustand erzeugen.

## 9. Umsetzung in kleinen Lieferungen

| Slice | Inhalt | Nachweis |
| --- | --- | --- |
| **M2.1** | Schiffsklassen, Referenzmassen, Energie- und Hardpoint-Definitionen | Bestehende M1-Tests unverändert; Definitions- und Standardklassentests |
| **M2.2** | Energie und direkte Massenwirkung einschließlich Antrieb | Massenformeln, sofortiger Energieverbrauch, Unterversorgung und Drifttests |
| **M2.3** | Modulinstanzen, Fracht und sichtbare externe Hardpoints | Mount/Unmount, Kapazitäten, Marker, Meshes und individuelle Arcs |
| **M2.4** | Feste Vorwärtswaffen und drehbare Turrets | Vorwärts-Arc, endliche Rotation, Zielausrichtung und Feuerbedingungen |
| **M2.5** | Stationsmodule | Reparatur-, Rezept-, Bestands- und Verteidigungstests |
| **M2.6** | Vollständige Modell- und HUD-Synchronisation | Sichtbare Hardpoints, Arcs und Turret-Bewegung gegen Simulationszustand |
| **M2.7** | A15-Regression und Performance-Vergleich | Gleiches Kursprotokoll wie in `docs/performance.md` |

M2.1–M2.6 wurden für die gemeinsame Abnahme auf einem fokussierten Branch gebündelt und werden gemeinsam über einen Pull Request geliefert. M2.7 bleibt ein separater Geräte-Nachweis; die historische M1-Baseline wird nicht als M2-Laufzeitnachweis umgedeutet.

## 10. Abnahmekriterien

M2 ist erst fertig, wenn alle folgenden Punkte nachgewiesen sind:

- Alle bisherigen 30 Tests sowie die neuen M2-Tests bestehen.
- Die Standardbestückung mit leerem Frachtraum besitzt `mass_factor=1` und reproduziert das bisherige M1-Flugverhalten.
- Zusätzliche Modul- und Frachtmasse verändert die Flugwerte sofort nach den dokumentierten Formeln.
- Der Antrieb verbraucht ab dem ersten energieführenden Slice sofort Energie; es gibt keine verzögerte Kopplung.
- Energie und Fracht bleiben kapazitäts- und vorzeichensicher; Unterversorgung folgt der festen Priorität.
- Mount/Unmount ist nur angedockt möglich; im Flug bleibt die Bestückung unverändert.
- Externe Hardpoints, Modul-Meshes und ihre individuellen Arcs sind sichtbar und unabhängig prüfbar.
- Fest verbaute Waffen rotieren nicht und feuern ausschließlich nach vorne innerhalb ihres Arcs.
- Drehbare Turrets rotieren mit endlicher Geschwindigkeit, überschreiten ihren Arc nicht und feuern erst innerhalb der Ausrichtungstoleranz.
- Sichtbare Turret-Bauteile folgen exakt dem simulierten Ausrichtungszustand.
- 3D-Reichweite und Arc berücksichtigen Y; Grenzfälle sind getestet.
- Reparatur, Produktion und Frachttransfers erzeugen oder verlieren keine Ressourcen.
- Wiederholte Ticks mit gleicher Eingabesequenz liefern denselben Zustand.
- Die Simulations-Crate behält ihre Dependency-Grenze; Rendering und physische Eingaben bleiben in `game`.
- Der A15-Lauf ist ohne Crash und mit dokumentiertem Performance-Vergleich abgeschlossen.

## 11. Numerisches Balancing in M2.1

Die Grundregeln sind mit diesem Plan festgelegt. In M2.1 werden noch die konkreten Zahlenwerte in den Definitionen festgehalten und durch Tests abgesichert:

- Klassen- und Referenzmassen
- Generator-, Capacitor- und Verbrauchswerte
- Standardbestückung für den unveränderten M1-Baseline-Kurs
- Hardpoint-Positionen, Reichweiten und Arc-Winkel
- Turret-Rotationsgeschwindigkeiten und Ausrichtungstoleranzen
- Charge-, Cooldown-, Munitions- und Schadenwerte

Diese Werte sind Balancing-Parameter, keine nachträglich änderbaren Architekturregeln.

## 12. Bauen und Prüfen

Für jeden Slice:

```bash
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run --release -p navpoint --locked
```

Vor Android-Änderungen zusätzlich:

```bash
bash -n scripts/build-apk.sh
cargo ndk -t arm64-v8a -P 31 check -p navpoint --locked
```

APK-Beispiel für den ersten Slice:

```bash
NAVPOINT_BUILD_VERSION=0.1.0-m2-01 \
GITHUB_RUN_NUMBER=14 \
./scripts/build-apk.sh
```

Die Android-Umgebung wird wie in `docs/android-apk.md` gesetzt. Da das Skript zunächst einen neuen Debug-Schlüssel erzeugt, muss das APK für ein Update mit dem vorhandenen Schlüssel neu signiert und anschließend mit `adb install -r` installiert werden. Nicht deinstallieren, damit Einstellungen und Logs erhalten bleiben.
