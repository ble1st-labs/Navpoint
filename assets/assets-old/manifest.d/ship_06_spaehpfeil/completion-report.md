# Abschlussbericht – ship.concept.06.spaehpfeil

## 1. Ergebnis und Scope

- **Asset-ID:** `ship.concept.06.spaehpfeil`
- **Gruppe:** `ship_06_spaehpfeil`, genau ein Job, genau ein Asset, keine Aliase oder zusätzlichen Varianten.
- **Status:** `graybox`; weder `implemented` noch `runtime_verified`.
- **Branch:** `docs/game-asset-design`; **kein Commit und kein Push**.
- **Form:** langer, leichter militärischer Pfeil mit facettiertem Rumpf, kurzen Flügelspitzen, großer statischer Sensorik, erkennbarer BRIDGE und großem Doppel-Heckantrieb.
- **Aufnahmen:** eine vertiefte Fixed-Bay und zwei vertiefte Sensor-/Utility-Bays mit Hüllenpaneelen, editierbaren Hohlschalen, bündigen Rahmen, Innenschienen, Klemmbacken und Power/Data-Anschlüssen. Keine Außen-Cradles, Außenringe oder Klotz-Anbauten.
- **Nicht montiert:** keine Waffen, Utility-Module, Mounts, Pivots, Muzzles oder Anker-Frames. Mining ist nicht Gegenstand dieses Assets; es gibt auch keine Drill-/Bohrer-Geometrie.
- **Scope-Nachweis:** keine Rust-/Simulationsänderungen, keine Root-Manifest-Änderung und keine Änderung an gemeinsamen Pipeline-Dateien oder fremden Bestandsdateien. Der vorher/nachher Hashvergleich fand **0 veränderte und 0 gelöschte Bestandsdateien**. Parallele Zugänge in `ship_02_reparaturwerft`, `ship_03_bergungswerft` und `ship_05_pfeil` wurden nicht verändert, zurückgesetzt oder als eigene Arbeit beansprucht. Während des Audits erschienen zwei nicht eigene `.pyc`-Dateien unter `scripts/blender/__pycache__/` zeitgleich mit `/tmp/ship03-schema-tests.log`; der parallele Owner entfernte sie vor dem letzten Statuslauf wieder. Der finale Integritätsbericht listet keine externen Binär-/Cache-Dateien mehr. Die eigenen Pfade sind cache- und temp-frei.

## 2. Alle eigenen Gruppenpfade

### Job und gruppenlokale Quellen

- `scripts/blender/jobs/ship_06_spaehpfeil/group.json`
- `scripts/blender/jobs/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.json`
- `scripts/blender/jobs/ship_06_spaehpfeil/builders.py`
- `scripts/blender/jobs/ship_06_spaehpfeil/catalog.py`
- `scripts/blender/jobs/ship_06_spaehpfeil/design_notes.md`
- `scripts/blender/jobs/ship_06_spaehpfeil/enrich_manifest.py`
- `scripts/blender/jobs/ship_06_spaehpfeil/integrity_checks.py`

### Editierbare Quelle

- `assets/blender/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.blend`
- SHA-256: `6f38f726cd8e47d02ca9b3734ed38a9b274dcd3773433749691b6a7f178560ea`

Genau eine `.blend` mit benannten getrennten Teilen: 147 LOD0-, 128 LOD1- und 79 LOD2-Einzelteile sowie 11 Kollisions- und 9 Debug-Meshes, insgesamt 374 persistente Mesh-Teile. Es bestehen 374 unbeapplied `EXPORT_Triangulate`- und 12 unbeapplied `EDIT_Bevel`-Modifier. Kein destruktiver Source-Join, kein Modifier-Apply und kein Boolean. Temporäre Export-Joins erfolgen ausschließlich in der vorhandenen Pipeline auf Duplikaten nach Parent+Material.

### Runtime-Exporte

- `assets/runtime/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.lod0.glb`
- `assets/runtime/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.lod1.glb`
- `assets/runtime/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.lod2.glb`
- `assets/runtime/ship_06_spaehpfeil/ship.concept.06.spaehpfeil_collision.glb`

### Previews

- `assets/previews/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.three_quarter.png`
- `assets/previews/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.side.png`
- `assets/previews/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.debug_collision.png`
- `assets/previews/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.debug_hardpoints.png`

### Manifeste und Nachweise

- `assets/manifest.d/ship_06_spaehpfeil/manifest.json`
- `assets/manifest.d/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.asset.json`
- `assets/manifest.d/ship_06_spaehpfeil/source-verification.json`
- `assets/manifest.d/ship_06_spaehpfeil/verification.json`
- `assets/manifest.d/ship_06_spaehpfeil/visual-review.json`
- `assets/manifest.d/ship_06_spaehpfeil/integrity-checks.json`
- `assets/manifest.d/ship_06_spaehpfeil/completion-report.md`

`finalize.py --group ship_06_spaehpfeil` wurde **ohne `--write-root`** ausgeführt (`root_written: false`).

## 3. Geometrie-Proposal und Längenabweichungen

Die binary32-Formeln aus `crates/game/src/model_catalog/data.rs` (`CONCEPT_SHIPS`, `concept_geometry`, `concept_hardpoints`, `concept_hardpoint_position`) sind in `catalog.py` transkribiert und werden vom Builder gegen den Job geprüft. Job und angereichertes Asset-Manifest enthalten `geometry_provenance`, `design_geometry`, `design_transforms` und die folgenden ausdrücklichen Abweichungen:

| Parameter | data.rs-Baseline | Graybox-catalog_proposal |
|---|---:|---:|
| Länge | 23.0 | **36.0** (+13.0, Faktor 1.56521737575531) |
| `nose_length` | 11.039999961853027 | 17.279998779296875 |
| `wing_chord` | 5.979999542236328 | 9.359999656677246 |
| `engine_length` | 3.679999828338623 | 5.759999752044678 |
| visueller Engine-Radius | 0.6299999952316284 | **1.25** |
| `wing_span` | 19.600000381469727 | unverändert |
| Body Width × Height | 7.0 × 4.0 | unverändert |
| `tail_height` | 2.5999999046325684 | unverändert |
| `detail_count` / Variant | 3 / 2 | unverändert |

Die sichtbaren Z-Bounds sind in allen LODs exakt `-18/+18`, der Ursprung bleibt `(0,0,0)`. Die Radiusabweichung dient nur der geforderten großen Heckoptik und ist kein Schub-, Energie-, Masse- oder sonstiger Spielwert. World Units haben weiterhin keine Meterzuordnung.

## 4. Hardpoint-Provenienz

**Exakt 1F / 0T / 0M / 2U** gemäß `data.rs` und `docs/ship-concepts.md` Abschnitt 2, Eintrag 06. `docs/universal-loadouts.md` §6.2 nennt `1×FP-S/H40 (SD)` und `2×SRV-S` als Zielkonzepte; am Basismodell ist nichts montiert.

Alle Transforms sind `catalog_proposal` aus den unveränderten data.rs-Formeln mit der dokumentierten Proposal-Länge 36. Es existiert keine `simulation_definition`. Richtungen bleiben `-Z`, Quaternionen `[0,0,0,1]` in XYZW.

| ID / Debug | Art | Baseline-Position | Proposal-Position | Physischer Scope |
|---|---|---|---|---|
| `ship.concept.06.spaehpfeil.F.0` / `F0` | Fixed | `[0, -0.6000000238418579, -8.739999771118164]` | `[0, -0.6000000238418579, -13.680000305175781]` | `FIXED_BAY__ship.concept.06.spaehpfeil.F.0` |
| `ship.concept.06.spaehpfeil.U.0` / `S0` | Utility | `[-5.200000286102295, 0.47999998927116394, 6.900000095367432]` | `[-5.200000286102295, 0.47999998927116394, 10.800000190734863]` | `UTILITY_BAY__ship.concept.06.spaehpfeil.U.0` |
| `ship.concept.06.spaehpfeil.U.1` / `S1` | Utility | `[5.200000286102295, 0.47999998927116394, 6.900000095367432]` | `[5.200000286102295, 0.47999998927116394, 10.800000190734863]` | `UTILITY_BAY__ship.concept.06.spaehpfeil.U.1` |

Ein speicherloser Raycast am finalen Builder-Stand bestätigt für alle drei Achsen: Der erste Treffer ist die jeweilige `RearBulkhead`; kein `NosePanel` oder Flügelpanel blockiert die Öffnung. Die ferne Utility-Bay ist in der einen Standard-Dreiviertelansicht perspektivisch teilweise verdeckt; die nahe Utility- und die Fixed-Öffnung sind mit Rahmen und Vertiefung sichtbar.

## 5. LOD-, Kollisions- und Performance-Werte

| Stufe | Dreiecke | Vertices | Runtime-Mesh-Nodes | Editierbare sichtbare Teile |
|---|---:|---:|---:|---:|
| LOD0 | **4.652** | 2.612 | **29** | 147 |
| LOD1 | **2.732** | 1.616 | **28** | 128 |
| LOD2 | **1.160** | 732 | **25** | 79 |
| Kollision | **132** | 88 | **11** | 11 grobe Boxen |

- LOD1/LOD0: **58,7274 %**; LOD2/LOD0: **24,9355 %**. Die Dreiecksfolge ist streng fallend und liegt in den design.md-Arbeitskorridoren von etwa 40–60 % und 10–25 %.
- Auch die Runtime-Mesh-Nodes sind mit **29 > 28 > 25** streng fallend. Die letzte Optimierung konsolidierte ausschließlich LOD1-/LOD2-BRIDGE-Akzente von `utility` auf das vorhandene `warm_grey`; LOD0-Geometrie und -Materialien blieben unverändert.
- LOD0 liegt im Job-Arbeitsbudget 3.000–8.000 Dreiecke.
- Das LOD0-Ziel von höchstens etwa 40 Runtime-Mesh-Nodes wird mit **29** eingehalten; **keine Node- oder Triangelbudget-Überschreitung**.
- Statische Teile nutzen nur `HULL`, `BRIDGE`, `SENSOR_ARRAY`, `PROPULSION` und die drei Hardpoint-Frames als Parent. Es gibt keine zusätzlichen beweglichen Pivots.
- Die separate Kollision aus elf groben Boxen umschließt die LOD0-Bounds. Kollisions-Bounds: min `[-9.971961975097656, -2.0199999809265137, -18.1200008392334]`, max `[9.971961975097656, 4.819999694824219, 18.1200008392334]`.
- Bewusste Geometrieabweichungen sind ausschließlich die oben tabellierten Proposal-Werte für Länge, abgeleitete Längen und Engine-Radius; sie sind keine Performance-Messung und keine Spielwerte.

## 6. Quellen-, Validator- und Integritätschecks

- `inspect_sources.py --group ship_06_spaehpfeil`: **bestanden** beim echten Reopen ohne Speichern. Exakt drei Hardpoint-Frames, keine Mount-/Pivot-/Muzzle-/Anchor-Frames, separate DEBUG-Collection, keine gespeicherten Preview-Objekte, 374 Einzelteile und unbeapplied Modifier bestätigt.
- `finalize.py --group ship_06_spaehpfeil`: **bestanden**, ohne Root-Schreibzugriff.
- `validate.py --group ship_06_spaehpfeil`: **bestanden mit 478 Checks und 0 Fehlern**. Einzige Warnung: `ship_06_spaehpfeil: reproducibility report missing`.
- `python3 scripts/blender/test_job_schema.py`: **14/14 Tests bestanden**.
- `integrity_checks.py`: **125 Checks bestanden, 0 Fehler**. Darunter unabhängige GLB-JSON-/Mesh-/Triangelzählung, Hardpoint-Formeln, streng fallende Dreiecks- und Node-Folgen, LOD-Verhältnisse, Kollisionsbounds, PNG-Formate, alle Output-/Source-/Preview-Hashes, JSON-Parsing, Python-AST, Whitespace, Artefakt- und Git-Prüfungen.
- `git diff --check`: bestanden. Eigene Textdateien haben saubere Whitespaces und finale Newlines; keine eigenen Caches, Backups oder Tempdateien im Repo.
- Alle finalen Runtime-/Preview-/Quellen-Hashes sind kohärent mit Fragment, Gruppenmanifest, Source-Report und `visual-review.json`.

## 7. Visuelle Prüfung

`assets/manifest.d/ship_06_spaehpfeil/visual-review.json` ist `passed` und hashaktuell. Alle vier finalen PNGs wurden nach dem letzten Build direkt mit `read_file` gesichtet; Fixed-/Utility-, Label-/Pfeil- und Side-Ausschnitte wurden zusätzlich vergrößert geprüft.

- `three_quarter` und `side`: Pfeilsilhouette, vertiefte Aufnahmen, BRIDGE, Sensorik und Heckantrieb lesbar; keine offensichtlichen Normalfehler oder störenden Z-Fighting-Artefakte.
- `debug_collision`: ausschließlich grobe orange Basiskanten der elf Kollisionsboxen, keine Hull und keine Hull-Triangulation.
- `debug_hardpoints`: job-abgeleitete Labels `F0/S0/S1` und drei sichtbare parallele `-Z`-Pfeile auf Ghost-Hull, keine Kollision.
- Der Side-Fill mit Exposure 0.90 ist ausschließlich temporär und gruppenlokal; Quelle, Materialien und Runtime-GLBs bleiben unverändert.
- Keine zentrale Detailkamera und keine Shared-Pipeline-Änderung wurden eingeführt. Eine optionale zusätzliche Detailansicht kann im Parent-Review angefragt werden; die offenen Achsen sind bereits per Raycast nachgewiesen.

## 8. Stil-/Technikreferenz und Herkunft

Verbindlich dokumentiert in `design_notes.md`, Job und Manifest ist der eigene ältere Stil-/Technikquellstand:

**`/home/gerd/space-adventure` bei `18c7e717c8bccf218556fd0eb0454be7ee34676b`**.

Gelesen wurden `docs/ships/falcon.png`, `swift.png`, `warden.png`, die Funktionen `falcon()`, `swift()`, `warden()` in `tools/blender/ship_models.py` und `tools/blender/README.md`. Außerdem dienten die aktuellen Scout-Bilder/Builder und validierte Gruppen nur lesend als Referenz. Der optionale alte Teilstand `/tmp/navpoint-wave0-ship_jaeger-backup/` wurde nur lesend zur Problemanalyse verwendet; keine alte Binärdatei wurde geöffnet, importiert oder kopiert.

Übernommen wurden nur Form-/Technikideen. Keine Binärmeshes, Texturen, Schriften, fremden Maßstäbe oder Spielwerte. Herkunft/Lizenz: `project_internal_original_procedural`, keine Drittanbieter-Assets.

## 9. Build-Ausführung – ausdrückliche Abweichung

Initiale und Review-Builds liefen mit Blender 5.2.3 im isolierten **Blender-MCP-CLI**-Prozess unter `/tmp/navpoint-ship06-spaehpfeil-work.blend`. Nach einem 60-Sekunden-MCP-Timeout und anschließendem `mcp_transport_failed` war der MCP-Dienst auch bei wiederholten Versuchen nicht mehr erreichbar.

Der finale korrigierte Stand und der Reopen-Check wurden deshalb mit demselben gruppenlokalen `build.py` beziehungsweise `inspect_sources.py` in separaten **`blender --background`**-Prozessen ausgeführt. Das ist eine Abweichung vom verlangten MCP-Weg und wird nicht als MCP-Erfolg ausgegeben. Die interaktive Benutzerszene wurde nicht verändert; keine Shared-Pipeline-Datei wurde angepasst. Ein finaler MCP-Wiederhollauf bleibt offen.

## 10. Offene Punkte

1. **Finaler MCP-Wiederhollauf:** wegen Transportausfalls offen; finaler Stand nutzt den oben dokumentierten isolierten CLI-Fallback.
2. **Reproducibility:** kein echter unabhängiger Wiederholtest durchgeführt. Es gibt bewusst kein `reproducibility.json`; dies ist die einzige Validator-Warnung. Bit-identische BLEND- oder Runtime-Wiederholung wird nicht behauptet.
3. **Review/Freigabe:** Parent-Design-Review und externe Lizenzentscheidung offen; Status bleibt `graybox`.
4. **Laufzeit:** keine Viewer-/Bevy-Integration, kein Runtime-Test, kein Galaxy-A15-/Touch-/Performance-Test und kein `runtime_verified`.
5. **Maßstab/LOD:** verbindliche World-Unit-Meterzuordnung und LOD-Übergangsdistanzen bleiben offen.
6. **Detailansicht:** die ferne Utility-Bay ist in der einen Standardansicht teilweise verdeckt; Geometrie und Achse sind per Raycast geprüft. Eine zusätzliche Detailkamera ist optional und wurde nicht heimlich in die Shared Pipeline eingebaut.

## 11. Reproduktionskommandos

Kanonischer Generator gemäß Manifest:

```bash
blender --background --factory-startup --threads 1 \
  --python scripts/blender/build.py -- \
  --job scripts/blender/jobs/ship_06_spaehpfeil/ship.concept.06.spaehpfeil.json
python3 scripts/blender/jobs/ship_06_spaehpfeil/enrich_manifest.py --group ship_06_spaehpfeil
blender --background --factory-startup --threads 1 \
  --python scripts/blender/inspect_sources.py -- --group ship_06_spaehpfeil
python3 scripts/blender/finalize.py --group ship_06_spaehpfeil
python3 scripts/blender/validate.py --group ship_06_spaehpfeil
python3 scripts/blender/test_job_schema.py
```

Beim tatsächlichen finalen Fallback wurde `/tmp/navpoint-ship06-spaehpfeil-work.blend` statt `--factory-startup` als isolierte Ausgangsdatei verwendet. Die eigenen Integritätschecks lauten:

```bash
python3 scripts/blender/jobs/ship_06_spaehpfeil/integrity_checks.py \
  --foreign-before /tmp/navpoint-ship06-foreign-before.sha256 \
  --foreign-after /tmp/navpoint-ship06-foreign-after.sha256
```

Die `/tmp`-Inventare und Logs sind Arbeitsnachweise außerhalb des Repos; es wurden keine Caches, Backups oder Tempdateien im Repo abgelegt.
