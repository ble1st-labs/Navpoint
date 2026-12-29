# Navpoint Blender-Asset-Pipeline

> Historie: Die hier beschriebene Job-Pipeline baut keine aktuellen Modelle mehr. `assets/assets-old/` und `assets/oldv2/` sind gelöscht, ebenso die Gruppen `weapons` und die Piloten dieser Pipeline; aktuelle Modelle baut `scripts/blender/v3/build_ships.py` (`design.md` §3).

**Status:** Graybox-Grundlage mit offenen Reproduzierbarkeits- und Sichtprüfungsbefunden; keine A15-Messung und kein `runtime_verified`. Aktiv sind 28 Waffen in `reference` und `weapons`, die beiden Graybox-Piloten `ship.m2.scout` und `utility.escape_capsule.scout` in `scout_capsule` sowie `ship.concept.11.schuerfer` und `utility.escape_capsule.schuerfer` in `mining_capsule`. Die 33 älteren Schiffs-Asset-Sets sind unter `assets/assets-old/` und `scripts/blender/jobs-old/` archiviert. Für die Referenz gelten weiterhin `turret_pulse` (Alias `weapon.turret_pulse_1.s`), `weapon.turret_pulse_1.m` und `weapon.turret_pulse_1.l`.

## 1. Verbindliche Konventionen

- Koordinaten sind direkt **+Y oben, −Z vorn, +X rechts**. Eine Generatoreinheit ist eine Navpoint-World-Einheit; es wird keine Meterzuordnung erfunden. Der glTF-Export verwendet `export_yup=False`.
- Materialien kommen aus `scripts/blender/components.py` (`NP_*`). Die Referenz ist untexturiert; spätere Texturen brauchen UVs, Power-of-two-Größen und Manifestzuordnung.
- LOD1/LOD2 entstehen aus denselben Jobparametern mit weniger Segmenten und optionalen Kleinteilen, **nicht** durch uniformes Skalieren. Gemessen wird die evaluierte Geometrie.
- Die Referenz-Turrets verwenden `Mount → PIVOT_YAW → PIVOT_PITCH → MUZZLE_*`. Yaw dreht rechtshändig um **−Y** (positiv Richtung +X), Pitch um **+X** (positiv Richtung +Y). Muzzles zeigen in Ruhelage auf **−Z**. Andere Fixed Weapons, Starter und Utility-Riggs deklarieren ihre Mount-/Pivot-/Muzzle-/Anchor-Folgen ausdrücklich im Job; es gibt keine impliziten zwei Pivots. Limits mit `asset_rig_graybox_not_simulation_limit` sind nur Rig-Metadaten und ersetzen keine Simulations-Feuerbögen.
- Kollision ist eine grobe, separate Collection und ein separates `*_collision.glb`. Namen lauten `COL__<asset_id>__…`; Pflicht-Properties sind `navpoint_role=collision` und `collision_shape`. Normale Previews enthalten keine Kollision. Der Debug-Nachweis zeigt ausschließlich die orangen Basiskanten der groben Kollisionskörper, ohne sichtbare Hull und ohne Triangulationsdiagonalen; Hardpoint-Labels und Richtungspfeile gehören in eine separate Debug-Preview.

## 2. Editierbare Quelle ist verbindlich

**Pro aktivem Asset existiert genau eine klar referenzierte `.blend` unter `assets/blender/<gruppe>/`.** Sie ist die Modellgrundlage; jede `.glb` ist nur eine aus ihr erzeugte Exportkopie.

- Bauteile bleiben benannt und möglichst getrennt. Hardpoint-, Mount-, Pivot-, Muzzle-, Anchor-, Debug- und Kollisionsobjekte bleiben eigene Objekte.
- `EDIT_Bevel`- und `EXPORT_Triangulate`-Modifier bleiben in der Quelle **unbeapplied und nicht destruktiv editierbar**. Im Quellobjekt wird weder `modifier_apply` noch `join` ausgeführt; ein joined Einzelmesh ist keine zulässige alleinige Quelle.
- Für Laufzeit-Draw-Calls wertet der Exporter temporäre Duplikate aus und gruppiert nur diese nach `Parent + Material`. Danach werden die Duplikate gelöscht. Kollisionen werden nicht joined. Die gespeicherte Quelle bleibt unverändert.
- Die Quelle wird **vor** Export- und Preview-Arbeit gespeichert. Temporäre Kamera-, Licht-, Wire- und Beschriftungsobjekte werden nie in sie geschrieben.
- `inspect_sources.py` öffnet jede gespeicherte Datei erneut und prüft Einzelteile, Modifier, Collections und SHA-256, ohne zu speichern. Es gleicht alle fünf Frame-Familien `hardpoints`/`mounts`/`pivots`/`muzzles`/`anchors` mit dem Manifest ab und erkennt jede Rolle `pivot` oder `pivot_*`; `pivot_roles` macht die tatsächlich persistente Rolle sichtbar. `source/generator` und jedes `outputs[].source` verweisen auf diese eine Datei und den reproduzierbaren Generator.

## 3. Verzeichnis- und Gruppenvertrag

```text
scripts/blender/
├── build.py                 Blender-Einstieg
├── components.py            wiederverwendbare Low-poly-Bauteile/Materialien
├── assembly_audit.py        geschlossene Meshes und physischer Kontaktgraph
├── capsule_states.py        angedockte/getrennte Graybox-Review-States
├── recess.py                nicht destruktive Box-/Cylinder-/Loft-Aussparungen
├── pipeline.py              Szenen, Exportkopien, Messwerte, Manifeste
├── job_schema.py            zentrale Job-Erwartungen ohne bpy-Abhängigkeit
├── previews.py              normale, Kollisions- und Hardpoint-Debugviews
├── png_utils.py             deterministische PNG-Metadaten-Normalisierung
├── inspect_sources.py       persistenter Quellencheck
├── finalize.py              Gruppenmanifest, optional serieller Root-Merge
├── validate.py              unabhängiger Binär-/Manifest-/Git-Validator
├── simulation.py            lesender Parser für Rust-Hardpointdefinitionen
├── test_job_schema.py       Schema-, Negativ- und Frame-Familientests
├── schema_examples/         ausdrücklich nicht baubare SCHEMA-Beispiele
└── jobs/<gruppe>/
    ├── group.json           nur diese Gruppe
    ├── builders.py          gruppenlokaler Geometrie-Builder
    └── <asset>.json         Asset-Spec mit validation-Block

assets/{blender,runtime,previews}/<gruppe>/
assets/manifest.d/<gruppe>/
```

Der aktive Blender-Bestand umfasst `jobs/reference/`, `jobs/weapons/`, `jobs/scout_capsule/` und `jobs/mining_capsule/`; `jobs/skyboxes/` ist eine separate aktive Asset-Gruppe. Archivierte Schiffs-Jobs unter `jobs-old/` und ihre historischen Pfadangaben sind keine aktiven Build-Groups und dürfen nicht direkt daraus gebaut werden.

Spätere Agenten legen eine **neue, disjunkte Gruppe** an und verändern weder `jobs/reference/` noch deren Builder oder Manifeste. Eine gemeinsame zentrale Jobliste gibt es nicht. `finalize.py --group <gruppe>` liest ausschließlich diese Gruppe. `--write-root` ist für den bereits erfolgten initialen Merge reserviert und darf den heutigen Fünf-Gruppen-Index nicht ungeprüft überschreiben; Root-Änderungen erfolgen nur seriell und ausdrücklich. Parallele Agenten lassen es weg.

Ein Job benennt `asset_id`, Aliase, `category`, `status` (`graybox` oder `in_review`), `builder`, `source_path`, `runtime_prefix`, `simulation_refs`, Herkunft/Lizenz, Previews und einen vollständigen `validation`-Block. `category` steuert ausschließlich den dokumentierten Assembly-Audit-Umfang (Schiff mit Kontaktgraph, andere Kategorien zunächst `not_applicable`); optionale Rollen wie `module_role`/`weapon_kind` bleiben Metadaten und leiten keine Spielmechanik ab. Hardpoint-Transforms kommen entweder aus dem benannten Rust-Symbol oder aus expliziten Concept-Definitionen; fehlende Konzept-Transforms werden niemals als `simulation_definition` umetikettiert.

Die aktiven Referenzwaffen sind in `jobs/reference/builders.py` reproduzierbar festgelegt: S bleibt ein kompakter Einzel-Emitter, M eine Doppel-Emitter-Baugruppe. L besitzt eine eigenständige rechteckige 2×2-Multi-Core-Projektorbaugruppe mit vier Kassetten/Muzzle-Frames, verstärkter Mantlet sowie getrennten Recoil- und Energiezuführungen. Diese optischen Unterschiede leiten keine Schaden-, Masse-, Energie- oder Ballistikwerte ab. Schiffsgeometrie und M2-Aufnahmen gehören zu archivierten Jobs unter `jobs-old/` und sind nicht Teil der aktiven Referenzgruppe. Nicht referenzierte Builder-Reste im aktiven Buildermodul sind keine aktive Asset-Definition und keine Freigabe.

## 4. Job-gesteuertes Validierungsschema

`scripts/blender/job_schema.py` ist die zentrale, Blender-unabhängige Schema-Instanz. Builder und Validator verwenden dieselben normalisierten Erwartungen. Es gibt **keine** generischen Verzweigungen nach Asset-ID. `category` steuert nur den dokumentierten Assembly-Audit-Umfang; Hardpoint-, Frame- und Provenienzschema bleiben davon unberührt. Fehlende Pflichtfelder, unbekannte Felder/Regeltypen, doppelte IDs, ungültige Vektoren oder widersprüchliche Rust-/Job-Angaben erzeugen `SchemaError`; der Validator meldet sie als Fehler und rät nicht.

### 4.1 Pflichtblock `validation`

Jeder echte Job enthält ausdrücklich alle folgenden Felder; leere Listen sind eine deklarierte Erwartung, eine fehlende Liste ein Fehler:

- `schema_version`: derzeit `1`.
- `hardpoint_mode`: `simulation`, `catalog_proposal` oder `none`.
- `hardpoint_rules`: Regeln für den Simulationsmodus, sonst `[]`.
- `mounts`, `pivots`, `muzzles`, `anchors`: explizite Frame-Erwartungen in Manifestreihenfolge, jeweils auch `[]` erlaubt.
- `forbidden_roles`: exakte Rollennamen oder ein abschließendes Wildcard wie `pivot_*`.
- `required_parts`: Objekt mit LOD-Schlüsseln (`LOD0`, `LOD1`, `LOD2`) und Listen familieneigener Namens-Token; mindestens ein Token ist Pflicht.
- `assembly_rules`: explizite zusätzliche Baugruppenregeln, auch `[]`.
- `budget`: `lod0_triangles: [min,max]` und `source`. Das Budget ist eine job-/klassenspezifische **Arbeitshypothese und Warnung**, keine harte Abnahme und keine aus der Optik abgeleitete Spielwertangabe.
- `required_views`: nichtleere Liste erwarteter Preview-Views.
- `debug_hardpoints`: nur zusammen mit einem `required_views`-Eintrag gleichen Namens; `direction` ist der explizit zu prüfende Metadaten-Text, beispielsweise `-Z`.

### 4.2 Hardpoints und physische Sockets

**Simulationsschiffe (z. B. M2):** Der Job enthält `simulation.path` und `simulation.hardpoints_symbol`. `load_hardpoints()` liest IDs, Art und Transforms ausschließlich aus diesem Symbol. `validation.hardpoint_rules` muss exakt dieselbe Anzahl/Reihenfolge/IDs haben; Transformwerte werden nicht in JSON dupliziert. Jede Regel enthält `id`, `kind`, `alternative_kinds`, `local_rotation_quaternion_xyzw`, `socket`, `required_extras` und optional `debug`. Der Ist-Typ muss den in der Job-Regel erlaubten Kinds entsprechen und bei Simulations-Hardpoints zusätzlich exakt dem Rust-Typ. `transform_source` ist `simulation_definition`; `required_extras` muss `transform_source`, `source_path` und `simulation_definition` nachweisen.

**Concept-Schiffe:** Der Job enthält stattdessen eine explizite Top-level-Liste `hardpoints` und `hardpoint_mode: catalog_proposal`. Jede Definition enthält `id`, `kind`, `alternative_kinds` (auch leer), optionales `hardpoint_type`, `local_position`, `local_direction`, `local_rotation_quaternion_xyzw`, `transform_source: catalog_proposal`, `source_path`, `catalog_proposal`, optional `source_symbol`, außerdem `socket`, `required_extras` und optional `debug` mit `label` und `material`. `required_extras` muss `transform_source`, `source_path` und `catalog_proposal` enthalten. `simulation_definition` ist unzulässig. `hardpoint_mode: none` verlangt leere Regeln und keine Job-Hardpoints.

`BuildContext.add_hardpoint()` führt Builder-/Rust-Definition und Job-Regel über `merge_hardpoint_definition()` zusammen. Abweichungen werden abgelehnt; Provenienz wird nicht fest auf `simulation_definition` gesetzt. Optionale Debug-Argumente müssen mit der Job-Regel übereinstimmen. Exportiert werden die in `required_extras` benannten Zusatzfelder. Zulässig sind `transform_source`, `source_path`, `source_symbol`, `simulation_definition`, `catalog_proposal`, `hardpoint_type`, `local_direction` und `local_rotation_quaternion_xyzw`; jeder Eintrag muss einen vorhandenen Wert nachweisen.

Jede `socket`-Regel enthält:

- `required` (boolesch), `scope` (Namensraum der physischen Baugruppe),
- `source_lod` für die Einzelteilprüfung und `runtime_lods` für das Vorhandensein beziehungsweise die ausdrücklich gewünschte Abwesenheit sichtbarer Socket-Geometrie,
- `required_parts`: Token **relativ zu `scope`**, bei `required: true` nichtleer,
- `forbidden_parts`: verbotene Muster innerhalb dieses Scopes.

Damit sind variable Hardpoint-Anzahl/IDs/Transforms, Art und optionale Alternativarten sowie familieneigene physische Aufnahmen prüfbar. Eine Schiffsbasis deklariert ihre verbotenen Weapon-Mounts/Muzzles/Pivots/Debug-Rollen selbst; Standard oder M2 wird nicht vorausgesetzt.

### 4.3 Mounts, Pivots, Muzzles und Anchors

Alle Frame-IDs sind innerhalb eines Jobs global eindeutig. `parent: null` bedeutet Asset-Root, ein String bedeutet exakt diesen Frame-Namen. Pflicht gemeinsam sind `id`, `parent`, `local_position` und die Einheitsquaternion `local_rotation_quaternion_xyzw` (XYZW). Richtungsvektoren sind Einheitsvektoren; ihre Quaternion muss kanonisch `-Z` auf `local_direction` drehen. Frames sind leere TRS-Nodes. Manifestreihenfolge, GLB-Frame-Menge, Elternhierarchie sowie lokale und weltweite Transforms werden geprüft.

- **Mounts:** `role: "mount"`; `properties` mit Pflicht `mount_type` und `transform_source`, optional `local_direction` und weitere explizite Eigenschaften. Der konkrete Typ steht also nicht in einer globalen Rolle.
- **Pivots:** `role: "pivot"` oder eine explizit Rolle wie `pivot_yaw`, `pivot_pitch`, `pivot_slew`; zusätzlich `axis`, `min`, `max`, `rest`, `source`, `convention`, optional `properties`. Anzahl und Hierarchie kommen ausschließlich aus der Liste. `inspect_sources.py` erkennt alle diese Rollen und berichtet `pivot_roles`.
- **Muzzles:** `id`, `parent`, Position/Rotation/Richtung, `role` (z. B. `emitter` oder `launch_cell`), `transform_source`, optional `properties`. Die GLB-Rolle bleibt `muzzle`, die fachliche Art steht in `muzzle_role`. Eine Fixed Weapon deklariert Mount und Muzzle(s) mit `pivots: []`; Turrets/Starter deklarieren jedes benötigte Pivot selbst. Muzzle-Anzahl und -Positionen sind variabel.
- **Anchors:** `role: "anchor"`, verpflichtende `local_direction` und `properties` mit `anchor_type` und `transform_source`. So werden Power/Data/Cargo/Repair/Production/Construction/Mining/Survey/Transfer/Hangar/Utility-Anschlüsse ohne Weapon-Muzzles beschrieben. `category` und `module_role` bleiben Metadaten; Engine/Generator/Capacitor/Cargo und Rollenmodule brauchen keine Waffenannahmen.

`pipeline.py` registriert Mounts und Anchors über `BuildContext.empty()`, `add_mount()` oder `add_anchor()` auch im Manifest. `build_manifest()` schreibt `validation_schema_version`, `mounts` und `anchors` neben den vorhandenen Hardpoint-/Pivot-/Muzzle-Listen.

### 4.4 Baugruppen, Budgets und Views

- `required_parts` prüft Namens-Token in den persistenten Quell-Einzelteilen je LOD.
- `assembly_rules` unterstützt `part_count` (`lod`, `count` und mindestens `include`/`prefix`/`suffix`; Abgleich nach Entfernen des LOD-Präfixes), `unique_muzzle_positions` (`count`) und `job_value` (`path`, `value`). Damit stehen beispielsweise M-Doppel-Emitter und L-2×2-Projektor als explizite Referenz-Jobregeln in den Jobdateien, nicht als `size == "M"/"L"` im Validator.
- `budget.lod0_triangles` ersetzt die pauschale Schiff/Waffen-Verzweigung. Die design.md-Budgets bleiben als Arbeitshypothesen in den jeweiligen Jobs und Warnungen erhalten.
- `required_views` ersetzt asset-ID-basierte Preview-Pflichten. Bei `debug_hardpoints` stammen Labels in Job-Reihenfolge aus den aufgelösten Hardpoint-`debug`-Regeln und der Richtungstext aus `debug_hardpoints.direction`; feste `F0/F1/T0`-Listen gibt es nicht im generischen Pfad.

Referenzspezifische Root-, Alias- und S/M/L-Vergleichsprüfungen bleiben ausschließlich im Block `group == "reference"` in `validate.py`.

### 4.5 Nicht baubare SCHEMA-Beispiele

Die folgenden Dateien sind **nur Schema-Beispiele, keine Assets und keine Gruppen**. Sie tragen `schema_example: true` und `do_not_build: true`; `build.py` weist sie ab und keine `group.json` referenziert sie:

- `scripts/blender/schema_examples/concept_ship.schema-example.json`
- `scripts/blender/schema_examples/fixed_weapon.schema-example.json`
- `scripts/blender/schema_examples/utility_module.schema-example.json`
- `scripts/blender/schema_examples/rotating_missile_launcher.schema-example.json`

Die Schema-/Negativtests laufen mit `python3 scripts/blender/test_job_schema.py`. Die Schürfer-Mount-Regression läuft zusätzlich im isolierten Blender-Prozess sowohl gegen die frisch gebaute Szene als auch gegen die gespeicherte Quelle:

```bash
blender --background --factory-startup --threads 1 --python-exit-code 1 \
  --python scripts/blender/jobs/mining_capsule/test_miner_mounts.py
blender --background --factory-startup --threads 1 --python-exit-code 1 \
  --python scripts/blender/jobs/mining_capsule/test_miner_mounts.py -- --saved-source
blender --background --factory-startup --threads 1 --python-exit-code 1 \
  --python scripts/blender/jobs/mining_capsule/test_ellipsoid_ordering.py
```

Sie prüft in LOD0–LOD2 geschlossene Baugruppen und Kapselzustände, exakten Utility-Frame-Kontakt ohne Socket-Geometrie oberhalb der Mount-Ebene, physischen Socket-/Hüllenkontakt sowie einen 20-Unit-Strahlweg ab dem realen Mining-Muzzle-Offset 2,6. `test_ellipsoid_ordering.py` ist repo-lokal und prüft den produktiven `components.ellipsoid()`-Pfad einschließlich absichtlich dirty `-1`-BMesh-Indizes, wiederholter Erzeugung und unveränderter Normalen; es benötigt keine Scratch-Fixtures. Der Root-Test verwendet denselben produktiven `build_one(..., produce=False)`- und Exportpfad und verlangt genau einen Asset-Root in `ctx.common`, Source-Audit und jeder GLB-Szene. Das sind diskrete Geometrieprüfungen, keine kontinuierliche Kollisions-, Arc-, Runtime- oder Gerätefreigabe. Simulations-Frames bleiben unverändert; Hülle und echte Recesses werden an ihre Positionen angepasst.

### 4.6 Kapsel-Anker, Loft-Recesses und Review-States

- `validation.recesses` deklariert nicht destruktive Aussparungen als `box`, `cylinder` oder `loft_z`. Genau eines der Felder `hardpoint_id` oder `anchor_id` bindet den Cutter an einen vorhandenen Frame. Zylinder deklarieren optional `segments` (3–32); `loft_z` verlangt mindestens zwei geschlossene Sektionen mit strikt aufsteigendem `z`, positiven `hx`/`hy` und nichtnegativem `chamfer`. Modifier bleiben vor `EXPORT_Triangulate` unbeapplied; jeder deklarierte LOD muss eine echte Geometrieänderung zeigen.
- `capsule_review` ist ein expliziter Top-level-Block für Schiffe. Er bindet `anchor_id`, eine vorläufige 3D-Trennrichtung, den Trennweg und diskrete Abtastanteile sowie Pflichtteile der getrennten Hülle. Pflicht-Views sind `capsule_closeup`, `capsule_separated`, `debug_collision_separated` und `debug_hardpoints` (mit Ankerlabels). Nur `attached` wird normal exportiert; `STATE__separated__...` bleibt editierbare Review-Geometrie und ist kein Runtime-State.
- `closed_assembly_review: true` prüft bei einem eigenständigen Utility-Asset wie `utility.escape_capsule.scout` zusätzlich geschlossene Einzelmeshes, Duplikate und Kontaktgraph, obwohl der allgemeine Nicht-Schiffs-Audit `not_applicable` bleibt.
- Der Scout-Pilot verwendet `ScoutCockpit.Interface.V1`, einen konturfolgenden `loft_z`-Cutter mit 0,025 World Units Spalt und die nominale 28-Unit-Baseline. Details und Beweisgrenzen stehen in `docs/escape-capsules.md`. Die BVH-Korridorprüfung ist diskret und beweist weder eine kontinuierliche Kollisionsfreiheit noch eine Trenn-/Bergungsmechanik.
- Der Schürfer-Pilot verwendet `SchuerferBridgeCapsule.Interface.V1` und die vier exakten `MINER_HARDPOINTS`-Frames. Hülle und nicht destruktive Utility-/Turm-Recesses wurden an diese unveränderten Simulationskoordinaten angepasst; der Katalogeintrag bleibt trotzdem `Concept`. Die BVH-Korridorprüfung ist diskret und beweist weder kontinuierliche Kollisionsfreiheit noch eine Trenn-/Bergungsmechanik.

## 5. Reproduzierbarer Build

Voraussetzungen: Blender 5.2.3 (mit glTF-Export) und Python 3; keine Rust-Änderung ist nötig.

```bash
cd /home/gerd/navpoint
export PYTHONDONTWRITEBYTECODE=1

# Schema-/Negativtests vor dem Blender-Lauf:
python3 scripts/blender/test_job_schema.py

# Gesamte Referenzgruppe in isolierten Hintergrundprozessen:
blender --background --factory-startup --threads 1 \
  --python scripts/blender/build.py -- --group reference
blender --background --factory-startup --threads 1 \
  --python scripts/blender/inspect_sources.py -- --group reference

# Gruppe finalisieren, ohne den aktiven Root-Index zu überschreiben:
python3 scripts/blender/finalize.py --group reference
python3 scripts/blender/validate.py --group reference

git diff --check
git status --short
```

Ein einzelnes Asset ist für Iteration so baubar:

```bash
blender --background --factory-startup --threads 1 \
  --python scripts/blender/build.py -- \
  --job scripts/blender/jobs/reference/turret_pulse_s.json
```

Vor einem Gruppenvalidator-Lauf müssen alle Jobs der Gruppe gebaut und finalisiert sein. `--skip-previews` und `--skip-comparison` sind nur Debug-Optionen und erzeugen keinen abnahmefähigen Stand. Previews verwenden Cycles CPU mit festem Seed und einem Thread, damit kein GPU-Kontext nötig ist.

Für MCP-Clients mit einem Zeitbudget von 60 Sekunden wird dieselbe Gruppe in kurze Aufrufe mit denselben Job- und Generatorpfaden geteilt:

```bash
for job in turret_pulse_s turret_pulse_m turret_pulse_l; do
  blender --background --factory-startup --threads 1 \
    --python scripts/blender/build.py -- \
    --job "scripts/blender/jobs/reference/${job}.json"
done
blender --background --factory-startup --threads 1 \
  --python scripts/blender/build.py -- --group reference --comparison-only
```

`--comparison-only` verändert keine Asset-Quellen, Runtime-Exporte oder Asset-Manifeste, sondern nur die gemeinsame Preview und `shared-previews.json`.

### Reproduzierbarer Blender-MCP-Weg

Eigene Arbeit läuft nicht in der verbundenen interaktiven Szene. Vor der Referenzarbeit wurde diese mit `save_as_mainfile(..., copy=True)` nach `/tmp/navpoint-satellite-before-design.blend` gesichert. Der folgende MCP-Aufruf öffnet nur diese Wegwerfkopie in einem Hintergrundprozess; er speichert niemals in die Eingabedatei oder die interaktive Szene zurück. `__file__` ist für `exec` ausdrücklich zu setzen.

```python
# Werkzeug: mcp_blender.execute_blender_code_for_cli
blend_file = "/tmp/navpoint-satellite-before-design.blend"
code = """
import sys
sys.dont_write_bytecode = True
sys.argv = ['blender', '--', '--job', 'scripts/blender/jobs/reference/turret_pulse_s.json']
__name__ = '__main__'
path = '/home/gerd/navpoint/scripts/blender/build.py'
__file__ = path
exec(compile(open(path, encoding='utf-8').read(), path, 'exec'), globals())
"""
```

Für `inspect_sources.py` wird derselbe Weg mit dessen Dateipfad und `sys.argv = ['blender', '--', '--group', 'reference']` verwendet. Spätere Agenten verwenden eine eigene wegwerfbare Ausgangsdatei unter `/tmp`, niemals die Benutzer-Satellitenszene als Arbeits-Szene.

## 6. Previews, Manifeste und Abnahme

- Jede aktive Referenz-Turret-Größe: `three_quarter`; zusätzlich gemeinsamer Maßstabsvergleich S/M/L. Archivierte Schiffs-Views unter `assets/assets-old/previews/` sind Historie und keine aktuelle Abnahme. Andere Gruppen deklarieren ihre Views über `required_views`. Die normalen Views verwenden Runtime-Materialien ohne Debugfarben. `debug_collision` ist eine Kollisions-only-Ansicht mit groben orangefarbenen Basiskanten, ohne Hull und ohne deren Mesh-Triangulation. `debug_hardpoints` zeigt die Hull mit einfarbigem Ghost-Material sowie die job-abgeleiteten Hardpoint-/Ankerlabels und Richtungspfeile, aber keine Kollision. `debug_anchors` ist die entsprechende Anker-only-Ansicht. `capsule_closeup` fokussiert die angedockte Kapsel; `capsule_separated` und `debug_collision_separated` verwenden ausschließlich die gekennzeichnete Review-only-Geometrie des getrennten Zustands. PNGs sind 8-bit RGB ohne Alpha und in ihrer Auflösung optimiert. `png_utils.py` entfernt nach dem Rendern und beim Finalize flüchtige Datums-, Pfad- und Laufzeit-Metadaten, ohne IDAT/Pixel zu verändern.
- Bilder werden tatsächlich mit `read_file` oder einem Bildwerkzeug gesichtet. Erst danach wird `assets/manifest.d/<gruppe>/visual-review.json` mit `status: passed`, vollständiger `reviewed_previews`-Liste, aktuellen normalisierten SHA-256-Werten und konkreten Notizen geschrieben. Ein gerendertes Bild allein ist kein Review.
- Jeder Asset-Eintrag folgt `design.md` §5.5 und enthält stabile ID, `simulation_refs`, Status, `validation_schema_version`, editierbare `source`, `generator`, `output`, `content_hash`, sämtliche Output-Hashes, LOD-/Dreieckszahlen, Materialien, Hardpoints/Mounts/Pivots/Muzzles/Anchors, Bounds, Kollision, Herkunft/Lizenz und Verification-Verweise.
- `assets/manifest.d/<gruppe>/*.asset.json` sind Job-Ergebnisse; `finalize.py` erzeugt daraus `manifest.json`. Der aktive Root-Index `assets/manifest.json` listet `reference`, `weapons`, `scout_capsule`, `skyboxes` und `mining_capsule`. `scout_capsule` enthält die beiden Graybox-Piloten `ship.m2.scout` und `utility.escape_capsule.scout`; `mining_capsule` enthält `ship.concept.11.schuerfer` und `utility.escape_capsule.schuerfer`. Die 33 älteren Schiffe sind nur über die Archivmetadaten und `assets/assets-old/file-inventory.json` zugeordnet, nicht als aktive Manifeste. Status `implemented` oder `runtime_verified` wird nicht allein durch Export, Build oder Preview vergeben.
- Budgets kommen aus `validation.budget` des jeweiligen Jobs. Für die aktiven Referenzwaffen bleibt die design.md-Arbeitshypothese von 300–2.000 LOD0-Dreiecken erhalten. Die frühere Standard-Annahme von 8.000–20.000 gehört nur noch zum archivierten Schiffs-Job. Abweichungen vom job-deklarierten LOD0-Budget werden als Warnungen im Validator und Ergebnisbericht sichtbar ausgewiesen; die weiteren LOD1/LOD2-Richtwerte aus `design.md` werden separat in der Doku geführt. Beim Scout-Piloten betragen die gemessenen Werte 2.952/1.344/604 (LOD0/LOD1/LOD2); LOD2 liegt damit über der vorläufigen 250–550-Arbeitshypothese und ist in `docs/escape-capsules.md` ausdrücklich als offene Abweichung statt als Budgetfreigabe dokumentiert. Die eigenständige Kapsel misst 468/212/104.

Der Validator prüft GLB-Struktur/Accessors/Indizes, endliche Daten und Bounds, Normalen und Degeneraten, angewandte Mesh-Transformationen sowie die job-deklarierten IDs, Rollen, Provenienz und Hierarchien aller fünf Frame-Familien. Simulations-Hardpoints werden gegen das im Job benannte Rust-Symbol geprüft, Concept-Hardpoints gegen ihre explizite Job-Definition. Hinzu kommen job-eigene Baugruppen/Sockets, Kollisionshüllen und -bounds, LOD-Zahlen, Budgets als Warnungen, Dateitypen, PNGs, Quellen-Persistenz und alle SHA-256. Er gleicht außerdem die finalen Runtime-/Preview-/Quellen-Hashes mit `visual-review.json` und `reproducibility.json` ab. Bei erweiterten Reproduzierbarkeitsreports sind Gruppen- und Test-Asset-Maps sowie der deklarierte Build-Input-Scope Pflicht; `comparison: A/B` oder `A/C` bestimmt den zu prüfenden zweiten Hash. Geprüft werden auch `git diff --check`, unveränderte Dateien unter `crates/simulation/`, Binärdateien außerhalb `assets/` und Backups/Caches. Änderungen am Game-Katalog und seinen Tests sind erlaubt, sofern die Simulation selbst unverändert bleibt und die gemeinsamen Regressionstests bestehen. Die Git-Prüfung betrachtet nur `git status` des aktuellen Working Trees; sie ersetzt keine Merge-Base-/Branch-Diff-Prüfung für bereits committete Änderungen.

**Evidence-Feldnamen:** Die aktuellen Reports verwenden `comparison: A/B`, behalten aber aus Schema-Kompatibilitätsgründen die Legacy-Bezeichner `*_a_c`, `counts_a_c`, `generator_input_sha256_a_c` und `source_sha256_run_c`. Deren inhaltliche zweite Run-Bezeichnung ist dann B; die itemisierten Hash-Felder heißen korrekt `sha256_a` und `sha256_b`. `source_sha256_run_c` bezeichnet bei `comparison: A/B` ebenfalls Lauf B, nicht einen dritten Lauf. Der Validator leitet den erwarteten zweiten Schlüssel aus `comparison` ab und prüft Scope, aktuelle Datei-Hashes und Input-Hashes. Ältere A/C-Reports bleiben davon getrennt.

**Reproduzierbarkeitsgrenze und offener Befund:** Der historische Wiederholtest für `turret_pulse` bei Commit `58b21478b1a4dfd72e29f93397669b86af11ef90` zeigte bit-identische Runtime-GLBs und normalisierte PNGs. Der isolierte Nachcheck vom 2026-12-26 mit Blender 5.2.3 ergab in zwei Builds A/B ebenfalls bit-identische Runtime-GLBs und PNGs, aber unterschiedliche BLEND-Container. Gegenüber dem aktiven Bestand sind die GLB-BIN-Payloads und die GLB-JSON-Inhalte nach Entfernung von `asset.generator` identisch; der Exportvermerk unterscheidet sich jedoch (aktiv v4.3.47, Repeat v5.2.41), weshalb die Datei-Hashes abweichen. Das aktive Preview unterscheidet sich in 220.856 Pixeln um höchstens 2 Kanalwerte. Außerdem passt der historische `source_sha256_after_repeat` nicht zur aktuellen aktiven Quelle; `validate.py --group reference` meldet deshalb derzeit genau diesen einen Fehler. Alle Messwerte und Hashes liegen in `assets/manifest.d/reference/reproducibility-review-2026-12-26.json`. Es wurden keine aktiven Waffen überschrieben und keine Hashes gepatcht. Vor einer grünen aktuellen Validierung ist eine ausdrückliche Entscheidung nötig: ältere Exportumgebung reproduzierbar fixieren oder den aktiven Bestand kontrolliert mit Blender 5.2.3 neu bauen, finalisieren und vollständig validieren. Eine bit-identische BLEND-Datei wird in keinem Fall versprochen.

**Historischer Reproduzierbarkeitsbefund beim Scout-Piloten:** Zwei unabhängige volle A/B-Builds der Gruppe `scout_capsule` am 2026-12-26 ergaben vier von acht bytegleichen Runtime-GLBs und zehn von elf bytegleichen normalisierten PNGs; beide BLEND-Container unterschieden sich. Bei den vier abweichenden GLBs waren JSON, Positionen, Normalen und die Multimengen der Dreiecke gleich; nur die Dreiecksreihenfolge einzelner Ellipsoid-Meshes wich ab. Ein Kapsel-Preview wich in 15 von 307.200 Pixeln um höchstens einen Kanalwert ab. Die Messwerte bleiben in `assets/manifest.d/scout_capsule/reproducibility-review-2026-12-26.json` erhalten. Der spätere kontrollierte A/B-Lauf nach der Kanonisierung der Ellipsoid-Face-Reihenfolge ergab dagegen 8/8 bytegleiche GLBs und 11/11 bytegleiche PNGs bei 19 identischen Build-/Test-Inputs; der aktuelle Report liegt in `assets/manifest.d/scout_capsule/reproducibility.json`. BLEND-Container bleiben nicht bytegleich. Der Validator bestätigt 755 Checks; offen sind nur die beiden Checks zur erneuten Sichtprüfung der aktuellen finalen PNGs.

**Aktueller Mining-Reproduzierbarkeitsstand:** Nach der unabhängigen Geometrie-Review wurde die nicht deterministische Face-Reihenfolge von `bmesh.ops.create_uvsphere` als Ursache des wiederholten 19-Pixel-Ausreißers in `debug_hardpoints.png` identifiziert. `components.ellipsoid` kanonisiert Vertices und Faces jetzt ohne Änderung der zyklischen Orientierung und verwendet explizite `enumerate()`-Indizes statt dirty `BMVert.index`. `test_ellipsoid_ordering.py` prüft repo-lokal den produktiven Ellipsoid-Pfad, dirty Indizes, wiederholte Erzeugung und die Normalen. Der anschließende frische A/B-Lauf ergab bei 21 identischen Mining-Build-/Test-Inputs 4/4 Schürfer-GLBs und 7/7 Schürfer-PNGs sowie gruppenweit 8/8 GLBs und 10/10 PNGs bytegleich. Der frühere Ausreißer umfasste 19 Pixel mit maximaler Kanalabweichung `[1,3,1]`. `assets/manifest.d/mining_capsule/reproducibility.json` itemisiert alle Hashes; BLEND-Container sind nicht bytegleich und `runtime_verified`/`device_tested` bleiben `false`. Der Validator bestätigt 870 Checks; offen sind nur die beiden Checks zur erneuten Sichtprüfung der aktuellen finalen PNGs.

**Aktueller Waffen-Validierungsstand:** Nach den kontrollierten Rebuilds mit Blender 5.2.3 bestehen die persistenten `not_applicable`-Recess-Nachweise für alle 25 Waffen ohne deklarierte Recesses. Der frische A/B-Lauf ergab bei 42 identischen Build-/Test-Inputs 100/100 bytegleiche Runtime-GLBs und 25/25 bytegleiche PNGs; die BLEND-Container bleiben unterschiedlich. `validate.py --group weapons` meldet 6.456 bestandene Checks; offen sind nur die beiden Checks zur erneuten Sichtprüfung der aktuellen finalen PNGs. Die früheren 25 `no undeclared recess audit`-Fehler sind beseitigt, ohne Hashes nachträglich zu ändern. Geometrische Abweichungen von `design.md` §4.3 bleiben separate offene Reviewpunkte und sind durch Reproduzierbarkeit nicht als behoben nachgewiesen.

**Code-Integration versus Laufzeitnachweis:** `crates/game/src/scout_asset.rs` referenziert Scout-LOD0–LOD2, `crates/game/src/miner_asset.rs` Schürfer-LOD0 und `crates/game/src/weapon_assets.rs` vier Waffen-GLBs. Das ist statisch nachgewiesene Game-Integration im Code, aber kein von diesem Asset-Validator ausgeführter Bevy-/Android-Lauf und kein `runtime_verified` oder `device_tested`. Offen bleiben daher reale Viewer-/A15-Messungen, die verbleibenden LOD-Distanzen und die vollständige Laufzeitabnahme; Parent-Review, externe Lizenzentscheidung und verbindliche World-Einheiten/Meter-Zuordnung bleiben ebenfalls offen. Aus Geometrie werden keine Schaden-, Masse-, Energie- oder Kompatibilitätswerte abgeleitet.
