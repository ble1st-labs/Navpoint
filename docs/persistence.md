# SQLite-Persistenzfoundation und M2-Roundtrip

- **Status:** implementierter technischer Foundation-Slice, kein vollständiges Universum-, Handels-, Multiplayer- oder Serverfeature.
- **Verbindliches Zielmodell:** [ER-Modell](er-model.md). Dessen I-/P-/K-Bewertungen bleiben unverändert; nur die hier ausdrücklich aufgelisteten Tabellen haben einen Implementierungsnachweis.
- **Architektur:** [Architektur und Simulationsgrenze](architecture.md), [Rust-/Server-Empfehlung](rust-server-recommendation.md).

> **Lesarten:** Die Branches, Commits und Testzahlen in Abschnitten 4 und 7 sind historische Nachweise für genau diese Stände, keine aktuelle Workspace-Testzahl. Die Zusatztabellen und die F5/F9-Integration beschreiben den späteren Stand.

## 1. Physische Trennung und Content-Modus

`navpoint-persistence` ist eine eigene Workspace-Crate außerhalb von `simulation` und `game`. SQLite mit `rusqlite` und gebündeltem SQLite ist der Default. PostgreSQL ist ausschließlich über das default-aus-Feature `postgresql` verfügbar.

Ein `SqlitePersistence`-Handle öffnet drei reale Dateien:

| Datei | Inhalt |
|---|---|
| `navpoint_content.sqlite` | genau ein aktives, versioniertes M2-Content-Paket und dessen Manifest |
| `navpoint_save_<slot>.sqlite` | genau ein Save-Slot mit Runtime und gepinntem Manifest |
| `navpoint_game.sqlite` | nur lokale Infrastrukturmetadaten; kein Server und keine Multiplayer-Laufzeit |

`SqlitePaths::new` erlaubt abweichende Pfade; `SqlitePaths::in_directory` erzeugt die dokumentierten Dateinamen. Das übergeordnete Verzeichnis muss vorhanden sein.

Der implementierte Modus ist **Referenzmodus**, nicht Snapshot-Modus: Runtime-Zeilen speichern `content_id`, `content_version` und `content_hash`; `save_meta` pinnt zusätzlich `content_package_id` und `seed_version`. Beim Öffnen, Speichern und Laden wird das Content-Manifest geprüft. Beim Lesen wird jede implementierte Content-Referenz gegen das Save-Manifest validiert. Der SHA-256-Content-Hash wird deterministisch über die Content-Tabellen in Primärschlüsselreihenfolge neu berechnet. Eine Content-Datei mit mehreren gleichzeitig aktiven Paketversionen, ein „latest“-Fallback und eine stille Ummigration werden abgelehnt.

Laufzeit-`f32`-Werte werden als vier Byte große Little-Endian-Bitmuster in BLOBs gespeichert. Das erhält die aktuellen Bits einschließlich der Reihenfolge von Stacks und Consumern. Eine plattformübergreifende Bit-Identität der Simulation wird trotzdem nicht zugesagt. Prüfsummen sind Integritätsprüfungen, keine Authentifizierung gegen einen böswilligen Datenbankbesitzer.

## 2. Öffentliche API

Wichtigste Typen und Funktionen:

- `SqlitePaths::{new, in_directory}`
- `SqlitePersistence::{open, paths, content_manifest, save_m2, load_m2}`
- `SaveMetadata`, `ContentManifest`, `ContentRef`, `CommandMetadata`, `RngStreamState`
- `StableIdRegistry` mit Entity-/Schiffsmodul-/Stationsmodul-Registrierung und Lookup
- `capture_m2_snapshot`, `M2Snapshot` für unabhängige state-equivalent Vergleiche
- `SaveReceipt`, `LoadedM2`, `PersistenceError`
- `CONTENT_TABLES`, `SAVE_TABLES`, `INFRASTRUCTURE_TABLES`, `IMPLEMENTED_CONTENT_TABLES`, `IMPLEMENTED_RUNTIME_TABLES`, `SCHEMA_VERSION`, `MIGRATION_ID`
- nur mit Feature `postgresql`: `PostgresConfig`, `PostgresAdapter`, `PostgresDatabaseRole`

Es werden keine SQL-Verbindungen aus dem Handle herausgereicht. `save_m2` liest vor dem Commit den Snapshot aus SQLite zurück und vergleicht ihn mit dem ECS-Snapshot. `load_m2` baut zunächst eine temporäre World auf, erfasst sie erneut und ersetzt die Ziel-World erst nach erfolgreichem Vergleich. Fehler lassen die Ziel-World unverändert.

## 3. Exakte Schemaabdeckung

Migration `0001_er_foundation` (`SCHEMA_VERSION = 1`) erzeugt alle **98 eindeutigen Tabellennamen** aus `docs/er-model.md`. Hinzu kommen die internen Tabellen `persistence_migrations` und `persistence_table_status`; sie sind nicht in den 98 Fachtabellen gezählt. `persistence_table_status` unterscheidet `implemented_m2_content`, `implemented_m2_runtime`, `foundation_only`, `implemented_metadata`, `future_empty` und `unimplemented_empty`.

| Physische Rolle | Fachtabellen in dieser Datei | M2-Daten | Nur Foundation/Metadaten | Leer |
|---|---:|---:|---:|---:|
| Content | 24 | 12 Content-Tabellen | 1 Manifest | 11 |
| Save | 74 | 22 Runtime-Tabellen | 1 RNG-Foundation + 1 Manifest | 50 |
| Infrastruktur | 3 | 0 | 1 Manifest | 2 |
| **Eindeutig über alle Rollen** | **98** | **34** | **1 RNG + 1 Manifest** | **62** |

`content_package_manifest` existiert physisch in allen drei Dateien, wird eindeutig aber nur einmal gezählt. `faction_definitions` existiert als leere Content-/Save-Rollentabelle und wird ebenfalls eindeutig nur einmal gezählt. Von den 62 leeren eindeutigen Tabellen sind 61 `future_empty`; `station_trade_offers` ist ausdrücklich `unimplemented_empty`.

### 3.1 Implementierte M2-Content-Tabellen (12)

`resources`, `module_definitions`, `weapon_definitions`, `flight_profiles`, `engine_profiles`, `ship_classes`, `slots`, `slot_compatibility`, `default_loadouts`, `default_loadout_entries`, `recipes`, `recipe_stacks`.

Die Seeds stammen direkt aus den aktuellen statischen Simulationsdefinitionen: 3 Ressourcen, 18 Module, 2 Waffen, 3 Flight-/Engine-Profile und Schiffsklassen, interne Slots und Hardpoints samt Kompatibilität, 3 Standard-Loadouts mit 15 Einträgen sowie `alloy_from_ore` mit Input/Output. Konzeptkataloge werden nicht als aktivierte Seeds eingefügt.

### 3.2 Implementierte M2-Runtime-Tabellen (22)

`save_meta`, `legacy_id_mappings`, `sectors`, `entities`, `ships`, `ship_state`, `control_state`, `npc_motion_state`, `ship_modules`, `station_modules`, `weapon_runtime`, `production_runtime`, `production_reservations`, `pending_outputs`, `cargo_holds`, `cargo_stacks`, `energy_states`, `energy_allocations`, `stations`, `station_hull`, `station_inventories`, `command_queue`.

Dazu kommt `rng_streams` im ursprünglichen M2-Snapshot als **`foundation_only`**: Diese Zeilen bilden ausdrücklich übergebene Snapshot-Metadaten ab. Später kamen kontrollierte Zufallsquellen für SplitMix64-Trefferwürfe und `NpcRandomNav` hinzu; die Trefferzufallzustände stehen in den unter 3.8 genannten Zusatztabellen `hit_random`, `projectile_luck` und `sustained_beam_luck`.

`content_package_manifest` ist **`implemented_metadata`**, aber kein M2-Spielinhalt.

Außerhalb der versionierten Migration liegen Zusatztabellen, darunter seit den eigenständigen Containern:

- `freight_containers`: eine Zeile je Außencontainer mit `container_id`, Sektor, Größe, Ort und Phase. `towed_by` nennt das Schiff, das ihn gerade zieht oder trägt (kein Eigentümer), `stored_sector`/`stored_npc` den NPC eines nicht geladenen Sektors.
- `freight_container_cargo`: die Ladung je Container in Stapelreihenfolge.
- `freight_terminal_state`: nur für Container in der Obhut eines Frachtterminals: Zustand (einlagern, gelagert, ausgeben, bereitgestellt), Stationsart, Zelle, Viertel und das wartende Schiff. Die Wege der Strahlen werden nicht gespeichert, sondern nach dem Laden neu erprobt.
- `terminal_stock`: der Warenbestand je Sektor und Station mit Terminal.
- `installation_state`: je beschädigter oder gefechtsbereiter Station Trefferpunkte und Turmzustand (Richtung, Ladung, Cooldown, Munition). Schlüssel sind Sektor, Stationsart und Lage, weil es Baken mehrfach gibt. Die Ziele wählen die Türme nach dem Laden neu.
- `installation_grievance`: die Schiffe, auf die eine Station schießt, mit der Restzeit.

`cargo_holds` eines Schiffs enthält nur noch den Rumpfraum. Ältere Spielstände, in denen die Container zum Laderaum zählten, werden beim Laden abgewiesen (`DerivedStateMismatch`); die App meldet das und bittet um erneutes Speichern. `ship_container_state` wird nicht mehr beschrieben. Die PostgreSQL-Variante kennt die Zusatztabellen nicht.

### 3.3 Leere Content-Tabellen (10 plus gemeinsame Fraktionstabelle)

`ship_variants`, `deposit_types`, `mining_module_yields`, `station_type_definitions`, `gate_class_definitions`, `gate_link_types`, `gate_link_type_compatibility`, `formation_definitions`, `research_definitions`, `research_links`.

Zusätzlich ist `faction_definitions` in Content und Save leer.

### 3.4 Leere Save-Tabellen (49 plus gemeinsame Fraktionstabelle)

`schema_migrations`, `deposit_instances`, `mining_runtime`, `station_trade_offers`, `credit_accounts`, `trade_transactions`, `trade_ledger_entries`, `persistent_orders`, `order_waypoints`, `fleets`, `fleet_memberships`, `focus_fire_orders`, `reinforcement_requests`, `contracts`, `passengers`, `contract_items`, `faction_reputation`, `faction_research`, `diplomacy_relations`, `diplomacy_events`, `outposts`, `trade_routes`, `trade_route_legs`, `faction_consequences`, `npc_identities`, `npc_lifecycle_events`, `simulation_presences`, `offscreen_states`, `economy_ticks`, `random_events`, `station_complexes`, `station_role_assignments`, `passenger_services`, `sector_hq_policies`, `faction_hq_policies`, `police_jurisdictions`, `defense_assignments`, `fleet_base_assignments`, `gate_endpoints`, `gate_links`, `gate_runtime`, `gate_queue_entries`, `gate_transits`, `gate_transit_bookings`, `customs_rules`, `customs_inspections`, `toll_rules`, `blockades`, `gate_permissions`.

Zusätzlich ist `faction_definitions` leer. `station_trade_offers` bleibt leer, weil aktuelle Offers aus `StationInventory`/`StationTrade` abgeleitet werden; diese Quellkomponenten werden in `station_inventories` gespeichert. Persistente Preise, Credits und Angebote sind nicht implementiert.

### 3.5 Leere Infrastruktur-Tabellen (2)

`world_registry`, `transfer_manifest`.

Es gibt keine Serverweltregistrierung, keinen Export-/Import-Cutover und keinen Multiplayer-Runtime-Pfad.

### 3.6 Schiffs-Fixwerte (`ship_stats`, Content-Datei)

Die Content-Datei enthält zusätzlich die Tabelle `ship_stats`: eine Zeile je Schiff aus `design.md` §3.1 mit `asset_id` (Schlüssel), `name`, `size`, `ship_class_id`, `hull_max`, `cargo_hull_volume` und `shield_max`. Bedeutung und Werte stehen in [Fixwerte der Schiffe](ship-stats.md).

Die Baukosten stehen ebenso außerhalb von Migration und Content-Hash in `ship_build_costs` und `ship_build_times`; sie werden bei jedem Öffnen aus der Simulation neu geschrieben (nur SQLite). Mit den Klassen für alle Schiffe hat sich der Content-Hash geändert; frühere Hashes stehen weiter in `RELEASED_CONTENT_HASHES`, eine bestehende Content-Datenbank behält ihren Stand.

- Sie liegt **außerhalb der versionierten Migration und außerhalb des Content-Hashs**. Spielstände pinnen diesen Hash; gehashte Zeilen würden jeden vorhandenen Spielstand aussperren.
- Sie ist nur ein Abbild von `SHIP_STATS` und wird nach der Content-Prüfung bei jedem `open` in einer Transaktion neu geschrieben. So bekommen auch schon befüllte Content-Dateien die Werte, und von Hand geänderte Zeilen werden zurückgesetzt.
- Sie zählt nicht zu den 98 Fachtabellen und steht nicht in `persistence_table_status`.
- Die PostgreSQL-Variante befüllt keinen Content (nur Migrationen) und kennt die Tabelle deshalb nicht.

Belegt durch `crates/persistence/tests/ship_stats.rs`: unveränderter Content-Hash, Befüllen einer Content-Datei ohne die Tabelle und Laden des zuvor gespeicherten Standes.

### 3.7 Ausrüstung (`equipment.rs`)

- **Spielstand:** `ship_equipment_state` hält je Schiff die freien U-Plätze, das Täuschkörpermagazin, die Abklingzeit und den angefangenen Täuschkörper. Die Tabelle liegt wie die anderen Zusatztabellen neben der Migration; ein Stand ohne Zeile bekommt beim Laden die Standardbelegung. Hardpoint-Module (etwa die Bergbaulaser des Dachs) stehen weiter in `ship_modules`. Schiffe in inaktiven Sektoren sind NPCs, ihre Belegung ändert sich nie und wird beim Einlagern nicht mitgeführt.
- **Content-Datei:** `ship_equipment` (U-Plätze, Standardbelegung, Scanner, Werfer und Magazin aller Schiffe), `utility_equipment` (Werte je Modul und Größe, Spalte `effective` für schon wirksame Module) und `decoy_ammunition`. Wie `ship_stats` außerhalb von Migration und Content-Hash, bei jedem `open` neu geschrieben, nur in SQLite.

Belegt durch `crates/persistence/tests/equipment.rs`.

### 3.8 Waffen (`catalog.rs`, `combat.rs`)

**Content-Datei.** Vier Tabellen, wie `ship_stats` außerhalb von Migration und Content-Hash, bei jedem `open` neu geschrieben, nur in SQLite:

| Tabelle | Inhalt |
|---|---|
| `weapon_catalog` | jede Waffe in jeder Variante und Größe mit allen Werten aus `universal-loadouts.md` §4 (Munition, Schadensart und -faktoren, Reichweite, Geschossart und -tempo, Umkreis, Effekt, Förderung, Energie) |
| `weapon_modules` | die Module, die diese Waffen tragen, mit Masse, Hülle, Grundlast und zulässigen Fassungsarten |
| `ammunition_definitions` | die 24 Sorten aus `trade-concept.md` §3.2 mit Packung, Preis, Material und Nachfertigungsrate |
| `damage_types` | Faktoren gegen Schild und Hülle |

Die gehashten Tabellen `weapon_definitions` und `module_definitions` einer vorhandenen Content-Datei bleiben unverändert. Vollständig ist der Katalog dort also nur in den vier Tabellen oben.

**Spielstand.** Zusatztabellen neben der Migration; fehlende Zeilen bedeuten den Grundzustand, alte Stände bleiben ladbar:

| Tabelle | Inhalt |
|---|---|
| `ship_turret_mode` | Turmmodus je Schiff, nur wenn nicht `defend` |
| `ship_attackers` | wer das Spielerschiff getroffen hat, mit Restzeit |
| `combat_effects` | Restzeiten von Schild-, Turm- und Antriebsausfall und Verlangsamung, auch für Stationen |
| `sustained_beams` | laufende Dauerstrahlen |
| `weapon_runtime_progress` | angefangene Munitionscharge, Bergbaurest und ein zugewiesenes Ziel auf einer modellierten Station |
| `inactive_hardpoint_progress` | Charge und Bergbaurest der NPC-Fassungen inaktiver Sektoren |
| `projectile_counter` | Zähler für Geschosse und Salven |
| `projectiles` | fliegende Geschosse und liegende Minen mit Besitzer, Waffe, Ziel, Lage, Richtung, Schaden, Trefferpunkten und Restzeit, auch in inaktiven Sektoren (`sector` = `-1` im geladenen Sektor) |
| `decoys` | brennende Täuschkörper mit Besitzer, Salve, Lage, Tempo und Restzeit, ebenso je Sektor |

Waffe und Munitionsstand je Fassung stehen weiter in `ship_modules` und `weapon_runtime`, die Täuschkörper in `ship_equipment_state`. Ein wartendes `SetTurretMode` steht in `command_queue` (Modus in der Spalte `definition_id`). Modellierte Stationen haben keine stabile ID; Verweise auf sie nennen Sektor, Art und Lage (`@station:…`). Ein zugewiesenes Ziel, das es nicht mehr gibt, wird als kein Ziel gespeichert.

In einem inaktiven Sektor läuft für Geschosse, Minen und Täuschkörper nur die Lebensdauer ab; nichts bewegt sich und nichts trifft. Bei der Rückkehr liegen die Minen noch da. Schiffe und Stationen dieses Sektors werden bis dahin über ihren Platz im gespeicherten Sektor benannt.

**Trefferzufall** (`universal-loadouts.md` §4.7): `hit_random` hält den Zustand des Zufallsgenerators, `projectile_luck` und `sustained_beam_luck` den Wurf eines fliegenden Geschosses beziehungsweise laufenden Dauerstrahls. Alle drei sind Zusatztabellen ohne Migration; Zeilen entstehen nur nach dem ersten Wurf. Ein Stand ohne sie lädt mit dem Startwert, seine Geschosse und Strahlen treffen wie zuvor.

**Nicht gespeichert:** die selbst gewählten Ziele (`auto_target`), die sichtbaren Impulse der Bergbaustrahlen und die Marke `Hostile`. Der Schildstand steht in eigenen Tabellen (3.16).

**Content-Hash.** Eine Content-Datei wird nie neu befüllt und behält ihren Hash. Trifft ein Spielstand auf eine Datei mit anderem Hash (etwa nach Verlust und Neuanlage), wird er geladen, wenn sein Hash in `RELEASED_CONTENT_HASHES` (`content.rs`) steht, und gehört danach zur vorhandenen Datei. Ebenso wird ein älteres Manifest in der Infrastruktur-Datei ersetzt. Unbekannte Hashes werden weiter abgewiesen. **Jede Änderung am Seed (auch an Waffenwerten) braucht einen neuen Eintrag**; ein Test erinnert daran.

**Zusätzliche Fassungen.** Bekommt eine Schiffsklasse neue Fassungen (stets am Ende ihrer Liste), lädt ein älterer Stand sie leer; Module und Munition der vorhandenen bleiben.

Belegt durch `crates/persistence/tests/weapon_state.rs`, darunter Dateien aus dem Stand vor dem Waffenkatalog (`tests/fixtures/pre_weapons/`) und ein Holk-Stand mit drei Fassungen (`tests/fixtures/holk_three_mounts/`), sowie durch `ordnance_state.rs` für Geschosse, Minen und Täuschkörper.

### 3.9 Reaktoren (`reactors.rs`, `revision.rs`)

- **Content-Datei:** `reactor_modules` (jede Variante und Stufe mit Größe, Masse, Hülle, Energie), `ship_reactors` (Anzahl, Stufe und Deckel aller Schiffe) und `station_reactors` (Anzahl, Stufe, Energie und Hülle je modellierter Station). Wie `ship_stats` außerhalb von Migration und Content-Hash, bei jedem `open` neu geschrieben, nur in SQLite.
- **Spielstand:** Die eingebauten Reaktoren stehen als Module in `ship_modules`, ein wartendes `SwapReactor` in `command_queue`. `save_rules` hält die Balance-Revision. Ein Stand ohne Zeile stammt aus der Zeit vor den Reaktoren und wird beim Laden übernommen ([reactors.md](reactors.md) §7).

Belegt durch `crates/persistence/tests/reactors.rs` und `weapon_state.rs`.

### 3.10 Güter und Stationsrezepte (`trade.rs`)

**Content-Datei.** Drei Tabellen nach [Handelskonzept](trade-concept.md) §8.1, wie `ship_stats` außerhalb von Migration und Content-Hash, bei jedem `open` in einer Transaktion neu geschrieben, nur in SQLite. Sie sind ein Abbild von `GOODS` und `STATION_RECIPES` der Simulation; vorhandene Dateien bekommen sie beim Öffnen, von Hand geänderte Zeilen werden zurückgesetzt.

| Tabelle | Inhalt |
|---|---|
| `trade_goods` | `good_id` (Schlüssel), `name`, `tier`, `unit_volume`, `unit_mass`, `storage`, `restricted`, `base_price`; 62 Güter einschließlich der 24 Munitionssorten |
| `station_recipes` | `recipe_id` (Schlüssel), `station`, `line_group`, `output_kind` (`good`, `module`, `reactor`), `output_id` (Gut, Modulfamilie oder Reaktor-Modul-ID), `output_size` (`s`, `m`, `l`, nur bei `module`), `quantity`, `seconds`, `energy_per_second`; 159 Rezepte |
| `station_recipe_inputs` | `recipe_id`, `good_id`, `quantity`; Schlüssel aus den ersten beiden, mit Fremdschlüsseln auf die zwei Tabellen oben |

Die Lagerbestände und die Produktion stehen im Spielstand (3.13). Auftragsbrett und Frachter sind in 3.14 beschrieben; Credits, Preise sowie Kaufen und Verkaufen sind weiterhin nicht implementiert. Die gehashten Tabellen `resources`, `recipes` und `recipe_stacks` gehören nicht dazu.

Belegt durch `crates/persistence/tests/trade.rs`; die Werte selbst prüft `crates/simulation/tests/trade_data.rs` gegen die Tabellen des Dokuments.

### 3.11 Bauplätze (`construction.rs`)

**Save-Datei.** Tabelle `build_sites`, beim Öffnen angelegt und nur mit Zeilen in die Prüfsumme gerechnet; ältere Stände laden unverändert und ohne Bauplätze. Schlüssel: Sektor, Erbauer (Index in `DockKind::ALL`), Position des Erbauers und Docknummer; dazu Produkt (`ship:<Klasse>` oder `station:<Index>`), geliefertes Material, Phase mit Zählerstand sowie Lage des Produkts. Phasen: `0` sammelt, `1` baut (Zählerstand: Schritte), `2` gehalten, `3` wird gezogen (Zählerstand: Auslieferungsplatz + 256 × Abschnitt), `4` liegt (Zählerstand: Platz). Ein Schiff, das sein Dock verlassen hat, steht mit der Docknummer *Zahl der Docks + Platz* in der Zeile. Die Strahlen an fertigen Schiffen werden nicht gespeichert. Laden lehnt Zeilen ab, die keine Regel erzeugt, auch zwei Schiffe auf einem Platz. Die Befehle `order_build`, `deliver_build_material` und `cancel_build` stehen wie die übrigen in `command_queue`. Eine fertig gebaute Station braucht keine eigene Zeile: sie entsteht beim Laden aus den Docks der Schiffe.

Die Content-Datei hat neben den Schiffstabellen auch `station_build_costs` und `station_build_times`. Die vier Baugüter sind als Frachtklassen Teil der gehashten Tabelle `resources`; der neue Content-Hash steht zusätzlich in `RELEASED_CONTENT_HASHES`. Seit der Stationswirtschaft ist jedes der 62 Güter eine Frachtklasse in `resources`, mit einem weiteren Hash in der Liste.

Belegt durch `crates/persistence/tests/construction.rs`.

### 3.12 Verlassene Schiffe (`moorings.rs`)

**Save-Datei.** Verlassene eigene Schiffe werden wie das gesteuerte gespeichert; die Tabelle `moored_ships` (`ship_id`, `sector`) sagt, welche es sind. Sie wird beim Öffnen angelegt und nur mit Zeilen in die Prüfsumme gerechnet. Die Befehle `take_over_ship` und `board_ship` stehen in `command_queue`. Die App registriert beim Speichern für jedes weitere eigene Schiff eine ID und stellt beim Laden alle wieder her.

Belegt durch `crates/persistence/tests/construction.rs` und `crates/game/src/save_load.rs`.

### 3.13 Stationswirtschaft (`industry.rs`)

**Save-Datei.** Die Bestände aller Güter stehen in `terminal_stock`. Vier Tabellen kommen dazu, beim Öffnen angelegt und nur mit Zeilen in die Prüfsumme gerechnet:

| Tabelle | Inhalt |
|---|---|
| `industry_clock` | eine Zeile: gelaufene Sekunden und Schritte in der laufenden Sekunde |
| `industry_lines` | je belegter Linie Sektor, Stationsart, Liniennummer, `recipe_id` und Restzeit in Sekunden |
| `miner_delivery` | die belieferte Station eines Schürfers im geladenen Sektor (`entity_id`) |
| `inactive_miner_delivery` | dasselbe für verpackte Sektoren (`numeric_sector_id`, `npc_ordinal`) |

Ein älterer Stand hat keine Uhr und lädt ohne `Industry`; die App beginnt die Wirtschaft dann neu, der Werftbestand bleibt. Laden lehnt Linien ab, deren Rezept nicht zur Station und Liniengruppe passt. Belegt durch `crates/persistence/tests/industry.rs`.

### 3.14 Aufträge und Flüge (`flights.rs`)

`flight_boards`, `flight_orders`, `flight_haulers`, `flight_hauler_orders`, `flight_hauler_moves`, `flight_ships` und `flight_traders` halten das Auftragsbrett, die Frachter samt Phase, Fortschritt und laufendem Containertausch, ihre Schiffe (auch Wracks) und die `NpcTrader` des geladenen Sektors. Reservierte Ware steht in den Aufträgen. Ein Auftrag des Spielers steht wie die übrigen in `flight_orders`, mit seiner Frist und der Nummer seines Containers; der Container samt Inhalt und laufendem Zug ist ein gewöhnlicher Frachtcontainer. Wartende Befehle `accept_order` und `return_order` stehen in `command_queue` (Schiff, dazu die Auftragsnummer in `slot_ordinal`). Die Tabellen gehen nur in die Prüfsumme ein, wenn sie Zeilen haben; ein älterer Stand lädt ohne sie, und die App setzt ein leeres Brett und die Frachterflotte neu an. Nicht gespeichert wird, was sich neu ergibt: die Halteplatzpläne, die Darstellung der Strahlen und die Ziele der Feuerleitung. Belegt durch `crates/persistence/tests/flights.rs`: Geladen und ungespeichert laufen in jeder Frachterphase gleich weiter, ebenso ein Auftrag des Spielers vom Annehmen bis zur Lieferung.

### 3.15 Befehle (`fleet_orders.rs`)

**Save-Datei.** `fleet_state` hält die nächste Schiffs- und Wartenummer, `ship_fleet_orders` je Schiff (`ship_id`) und `inactive_fleet_orders` je NPC eines verpackten Sektors (`numeric_sector_id`, `npc_ordinal`) Haltung, Warteschlange mit Fortschritt, Halteposition, Liege- oder Halteplatz und laufende Reaktion, als Zahlenfolge mit den Gleitkommawerten als Bitmustern. Ein wartendes `Fleet`-Kommando steht in `command_queue`. Die Tabellen gehen nur mit Zeilen in die Prüfsumme ein; ein älterer Stand lädt ohne Befehle. Eine laufende Frachtfahrt (`HaulWork`: Phase, Fahrtabschnitt, Aufträge, bewegte Container) hängt hinter den Befehlen des Schiffs, dann unter Satzversion 2; ältere Sätze laden unverändert. Die App übernimmt `ShipOrders` und `FleetCounter` beim Laden (`save_load.rs`). Belegt durch `crates/persistence/tests/fleet_roundtrip.rs` und `tests/economy_orders.rs`.

### 3.16 Schilde (`shields.rs`)

**Save-Datei.** `ship_shields` (`ship_id`) und `inactive_ship_shields` (`numeric_sector_id`, `npc_ordinal`) halten Ladung und Wartezeit bis zum Nachladen, nur für nicht volle Schilde. Alles andere ergibt sich aus dem Schiff. Ohne Zeile ist ein Schild voll, so laden ältere Stände. Belegt durch `crates/persistence/tests/fleet_roundtrip.rs`.

## 4. Tatsächlich geprüfter M2-Roundtrip

Die Headless-Tests verwenden echte temporäre SQLite-Dateien und ein Standard-Schiff im aktuellen Sektor. Der komplexe Test verändert und vergleicht unter anderem:

- Klassenreferenz, Position, Velocity, Heading, Activity, Player-/NPC-Marker und Registry-Reihenfolgen;
- installierte und verstautere Module einschließlich lokaler Zähler und Stowed-`installed_index`;
- Hull, abgeleitete Masse-/Kapazitäts-Prüfwerte, gespeicherte Energie, letzte Ledger-Werte und geordnete Energy-Consumer;
- Cargo-Stacks und Stationsinventar-/Transferrechte;
- leere und besetzte Hardpoints sowie Station Defense mit Target, Auto-Acquire, Enable, Trigger, Aim, Ammo, Charge und Cooldown;
- einen separaten verstauten Waffen-Snapshot und den gleichzeitig leeren aktuellen Mount;
- Repair-Target, Production Progress/Energy/Flags, reservierte Inputs auf einer Station und Pending Outputs auf einer anderen;
- 17 Commands in 16 Varianten mit FIFO-Sequenz, Pre-/Post-Station-Phase, stabilen Referenzen und Payload-Hash;
- zwei ausdrücklich nur als Metadaten behandelte RNG-Streams;
- Save-Tick, Fixed Delta, Schema-/Content-Versionen, Hashes, Migration-Metadaten und Runtime-Prüfsumme.

Der Test vergleicht den vollständigen öffentlichen `M2Snapshot` vor und nach dem Load, prüft zusätzliche ECS-Felder direkt und speichert den geladenen Zustand erneut. Die zweite Runtime-Prüfsumme muss identisch sein. Weitere Tests decken Migrationen, alle 98 Tabellennamen, leere Zukunftstabellen, idempotentes Reopening, Content-Versions-/Hash-Konflikte, manipulierte Content-Rows, fehlende stabile IDs und atomare ID-Registrierung ab.

Stabile Text-IDs sind Pflicht. Fehlende Mappings führen zum Abbruch; es gibt keinen Fallback auf Bevy-`Entity`-Bits. Lokale Stations- und Modul-`u64`-Werte werden ausschließlich als ausdrücklich benannte Legacy-Mappings geführt, nicht als runtime FKs. Hardpoint-Identitäten werden über Content-`slot_id` aufgelöst; Ordinale dienen nur der deterministischen Reihenfolge.

## 5. Bewusste Grenzen und nicht implementierte Verhalten

1. **Zukunftstabellen:** Alle in Abschnitt 3.3–3.5 genannten Tabellen haben kein Seed- oder Runtime-Repository und bleiben leer. Strukturierte Konzeptwerte sind dort nur typisierte BLOB-/Text-Felder; ihre fachlichen Regeln und sämtlichen künftigen Constraints sind nicht implementiert.
2. **Migrationen:** Nur Baseline Version 1 ist implementiert. `schema_migrations` für Save-/Content-Transformationen, Aliase, Datenmigrationen und Export-/Import-Cutover bleiben leer beziehungsweise offen. `persistence_migrations` belegt nur die angewendete Datenbank-Baseline.
3. **Content-Modi:** Nur Referenzmodus mit genau einem Paket pro Content-Datei. Snapshot-Modus, mehrere aktive Versionen pro Datei und Konzeptpakete sind nicht implementiert.
4. **RNG:** Der ursprüngliche M2-Snapshot persistiert nur Metadaten. SplitMix64-Trefferzufall und `NpcRandomNav` sind später mit kontrolliertem Zustand ergänzt worden; ein universelles deterministisches Replay über alle Systeme und Plattformen wird nicht zugesagt.
5. **Commands:** FIFO und Payload-Hashes sind persistiert; eine Unique-Idempotency-Constraint existiert. Exactly-once-Ausführung, Retry-Results, Receipts und Drain-Offsets der Simulation sind nicht implementiert. `CommandResults`, `SimulationEvents` und `CombatEvents` müssen vor dem Speichern leer/gedrained sein und werden nicht persistiert.
6. **Tick-Integration:** Der Tick wird von `SaveMetadata` übergeben und zurückgegeben. Die Simulation besitzt keinen persistenten Tick-Zähler; die Crate registriert kein System und schreibt niemals pro Tick. Command-Metadaten müssen vom Aufrufer in derselben Reihenfolge wie die Queue gepflegt werden.
7. **Sektorform:** Der ursprüngliche komplexe M2-Roundtrip verwendet die Legacy-Form mit einem Spieler, drei Stationen und zwei NPCs. Der Snapshot erfasst dynamische Registry-Einträge und validiert deren zusammenhängende Ordinale, nicht eine feste Stations- oder NPC-Zahl. Weitere Roundtrips decken dynamische Schiffe, Sektoren und Flottenzustand ab; die historischen Testumfänge sind in Abschnitten 4 und 7 von ihren späteren Ergänzungen zu unterscheiden.
8. **Handel und Konzeptsysteme:** Die vollständigen M3–M6-Meilensteine sind nicht implementiert; einzelne Flottenbefehle und ihre Persistenz existieren bereits. Prices, Credits und das Vertragssystem fehlen weiterhin. Auftragsbrett, Frachter, Mining, Gas und Jumpgates sind integrierte Systeme mit eigenen Nachweisen und teils eigenen Zusatztabellen. Abgeleitete preisfreie Offers werden nicht in `station_trade_offers` dupliziert.
9. **PostgreSQL:** Feature und Migrationsdateien sind compile-geprüft. `connect_explicit` ist die einzige Netzwerkmethode; es gibt keinen Pool, Server oder normalen Verbindungsaufruf. Es gab keinen PostgreSQL-Laufzeittest, keine TLS-/Produktionshärtung und keinen Multiplayer-Test.
10. **Android:** Gebündeltes SQLite vermeidet eine externe SQLite-Systemabhängigkeit. Ein Android-Build oder Gerätetest ist durch diese Headless-Nachweise nicht erbracht.
11. **UI:** `game` ist über `save_load.rs` auf die Crate verdrahtet; **F5** speichert und **F9** lädt. UI-Systeme erhalten keine eigene SQL-Verbindung, und es gibt weiterhin keine Datenbankschreibzugriffe pro 60-Hz-Tick.
12. **Datenverlust bei Migrationsfehlern:** Trifft `save_game_to` beim Öffnen auf `PersistenceError::Migration`, löscht der aktuelle Pfad die Content-, Save- und Infrastruktur-Datenbank einschließlich `-wal`-, `-shm`- und `-journal`-Sidecars und öffnet sie anschließend neu. Das ist Ersatz, keine datenerhaltende Migration. Vor F5 ist ein externes Backup erforderlich; ein sicherer Migrations-/Wiederherstellungspfad bleibt offen.

## 6. Integrationshinweise für die App-Anbindung

1. `navpoint-persistence` nur in der Backend-/App-Schicht referenzieren, nicht in `simulation`; keine SQL-Verbindung an UI-Systeme reichen.
2. Vor dem ersten Speichern für jede Entity und Modulinstanz dauerhafte Text-IDs registrieren. Niemals `Entity::to_bits`, Stations-`id` oder Modul-`u64` als neue öffentliche ID verwenden.
3. Save/Lade-Aufrufe ausdrücklich an einer vollständigen 60-Hz-Tickgrenze und außerhalb von `FixedUpdate`-Datenbankschreibern aufrufen. Vorher `CommandResults`, `SimulationEvents` und `CombatEvents` drainen.
4. `SaveMetadata.tick` selbst fortschreiben. `command_metadata` beim Enqueue/Dequeue synchron mit `CommandQueue` führen; nach einem Simulationsschritt mit geleerter Queue auch die Metadaten leeren. `LoadedM2.metadata` nach dem Laden behalten.
5. Content-, Save- und Infrastruktur-Dateien gemeinsam versionieren und **extern backuppen**, besonders vor F5 wegen des destruktiven Migrationsfehlerpfads in 5.12. Bei `ContentVersionMismatch`, `ContentHashMismatch` oder `ChecksumMismatch` nicht still auf einen anderen Content-Stand laden.
6. PostgreSQL nicht als stillen Fallback aktivieren. Ein späterer Server benötigt eigene Autorisations-, TLS-, Backup-, Recovery- und Laufzeittests.

## 7. Verifikation

Auf dem Persistenz-Branch `34dfb36` wurden folgende Befehle erfolgreich ausgeführt:

```text
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo check -p navpoint-persistence --features postgresql --locked
cargo clippy -p navpoint-persistence --all-targets --features postgresql --locked -- -D warnings
```

`cargo test --workspace --locked` umfasst elf erfolgreiche Persistence-Tests sowie alle vorhandenen Simulation- und Game-Tests. Die beiden optionalen PostgreSQL-Kommandos sind ausschließlich Compile-/Clippy-Nachweise. Es wurden kein PostgreSQL-Laufzeittest, kein Android-APK-Build und kein Android-Gerätetest ausgeführt.

Auf dem Integrationsbranch `integration/sqlite-model-viewer` wurden dieselben Format-, Build-, Test- und Clippy-Kommandos einschließlich beider optionaler PostgreSQL-Checks erneut erfolgreich ausgeführt. Das integrierte Workspace-Ergebnis sind **22 Test-Suites mit 192 bestandenen Tests und keinem Fehlschlag**. Der Schema-Test assertiert zusätzlich die eindeutigen Statuszahlen: 12 M2-Content-, 22 M2-Runtime-, eine Metadaten-, eine RNG-Foundation-, 61 `future_empty`- und eine `unimplemented_empty`-Tabelle, zusammen 98. Auch dieser Lauf ist kein PostgreSQL-Laufzeit- oder Android-Nachweis.
