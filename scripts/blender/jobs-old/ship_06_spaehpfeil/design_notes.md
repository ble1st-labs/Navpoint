# Design Notes – ship.concept.06.spaehpfeil

## Verbindlicher Umfang

- Gruppe: `ship_06_spaehpfeil`; genau ein Job und ein Asset, keine Aliase oder Varianten.
- Asset-ID: `ship.concept.06.spaehpfeil`; Status: `graybox`.
- Hardpoints: exakt **1F / 0T / 0M / 2U** gemäß `crates/game/src/model_catalog/data.rs` und `docs/ship-concepts.md` Abschnitt 2, Eintrag 06.
- `docs/universal-loadouts.md` §6.2: `1×FP-S/H40 (SD)` und `2×SRV-S` sind Zielkonzepte. Am Basismodell ist nichts montiert; es gibt keine Mounts, Pivots, Muzzles oder Anker-Frames.
- World Units ohne Meterzuordnung. Aus der Optik werden keine Schaden-, Masse-, Energie-, Schub-, Ballistik-, Munitions- oder Kompatibilitätswerte abgeleitet.

## Katalog-Baseline und ausdrücklicher Proposal

Die binary32-Formeln aus `concept_geometry`, `concept_hardpoints` und `concept_hardpoint_position` sind in `catalog.py` transkribiert und werden vom Builder gegen den Job geprüft.

| Parameter | data.rs-Baseline | Graybox-catalog_proposal |
|---|---:|---:|
| Länge | 23.0 | **36.0** (+13.0, Faktor 1.56521737575531) |
| `nose_length` | 11.039999961853027 | 17.279998779296875 |
| `wing_chord` | 5.979999542236328 | 9.359999656677246 |
| `engine_length` | 3.679999828338623 | 5.759999752044678 |
| `wing_span` | 19.600000381469727 | unverändert |
| Body Width × Height | 7.0 × 4.0 | unverändert |
| `tail_height` | 2.5999999046325684 | unverändert |
| `detail_count` / Variant | 3 / 2 | unverändert |
| visueller Engine-Radius | 0.6299999952316284 | **1.25** (nur Formvorgabe für großen Heckantrieb) |

Die Graybox-Hülle ist von `z=-18` bis `z=+18` authored; der Modellursprung bleibt `(0,0,0)`. Die Längen- und Radiusabweichungen sind ausschließlich visuelle Asset-Geometrie, keine Rust-/Simulationsänderung.

### Hardpoint-Provenienz

Alle IDs, Arten, Anzahlen, Richtungen und Formeln kommen aus `data.rs`; die neuen Längen werden ausdrücklich als `catalog_proposal` ausgewiesen. Es existiert keine `simulation_definition`.

| Frame | Baseline-Position | Proposal-Position | Richtung / Debug |
|---|---|---|---|
| `ship.concept.06.spaehpfeil.F.0` | `[0, -0.6000000238418579, -8.739999771118164]` | `[0, -0.6000000238418579, -13.680000305175781]` | `-Z` / `F0` |
| `ship.concept.06.spaehpfeil.U.0` | `[-5.200000286102295, 0.47999998927116394, 6.900000095367432]` | `[-5.200000286102295, 0.47999998927116394, 10.800000190734863]` | `-Z` / `S0` |
| `ship.concept.06.spaehpfeil.U.1` | `[5.200000286102295, 0.47999998927116394, 6.900000095367432]` | `[5.200000286102295, 0.47999998927116394, 10.800000190734863]` | `-Z` / `S1` |

Die Quaternionen bleiben `[0,0,0,1]` in XYZW. `S0/S1` bezeichnen die beiden Sensor-/Utility-Plätze; die Labels werden ausschließlich aus dem Job für das Debug-Preview abgeleitet.

## Form und technische Konstruktion

- Lange, leichte militärische Pfeilform mit facettiertem Zentralrumpf, langer Bugschale, durchgehenden konkaven Tragpaneelen, drei Heckfinnen und großem Doppel-Heckantrieb; keine Klotzform und kein Ringflügel.
- Die Fixed-Bay öffnet sich nach vorn in der Bugschale. Beide Utility-Bays öffnen sich nach vorn in echten Nischen der Tragpaneele.
- Öffnungen bestehen aus separaten Fairing-Paneelen und editierbaren Hohlschalen. Bündige Rechteckrahmen, Innenwände, Führungsschienen, Klemmbacken, Power/Data-Anschlüsse und Innenmarken erklären die Funktion ohne Debugfarben.
- Nach der direkten Bildprüfung wurden die Fairing-Kanäle verkürzt, damit die Öffnungen in der Standard-Dreiviertelansicht sichtbar bleiben; die Hardpoint-Transforms bleiben unverändert. Die Bugspitze läuft als tiefer Kiel auf `z=-18` weiter. Debug-Pfeile sind nur in `DEBUG` verlängert. Die Side-Preview erhält einen gruppenlokal temporären Fill mit Exposure 0.90; Quelle, Materialien und Runtime-GLBs bleiben unverändert. Eine zentrale Detailkamera oder Shared-Pipeline-Änderung ist nicht erforderlich.
- Keine aufgeschraubten Außenringe, Cradles, Racks, Klotz-Anbauten, montierten Waffen oder Sensor-Module. Keine Booleans, destruktiven Source-Joins oder Modifier-Applies.
- Erkennbare `BRIDGE` mit Viewport, Dachsensor, Wartungspanel und Zugang. Große statische eigene Sensorik mit drei Optiken; keine Sensor-Drehpivots. Kleine Radiatoren.
- Benannte Einzelteile bleiben in genau einer `.blend` erhalten. `EDIT_Bevel` und `EXPORT_Triangulate` bleiben unbeapplied. Statische Teile werden nur unter `HULL`, `BRIDGE`, `SENSOR_ARRAY`, `PROPULSION` und den drei Hardpoint-Frames für den vorhandenen Parent+Material-Export gebündelt.
- LOD1/LOD2 verwenden weniger Querschnittssegmente, Loftsektionen und Kleinteile, nicht uniformes Skalieren. Für streng fallende Dreiecks- und Runtime-Mesh-Nodezahlen konsolidieren sie die blauen BRIDGE-Akzente in das vorhandene WarmGrey-Material; LOD0 bleibt unverändert. Separate grobe Kollision: elf aus LOD0-Baugruppen vermessene Boxen mit 0.12 Margin, maximal 16 erlaubt.
- Performance-Arbeitsziel: höchstens etwa 40 Runtime-Mesh-Nodes in LOD0. Das ist eine Arbeitshypothese aus dem Auftrag, kein Spielwert und keine harte Abnahmegrenze; Istwerte und eine etwaige Überschreitung werden offen berichtet.

## Lesende Referenzen und Herkunft

Verbindlicher Stil-/Technikquellstand: **`/home/gerd/space-adventure` bei `18c7e717c8bccf218556fd0eb0454be7ee34676b`**.

Gelesen wurden:

- `docs/ships/falcon.png`, `docs/ships/swift.png`, `docs/ships/warden.png`;
- `falcon()`, `swift()`, `warden()` in `tools/blender/ship_models.py`;
- `tools/blender/README.md`;
- aktuelle `assets/previews/ship_scout/ship.m2.scout.*.png` und `scripts/blender/jobs/ship_scout/builders.py` im Navpoint-Repo;
- validierte Referenz-Builder/Jobs von `ship_jaeger`, außerdem die Pipeline-, Schema- und Validator-Dateien.

Übernommen werden nur Ideen für schlanke Lofts, Pfeil-/Hecklinien und integrierte Öffnungen. Keine Binärdateien, Texturen, Schriften, fremden Maßstäbe oder Spielwerte wurden importiert. Der Ringflügel von `falcon()` und die breite Warden-Form werden nicht kopiert.

Der optionale alte Teilstand `/tmp/navpoint-wave0-ship_jaeger-backup/` wurde ausschließlich lesend als Referenz geprüft. Sein Spähpfeil-Stand hatte außenliegende Aufnahmen und 51 LOD0-Runtime-Mesh-Nodes; diese Probleme werden nicht übernommen. Alte `.blend`-/`.glb`-Dateien werden nicht geöffnet, importiert oder kopiert.

## Build-Ausführung und offene Nachweise

Initiale und Review-Builds liefen im isolierten Blender-MCP-CLI-Prozess mit der eigenen Wegwerfdatei `/tmp/navpoint-ship06-spaehpfeil-work.blend`. Nach einem MCP-Timeout und anschließendem Transportausfall wurde der finale korrigierte Stand mit demselben `scripts/blender/build.py` in einem separaten `blender --background`-Prozess erzeugt. Das ist eine ausdrückliche Abweichung vom verlangten MCP-Weg. Ein finaler MCP-Wiederhollauf und ein echter Reproducibility-Wiederholtest bleiben offen. Die interaktive Benutzerszene wurde nicht verändert; keine Shared-Pipeline-Datei wurde angepasst.

Lizenz/Herkunft: neue originale prozedurale Navpoint-Geometrie, `project_internal_original_procedural`, keine Drittanbieter-Assets. Parent-Review, externe Lizenzentscheidung, Viewer-/Bevy-Integration, A15-/Laufzeittest und Reproducibility-Wiederholtest bleiben getrennt und werden nicht vorgetäuscht.
