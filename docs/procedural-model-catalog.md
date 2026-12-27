# Prozeduraler Schiff- und Waffenmodellkatalog

- **Status:** Rendering-/Viewer-Katalog mit Headless-Tests und manuellem Desktop-Test. Alle 30 Schiffskonzepte und alle neuen universellen Waffenmodelle bleiben **Concept**, nicht implementierte Spielmechanik.
- **Umfang:** 33 kanonische Schiffseinträge und 28 kanonische Waffenmodell-Einträge, insgesamt 61 Einträge. Lookup-Aliase erzeugen keine zusätzlichen Identitäten.
- **Technik und Scope:** Dieser aktive Rust-/Bevy-Viewer erzeugt seine Meshes zur Laufzeit aus Parametern, ohne Binärassets oder neue Abhängigkeiten. Archivierte und künftige Blender-/GLB-Assets unter `assets/` sind ein separater Bestand und werden durch diesen Katalog nicht als integriert oder laufzeitverifiziert ausgegeben.
- **Architekturgrenze:** `crates/game/src/model_catalog/` enthält nur Darstellung und Metadaten. Es werden keine Simulationsentitäten erzeugt, keine Module gemountet, keine Ziele gewählt und keine Waffen abgefeuert.
- **Nachweisgrenze:** Die automatisierten Tests sind Headless-/ECS- und Mesh-Daten-Tests. Startmenü, Einstellungen und Viewer wurden zusätzlich auf dem Desktop visuell geprüft; ein Android-/Touch-Gerätetest wird nicht behauptet.

## 1. Abdeckung und Lücken

| Bereich | Dokumentierter Umfang | Katalog | Fehlend |
|---|---:|---:|---|
| Konzeptschiffe | 30 Schiffe in 12 Klassen | 30/30 in 12/12 Klassen, alle `Concept` | Keine |
| Vorhandene M2-Schiffsklassen | Standard, Scout, Hauler | 3/3, alle `Implemented` als M2-Klassen | Keine |
| Universelle Waffenfamilien/-größen | 9 Familien × S/M/L = 27 Zellen | 27/27 Zellen | Keine |
| Dokumentierte Fixed-Pulse-S-Gehäusealternative | H40 zusätzlich zu H50 | 1 zusätzliches, separat adressierbares Gehäusemodell | Keine |
| Vorhandene M2-Waffen | `fixed_pulse`, `turret_pulse` | 2/2 als kanonische IDs; universelle S-Namen als Aliase | Keine |

**Fehlende Schiffe: keine. Fehlende dokumentierte Waffenfamilien oder -größen: keine.**

Nicht zum angefragten Schiff-/Waffenmodellumfang gehören die Core- und Rollenmodule aus `docs/universal-loadouts.md` §§2–3. Missile-Nutzlast-tags (`Standard`, `Tiefe`, `Flächenabwehr`, `Salve`) sind laut Quelle ausdrücklich keine Größen und erhalten daher keine zusätzlichen Schein-Gößenmodelle. Gameplay-Mounting, Feuerlogik, Raketenflug, Utility-Mechaniken und Klassenbudgets sind ebenfalls nicht Bestandteil dieses Katalogs.

## 2. Geprüfter Quellenstand

SHA-256 des bei der Implementierung gelesenen Ausgangsstands:

| Quelle | SHA-256 |
|---|---|
| `docs/ship-concepts.md` | `bdf00e63fe348d5022bd388066c70d4bbebb6a56caa1d0613aba5a7f1fb00806` |
| `docs/universal-loadouts.md` | `79ca4aec63c7a48cc97c922341bb6f200b595e218a759f34fc55bd938b331ac2` |
| `crates/simulation/src/definitions.rs` | `daaaa4df587d8446e87b37c1238f8e04156d3757ece8a62fd31927a553df3d01` |
| `crates/game/src/models.rs` | `7c7826e08fadf533c075d509f31a94c09b077ad8f2850e2a59e340e1bed79947` |
| `crates/game/src/hardpoint_view.rs` | `54999301afb486673e7c344c0ddfaff7bd3f94558c4514fe334c6d4ef751834e` |

Quellenkürzel in den Inventurtabellen:

- **SC-n:** `docs/ship-concepts.md`, Abschnitt *n* und die in der Zeile genannte Schiffsnummer bzw. der Schiffsname, insbesondere der dortige `Hardpoints`-Eintrag.
- **UL-6/n:** `docs/universal-loadouts.md`, Abschnitt 6, Klassentabelle *n*, Zeile der genannten Schiffsnummer bzw. des Schiffnamens, Spalte `HP`.
- **UL-4:** `docs/universal-loadouts.md`, Abschnitt 4, Tabelle `Universeller Waffenkatalog`, in der Zeile genannte Familie und Spalte S/M/L.
- **UL-5:** `docs/universal-loadouts.md`, Abschnitt 5, `Rückwärtskompatibilität und Gehäusemarken`.
- **DEF:** `crates/simulation/src/definitions.rs`, in der Zeile genannte statische Definition.
- **MODELS:** `crates/game/src/models.rs`, Funktion `spawn_ship`.
- **HPV:** `crates/game/src/hardpoint_view.rs`, Funktionen `spawn_view` und `module_assets`.

Jeder Katalog-Eintrag enthält zusätzlich einen ausformulierten `source.reference`-String und einen `source.note`-String mit Status- und Beweisgrenzen.

## 3. Schiffsinventur

`F/T/M/U/E` bedeutet Fixed/Turret/Missile/Utility/universeller External-Platz. Bei Wechselwerk sind vier E-Marker physisch vorhanden; F und T sind alternative Konfigurationen derselben vier Plätze.

| Nr. | Kanonische ID | Name / Klasse | Status | Physische HP | Exakte Quelle |
|---:|---|---|---|---|---|
| M2 | `ship.m2.standard` | Standard / Standard | Implemented | 2F·1T·0M·0U | DEF `STANDARD_SHIP_CLASS`, `STANDARD_HARDPOINTS`; MODELS; HPV |
| M2 | `ship.m2.scout` | Scout / Scout | Implemented | 1F·1T·0M·0U | DEF `SCOUT_SHIP_CLASS`, `SCOUT_HARDPOINTS`; MODELS; HPV |
| M2 | `ship.m2.hauler` | Hauler / Hauler | Implemented | 0F·1T·0M·0U | DEF `HAULER_SHIP_CLASS`, `HAULER_HARDPOINTS`; MODELS; HPV |
| 01 | `ship.concept.01.werft` | Werft / Bauschiff | Concept | 0F·1T·0M·4U | SC-1; UL-6/1 |
| 02 | `ship.concept.02.reparaturwerft` | Reparaturwerft / Bauschiff | Concept | 0F·2T·0M·3U | SC-1; UL-6/1 |
| 03 | `ship.concept.03.bergungswerft` | Bergungswerft / Bauschiff | Concept | 0F·1T·0M·4U | SC-1; UL-6/1 |
| 04 | `ship.concept.04.sturmpfeil` | Sturmpfeil / Jäger | Concept | 2F·0T·2M·0U | SC-2; UL-6/2 |
| 05 | `ship.concept.05.pfeil` | Pfeil / Jäger | Concept | 2F·0T·0M·0U | SC-2; UL-6/2 |
| 06 | `ship.concept.06.spaehpfeil` | Spähpfeil / Jäger | Concept | 1F·0T·0M·2U | SC-2; UL-6/2 |
| 07 | `ship.concept.07.karawane` | Karawane / Händler | Concept | 0F·2T·0M·6U | SC-3; UL-6/3 |
| 08 | `ship.concept.08.kontor` | Kontor / Händler | Concept | 0F·1T·0M·2U | SC-3; UL-6/3 |
| 09 | `ship.concept.09.kurier` | Kurier / Händler | Concept | 0F·1T·0M·1U | SC-3; UL-6/3 |
| 10 | `ship.concept.10.vermessungsstern` | Vermessungsstern / Schürfschiff | Concept | 0F·1T·0M·4U | SC-4; UL-6/4 |
| 11 | `ship.concept.11.schuerfer` | Schürfer / Schürfschiff | Concept | 0F·1T·0M·3U | SC-4; UL-6/4 |
| 12 | `ship.concept.12.gassammler` | Gassammler / Schürfschiff | Concept | 0F·1T·0M·3U | SC-4; UL-6/4 |
| 13 | `ship.concept.13.wechselwerk` | Wechselwerk / Multiklass | Concept | 4E; alternativ 4F oder 4T | SC-5; UL-6/5 und §7.2 |
| 14 | `ship.concept.14.allrounder` | Allrounder / Multiklass | Concept | 1F·1T·0M·3U | SC-5; UL-6/5 |
| 15 | `ship.concept.15.dauerwache` | Dauerwache / Fregatte | Concept | 2F·2T·0M·3U | SC-6; UL-6/6 |
| 16 | `ship.concept.16.tiefenjaeger` | Tiefenjäger / Fregatte | Concept | 2F·1T·2M·2U | SC-6; UL-6/6 |
| 17 | `ship.concept.17.konvoischild` | Konvoischild / Fregatte | Concept | 0F·2T·2M·2U | SC-6; UL-6/6 |
| 18 | `ship.concept.18.kuestenschwarm` | Küstenschwarm / Korvette | Concept | 0F·1T·4M·1U | SC-7; UL-6/7 |
| 19 | `ship.concept.19.kuestenspeer` | Küstenspeer / Korvette | Concept | 2F·1T·0M·1U | SC-7; UL-6/7 |
| 20 | `ship.concept.20.tarnessel` | Tarnessel / Korvette | Concept | 1F·1T·0M·2U | SC-7; UL-6/7 |
| 21 | `ship.concept.21.glaskanne` | Glaskanne / Kanonenboot | Concept | 4F·1T·2M·0U | SC-8; UL-6/8 |
| 22 | `ship.concept.22.salve` | Salve / Kanonenboot | Concept | 0F·1T·6M·0U | SC-8; UL-6/8 |
| 23 | `ship.concept.23.aussenpostentank` | Außenpostentank / Tankschiff | Concept | 0F·2T·0M·6U | SC-9; UL-6/9 |
| 24 | `ship.concept.24.tanker` | Tanker / Tankschiff | Concept | 0F·2T·0M·4U | SC-9; UL-6/9 |
| 25 | `ship.concept.25.kronentraeger` | Kronenträger / Träger | Concept | 0F·4T·0M·8U | SC-10; UL-6/10 |
| 26 | `ship.concept.26.landungsfalke` | Landungsfalke / Träger | Concept | 0F·2T·0M·6U | SC-10; UL-6/10 |
| 27 | `ship.concept.27.luftschild` | Luftschild / Zerstörer | Concept | 2F·2T·4M·2U | SC-11; UL-6/11 |
| 28 | `ship.concept.28.sturmgeleit` | Sturmgeleit / Zerstörer | Concept | 4F·2T·2M·2U | SC-11; UL-6/11 |
| 29 | `ship.concept.29.minengeleit` | Minengeleit / Minenabwehr | Concept | 0F·2T·0M·4U | SC-12; UL-6/12 |
| 30 | `ship.concept.30.minenjaeger` | Minenjäger / Minenabwehr | Concept | 0F·1T·0M·4U | SC-12; UL-6/12 |

Die M2-Zählung leitet sich aus den tatsächlichen Definitionen ab: `FixedForward` und nicht rotierendes `External` zählen als F; `RotatingTurret` und rotierendes `External` zählen als T. Die geometrischen Werte der drei M2-Katalogrümpfe entsprechen den gemeinsamen Parametern aus `models.rs::spawn_ship`; ihre Hardpoints bleiben klassenspezifisch und exakt.

## 4. Waffeninventur

`Sim-ID` ist nur eine vorhandene Simulations-Waffenidentität, keine automatische Montage- oder Freigabeerklärung. `—` bedeutet: keine vorhandene Simulationsdefinition, nur Concept-Modell.

| Kanonische ID | Familie / Größe / Gehäuse | Status | Mount | Sim-ID | Exakte Quelle |
|---|---|---|---|---|---|
| `fixed_pulse` | Fixed Pulse 1 / S / H50 | Implemented | F | `fixed_pulse` | UL-4; UL-5 `fixed_pulse_module`; DEF `FIXED_PULSE_WEAPON`, `FIXED_WEAPON_MODULE`; HPV |
| `weapon.fixed_pulse_1.s.h40` | Fixed Pulse 1 / S / H40 | Concept | F | `fixed_pulse` | UL-4 H40-Alternative; UL-5 `scout_fixed_pulse_module`; DEF `FIXED_PULSE_WEAPON`, `SCOUT_FIXED_WEAPON_MODULE` |
| `weapon.fixed_pulse_1.m` | Fixed Pulse 1 / M / Standard | Concept | F | — | UL-4 |
| `weapon.fixed_pulse_1.l` | Fixed Pulse 1 / L / Standard | Concept | F | — | UL-4 |
| `turret_pulse` | Turret Pulse 1 / S / H70 | Implemented | T | `turret_pulse` | UL-4; UL-5 `turret_pulse_module`; DEF `TURRET_PULSE_WEAPON`, `TURRET_WEAPON_MODULE`; HPV |
| `weapon.turret_pulse_1.m` | Turret Pulse 1 / M / Standard | Concept | T | — | UL-4 |
| `weapon.turret_pulse_1.l` | Turret Pulse 1 / L / Standard | Concept | T | — | UL-4 |
| `weapon.defense_pulse_1.s` | Defense Pulse 1 / S / Standard | Concept | T, Defense | — | UL-4 |
| `weapon.defense_pulse_1.m` | Defense Pulse 1 / M / Standard | Concept | T, Defense | `turret_pulse` | UL-4; UL-5 `station_defense` nur für Teilwerte und Waffen-ID; DEF `DEFENSE_MODULE` |
| `weapon.defense_pulse_1.l` | Defense Pulse 1 / L / Standard | Concept | T, Defense | — | UL-4 |
| `weapon.missile_1.s` | Missile 1 / S / Standard | Concept | M | — | UL-4 |
| `weapon.missile_1.m` | Missile 1 / M / Standard | Concept | M | — | UL-4 |
| `weapon.missile_1.l` | Missile 1 / L / Standard | Concept | M | — | UL-4 |
| `weapon.heavy_fixed_energy_1.s` | Heavy Fixed Energy 1 / S / Standard | Concept | F | — | UL-4 |
| `weapon.heavy_fixed_energy_1.m` | Heavy Fixed Energy 1 / M / Standard | Concept | F | — | UL-4 |
| `weapon.heavy_fixed_energy_1.l` | Heavy Fixed Energy 1 / L / Standard | Concept | F | — | UL-4 |
| `weapon.heavy_fixed_cannon_1.s` | Heavy Fixed Cannon 1 / S / Standard | Concept | F | — | UL-4 |
| `weapon.heavy_fixed_cannon_1.m` | Heavy Fixed Cannon 1 / M / Standard | Concept | F | — | UL-4 |
| `weapon.heavy_fixed_cannon_1.l` | Heavy Fixed Cannon 1 / L / Standard | Concept | F | — | UL-4 |
| `weapon.mining_beam_fixed_1.s` | Mining Beam 1-F / S / Standard | Concept | F | — | UL-4 |
| `weapon.mining_beam_fixed_1.m` | Mining Beam 1-F / M / Standard | Concept | F | — | UL-4 |
| `weapon.mining_beam_fixed_1.l` | Mining Beam 1-F / L / Standard | Concept | F | — | UL-4 |
| `weapon.mining_beam_turret_1.s` | Mining Beam 1-T / S / Standard | Concept | T | — | UL-4 |
| `weapon.mining_beam_turret_1.m` | Mining Beam 1-T / M / Standard | Concept | T | — | UL-4 |
| `weapon.mining_beam_turret_1.l` | Mining Beam 1-T / L / Standard | Concept | T | — | UL-4 |
| `weapon.point_defense_1.s` | Point Defense 1 / S / Standard | Concept | T, Defense | — | UL-4 |
| `weapon.point_defense_1.m` | Point Defense 1 / M / Standard | Concept | T, Defense | — | UL-4 |
| `weapon.point_defense_1.l` | Point Defense 1 / L / Standard | Concept | T, Defense | — | UL-4 |

Die Geometrieparameter (`body_dimensions`, `barrel_length`, `barrel_radius`, `detail_count`) sind am jeweiligen öffentlichen Eintrag sichtbar. Sie sind Viewer-Parameter, keine zusätzlichen Massen-, Hull-, Schadens- oder Energiedefinitionen. Für `fixed_pulse` und `turret_pulse` entsprechen Körperdimensionen und das Fehlen eines zusätzlichen Laufes den bisherigen rechteckigen Modul-Meshes aus `hardpoint_view.rs`.

## 5. Stabile Aliase

| Alias | Kanonischer Eintrag |
|---|---|
| `standard`, `ship.standard`, `standard_class` | `ship.m2.standard` |
| `scout`, `ship.scout`, `scout_class` | `ship.m2.scout` |
| `hauler`, `ship.hauler`, `hauler_class` | `ship.m2.hauler` |
| `weapon.fixed_pulse_1.s`, `weapon.fixed_pulse_1.s.h50`, `fixed_pulse_module` | `fixed_pulse` |
| `fixed_pulse_h40` | `weapon.fixed_pulse_1.s.h40` |
| `weapon.turret_pulse_1.s`, `weapon.turret_pulse_1.s.h70`, `turret_pulse_module` | `turret_pulse` |

`catalog_entries()` listet nur kanonische IDs. `catalog_entry()` und `spawn_catalog_model()` akzeptieren kanonische IDs und Aliase. Kanonische IDs, Aliase und Hardpoint-IDs werden in Tests auf globale Eindeutigkeit geprüft.

## 6. Hardpoint- und Mount-Verhalten

### Schiffe

- Kanonische Basis: **-Z vorn, +Y oben, +X rechts**.
- Jeder dokumentierte physische Hardpoint erhält eine eigene `CatalogHardpoint`-Entität mit lokaler `Transform` und genau einem sichtbaren Mesh-Kind mit `CatalogGeometryRole::HardpointMarker`.
- Markerformen/-farben: F = langer oranger Quader, T = grüner achteckiger Zylinder, M = roter Quader, U = blauer Würfel, E = gelber Zylinder mit vier Ecken. Die maschinenlesbare Art steht zusätzlich in `HardpointMetadata.kind`.
- Schiffsbasis-Hierarchien enthalten `ShipHull`/`ShipDetail`, aber keine `WeaponBody`/`WeaponDetail`, kein `CatalogWeaponMount` und kein `CatalogMuzzle`.
- M2-Einträge referenzieren mit `simulation_definition` direkt die jeweilige `HardpointDefinition`. ID, Position, Richtung und gespawnter Transform werden gegen `STANDARD_HARDPOINTS`, `SCOUT_HARDPOINTS` und `HAULER_HARDPOINTS` getestet.
- Auch M2-`FixedForward`-Marker sind im Katalog sichtbar. Das Feld `HardpointDefinition.weapon` wird für diese Basismodelle ignoriert; vorhandene Standard-Defaultbelegung erzeugt daher keine Waffen-Kinder.
- Concept-IDs und -Transforms sind grundsätzlich deterministisch aus Schiff-ID, Art, Index und Geometrie abgeleitet und als `HardpointTransformSource::CatalogProposal` markiert. Beim Schürfer ist das eine ausdrücklich dokumentierte Ausnahme: Sein Viewermodell bleibt `Concept`, aber seine vier Hardpoints referenzieren exakt `MINER_HARDPOINTS` als `SimulationDefinition`. Das ändert weder Modellstatus noch Modulfreigabe oder Runtime-Verifikation.

### Wechselwerk

Wechselwerk besitzt genau **vier** sichtbare `External`-Marker, nicht acht. Jeder Marker hat `alternative_kinds = [Fixed, Turret]`. `ShipClassMetadata.configurations` enthält `fixed = 4F·0T·0M·0U` und `rotating = 0F·4T·0M·0U`. Ein Konfigurationswechsel oder eine Docked-only-Mountlogik wird nicht implementiert.

### Waffen

Jede Waffe wird unabhängig ohne automatischen Parent gespawnt:

```text
CatalogModelRoot
└── CatalogWeaponMount (metadata.mount)
    ├── WeaponBody / WeaponDetail-Meshes
    └── CatalogMuzzle (metadata.muzzle, canonical -Z)
```

`mount` und `muzzle` sind explizite öffentliche `CatalogTransform`-Werte. Bei Mehrrohr-/Starter-Geometrie ist die Muzzle der kanonische Mittig-Referenzframe, keine bereits implementierte ballistische Einzelrohrlogik. Ein späterer Viewer kann eine Waffe an einer `CatalogHardpoint`-Entität anhängen; Kompatibilität und tatsächlich erlaubtes Mounten müssen dann separat gegen Simulationsregeln geprüft werden.

`despawn_catalog_model` entfernt die vollständige Kind-Hierarchie und gibt die Anzahl entfernter Entitäten einschließlich Root zurück. Bevy-Ressourcen wie Mesh-/Material-Assets bleiben als Ressourcen bestehen.

## 7. Mehrdeutigkeiten in den Dokumenten und bewusste Grenzen

1. **Concept-Koordinaten fehlen überwiegend in den Quellen.** `ship-concepts.md` und `universal-loadouts.md` dokumentieren Anzahlen, aber keine lokalen Positionen, Richtungen oder Hardpoint-IDs. Der Katalog liefert dafür deterministische Viewer-Vorschläge als `CatalogProposal`. Ausnahme: Die vier Schürfer-Hardpoints referenzieren die vorhandene Simulationsdefinition `MINER_HARDPOINTS`; sein Viewermodell bleibt trotzdem `Concept`.
2. **Wechselwerk hat zwei F/T-Konfigurationen auf vier physischen Plätzen.** Die Darstellung als vier E-Marker mit zwei Konfigurationen ist die eindeutige nicht-duplizierende Abbildung. Ein universeller External-Mount-Modus bleibt eine offene Simulationsentscheidung.
3. **Fixed Pulse S hat H40 und H50 bei derselben Waffen-ID.** H50/`fixed_pulse` und H40 bleiben getrennte Gehäusemodell-IDs mit gemeinsamem `simulation_weapon_id = fixed_pulse`; sie sind keine zwei verschiedenen Waffendefinitionen. H40 ist als separates neues Viewer-Gehäusemodell `Concept`, obwohl `scout_fixed_pulse_module` und seine 40/20-Werte M2-Bestand sind.
4. **Universelle Namen und Gehäusemarken sind Vorschläge.** `Implemented` bei `fixed_pulse` und `turret_pulse` bezieht sich nur auf die vorhandene M2-Waffe und ihr bestehendes Render-Mesh. Die universellen S-Aliase erzeugen keine universellen Moduldefinitionen, Größenfreigaben oder Whitelist-Einträge.
5. **Defense Pulse M ist nur teilweise M2-Bestand.** Einzelne Werte und `turret_pulse` stammen aus `station_defense`; die universelle Familie und dieses Modell bleiben `Concept`. `station_defense` wird bewusst nicht als Alias auf das neue Modell umgedeutet. Auch `scout_fixed_pulse_module` wird nicht als Alias auf das separate Concept-H40-Viewermodell gesetzt.
6. **Mining Beam 1-F und 1-T sind getrennte Tabellenfamilien.** Sie erhalten wegen unterschiedlicher Mounts und Geometrie getrennte IDs, jeweils für S/M/L.
7. **Missile-Nutzlast-tags sind keine Größen.** `Standard`, `Tiefe`, `Flächenabwehr` und `Salve` erzeugen keine zusätzlichen S/M/L-Modelle und keine Flug-/Führungslogik.
8. **Concept-Geometrie ist keine Klassenbalance.** Längen, Breiten, Detailzahlen und Markerpositionen sind erkennbare Viewer-Parameter. Die in den Dokumenten ausdrücklich offenen Hull-, Masse-, Energie-, Cargo-, Engine- und Klassenbudgets werden nicht erfunden.
9. **Status ist nicht Laufzeitverifikation.** `Implemented` bezeichnet vorhandene M2-Content-Identitäten. `Concept` bezeichnet neue Kataloggeometrie/Metadaten. Keine der neuen Concept-Mechaniken wird durch das Spawnen eines Meshes implementiert oder Laufzeit-verifiziert.

## 8. Öffentliche Viewer-API

Die Funktionen liegen unter `navpoint::model_catalog`:

```rust
pub fn catalog_entries() -> &'static [ModelCatalogEntry]
pub fn catalog_entry(id: &str) -> Option<&'static ModelCatalogEntry>
pub fn spawn_catalog_model(
    world: &mut World,
    id: &str,
    transform: Transform,
) -> Result<Entity, ModelCatalogError>
pub fn despawn_catalog_model(
    world: &mut World,
    root: Entity,
) -> Result<usize, ModelCatalogError>
```

Wichtige öffentliche Lesetypen für den Viewer:

- `ModelCatalogEntry`: `id`, `display_name`, `aliases`, `category`, `status`, `source`, `geometry`, `ship_class`, `hardpoints`, `weapon`.
- `CatalogModelRoot.entry`: Verknüpfung zur statischen Katalogdefinition der gespawnten Root.
- `CatalogHardpoint.definition` und `.marker`: Mount-Metadaten und sichtbare Marker-Entität.
- `CatalogGeometryPart.role`: Unterscheidung von Schiff, Marker und Waffe.
- `CatalogWeaponMount` und `CatalogMuzzle`: explizite Waffen-Frames.
- `ModelCatalogError::{UnknownModelId, NotCatalogRoot}`: Fehlerfälle ohne stille Fallback-Geometrie.

Der Modellviewer beschriftet `entry.status` sichtbar als `Implemented` oder `Concept` und kennzeichnet `Concept` ausdrücklich als nicht installierbar und nicht gameplay-implementiert. `spawn_catalog_model` initialisiert fehlende `Assets<Mesh>`- und `Assets<StandardMaterial>`-Ressourcen, sodass dieselbe API in App und Headless-`World` funktioniert.

## 9. Headless-Nachweise

Die Integrationstests in `crates/game/tests/model_catalog.rs` lesen beide Markdown-Quellen direkt ein und prüfen unter anderem:

- 30/30 Konzeptschiffe, 12/12 Klassen und normalisierte F/T/M/U-Quellzellen;
- 27/27 Waffen-Familien-/Größenzellen plus H40;
- kanonische IDs, Aliase und globale Hardpoint-IDs sowie nicht stapelnde Markerpositionen;
- exakte M2-Definitionen und gespawnte M2-Transforms;
- sichtbare Marker und dokumentierte Anzahlen für jeden Schiffseintrag;
- echte, indizierte Low-poly-Meshes für alle 61 Einträge;
- keine Waffen an Schiffsbasismodellen, unabhängige Waffen mit -Z-Muzzle;
- Alias-Spawning, Fehlerfälle, unabhängige Roots und rekursives Spawn/Despawn.

Fokussiert ausgeführter Stand:

```text
cargo test -p navpoint --test model_catalog --locked
9 passed; 0 failed

cargo clippy -p navpoint --all-targets --locked -- -D warnings
erfolgreich
```

Workspace-Prüfungen des Katalog-Commits `da5aae5`:

```text
cargo fmt --all -- --check
erfolgreich (Exitcode 0)

cargo build --workspace --locked
erfolgreich (Exitcode 0)

cargo test --workspace --locked
172 passed; 0 failed; 0 ignored (Exitcode 0)

cargo clippy --workspace --all-targets --locked -- -D warnings
erfolgreich (Exitcode 0)
```

## 10. Interaktiver Viewer

Das Hauptmenü startet lazy in den M2-Sektor, öffnet die vorhandenen Einstellungen oder den Modellviewer. Der Viewer nutzt die oben dokumentierte Spawn-/Despawn-API, zeigt Hardpoint-Marker ohne aufgesetzte Waffen und hält Waffen als separate Hierarchien. Bildschirmrand-Buttons wechseln mit Wrap; Drag/Touch und WASD/Pfeiltasten steuern den Orbit um `Vec3::ZERO`, Pinch sowie +/- Buttons oder Tasten den Zoom.

Die Screen-Tests decken lazy Initialisierung, Sektor-Erhalt, Einstellungs-Wiederverwendung, Katalog-Spawn/Despawn, Wrap, ASCII-Anzeige, Orbit-Grenzen und die Kommando-/Disarm-Sicherheit ab. Startmenü, Einstellungen und Viewer wurden auf dem Desktop visuell geprüft. Auf dem Integrationsbranch wurden Hauptmenü, Viewer und erster Sektorstart erneut per Fensteraufnahme geprüft; `Sector initialized`, `Simulation configuration` und drei `Station spawned`-Einträge erschienen im Log. Touch/Pinch und die Android-Darstellung bleiben bis zu einem Gerätetest ausdrücklich offen.
