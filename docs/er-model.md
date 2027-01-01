# ER-Modell und Persistenzarchitektur für Navpoint

- **Status:** Architektur- und Konzeptdokument für das erweiterbare Zielmodell. Die I-Bewertungen beziehen sich auf den unten genannten Snapshot; ausdrücklich markierte spätere Nachträge und der jeweils nachgewiesene Implementierungsumfang stehen in [SQLite-Persistenzfoundation](persistence.md). Nicht nachgewiesene Tabellen und Funktionen behalten ihren Konzeptstatus.
- **Codebasis für die mit `I` markierten Werte:** `origin/main` `7ea99d5f29ff74a1e15bd24b5aa773d8729b7d13`.
- **Zugehörige Dokumente:** [Architektur und Simulationsgrenze](architecture.md), [MVP und Meilensteine](../mvp.MD), [Schiffskonzepte](ship-concepts.md), [universelle Module, Waffen und Loadouts](universal-loadouts.md), [Handels- und Produktionskonzept](trade-concept.md), [Stationskatalog](station-catalog.md) und [Jumpgates](jumpgates.md).
- **Rust- und Server-Empfehlung:** [Rust-, Server- und Multiplayer-Empfehlung](rust-server-recommendation.md).

Die mit `I` markierten Werte sind an den oben genannten Code-Snapshot `7ea99d5` gebunden und nicht pauschal auf den aktuellen Arbeitsbaum übertragbar. Dasselbe gilt für alle nicht ausdrücklich als später markierten Formulierungen mit „aktuell“ oder „derzeit“ in diesem Dokument. Navpoint-Daten sind statische Rust-Definitionen und veränderliche Bevy-ECS-Komponenten. Der jeweils nachgewiesene Persistenzumfang einschließlich späterer Zusatztabellen steht in [SQLite-Persistenzfoundation](persistence.md). Game-Server und Multiplayer bleiben nicht implementiert; kontrollierter Simulationszufall für Treffer und `NpcRandomNav` existiert inzwischen und ist in [Architektur](architecture.md) beschrieben. Eine Tabelle in diesem Dokument ist deshalb ohne ausdrücklichen Implementierungsnachweis kein Nachweis für eine implementierte Funktion.

## 1. Statusbegriffe und verbindliche Grenzen

| Kürzel | Bedeutung |
|---|---|
| **I** | Im referenzierten Snapshot `7ea99d5` als Definition, Komponente, Ressource oder Regel vorhanden; spätere Änderungen nur durch einen ausdrücklichen Nachtrag. Eine relationale Tabelle oder ein Save existiert dadurch nicht automatisch. |
| **I-abgeleitet** | Aus Werten des referenzierten Snapshots nach einer dort vorhandenen Formel ableitbar. |
| **P-M3 bis P-M6** | In der Roadmap geplant, aber nicht implementiert. Konkrete Tabellen und Felder sind Modellvorschläge, sofern nicht anders markiert. |
| **P-Ziel** | Ursprüngliches PostgreSQL-/Server-Zielbild. Die aktuelle Default-Entscheidung ist SQLite; PostgreSQL ist nur ein optionales, default-ausgeschaltetes Adapterfeature. Server und Multiplayer bleiben nicht implementiert. |
| **K** | Nur Konzept oder Designdokument. Niemals als vorhandenes Feature darstellen. |
| **offen/B** | Balancing oder konkrete Regel noch nicht festgelegt; immer zusammen mit `I`, `P` oder `K` lesen. |

Folgende Grenzen bleiben verbindlich:

1. `crates/simulation` enthält Spielzustand und Regeln mit Bevy ECS, aber ohne Fenster, Renderer, Eingabe-Backend, SQL oder Netzwerkprotokoll.
2. `navpoint_simulation::step(world)` bleibt die gemeinsame Simulationsgrenze für App und Tests. Der feste Schritt beträgt **60 Hz**; `Time<Fixed>` und `SimulationConfig::fixed_delta_seconds` müssen zusammenpassen.
3. Die aktive Sektorlogik verwendet `Vec3`; **Y ist die Höhe**. Docking, Reichweiten und Gate-Annäherung prüfen den vollen 3D-Abstand.
4. Während des Spiels ist der ECS-Zustand autoritativ. SQLite ist die lokale Standard-Persistenz und PostgreSQL ein optionales Adapterfeature; beide sind versionierte Content-, Save- und Checkpoint-Schichten, keine Datenbanken für jeden Simulationsschritt.
5. Zufall, Zeiten und Eingaben müssen für Tests kontrollierbar bleiben. Gleicher Anfangszustand plus gleiche Eingabesequenz soll denselben Folgezustand erzeugen. Plattformübergreifende Bit-Identität wird nicht ohne gesonderte Prüfung zugesagt.
6. Neue Mechaniken werden zuerst in der Simulation mit Headless-Tests umgesetzt und danach dargestellt.
7. Settings und Log-Exporte sind Installations-/Diagnosedaten und kein Teil des Spielwelt-ER-Modells.

## 2. Physische Datenbankgrenzen

```text
AKTUELL LOKAL – SQLite-Dateien                  [implementierter M2-Slice]
├── navpoint_content.sqlite
│   ├── genau ein aktives, versioniertes M2-Content-Paket
│   └── content_id + content_version + content_hash
├── navpoint_save_<slot>.sqlite
│   ├── Runtime und gepinntes Content-Manifest
│   └── Referenzmodus, kein Content-Snapshot
└── navpoint_game.sqlite
    └── nur lokale Infrastrukturmetadaten

ZIELBILD LOKAL – eigene PostgreSQL-Instanz                 [P-Ziel]
├── navpoint_content
│   ├── read-only Standarddefinitionen und Seed-Pakete
│   ├── content_id + content_version + content_hash
│   └── Konzept-Seeds nur als ausdrücklich inaktive/versionierte Pakete
│
└── navpoint_save_<slot>                  – eine Datenbank je lokalem Save-Slot
    ├── Runtime, Orders, Cargo, Module, Policies, Ledger, Command Queue
    ├── save_meta: schema_version + content_version + content_hash
    └── optional: unveränderlicher Content-Snapshot für portable Saves

SPÄTER – eigene PostgreSQL-Instanz auf dem Game-Server   [P-Ziel]
├── navpoint_game
│   ├── serverglobale Weltregistrierung
│   ├── freigegebene Seed-Paket-Manifeste
│   └── Schema-/Content-Kompatibilitätsinformationen
│
└── navpoint_world_<id>                   – eine Datenbank je Spielwelt
    ├── Runtime mit stabiler world_id
    ├── logische shard_id
    └── gepinnter Content-Verweis oder eigener Content-Snapshot

Client/UI ──X──────────────────────> SQLite/PostgreSQL (keine SQL-Verbindung)
lokale Backend-Schicht ────────────> SQLite (aktuell)
lokale Backend-Schicht ────────────> lokale PostgreSQL-Instanz [P-Ziel]
Game-Server-Backend ───────────────> Server-PostgreSQL [P-Ziel]
```

- Der aktuelle Slice verwendet ausschließlich die drei SQLite-Dateien im Referenzmodus. Das PostgreSQL-Diagramm bleibt Zielbild; der optionale `PostgresAdapter` ist standardmäßig deaktiviert und mit `SqlitePersistence` nicht verbunden.
- `navpoint_content` wird von allen lokalen Save-Slots gemeinsam gelesen. Der normale Runtime-Zugriff ist read-only; Content-Pflege verwendet einen getrennten privilegierten Verwaltungsweg.
- Jeder lokale Slot besitzt eine eigene Runtime-Datenbank. Der Slot-Name ist eine lokale Installationskennung und **nicht** die dauerhafte `world_id`.
- Bereits ein lokaler Save erhält eine stabile `world_id` **[P-Ziel/P-M6]**. Lokal kann `shard_id` einen einzigen Standard-Shard bezeichnen oder `NULL` sein.
- `navpoint_game` enthält keine autoritativen Schiff-, Cargo-, Handels- oder Sektorzustände. Es hält nur serverglobale Infrastrukturmetadaten.
- `shard_id` ist zunächst eine logische Partition innerhalb einer World-Datenbank, nicht automatisch eine weitere PostgreSQL-Datenbank.
- Eine PostgreSQL-Instanz kann mehrere logische Datenbanken hosten. „Eigene PostgreSQL“ bedeutet nicht zwingend ein eigener physischer Server pro Welt.
- Clients erhalten weder lokal noch später SQL-Credentials oder eine direkte PostgreSQL-Verbindung.

### Keine datenbankübergreifenden PostgreSQL-FKs

```text
navpoint_save_07.ships.ship_class_id
        ──X──> navpoint_content.ship_classes.ship_class_id
```

PostgreSQL kann einen FOREIGN-KEY-Constraint nicht über zwei Datenbanken hinweg erzwingen, auch nicht auf derselben Instanz. Deshalb gelten folgende Regeln:

1. Runtime-Zeilen speichern mindestens `(content_id, content_version)`.
2. Das Save-/World-Manifest pinnt `content_package_id` und `content_hash`.
3. Die Backend-Schicht prüft Content-Referenzen beim Anlegen, Laden, Importieren und Aktivieren.
4. Entweder ist der exakt identische Content-Stand verfügbar oder die benötigten Definitionen liegen als versionierter Snapshot vor.
5. Ein Save wird nicht ohne ausdrückliche Migration auf eine neuere Content-Version mit geänderten Massen, Rezepten, Energien oder Kompatibilitäten umgeleitet.
6. Runtime-FKs innerhalb derselben Save-/World-Datenbank werden normal durch PostgreSQL erzwungen.
7. Liegt ein Content-Snapshot in derselben Datenbank wie die Runtime, können Runtime-FKs auch auf diesen lokalen Snapshot zeigen.
8. Verteilte Transaktionen über `navpoint_game` und mehrere World-Datenbanken werden nicht vorausgesetzt.

| Modus | Funktionsweise | Konsequenz |
|---|---|---|
| Referenzmodus | Save-/World-DB speichert Content-ID, Version und Hash; das Backend löst sie gegen `navpoint_content` oder ein freigegebenes Serverpaket auf. | Die exakte Content-Version muss beim Laden und Importieren verfügbar und kompatibel sein. |
| Snapshot-Modus | Die benötigten Definitionen werden unveränderlich mitgespeichert oder logisch exportiert. | Der Save ist selbstbeschreibender und portabler; doppelte Speicherung muss versionskonsistent bleiben. |

## 3. IDs, Referenznotation und Erweiterungsregeln

- Content-IDs wie `ore`, `fixed_pulse`, `standard_engine` und `alloy_from_ore` sind stabile Text-IDs, soweit sie im Code vorhanden sind.
- Persistente Laufzeit-IDs für Schiffe, Stationen, Modulinstanzen, Kommandos, Verträge und Transits sind stabile Text-IDs **[P-M6/P-Ziel]**.
- Bevy-`Entity`, `Station.id: usize`, Hardpoint-Indizes und nur pro Inventar eindeutige `u64`-Werte dürfen nicht als dauerhafte Save-FKs persistiert werden.
- Für die Migration alter Stände ist `legacy_id_mappings` vorgesehen. Die neue ID und die Migrationshistorie bleiben nachvollziehbar.
- Weltgebundene Schlüssel werden bei Bedarf um `T = (world_id, shard_id)` ergänzt. In Diagrammen wird `T` zur Lesbarkeit nicht wiederholt.
- `→` bezeichnet einen FK innerhalb derselben PostgreSQL-Datenbank. `⇢` bezeichnet eine logische, anwendungsseitig geprüfte Referenz über eine Datenbankgrenze.
- `C` bedeutet Content-Datenbank, `S` Save-/World-Datenbank, `G` serverglobale `navpoint_game`-Datenbank und `C/S` Templates in C mit weltbezogenen Instanzen in S.

| Regel | Bedeutung |
|---|---|
| **R1 – additiv** | Neue Tabellen/Spalten additiv; IDs nicht still umdeuten; Umbenennungen über Aliase und Migration. |
| **R2 – Content-versioniert** | Definitionen, Whitelists, Massen, Referenzmassen und Rezepte nur versioniert ändern. |
| **R3 – Runtime-Snapshot** | Veränderlichen Zustand, Zähler, Restwerte und Reihenfolgen vollständig speichern; Ableitungen neu berechnen und prüfen. |
| **R4 – Ledger/idempotent** | Gebuchte Einträge append-only; Korrekturen durch Gegenbuchung; Effekte genau einmal pro Command-/Transit-ID. |
| **R5 – Policy-versioniert** | Richtlinien versionieren; laufende Transaktionen pinnen ihre Versionen; autoritative Einzelexemplare per Constraint sichern. |
| **R6 – Subtyp offen** | Neue Funktionen über 1:1-Subtypen oder Zuordnungen andocken, nicht über geschlossene Enum-Umbauten. |
| **R7 – deterministische Ordnung** | `definition_order`, Installationsreihenfolge, FIFO und Waypoint-Ordnungen persistieren; keine Hash-Iteration als Fachlogik. |
| **R8 – tenancyfähig** | `world_id`/`shard_id` in weltgebundenen Schlüsseln vorsehen, ohne Multiplayer vorwegzunehmen. |

## 4. Logisches ER-Übersichtsdiagramm

```text
C ──ContentRef: content_id + content_version + content_hash──⇢ S
   logische Referenz, anwendungsseitig geprüft; kein Cross-Database-FK

S: SAVE_META 1─* SECTOR 1─* ENTITY
                         ├── 0..1 SHIP 1─* SHIP_MODULE 1──0..1 WEAPON_RUNTIME
                         │       ├── 1 SHIP_STATE
                         │       ├── 1 CONTROL_STATE
                         │       ├── 1 ENERGY_STATE
                         │       ├── * CARGO_HOLD 1─* CARGO_STACK
                         │       └── * PERSISTENT_ORDER
                         ├── 0..1 STATION 1─* STATION_MODULE
                         │       ├── * STATION_INVENTORY
                         │       └── 0..1 PRODUCTION_RUNTIME
                         │             ├── * PRODUCTION_RESERVATION
                         │             └── * PENDING_OUTPUT
                         ├── 0..1 DEPOSIT_INSTANCE
                         └── 0..1 GATE_ENDPOINT

S: FLEET *──* SHIP; FLEET 1─* PERSISTENT_ORDER/FOCUS_FIRE_ORDER
S: SECTOR 1──1 aktuelle SECTOR_HQ_POLICY (versionierte History)
S: GATE_ENDPOINT 2──1 GATE_LINK 1─* GATE_TRANSIT 1─* GATE_TRANSIT_BOOKING
S: COMMAND_QUEUE 1──0..1 TRADE_TRANSACTION/GATE_TRANSIT/PERSISTENT_ORDER

Client/UI ──X──────────────────────────────> PostgreSQL
lokale Backend-Schicht ────────────────────> C und S lokal
Game-Server-Backend ───────────────────────> G und S auf dem Server
```

## 5. Tabellenkatalog

Die Statusangabe bezieht sich auf die fachlichen Daten und Regeln. Eine mit `I-Werte/P-Ziel` markierte Tabelle ist eine vorgeschlagene relationale Abbildung bereits vorhandener Rust-Werte, noch keine vorhandene Tabelle.

### 5.1 Content und Masterdata

| Tabelle [DB] | Zweck und PK | Wichtige Attribute | FKs und Kardinalität | Status | Migration |
|---|---|---|---|---|---|
| `resources` [C] | Stapelbare Güter; PK `resource_id` | Name, `unit_volume`, `unit_mass`, `mass_factor`; später Kategorie, Grundpreis, Legal Class | 1:N Cargo-Stacks, Rezept-Stacks, Angebote, Deposit-Typen | **I:** `ore`/`food`/`alloy`; **K:** weitere Güter | R1/R2/R8; neue Werte offen/B |
| `module_definitions` [C] | Moduldefinitionen; PK `module_definition_id` | Typ, Größe, Masse, Hull, Energie, Capacitor, Cargo, Priorität, `definition_order`, Activation, optionale Waffe | N:0..1 Waffe; 1:N Instanzen, Loadouts, Kompatibilität, Mining | **I:** 18 Definitionen; **K:** Universalkatalog | R2/R7 |
| `weapon_definitions` [C] | Waffendefinitionen; PK `weapon_id` | Charge, Cooldown, Ammo, Schaden, Rotation, Lade-/Schussenergie; später Dauerbedarf und Projektilregeln | 1:N Module/Runtimes; N:M Slots über Kompatibilität | **I:** zwei Pulse; **K:** übrige Familien/Größen | R2/R6 |
| `flight_profiles` [C] | Flugwerte; PK `flight_profile_id` | Acceleration, Max Speed, Bremswerte, Turn, Pitch, Max Pitch | 1:N Schiffsklassen; aktuell in Rust eingebettet | **I-Werte/P-Ziel** | R2 |
| `engine_profiles` [C] | Propulsionsprofile; PK `engine_profile_id` | Idle-, Thrust- und Maneuver-Bedarf | 1:N Schiffsklassen | **I-Werte/P-Ziel**; neue Zuordnungen **K** | R2; Mount ändert nicht still das Klassenprofil |
| `ship_classes` [C] | Klassenbudgets; PK `ship_class_id` | Name, Hull, Trocken-/Referenzmasse, integrierte Cargo/Energie | N:1 Flight/Engine; 1:N Slots, Loadouts, Varianten, Schiffe | **I:** Standard/Scout/Hauler; **K:** zwölf Konzeptklassen | R2/R6 |
| `ship_variants` [C] | Konkrete Schiffsvariante; PK `ship_variant_id` | Rolle, Sonderfunktionen, Loadout-Verweise; numerische Budgets offen/B | N:1 Klasse; 1:N Loadouts und Schiffe | **K:** 30 Varianten | R2/R6 |
| `slots` [C] | Interne Buchten und Hardpoints; PK `slot_id` | Typ, Ordinal, Position/Richtung, Arc, Rotation, Toleranz, Definitionswaffe | N:1 Klasse/Stationsdefinition; 1:N Loadout-Einträge/Belegung | **I-Werte/P-Ziel**; Zielbild **K** | R2/R7; Ordinal nicht als öffentliche ID |
| `slot_compatibility` [C] | Typ-, Größen- und Waffenfreigaben; PK `compatibility_rule_id` | Accepted Types/Sizes/Weapon IDs/Mounts/Ruhelage | N:M Slot ↔ Modul/Waffe | **I-Regeln/P-Ziel**; Erweiterungen **K** | R2; leere Waffenliste aktuell = alle kompatiblen Waffen |
| `default_loadouts` [C] | Standardbestückung; PK `loadout_id` | Klassenreferenz; später Varianten-/Konfigurationsname | N:1 Klasse/Variante; 1:N Einträge | **I:** drei Loadouts; **K:** 30 Varianten | R2/R7 |
| `default_loadout_entries` [C] | Ein Modul je geplantem Slot; PK `loadout_entry_id` | Modul, `ModuleSlot`, `active`, Ordnung | N:1 Loadout/Modul/Slot | **I-Werte/P-Ziel**; Konzept-Loadouts **K** | R7 |
| `recipes` [C] | Produktionsvorschrift; PK `recipe_id` | Dauer und Energie/s; später Stationsrolle, Linie, Version | Optional N:1 Stationsrolle; 1:N Stacks/Runtimes | **I:** `alloy_from_ore`; **K:** Zusatzrezepte | R2/R4 |
| `recipe_stacks` [C] | Input-/Output-Menge; PK `recipe_stack_id` | Richtung, Menge, Ordnung | N:1 Rezept/Ressource | **I:** zwei Alloy-Stacks; **K:** weitere | R2/R7 |
| `deposit_types` [C] | Vorkommnistypen; PK `deposit_type_id` | Quellart, Ressource, Kapazität, Depletion, Respawn, Yield-Profil | N:1 Ressource; 1:N Instanzen/Yields | **K**, Zahlen offen/B | R2/R6 |
| `mining_module_yields` [C] | Extraktionsrate je Typ; PK `mining_yield_id` | Nennrate, Energieskalierung, Deposit-Multiplikator | N:1 Modul **oder** Waffe und Deposit-Typ | **K**, offen/B | R2; genau eine Extraktionsdefinition je Zeile |
| `station_type_definitions` [C] | Zwanzig logische Rollen; PK `station_type_id` | Rollennummer, zivile/militärische Funktion, Passagierdienst, Zuständigkeit | 1:N Rollenzuordnungen und Rollenregeln | **K:** alle 20; aktuell nur generische Station **I** | R5/R6 |
| `faction_definitions` [C/S] | Fraktionsstammdaten; PK `faction_id` | Identität; später Namen, Startwerte, HQ-Bezüge | 1:N Schiffe, Stationen, Verträge, Beziehungen | **P-M3/M5/K** | R1/R5/R6; Templates in C, Weltinstanzen in S |
| `gate_class_definitions` [C] | Gate-Klassen; PK `gate_class_id` | Massen-/Geschwindigkeitslimits, Ladezeit, Energie, Kapazität, Cooldown | 1:N Endpunkte und Link-Kompatibilität | **K**, offen/B | R2/R5 |
| `gate_link_types` [C] | Verbindungstypen; PK `gate_link_type_id` | Basis-Transitzeit und Route Flags | 1:N Links/Kompatibilität | **K**, offen/B | R2/R5 |
| `gate_link_type_compatibility` [C] | Erlaubte Gate-Klassen je Linktyp; PK `(gate_link_type_id, gate_class_id)` | Optionale klassenspezifische Limits | N:M Linktyp ↔ Gate-Klasse | **K** | R2 |
| `formation_definitions` [C] | Wiederverwendbare Formation; PK `formation_id` | Typ und geordnete Offsets | 1:N Flottenzuordnungen in S | **P-M4/K**, Parameter offen/B | R2/R7 |
| `research_definitions` [C] | Forschungsinhalt; PK `research_id` | Kosten, Dauer, Freischaltungen | 1:N Links/Fraktionsforschung | **P-M5/K**, Werte offen/B | R2/R6 |
| `research_links` [C] | Voraussetzungen/Freischaltziele; PK `research_link_id` | Linktyp, Ziel-Forschung oder stabile Content-ID | N:1 Ausgangs-/Zielforschung beziehungsweise Content | **P-M5/K** | R2/R6 |

### 5.2 Runtime, Save, Cargo, Energie, Stationsbetrieb und Handel

| Tabelle [DB] | Zweck und PK | Wichtige Attribute | FKs und Kardinalität | Status | Migration |
|---|---|---|---|---|---|
| `save_meta` [S] | Save-Identität; PK `save_id` | `world_id`, Schema-/Content-/Seed-Version, `content_package_id`, `content_hash`, Tick, Fixed Delta, Spielversion, Prüfsumme | 1:N Sektoren, Migrationen, RNG-Streams | **P-M6/P-Ziel** im Snapshot; **später implementiert:** lokale SQLite-Saves mit F5/F9 | R3/R8; Settings-Version ist kein Save-Schema |
| `schema_migrations` [S] | Save-Migrationen; PK `migration_id` | From/To-Schema und Content, Status, Tick, Transform-Hash, Fehler | N:1 Save; 1:N ID-Mappings | **P-M6/P-Ziel** | R3/R4 |
| `legacy_id_mappings` [S] | Alte ECS-/Index-IDs auf Text-IDs; PK `(save_id, owner_id, legacy_kind, legacy_id)` | Neue stabile ID, Migrationsreferenz | N:1 Migration; Owner für lokal eindeutige IDs | **P-M6** | R1/R3/R7 |
| `rng_streams` [S] | Benannter Zufallsstrom; PK `(world_id, shard_id, rng_stream_id)` | Algorithmusversion, State Words, Counter, Draw Count, Tick | N:1 Save/Welt | Im Snapshot nicht vorhanden; **später als `foundation_only` für Snapshot-Metadaten implementiert**, Trefferzufall zusätzlich in eigenen Tabellen; **P-M6/K** für das volle Ziel | R3/R7 |
| `sectors` [S] | Sektor; PK `sector_id` | Halbachsen, Registry; später Text-ID/Save-FK, Policy und Gates | N:1 Save; 1:N Entities/Endpunkte; 1:1 aktuelle Policy | **I-Kern/P-M6/K** | R3/R5/R8 |
| `entities` [S] | Räumlicher Supertype; PK `entity_id` | Position, Velocity, Heading, Activity, Artmarker; später stabile Text-ID/Sektor-FK | N:1 Sektor; 0..1 Ship/Station/Deposit/Gate-Endpunkt | **I-Kern/P-M6** | R3/R6/R8 |
| `ships` [S] | Schiff und Kontrolle; PK `ship_id = entity_id` | Klasse, Fraktion; Ziel: `is_player_controlled`, `is_sector_player`, `control_mode`, NPC/Presence | 1:1 Entity; N:1 Klasse/Fraktion; N:M Flotten | **I-Kern/P-M4/M6** | R3/R6/R7; Unique-Sektor-Spieler |
| `ship_state` [S] | Hull/Masse/Antriebsableitung; PK `ship_id` | Hull/Max, Trocken-/Referenz-/Modul-/Cargo-/Gesamtmasse, Mass Factor, Supply Ratio, letzter Bedarf | 1:1 Ship | **I-Werte/P-M6** | R3; Ableitungen nicht doppelt als Wahrheit führen |
| `control_state` [S] | Flug-/Docking-Eingabe; PK `ship_id` | Throttle, Turn, Pitch, One-shot Dock Request, `DockedTo`; später persistente Teilmenge | 1:1 Ship; N:1 Station | **I/P-M6** | R3; One-shot und persistente Trigger trennen |
| `npc_motion_state` [S] | Vorhandene NPC-Bewegung; PK `ship_id` | Zwei Waypoints, `target_index`, Arrival Radius | 1:1 NPC-Schiff | **I**, nicht das M4-Order-System | R3/R7; bei M4 ausdrücklich migrieren |
| `ship_modules` [S] | Installierte und verstaute Module; PK `module_instance_id` | Schiff, Definition, Slot, Hull, Active, Installationsindex, Stowed Snapshot | N:1 Schiff/Definition; 0..1 Slot; 0..1 Weapon Runtime | **I-Kern/P-M6** | R3/R7; Hull, Ammo, Charge, Cooldown, Aim und Zähler erhalten |
| `station_modules` [S] | Stationsmodule und Reparatur; PK `(station_id, module_instance_id)` | Definition, Hull, Active, Repair Enabled/Target; später Rollenzuordnung | N:1 Station/Definition; 0..1 Production/Weapon Runtime | **I-Kern/P-M6/K** | R3/R6; busy Producer nicht löschen |
| `weapon_runtime` [S] | Schiffs-/Stations-Mountstate einschließlich leerer Hardpoints; PK `weapon_runtime_id` | Owner/Mount, optionale Modulinstanz, Ziel, Auto Acquire, Enabled, Trigger, Aim, Charge, Cooldown, Ammo | 1:1 Hardpoint/Mount; Modul optional; N:1 Ziel-Entity | **I-Kern/P-M6** | R3/R7; leere und besetzte Mounts sowie stabile Ziel-/Mount-IDs erhalten |
| `production_runtime` [S] | Produktionsjob; PK `station_module_id` | Rezept, Running, Enabled, Progress, Energy Invested, Completed, Pending Reported | 1:1 Stationsmodul; N:1 Rezept; 1:N Reservationen/Pending Outputs | **I-Werte/P-M6** | R3/R7; exakte Energie-/Tick-Reste erhalten |
| `production_reservations` [S] | Reservierte Rezeptinputs; PK `(station_module_id, stack_ordinal)` | Ressource, Menge, Ordnung | N:1 Production Runtime/Ressource; **kein** normaler Cargo-Hold-Eintrag | **I-Runtimevektor/P-M6-Tabelle** | R3/R7; bei Stationskapazität mitzählen |
| `pending_outputs` [S] | Fertige, noch nicht abgelieferte Outputs; PK `(station_module_id, output_ordinal)` | Ressource, Menge, Ordnung | N:1 Production Runtime/Ressource; separater Puffer | **I-Runtimevektor/P-M6-Tabelle** | R3/R4; vollständiger Output-Vector, kein Verlust |
| `deposit_instances` [S] | Konkretes Vorkommen; PK `deposit_id` | Restmenge, Depleted State, Respawn-/Eventverweis | 1:1 Entity; N:1 Deposit-Typ | **K** | R3/R6 |
| `mining_runtime` [S] | Extraktionsvorgang; PK `mining_runtime_id` | Schiff, Modul/Waffe, Deposit, Allocated Energy, Fortschritt/Yield-Rest, Ziel-Cargo, Kommando | N:1 Schiff/Extraktionsdefinition/Deposit/Cargo Hold | **K** | R3/R4/R7 |
| `cargo_holds` [S] | Schiffslager, Stationsbestand und spätere Vertrags-/Rollenreservationen; PK `cargo_hold_id` | Owner, Hold Art, Volumen-/Massenkapazität | N:1 Owner; optional Vertrags-/Rolleninventar; 1:N Stacks | **I-Kern/P-M3/K** | R3/R6; verfügbare/reservierte/pending Mengen fachlich trennen |
| `cargo_stacks` [S] | Ressourcenmenge in Hold; PK `(cargo_hold_id, stack_ordinal)` | Ressource, `quantity:f32`, abgeleitete Masse/Volumen | N:1 Hold/Ressource | **I-Werte/P-M6** | R3/R7; doppelte Stacks bei Migration explizit konsolidieren |
| `energy_states` [S] | Capacitor und Energie-Ledger; PK `owner_entity_id` | Stored, Capacity, Generation, letzte Erzeugung/Anfrage/Allokation/Curtailment, Supply Ratio, Stationsflag | 1:0..1 Ship/Station; 1:N Allokationen | **I-Werte/P-M6** | R3; beim Kapazitätsabbau nicht still clampen |
| `energy_allocations` [S] | Verbraucherzuteilung; PK `(owner_entity_id, tick, consumer_key)` | Consumer ID, Priorität, Definitionsordnung, Request/Allocation, Supply Ratio | N:1 Energy State; optional N:1 Modul/Waffe | **I:** letzter Schritt; **P-M6:** Replay-History | R3/R7 |
| `stations` [S] | Physische Station; PK `station_id = entity_id` | Docking Radius, später Typ, Komplex, Fraktion | 1:1 Entity; N:1 Komplex/Fraktion; 1:N Module/Inventare/Rollen | **I-Kern/P/K** | R3/R6; numerische lokale ID migrieren |
| `station_hull` [S] | Stationshull; PK `station_id` | `hull`, `hull_max` | 1:1 Station | **I-Werte/P-M6** | R3 |
| `station_inventories` [S] | Stationsbestand und Rechte; PK `station_inventory_id` | Cargo Hold, Load/Unload, Allowed Classes; später rollenbezogener Scope | N:1 Station/optional Rollenzuordnung; 1:1 Cargo Hold | **I-Kern/K** | R3/R6; Bündel behalten getrennte Bestände |
| `station_trade_offers` [S] | Preisfreie Snapshots und künftige Angebote; PK `(station_id, resource_id, offer_version)` | Unreservierte Menge, Offered Classes; später Ask/Bid/Reservation/Gültigkeit | N:1 Station/Ressource; 1:N Transaktionen | **I:** abgeleitete preisfreie Offers; **P-M3/K:** persistente Angebote | R4/R5; Angebotsversion pinnen |
| `credit_accounts` [S] | Endliche Kassen; PK `account_id` | Owner, Währung, Balance, Version; keine Startwerte vorgegeben | 1:0..1 Station/Fraktion/Spielerowner; 1:N Ledger | **K**, M3-Kandidat | R4/R8 |
| `trade_transactions` [S] | Atomarer Kauf/Verkauf; PK `transaction_id` | Angebot, Ware, Menge, Preis, Tick, Kommando; später Konten/Status | N:1 Angebot/Kommando; 1:N Ledger | **P-M3/K** | R4; Gesamtmenge und Idempotenz vor Commit prüfen |
| `trade_ledger_entries` [S] | Waren-/Kreditbewegungen; PK `ledger_entry_id` | Transaktion, Account/Hold, Ressourcen-/Credit-Delta, Buchungsart, Reversal Of | N:1 Transaktion/Account/Hold/Ressource | **P-M3 Funktion/K Details** | R4; append-only |
| `command_queue` [S] | Deterministische Kommandos und Ergebnisse; PK `(world_id, shard_id, queue_sequence)` | Payload, FIFO, Pre-/Post-Station-Phase, Result/Receipt; später `command_id`, Idempotency Key, Issuer, Ticks, Status, Payload Hash, Drain Offset | N:1 Welt/Sektor/Issuer; 1:0..1 Transaktion/Transit/Order | **I-Kern/P-M6** | R4/R7/R8; aktuelle Batch-Sequenz ist keine Idempotenz |

**Wichtige Produktionsabgrenzung:** Die aktuellen `reserved_inputs` werden aus dem normalen `StationInventory.cargo` entfernt und in `ProductionRuntime` gehalten. Sie werden bei `validate_station_total_capacity` zusätzlich zum physischen Stationsbestand gezählt. `pending_outputs` liegen ebenfalls in `ProductionRuntime`, aber in einem separaten, stationsweit über `StationBufferCapacity` begrenzten Puffer. Die Tabellen `production_reservations` und `pending_outputs` bilden diese Runtime-Vektoren ab; sie sind keine beliebigen zusätzlichen Cargo-Holds.

**Mount-Abgrenzung:** `weapon_runtime` ist im Zielmodell als Mount-Runtime zu verstehen. Auch ein leerer Hardpoint besitzt Runtime-Zustand (unter anderem Aim, Enable, Trigger, Charge, Cooldown und Ammo); seine `module_instance_id` ist dann `NULL`. Erst eine besetzte Waffe verknüpft denselben Mount mit einer Modulinstanz. So gehen leere Hardpoints und ihr Zustand beim Save/Load nicht verloren.

### 5.3 M3–M6: Verträge, Flotten, Strategie und persistentes Universum

| Tabelle [DB] | Zweck und PK | Wichtige Attribute | FKs und Kardinalität | Status | Migration |
|---|---|---|---|---|---|
| `persistent_orders` [S] | Speicherbarer Auftrag; PK `order_id` | Typ, State, Priorität, Ticks, Kommando | N:1 Schiff **oder** Flotte/Kommando; 1:N Waypoints; 0..1 Fokusfeuer | **P-M4/M6** | R3/R4/R6/R7 |
| `order_waypoints` [S] | Auftragswegpunkte; PK `waypoint_id` | Sektor, Position, Ordinal, Arrival Radius, Aktion | N:1 Order/Sektor | **P-M4**; aktuelle NPC-Waypoints separat **I** | R3/R7 |
| `fleets` [S] | Taktischer Verband; PK `fleet_id` | Sektor, Fraktion, Leader, Control Mode, aktuelle Formation/Ursprung | N:1 Sektor/Fraktion/Schiff/Formation; 1:N Members/Orders | **P-M4** | R3/R6/R7 |
| `fleet_memberships` [S] | Verbandszugehörigkeit; PK `membership_id` | Rolle, Join/Leave Tick | N:1 Flotte/Schiff | **P-M4** | R3/R7; höchstens eine aktive Membership als Zielconstraint |
| `focus_fire_orders` [S] | Gemeinsames Ziel/Zielmodul; PK `order_id` | Ziel-Entity, optional Zielmodul, Priorität, State | 1:1 Persistent Order; N:1 Ziel/Modul | **P-M4** | R4/R6/R7 |
| `reinforcement_requests` [S] | Verstärkungsanforderung; PK `request_id` | Flotte, Herkunft/Ziel, State, Tick | N:1 Flotte/Sektor/Station | **P-M4/K Details** | R3/R6 |
| `contracts` [S] | Passagier-/Waren-/Dienstleistungsverträge; PK `contract_id` | Typ, Start/Ziel, State, Fristen; später Belohnung und Fraktions-/Zollbedingungen | N:1 Start-/Zielstation/Fraktion; 1:N Passagiere/Items | **P-M3/K Details** | R4/R5/R6 |
| `passengers` [S] | Reisende Person und Bordstatus; PK `passenger_id` | Vertrag, Ort, Boarding-/Alighting-State und Stationen | N:1 Vertrag; N:1 aktuelle Entity/Station | **P-M3/K**; keine automatische Besatzungs-/Lebenserhaltungssimulation | R3/R6 |
| `contract_items` [S] | Waren-/Dienstleistungspflichten; PK `contract_item_id` | Ressource/Service, Menge, reservierter Hold, State | N:1 Vertrag/Ressource/Cargo Hold | **P-M3/K** | R4/R6 |
| `faction_reputation` [S] | Ruf bei Fraktion; PK `(faction_id, subject_id, scope)` | Wert, Tick, Grund; Zahlen offen/B | N:1 Fraktion und Spieler/NPC/Flotten-Subjekt | **P-M3/M5/K Werte** | R4/R5 |
| `faction_research` [S] | Fraktionsfortschritt; PK `(faction_id, research_id)` | State, Fortschritt, Start-/Endtick, optional Außenposten | N:1 Fraktion/Forschung/Außenposten | **P-M5** | R3/R5 |
| `diplomacy_relations` [S] | Fraktionsbeziehung; PK `(faction_a_id, faction_b_id)` | State, Standing, Gültigkeit, Policy Version | N:1 zwei Fraktionen; 1:N Ereignisse | **P-M5/K Werte** | R4/R5 |
| `diplomacy_events` [S] | Diplomatieänderungen; PK `diplomacy_event_id` | Alter/neuer State, Tick, Ursache, Kommando | N:1 Relation; 1:N Fraktionsfolgen | **P-M5** | R4/R5 |
| `outposts` [S] | Außenposten; PK `outpost_id` | Sektor, Owner, Stationskomplex, State, Gründungstick | N:1 Sektor/Fraktion; 0..1 Stationskomplex | **P-M5/K Details** | R3/R5/R6 |
| `trade_routes` [S] | Handelsroute/Schedule; PK `trade_route_id` | Owner, Schiff/Flotte, State, aktuelle Etappe, Schedule | N:1 Fraktion/Schiff/Flotte; 1:N Etappen | **P-M5/K** | R3/R5/R7 |
| `trade_route_legs` [S] | Geordnete Route-Etappen; PK `(trade_route_id, leg_ordinal)` | Start/Ziel, Sektor, Gate, Ware und Mengen-/Preisregeln offen | N:1 Route/Sektor; optional N:1 Station/Gate/Ressource | **P-M5/K** | R5/R7 |
| `faction_consequences` [S] | Persistente Fraktionsfolgen; PK `consequence_id` | Effektart, stabiler Zielverweis, State, Gültigkeit, Policy Version | N:1 Fraktion und Ursache/Ereignis | **P-M5/K Effekte** | R4/R5/R6 |
| `npc_identities` [S] | Persistente NPC-Identität; PK `npc_id` | Schiff, Fraktion, Template, Spawn Seed, Lifecycle State, Erzeugungstick | 0..1 Schiff; N:1 Fraktion/Variante | **P-M6**; `NpcShip` allein **I**, aber nicht persistent | R3/R6 |
| `npc_lifecycle_events` [S] | Spawn/Tod/Respawn/Cleanup; PK `npc_lifecycle_event_id` | NPC, Ereignistyp, Tick, Ursache, RNG Stream/Draw Counter | N:1 NPC/RNG; optional N:1 auslösendes Event | **P-M6** | R3/R4/R7; nicht aus `Activity` ableiten |
| `simulation_presences` [S] | Aktiv-/Offscreen-Modus; PK `entity_id` | Active/Offscreen Active/Offscreen Abstract, Budgetklasse, Tick | 1:0..1 Entity/Sektor | **P-M6**; vorhandenes `Activity` separat **I** | R3/R6/R7 |
| `offscreen_states` [S] | Vereinfachter entfernter Zustand; PK `entity_id` | Route/Position, Bewegung, Gefecht, Wirtschaft, Accumulator, nächste Bearbeitung | 1:0..1 Entity; optional N:1 Route | **P-M6/K Algorithmus** | R3/R7 |
| `economy_ticks` [S] | Wirtschaftsschritte; PK `(world_id, shard_id, tick, scope_id)` | Scope, Input-/Output-Hashes, RNG Counter, Status | N:1 Sektor/Fraktion/Station/RNG | **P-M6/K Algorithmus** | R3/R4/R7 |
| `random_events` [S] | Universelle Ereignisse; PK `event_id` | Typ, Sektor, geplanter Tick, RNG Stream/Draw Counter, Payload Hash, State | N:1 Welt/Sektor/RNG; 1:N Fraktionsfolgen | **P-M6 allgemein/K konkrete Ereignisse** | R3/R4/R7 |

### 5.4 Stationsrollen, Hoheit und Jumpgates

| Tabelle [DB] | Zweck und PK | Wichtige Attribute | FKs und Kardinalität | Status | Migration |
|---|---|---|---|---|---|
| `station_complexes` [S] | Physischer Standort mit Rollen; PK `station_complex_id` | Sektor, Standort, Bündeltyp | N:1 Sektor; 1:N Stationen/Rollenzuordnungen | **K** | R6; Bündel erzeugen keine neuen Rollen |
| `station_role_assignments` [S] | N:M Station ↔ Rolle; PK `station_role_assignment_id` | Rolle, Scope, Passagierzugang, Inventory Scope, State | N:1 Station/Komplex/Rollentyp; 1:N Inventare/Services | **K** | R5/R6; Rezepte/Bestände/Preise/Rechte rollentrennt |
| `passenger_services` [S] | Wiederverwendbarer Passagierdienst; PK `passenger_service_id` | Docking, Wartebereich, Ein-/Aussteigen, Grundversorgung, Kontrakte, Zutrittsklasse | N:1 Rollenzuordnung oder Gate-Einrichtung; 1:N Verträge | **K**; Verträge selbst **P-M3** | R6; kein eigenes Terminal und keine 21. Rolle |
| `sector_hq_policies` [S] | Sektorweite Richtlinien; PK `(sector_id, policy_version)` | Security, Customs, Gate Permissions, Toll, Blockade State, Effective Tick, `is_current` | N:1 Sektor/Rolle-20-Zuordnung; 1:N Regeln/Rechte/Blockaden/Transits | **K** | R5; genau ein `is_current` je Sektor per gefiltertem Unique-Constraint |
| `faction_hq_policies` [S] | Fraktionsweite Rahmenrichtlinien; PK `(faction_id, policy_version)` | Diplomatie, Logistik, Kassenbezug, `is_current` | N:1 Fraktion/Rolle-19-Zuordnung | **K** | R5; ein aktuelles HQ je großer Fraktion wird empfohlen |
| `police_jurisdictions` [S] | Lokaler Polizeibezirk; PK `jurisdiction_id` | Rolle 17, Sektor, lokaler Bereich, Patrouillenflotte, gelesene Sektorpolicy | N:1 Polizeistation/Sektor/Flotte/Policy | **K** | R5/R6; keine eigene Sektor-Zollpolitik |
| `defense_assignments` [S] | Physische Verteidigung/Blockade; PK `defense_assignment_id` | Rolle 16, Sektor, Gate Link, Blockade, Flotte, delegierte Regeln | N:1 Verteidigungsstation/Link/Blockade/Flotte | **K** | R5; keine Maut-/Zoll-/Berechtigungshoheit |
| `fleet_base_assignments` [S] | Flottenbereitstellung und Logistik; PK `fleet_base_assignment_id` | Rolle 18, Flotte, Kommando Scope, ausdrücklich gebündelte Rollen 2/7/11 | N:1 Flottenstützpunkt/Flotte/Komplex | **K** | R5/R6; keine Sektorhoheit und keine stillen Doppelrollen |
| `gate_endpoints` [S] | Physischer Endpunkt; PK `endpoint_id` | Sektor, `Vec3`-Position, Gate-Klasse, Approach-/Docking-Radius | N:1 Sektor/Gate-Klasse; 0..1 Entity; zwei Endpunkte je Link | **K** | R3/R6/R8; volle 3D-Geometrie, Y = Höhe |
| `gate_links` [S] | Verbindung zweier Endpunkte; PK `link_id` | Linktyp, `endpoint_a`, `endpoint_b`, Route Flags | N:1 Linktyp; N:1 zwei verschiedene Endpunkte; 1:N Transits | **K** | R2/R5; Endpunkt- und Link-ID getrennt |
| `gate_runtime` [S] | Gate-Zustand; PK `(gate_scope, gate_id)` | Charge, Cooldown, Kapazität, Congestion, Operational State | 1:0..1 Endpunkt **oder** Link | **K**, Werte offen/B | R3/R5; Policy überschreibt Runtime nicht beliebig |
| `gate_queue_entries` [S] | Gate-Warteschlange; PK `(gate_scope, gate_id, queue_ordinal)` | Transit, Enqueued Tick, State | N:1 Gate/Transit | **K** | R7; FIFO mit stabiler Transit-ID |
| `gate_transits` [S] | Transit-Zustandsautomat; PK `transit_id` | Schiff, Link, Endpunkte/Sektoren, State, Policy-Versionen, Ticks, Exit Position/Velocity, Kommando | N:1 Schiff/Link/Kommando; 1:N Buchungen/Inspektionen | **K** | R3/R4/R5/R7 |
| `gate_transit_bookings` [S] | Atomare Transitbuchungen; PK `booking_id` | Transit, Buchungsart, Account/Hold/Gate, Delta, Reservation, Reversal Of | N:1 Transit; N:1 Account/Hold/Gate | **K** | R4; genau eine Transitmaut je erfolgreichem Transit |
| `customs_rules` [S] | Zielseitige Zollregeln; PK `(sector_id, policy_version, customs_rule_id)` | Fracht-/Passagier-/Vertragsprüfungen; Zollgebühren im ersten Konzept nicht eingeführt | N:1 Sektorpolicy; 1:N Inspektionen | **K** | R4/R5 |
| `customs_inspections` [S] | Zollkontrolle; PK `customs_inspection_id` | Transit, Zielpolicy/Regel, kontrollierende Rolle, State/Resultat | N:1 Transit/Policy/Regel/Station oder Gate | **K** | R4/R5; spätere Gebühren nur in derselben Transaktion |
| `toll_rules` [S] | Ausgangsseitige Maut; PK `(sector_id, policy_version, toll_rule_id)` | Gate-/Link-/Schiffsklassenbedingungen, Formel, Betrag offen/B | N:1 Sektorpolicy; optional N:1 Linktyp/Gate-Klasse/Schiffsklasse | **K** | R4/R5; nur Ausgangs-HQ belastet Transitmaut |
| `blockades` [S] | Autoritative Blockade; PK `blockade_id` | Sektor, Policy Version, optional Link, State, Start/Ende | N:1 Sektor/Policy/Link; 1:N Defense Assignments | **K** | R4/R5; Rolle 16 führt aus, Rolle 20 bestimmt Policy |
| `gate_permissions` [S] | Fraktions-/Schiffs-/Gate-Rechte; PK `gate_permission_id` | Subjekt, Endpoint/Link/Gate-Klasse, Recht, Gültigkeit | N:1 Sektorpolicy/Fraktion/Schiff/Gate | **K** | R5; Rollen 16–19 nur delegierte Lese-/Ausführungsrechte |

### 5.5 Physische Infrastrukturmetadaten – nicht Spielwelt-ER

| Tabelle [DB] | Zweck und PK | Wichtige Attribute | FKs/Kardinalität | Status | Regeln |
|---|---|---|---|---|---|
| `content_package_manifest` [C/G] | Versioniertes Seed-Paket; PK `(content_package_id, content_version)` | `content_hash`, Schema-Bereich, I/P/K-Status, Aktivierungsstatus, Seed-URI | Logisch 1:N Content-Zeilen; keine Runtime-FK über DB-Grenzen | **P-Ziel** | R1/R2/R4; Konzeptpakete bleiben inaktiv bis ausdrückliche Freigabe |
| `world_registry` [G] | Serverweltregistrierung; PK `world_id` | Datenbankname, Weltstatus, Schema-Version, Content-Paket/Version/Hash | 1:N Transfer-Manifeste; keine FK in eine World-DB | **P-Ziel** | R1/R5/R8 |
| `transfer_manifest` [G/export] | Export-/Import-Nachweis; PK `transfer_id` | Quell-Slot, Zielwelt, Quell-/Zielschema, Content-Hash, Export-Hash, Status, Fehler | N:1 `world_registry`; Quell-Save-DB nur logisch `⇢` | **P-Ziel** | R4/R8; kein Dual-Write voraussetzen |

## 6. Implementierte M2-Standardwerte als Seed-Grundlage

Die folgenden Werte sind **I** beziehungsweise ausdrücklich **I-abgeleitet**. Sie beschreiben Navpoint, nicht Interstellar Pilot und nicht eine neue Geräteverifikation.

### 6.1 Ressourcen

| ID | Name | Volumen/Einheit | Masse/Einheit | `mass_factor` |
|---|---|---:|---:|---:|
| `ore` | Ore | 2 | 4 | 1 |
| `food` | Food | 1 | 1 | 1 |
| `alloy` | Alloy | 1,5 | 3 | 1 |

### 6.2 Schiffsklassen

| Wert | `standard` | `scout` | `hauler` |
|---|---:|---:|---:|
| Klassen-`hull_max` | 700 | 450 | 1.260 |
| Trockenmasse | 1.010 | 690 | 1.820 |
| Standardmodulmasse | 410 | 330 | 500 |
| Referenzmasse | 1.420 | 1.020 | 2.320 |
| Initiale Gesamtmasse, leer | 1.420 | 1.020 | 2.320 |
| Initiale `mass_factor` | 1 | 1 | 1 |
| Runtime-Hull-Max inkl. Module, **I-abgeleitet** | 920 | 625 | 1.590 |
| Integrierte Cargo Volumen/Masse | 160 / 160 | 80 / 80 | 500 / 500 |
| Cargo-Module Volumen/Masse | 140 / 140 | 60 / 60 | 300 / 300 |
| Standard-Cargo gesamt Volumen/Masse | **300 / 300** | **140 / 140** | **800 / 800** |
| Integrierte Energie Kapazität/Erzeugung | 120 / 60 pro s | 80 / 50 pro s | 240 / 80 pro s |
| Module Kapazität/Erzeugung | 120 / 60 pro s | 40 / 60 pro s | 160 / 80 pro s |
| Standard-Energie gesamt Kapazität/Erzeugung | **240 / 120 pro s** | **120 / 110 pro s** | **400 / 160 pro s** |

```text
total_mass  = mass_dry + installierte Module + cargo_mass       [I]
mass_factor = reference_mass / total_mass                       [I]
hull_max    = class.hull_max + Summe installierte module.hull_max [I]
```

Verstaute Module zählen nicht zu installierter Masse, Hull, Kapazität, Produktion oder Energieanforderung. Inaktive installierte Waffen zählen weiterhin zu Masse und Modul-Hull.

### 6.3 Flight- und Engine-Profile

| Klasse | Acceleration | Max Speed | Brake | Brake Input | Turn rad/s | Pitch rad/s | Max Pitch rad | Engine idle/thrust/maneuver E/s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Standard | 240 | 160 | 80 | 240 | 2,5 | 1,8 | 1,2 | 6 / 48 / 18 |
| Scout | 280 | 190 | 90 | 260 | 3,1 | 2,1 | 1,25 | 5 / 40 / 15 |
| Hauler | 170 | 120 | 60 | 180 | 1,7 | 1,2 | 1,0 | 8 / 60 / 20 |

```text
propulsion_demand = idle + abs(throttle) * thrust
                  + (abs(turn) + abs(pitch)) * maneuver          [I]
```

Angedockt ist der Propulsionsbedarf null. Acceleration, Bremswerte, Turn und Pitch skalieren mit Masse und Supply; Max Speed skaliert mit Masse; Max Pitch bleibt die Klassengrenze.

### 6.4 Moduldefinitionen

**Nicht aufgeführte Energie-, Capacitor- und Cargo-Werte sind `0`.** Die Angabe `Masse/Hull` verwendet dieselben Einheiten wie der Code.

| ID | Typ/Größe | Masse/Hull | Bedarf/Produktion E/s | Cap bzw. Cargo V/M | Activation; Mounts/Waffe |
|---|---|---:|---:|---:|---|
| `standard_engine` | Engine/M | 120/80 | 0/0 | – | ACTIVE; – |
| `standard_generator` | Generator/M | 80/40 | 0/60 | – | ACTIVE; – |
| `standard_capacitor` | Capacitor/M | 60/30 | 0/0 | Cap 120 | PASSIVE; – |
| `standard_cargo` | Cargo/M | 40/20 | 0/0 | 140/140 | PASSIVE; – |
| `fixed_pulse_module` | Weapon/S | 50/25 | 0/0 | – | DISABLED; Fwd+Ext; `fixed_pulse` |
| `turret_pulse_module` | Weapon/S | 70/35 | 0/0 | – | DISABLED; Ext+Rot; `turret_pulse` |
| `scout_engine` | Engine/S | 90/60 | 0/0 | – | ACTIVE; – |
| `scout_generator` | Generator/S | 60/30 | 0/50 | – | ACTIVE; – |
| `scout_capacitor` | Capacitor/S | 40/20 | 0/0 | Cap 40 | PASSIVE; – |
| `scout_cargo` | Cargo/S | 20/10 | 0/0 | 60/60 | PASSIVE; – |
| `scout_fixed_pulse_module` | Weapon/S | 40/20 | 0/0 | – | DISABLED; Fwd+Ext; `fixed_pulse` |
| `hauler_engine` | Engine/L | 180/140 | 0/0 | – | ACTIVE; – |
| `hauler_generator` | Generator/L | 120/80 | 0/80 | – | ACTIVE; – |
| `hauler_capacitor` | Capacitor/L | 100/60 | 0/0 | Cap 160 | PASSIVE; – |
| `hauler_cargo` | Cargo/L | 120/80 | 0/0 | 300/300 | PASSIVE; – |
| `repair_bay` | Repair/M | 90/40 | 24/0 | – | DOCKED_DISABLED; – |
| `production_bay` | Production/L | 160/70 | 32/0 | – | DOCKED_DISABLED; – |
| `station_defense` | Defense/M | 110/50 | 16/0 | – | DISABLED; Ext+Rot; `turret_pulse` |

| Activation | `default_active` | `docked_only` | `requires_energy` |
|---|---|---|---|
| ACTIVE | true | false | true |
| PASSIVE | true | false | false |
| DISABLED | false | false | true |
| DOCKED_DISABLED | false | true | true |

`ModuleType::Utility` und `standard_utility_bay` existieren, aber derzeit keine Utility-Moduldefinition in `MODULE_DEFINITIONS`.

### 6.5 Waffen

| ID | Ladung s | Cooldown s | Ammo | Schaden | Rotierend | Ladeenergie | `shot_energy` |
|---|---:|---:|---:|---:|---|---:|---:|
| `fixed_pulse` | 0,75 | 0,35 | 120 | 12 | false | 8 | 0 |
| `turret_pulse` | 1,10 | 0,55 | 80 | 18 | true | 12 | 0 |

Die Ladung wird über priorisierte Energieallokation genau einmal bezahlt; beim Schuss erfolgt keine zweite Capacitor-Abbuchung.

### 6.6 Interne Slots und Hardpoints

| Klasse | Slot-ID = Accepted Type : Accepted Sizes |
|---|---|
| Standard | `standard_engine_bay` = Engine : M/L; `standard_generator_bay` = Generator : S/M; `standard_capacitor_bay` = Capacitor : S/M; `standard_cargo_bay` = Cargo : S/M; `standard_utility_bay` = Utility : S/M/L |
| Scout | `scout_engine_bay` = Engine : S/M; `scout_generator_bay` = Generator : S/M; `scout_capacitor_bay` = Capacitor : S/M; `scout_cargo_bay` = Cargo : S/M |
| Hauler | `hauler_engine_bay` = Engine : M/L; `hauler_generator_bay` = Generator : M/L; `hauler_capacitor_bay` = Capacitor : M/L; `hauler_cargo_bay` = Cargo : M/L; `hauler_repair_bay` = Repair : M/L; `hauler_production_bay` = Production : nur L |

Alle aktuellen `local_direction`-Werte sind `-Z`. Eine Definitionswaffe auf einem Hardpoint ist Content für Renderer/Werkzeuge und bedeutet nicht automatisch Runtime-Belegung.

| ID | Typ; Position | Accepted | Waffe(n) | Reichweite | Yaw/Pitch halb rad | Rotation / Toleranz | Standardbelegung |
|---|---|---|---|---:|---:|---:|---|
| `standard_fixed_forward` | FixedForward; `(0,-0.5,-14.5)` | Weapon S/M | `fixed_pulse` | 0–500 | 0,26/0,18 | 0 / 0 | `fixed_pulse_module`, inaktiv |
| `standard_external_fixed` | External; `(13.5,0,6)` | Weapon S/M | `fixed_pulse` | 5–450 | 0,35/0,25 | 0 / 0 | leer |
| `standard_rotating_turret` | RotatingTurret; `(0,3,1.4)` | Weapon S/M | `turret_pulse` | 2–400 | 2,10/1,00 | 1,5 / 0,035 | `turret_pulse_module`, inaktiv |
| `scout_fixed_forward` | FixedForward; `(0,-0.5,-14.5)` | Weapon S/M | `fixed_pulse` | 0–550 | 0,08/0,08 | 0 / 0 | `scout_fixed_pulse_module`, inaktiv |
| `scout_external_turret` | External, rotierend; `(0,1.55,6)` | Weapon S/M | `turret_pulse` | 2–425 | 1,8/0,9 | 2,0 / 0,03 | leer |
| `hauler_external_defense` | External, rotierend; `(0,5.05,9)` | Defense M/L | `turret_pulse` | 5–350 | 1,9/0,8 | 1,0 / 0,05 | leer |
| `station_defense_turret` | RotatingTurret; `(0,13,-6)` | Defense M/L | `turret_pulse` | 2–500 | 2,10/1,00 | 1,5 / 0,035 | `station_defense`, inaktiv |

Reichweiten- und Winkelgrenzen sind einschließlich und verwenden den vollen 3D-Abstand einschließlich Y.

### 6.7 Standard-Loadouts, Rezept und Stationen

| Klasse | Interne Einträge, jeweils `active=true` | Hardpoint-Einträge | Leere Slots |
|---|---|---|---|
| Standard | 0 `standard_engine`; 1 `standard_generator`; 2 `standard_capacitor`; 3 `standard_cargo` | HP0 `fixed_pulse_module=false`; HP2 `turret_pulse_module=false` | HP1 und Utility Bay |
| Scout | 0 `scout_engine`; 1 `scout_generator`; 2 `scout_capacitor`; 3 `scout_cargo` | HP0 `scout_fixed_pulse_module=false` | HP1 |
| Hauler | 0 `hauler_engine`; 1 `hauler_generator`; 2 `hauler_capacitor`; 3 `hauler_cargo` | keine | HP0 sowie interne Repair-/Production-Bays 4/5 |

| Wert | Stand im Snapshot `7ea99d5` |
|---|---|
| Rezept-ID | `alloy_from_ore` |
| Input | 2 `ore` |
| Output | 1 `alloy` |
| Dauer | 2 s |
| Rezeptenergie | 16 E/s |
| Gesamtenergie, **I-abgeleitet** | 32 E |
| Moduldeckel `production_bay` | 32 E/s; das Rezept begrenzt hier auf 16 E/s |
| Reparatur | 2,5 Hull pro zugewiesener Energieeinheit |
| Repair-Default | `enabled=false`, `target=None` |
| Production-Default | Rezept zugeordnet, aber `running=false`, `enabled=false`, Progress/Energy = 0, keine Reservationen/Pending Outputs |
| Docking-Radius je `spawn_station` | 75 |
| Stations-Hull | 1.000 |
| Integrierte Stationsenergie Kapazität/Erzeugung | 100 / 30 pro s (Reaktor Stufe 1, [reactors.md](reactors.md)) |
| Tatsächliche `spawn_station`-Cargo-Kapazität | 10.000 Volumen / 10.000 Masse |
| Pending-Output-Puffer | separat und stationsweit über `StationBufferCapacity` begrenzt: 128 Volumen / 128 Masse |
| `StationInventory::default()` | abweichend davon explizit unbegrenzte Cargo-Kapazität |
| Standard-Transferrechte | Load=true, Unload=true; leere Klassenliste = alle drei Klassen |
| Standardmodule je Station | `station_defense`, `repair_bay`, `production_bay`, alle inaktiv |
| Preisfreie Offers | Standardfilter enthält `ore`, `food`, `alloy`; keine Preise/Credits |

| Seed | Station `id=0` | Station `id=1` | Station `id=2` |
|---|---:|---:|---:|
| Position | `(-180,0,0)` | `(220,120,-160)` | `(-260,-100,-280)` |
| `spawn_game_sector`: Ore | 20 | 20 | 20 |
| Food | 8 | 8 | 8 |
| Alloy | 4 | 4 | 4 |
| Belegtes Volumen, **I-abgeleitet** | 54 | 54 | 54 |
| Belegte Masse, **I-abgeleitet** | 100 | 100 | 100 |

`spawn_test_sector` erzeugt leere Cargo-Bestände. Die numerischen Stations-IDs `0/1/2` sind keine stabilen Persistenz-IDs.

### 6.8 Übrige Sektor- und Runtime-Defaults

| Wert | Stand im Snapshot `7ea99d5` |
|---|---|
| Fixed Delta | `1/60 s` |
| Sektor-Halbachsen | `(600,250,600)` |
| Activation Radius | 240 |
| NPC Speed | 42 |
| Inactive Motion Scale | 0,2 |
| Undock Offset | 46 über der Station |
| Spielerstart | Position `(-180,0,140)`, Velocity 0, Heading `(0,0)`, Standardklasse |
| Aktiver NPC | Position `(0,40,140)`, Velocity `(-42,0,0)`, Heading Yaw `π/2`; Waypoints `(0,40,140)` und `(-360,40,140)`, Target Index 1, Arrival 12 |
| Inaktiver NPC | Position `(360,-80,-220)`, Velocity `(0,0,32)`, Heading Yaw `π`; Waypoints `(360,-80,-220)` und `(360,-80,220)`, Target Index 1, Arrival 12 |
| Neues Schiff | Hull voll, Energie voll, Cargo leer, `mass_factor=1`, Propulsion Supply Ratio=1 |
| Neue leere Hardpoint-Runtime | Rest-Aim, kein Ziel, Auto Acquire/Enable/Trigger=false, Charge/Cooldown/Ammo=0 |
| Frisch installierte Waffe | Ammo = Waffenkapazität; Charge/Cooldown=0; Trigger=false; Enable folgt Modulaktivierung |

**Späterer Nachtrag:** Die Tabelle beschreibt den Snapshot. Die App ersetzt die Runtime des Spielerschiffs in `screens::initialize_sector` inzwischen durch den **Holk**; das ist keine Änderung der hier dokumentierten Snapshot-Defaults.

## 7. Konzept-Seeds und offene Werte

### 7.1 Versionierte Paketreferenzen

| Seed-Referenz | Quellenumfang | Status |
|---|---|---|
| `K-SHIP-v1` | [Schiffskonzepte](ship-concepts.md) und Loadouts in [universal-loadouts.md](universal-loadouts.md) | **K**; keine aktivierte Content-Version |
| `K-CATALOG-v1` | Universelle Module, Waffen und Loadouts | **K**, außer ausdrücklich als Legacy-Werte markierten Zellen |
| `K-TRADE-v1` | [Handels- und Produktionskonzept](trade-concept.md) | **K/offen/B** |
| `K-STATION-v1` | [Stationskatalog](station-catalog.md) | **K** |
| `K-GATE-v1` | [Jumpgates](jumpgates.md) | **K/offen/B** |

Die Dokumente verweisen teilweise auf den historischen M2-Stand `9123513052588bf1e0833c2fcb0a5bae5341e39c`. Das ist eine Quellenangabe, kein Nachweis für einen späteren Arbeitsbaum und kein neuer Laufzeitnachweis.

### 7.2 Schiffsvarianten

Die folgenden 30 Varianten in zwölf Klassen sind vollständig als **K** referenziert, aber noch nicht als aktivierbare Standard-Content-Zeilen freigegeben:

- **Bauschiff:** Werft, Reparaturwerft, Bergungswerft.
- **Jäger:** Sturmpfeil, Pfeil, Spähpfeil.
- **Händler:** Karawane, Kontor, Kurier.
- **Schürfschiff:** Vermessungsstern, Schürfer, Gassammler.
- **Multiklass:** Wechselwerk, Allrounder.
- **Fregatte:** Dauerwache, Tiefenjäger, Konvoischild.
- **Korvette:** Küstenschwarm, Küstenspeer, Tarnessel.
- **Kanonenboot:** Glaskanne, Salve.
- **Tankschiff:** Außenpostentank, Tanker.
- **Träger:** Kronenträger, Landungsfalke.
- **Zerstörer:** Luftschild, Sturmgeleit.
- **Minenabwehr:** Minengeleit, Minenjäger.

Für alle Varianten bleiben Hull, Trocken-/Referenzmasse, Flight-/Engine-Definitionen, integrierte Energie/Cargo, tatsächliche interne Slotlisten und Whitelists **offen/B [K]**. Die vorhandenen Loadout-Vorschläge sind keine Energie-/Massenfreigabe. Neue report-lokale IDs wie `concept.ship.*` oder `concept.loadout.*` sind Konzept-IDs und keine bereits im Code vorhandenen IDs.

### 7.3 Stationsrollen

Die 20 Rollen sind in `K-STATION-v1` referenziert und im [Stationskatalog](station-catalog.md) vollständig beschrieben:

1. Handelsstation
2. Werft
3. Raffinerie
4. Gasraffinerie
5. Modulwerk
6. Fracht- und Umschlagterminal
7. Tank- und Versorgungsdepot
8. Asteroidenbergwerk
9. Gassammelstation
10. Bergungs- und Recyclingstation
11. Arsenal / Munitions- und Verbrauchsmaterialwerk
12. Forschungs- und Vermessungszentrum
13. Siedlungs- und Hydroponikstation
14. Medizinische Station
15. Kommunikations- und Navigationsrelais
16. Verteidigungsstation
17. Polizeistation
18. Flottenstützpunkt
19. Fraktionshauptquartier
20. Sektorhauptquartier

Passagierdienst ist an jeder bemannten Station vorgesehen; automatisierte oder eingeschränkte Ausnahmen werden in der jeweiligen Rolle markiert. Es gibt kein eigenes Passagierterminal. Physische Bündel wie Raffineriekomplex `3+4` erzeugen keine zusätzlichen Rollen. Jumpgates sind keine 21. Rolle.

### 7.4 Nicht erfundene Werte

Für neue Ressourcen, universelle Module und Waffen, Mining, Depot-Kapazitäten, Depletion/Respawn, Preise, Credits, Jumpgate-Klassen, Transitzeiten, Kapazitäten, Maut und Zollregeln fehlen teilweise verbindliche Werte. Diese bleiben **K/offen/B** und werden nicht als implementierte Standardwerte in aktive Seed-Pakete übernommen. Insbesondere erzeugt ein Ressourcenname wie `fuel`, `power_cell` oder `coolant` keine automatische Treibstoff-, Wärme- oder Kühlmechanik.

## 8. Kontrolle, Transaktionen und Determinismus

### 8.1 Schiffskontrolle

| Feld | Code im Snapshot `7ea99d5` | Zielbedeutung / ausdrücklicher späterer Nachtrag |
|---|---|---|
| `is_sector_player` | Genau ein `TestSector.player`; die Legacy-`ControlInput`-Ressource wirkt nur auf dieses Schiff. Ein gleichnamiges persistentes Feld existiert nicht. | **P-M4/M6:** pro Sektor genau ein als Sektor-Spieler markiertes Schiff; Unique-Constraint auf `(world_id, shard_id, sector_id)` mit Filter `is_sector_player=true`. |
| `is_player_controlled` | Kein äquivalentes persistentes Feld. `PlayerShip` ist kein sicherer Ersatz für direkte menschliche Kontrolle. | **P-M4:** direkte menschliche Kontrolle; beim Flottenkommando kann sie false sein, während Orders weiterlaufen. |
| `control_mode` | Kein Enum. Vorhanden sind Legacy-/Dynamic-Inputpfade und NPC-Bewegung. | **P-M4:** Zielwerte wie `direct`, `fleet`, `npc`; Offscreen-Verarbeitung zusätzlich über `simulation_presences`, nicht durch Überladen dieses Feldes. |

Direkte Kontrolle verlangt einen Controller und einen Direct-Modus. Der Wechsel des Sektor-Spielerschiffs ändert Markierungen und Kontrolle atomar; Schiffszustand und persistente Orders bleiben erhalten.

### 8.2 Cargo-/Produktionsbuchungen im Snapshot `7ea99d5`

1. Cargo-Transfers erfordern korrektes Docking an genau der Zielstation und ausreichende Permissions.
2. Bestand, Volumen, Masse, Kapazitäten und Vorzeichen werden vor der ersten Mutation auf beiden Seiten geprüft.
3. Bei einem Fehler findet kein Teiltransfer statt; nach Erfolg wird die Schiffsmasse neu abgeleitet.
4. Produktionsinputs werden atomar reserviert; verfügbare und reservierte Menge bleiben getrennt, aber beide zählen gegen die physische Stationskapazität.
5. Pending Outputs verwenden einen separaten endlichen Puffer. Ein voller Puffer blockiert, ohne Inputs oder Outputs zu löschen.
6. Nicht angewandte Reparatur-/Produktionsenergie wird ledger-neutral zurückgebucht; Brownout verlangsamt energiebasierte Produktion, statt Outputs zu duplizieren.

### 8.3 Künftige Trade-Buchungen

```text
Command + Idempotency Key
  -> Angebotsversion und Gesamtpreis pinnen
  -> gesamte Ware, Credits, Cargo-Kapazität, Rechte und Reservationen prüfen
  -> Cargo + Credits + Reservationen + Ledger atomar committen
  -> genau ein CommandResult
```

Unzureichender Bestand, Platz oder Kredit führt zur Ablehnung der gesamten Bestellung. Aufteilen oder Wiederholen darf keine zusätzlichen Buchungen erzeugen. Retry mit gleichem Idempotency Key und gleichem Payload Hash liefert das ursprüngliche Ergebnis; gleicher Key mit anderem Payload wird abgelehnt. Die konkrete Preisformel und Credits-Ausprägung bleiben **K/offen/B**.

### 8.4 Atomare Jumpgate-Buchungen

```text
transit_id erzeugen
  -> Ausgangs- und Zielpolicy in festen Versionen lesen
  -> Link, Gates, 3D-Docking, Masse, Fracht, Passagiere, Rechte,
     Energie/Ladung, Kapazität, sicheren Ausgang und Credits prüfen
  -> Gate-Kapazität und sämtliche Buchungen reservieren
  -> Schiff + Module + Cargo + Passagiere + Credits + Sektorzugehörigkeit
     genau einmal atomar committen
  -> Reservationen auflösen, Zielzustand und Cooldown setzen
```

- Das Ausgangs-HQ prüft Ausreise/Blockade und erhebt genau eine Transitmaut.
- Das Ziel-HQ prüft Einreise und Zoll, erhebt aber keine zweite Transitmaut.
- Zollgebühren sind im ersten Konzept nicht eingeführt; spätere Gebühren müssen in derselben atomaren Buchungsgruppe erscheinen.
- Bei Fehlschlag vor dem Commit entstehen weder Transfer noch dauerhafte Abbuchung.
- Es darf keine Schiffskopie im Ausgangssektor zurückbleiben; Hull, Fracht, Passagiere und Modulinstanzen einschließlich Ammo, Charge, Cooldown und Aim bleiben erhalten.
- Ein Save darf weder einen halb committed Transit noch eine nicht auflösbare Reservation enthalten.
- Die Atomarität gilt innerhalb einer World-Datenbank, nicht als verteilte Transaktion über mehrere World-Datenbanken.

### 8.5 Save-Tick, RNG und Command-Idempotenz

Ein künftiger Save wird an einer vollständigen Fixed-Tick-Grenze erstellt und enthält mindestens:

- Tick, `fixed_delta_seconds`, Schema-/Content-/Seed-Versionen und `content_hash`;
- geordnete Entities, Schiffe, Module inklusive Stowed Snapshots und nächste ID-Zähler;
- Cargo inklusive verfügbarer, reservierter und pending Mengen;
- Hull, gespeicherte Energie und replayrelevante Ledger-Reste;
- Waffen-Aim, Charge, Cooldown, Ammo, Enable und persistent Trigger;
- Production Progress, `energy_invested`, Completed/Pending Flags;
- persistente Orders, Waypoint-Ordnungen und Flottenmitglieder;
- Command Queue einschließlich deferred Post-Station-Kommandos, Command-IDs, Results und Drain-Offsets;
- aktive Policy-Versionen und gepinnte Transitversionen;
- RNG-Algorithmus, State, Counter und Draw Count je Stream;
- Offscreen-/Presence-Zustand und wirtschaftliche Accumulatoren.

Masse, Kapazitäten und andere Ableitungen werden nach dem Laden neu berechnet und gegen optional gespeicherte Prüfwerte validiert. Aktuelle `f32`-Werte müssen entweder bit-erhaltend serialisiert oder durch eine ausdrücklich versionierte Fixed-Point-Migration ersetzt werden. Eine plattformübergreifende Bit-Identität wird nicht zugesagt.

| Aspekt | Snapshot `7ea99d5` | Ziel / ausdrücklicher späterer Nachtrag |
|---|---|---|
| Ordnung | `VecDeque`; FIFO innerhalb der ausdrücklichen Pre-/Post-Station-Phasen | `(enqueued_tick, queue_sequence)` und Phase persistieren |
| Ergebnisse | `CommandResults`; Sequenz zur Wiederherstellung der ursprünglichen Ergebnisreihenfolge eines Batches | Dauerhafte `command_id`, Ergebnis und Drain Offset speichern |
| Idempotenz | Nicht vorhanden | Unique `(world_id, shard_id, issuer_id, idempotency_key)` plus Payload Hash |
| Wirkung | Direkte ECS-Mutationen | Effekt-Ledger mit Unique `command_id`; Retry erzeugt keine zweite Buchung |
| Determinismus | Stabile Vektoren/Sortierung, im Snapshot keine Zufallsquelle | **Später:** kontrollierter SplitMix64-Trefferzufall und `NpcRandomNav`; zusätzlich RNG-Streams und persistente Orders versionieren |

## 9. Migrationspfad lokale Save-DB → Server-World-DB

1. **Konsistenten lokalen Stand herstellen:** Simulation an einer vollständigen Fixed-Tick-Grenze anhalten, keine aktiven Schreibzugriffe zulassen und keine halb ausgeführten Trade-, Production- oder Jumpgate-Transaktionen exportieren.
2. **Kompatibilität prüfen:** Quell-Schema, Migrationskette, Regelversion, Content-Paket/Version/Hash und stabile IDs prüfen. Unbekannte IDs oder nicht unterstützte Schemas führen zur Ablehnung.
3. **Zieldatenbank vorbereiten:** Neue `navpoint_world_<id>` oder Staging-Datenbank mit derselben Baseline und versionierten Migrationen anlegen; freigegebene Seed-Pakete bereitstellen; Welt zunächst als „Import in Arbeit“ registrieren.
4. **Logischen Export erzeugen:** `save_meta`, Migrationshistorie, Content-Manifest und optional Snapshot, Sektoren/Entities, Schiffe/Module/Stowed Snapshots/Waffenruntime, Cargo, Energy, Production, Orders, Flotten, Verträge, Policies, Ledger, Jumpgate-Buchungen, Command Queue, RNG und Offscreen-Zustand exportieren. Keine physischen PostgreSQL-Dateien übernehmen.
5. **Staging-Import:** Content zuerst, dann `save_meta`, Sektoren/Entities und abhängige Runtime-Zeilen, Ledger/Policies/Queue/Transits. ID-Zähler, Sequenzen und deterministische Ordnungen auf die importierten Maxima beziehungsweise gespeicherten Zählerstände setzen. Noch nicht für Clients oder Simulation freigeben.
6. **Validieren:** Content-Referenzen, Runtime-FKs, `world_id`/`shard_id`, genau eine aktuelle Sektor-HQ-Policy, höchstens ein Sektor-Spieler, Cargo-Kapazitäten, Modulinstanzen, Ledger, Idempotency Keys, Transit-IDs, offene Produktionen, Prüfsummen und Zeilenzahlen prüfen.
7. **Cutover und Rollback:** Lokale Quelle bis zur erfolgreichen Zielvalidierung unverändert lassen und anschließend read-only archivieren. Erst danach Serverwelt auf „bereit“ setzen. Kein Dual-Write. Bei Fehlschlag Staging-Ziel verwerfen; die lokale Quelle bleibt Rollback-Stand.

Benutzerrollen, lokale Zugangsdaten und installationsspezifische Settings werden nicht als Spielweltinhalt übertragen.

## 10. Andocken späterer Funktionen

1. **Neue Entitätsarten:** `entities` bleibt Supertype; neue 1:1-Subtyp-Tabellen mit `entity_id` als PK/FK andocken.
2. **Neue Module/Waffen:** Neue Definitionszeilen plus ausdrückliche `slot_compatibility`; vorhandene Whitelists nicht still erweitern.
3. **Neue Schiffsvarianten:** `ship_variants` → `ship_classes` → `slots`/`default_loadouts`; Runtime-Schiffe referenzieren eine versionierte Klasse/Variante.
4. **Neue Aufträge:** `persistent_orders` als gemeinsame Basis, fachspezifische 1:1-Tabellen wie `focus_fire_orders`; Waypoints und Kommandoherkunft bleiben generisch.
5. **Neue Stationsfunktionen:** Nicht für jede Funktion eine neue physische Stationsart; `station_role_assignments` und rollenspezifische Inventare/Module/Policies verwenden.
6. **Neue Wirtschaftsgüter:** `resources` → `recipe_stacks`/`cargo_stacks`/`station_trade_offers`; Quelle und Senke sind vor Aktivierung Pflicht.
7. **Neue Policies:** Versionszeilen statt Überschreiben; laufende Trades/Transits behalten ihre gepinnte Version.
8. **Neue Buchungsarten:** Append-only Ledger mit Buchungsart und optionaler Reversal-Referenz.
9. **Optionale Shards:** Composite Keys und FKs mit `world_id`/`shard_id` von Anfang an; HQ-Eindeutigkeit gilt pro `(world_id, shard_id, sector_id)`.

## 11. Offene Spezifikationspunkte und erster Slice

| Bereich | Offener Punkt | Status |
|---|---|---|
| 30 Schiffe | Sämtliche Klassen-Hull-/Masse-/Energie-/Cargo-/Flightbudgets und realen Slotfreigaben | **K/offen/B** |
| Universalkatalog | Neue IDs, Gehäuse, U-/universelle External-Modi, M/L-Waffen und neue Flug-/Treffermechaniken | **K/offen/B** |
| Mining | Deposit-Kapazitäten, Yield-Multiplikatoren, Depletion, Respawn, Gasverdichtung | **K/offen/B** |
| Neue Güter | Volumen, Masse, Grundpreise, Legal Class, Zielbestände, Credits | **K/offen/B** |
| Rezepte | S/M-Linien, Grundbedarf versus Rezeptenergie, vollständige BOMs, Munition und Repair-Kit-Verbraucher | **K/offen/B** |
| Handel | Finale Preisformel, Rollen-/Fraktions-/Zollfaktoren, NPC-Kauflimits und Arbitragegrenzen | **K/offen/B** |
| M4 | Formations-Offsets, Abstände, Fokusfeuerprioritäten, Verstärkungslimits | **P-M4/K/offen/B** |
| M5 | Forschungskosten, Diplomatiewerte, Außenpostenbudgets, Routenpläne und Fraktionsfolgen | **P-M5/K/offen/B** |
| M6 | Unit-Caps, Offscreen-Budgets, Respawn-/Cleanup-Regeln, RNG-Algorithmen, Ereigniswahrscheinlichkeiten und Save-Format | **P-M6/K/offen/B** |
| Jumpgates | Numerische Klassen-, Transit-, Kapazitäts-, Maut-, Zoll- und Blockadenwerte | **K/offen/B** |

Der erste technische Slice sollte nicht das gesamte Modell auf einmal anlegen, sondern einen rundum prüfbaren M2-Roundtrip liefern:

1. ein Standard-Schiff mit Klassenreferenz;
2. installierte und verstaute Module;
3. Hull und Energy;
4. Cargo Stacks;
5. Hardpoint-/Waffenstate einschließlich Ammo, Charge, Cooldown und Aim;
6. Production Reservations und Pending Outputs;
7. geordnete Command Queue;
8. **Save → Load → state-equivalent ECS-Vergleich in Headless-Tests**.

Erst danach folgen Content-Migrationen und Aliase, Mining-/Deposit-Persistenz und anschließend ein autoritativer Server. Die aktuelle M2.7-Geräteabnahme bleibt davon unberührt und ist in [mvp.MD](../mvp.MD) beziehungsweise [M2-Dokumentation](m2.md) gesondert zu führen.

---

**Evidenzgrenze:** Die Modellerstellung beruhte auf Code- und Dokumentationsanalyse. Das Zielmodell ist kein PostgreSQL-, Build-, Test- oder Geräte-Laufzeitnachweis. Die aktuelle M2.7-Geräteabnahme bleibt gesondert offen.
