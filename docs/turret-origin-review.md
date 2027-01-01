# Unabhängige Review des Muzzle-Origin-Vertrags

> **Integrationsvermerk, 01.01.2027:** Der folgende Bericht wurde vom read-only Subagenten `turret-origin-audit` erstellt. Das Original `/tmp/navpoint-independent-review/report.md` hat SHA-256 `1a8e92e3aeb677adbef3d750eb415106076aac073f5450ef76eb0788397048bd`. Alle Kontrollkopien, Builds und Logs liegen unter `/tmp/navpoint-independent-review`; der Agent hat keine Repository-Dateien verändert. Seine Empfehlung war keine Nutzerentscheidung; der Nutzer hat anschließend ausdrücklich **„MUZZLE-Vertrag spezifizieren“** gewählt (siehe Status §21). Maßgeblich für den aktuellen Arbeitsstand ist [status-turret.md](../status-turret.md) §§16–24. Die Wiederherstellung des historischen `o`-Vertrags ist keine Sicherheitsfreigabe; produktive Mount-, Arc-, Modell- und Asset-Änderungen bleiben blockiert.

# Unabhängige Ursachenanalyse Muzzle-Origin

## Ergebnis und Empfehlung

**Die sieben `weapon_behaviour`-Failures wurden durch den Originwechsel `o → p` gegenüber den unveränderten Bestands-Fixtures/Assertions ausgelöst, nicht durch die Occlusion-Refaktorisierung und nicht durch die spätere Testmigration.** Der geparkte grüne Endstand beruhte dagegen auf **beidem**: Produktionsvertrag `p` **und** migrierten Tests. Das ist kein Nachweis, dass die ursprünglichen Regressionen fachlich behoben wurden.

**Empfehlung für jetzt: Option 3 – nur unabhängige Beweistests ohne Produktivänderung.** Die Wiederherstellung von `o` ist als Rücknahme des ungeprüften Patchs nachvollziehbar, aber keine Sicherheitsfreigabe für `o`: Ein unabhängiger Test fand unter `o` einen emittierten PD-Strahl durch eine eigene Simulations-AABB. Mittelfristig ist **Option 2**, ein waffen-/mountspezifischer tatsächlicher `MUZZLE_`-Vertrag, das schlüssigste Zielbild. **Option 1**, globales `p` mit neuen Sockets/Visuals, ist mit der vorliegenden Evidenz nicht freigebefähig.

## 1. Dateistände: Produktion versus Tests

`/tmp/navpoint-origin-review-current` ist eine Textdatei mit dem Ziel `/tmp/navpoint-origin-review-20270101T175933Z`. Im Folgenden bezeichnet `before/` bzw. `current/` genau deren Unterverzeichnisse, nicht den aktuellen Repo-Stand.

**Bestätigt:** Alle acht in `before/` vorhandenen Dateien sind in `/home/gerd/Navpoint` byte-identisch mit `before/`; keine entspricht dem geparkten `current/`. Die zusätzliche Datei `current/crates/simulation/tests/turret_origin_safety.rs` fehlt im Repo. Der Git-Status ist seit Review-Beginn unverändert (`/tmp/navpoint-independent-review/repo-status.diff` ist leer). Andere bereits vorhandene Working-Tree-Änderungen blieben unangetastet.

### Produktion

| Datei | Geparkter Diff `before → current` | Repo jetzt |
|---|---|---|
| `crates/simulation/src/weapon_geometry.rs` | Für rotierende Mounts `occlusion_origin_local` von `p+local_up*1.5` auf `p`; `SHIP_TURRET_BARREL_HEIGHT` entfernt; gemeinsame f32/f64-Helfer für Bounds, Far Endpoint und Epsilon | `repo == before`, SHA-256 `dde55a6b…`; geparkt `b3b2b31d…` |
| `crates/simulation/src/turret_coverage.rs` | Intervall-Origin ebenfalls `o → p`; doppelte Konstanten/Bounds/Far-Berechnung durch gemeinsame Helfer ersetzt | `repo == before`, SHA-256 `758c69f4…`; geparkt `39cd5871…` |

Diese Produktionsdiffs ändern keine Hardpoint-Koordinaten, Arcs, Loadouts oder Assets. `hardpoints.rs` und `turrets.rs` haben im Repo und im Meshbericht dieselben Hashes wie in den Original-Logkopien.

### Tests

| Datei | Wesentliche Migration im geparkten Stand |
|---|---|
| `crates/simulation/tests/weapon_behaviour.rs` | Unabhängiges f64-Slab-Orakel; Ziele auf `standard_clear_point(...)` verlegt; Holk-Richtung `0.05 → 0.1`; PD-Test umbenannt, mit bedingter Low-Fire-Erwartung und zusätzlicher Emitted-Ray-Prüfung |
| `crates/simulation/tests/shields_and_turrets.rs` | Aus der allgemeinen Feuer-Assertion wird bei unabhängigem AABB-Hit eine `SelfOccluded`/No-Shot-Erwartung |
| `crates/simulation/tests/ship_verification.rs` | `p`-Coverage-Goldens; synthetische Box `min.y 3.5 → 2.5`; Below-Plane-Feuertest von `Scout` auf `Standard` umgestellt |
| `crates/simulation/tests/turret_intervals.rs`, `turret_runtime_parity.rs` | `p`-Fixtures/Goldens und zusätzliche unabhängige Origin-/Emitted-Ray-Orakel |
| `crates/simulation/tests/fleet.rs` | Nur `retain` der alten Target-Entity in `TestSector` und `SectorRegistry` vor `despawn`; **kein** Target wird aus der Szenario-Auswahl entfernt |
| `crates/simulation/tests/turret_origin_safety.rs` | Neue fünf Tests, die `p` bereits als entschiedenen Vertrag voraussetzen; im Repo nicht vorhanden |

Die vollständigen Diffs liegen unter `/tmp/navpoint-independent-review/*.diff`.

## 2. Kausalität der sieben Failures

### Vorhandene Logs

- `/tmp/navpoint-muzzle-origin.bCtWIt/contract4-simulation-all.log:807-879`: exakt die sieben genannten Failures, **36 bestanden/7 fehlgeschlagen**. Die Zeilennummern und der ursprüngliche PD-Testname passen zur unmigrierten `weapon_behaviour.rs`.
- `/tmp/navpoint-muzzle-origin.bCtWIt/weapon-migration1.log:29-57`: nach der Migration **43/43 bestanden**. Zeilen 39–51 zeigen zugleich für Scout und Standard voraus `initial_hit=Some(...)`, aber `lowest=f32::MAX`; seitlich ist der Anfangsstrahl frei und der tiefste Schuss etwa `3.67°` bzw. `3.09°`.
- `/tmp/navpoint-muzzle-origin.bCtWIt/before-origin-safety-v2.log:24-38`: Unter `o` schneidet ein synthetischer tatsächlich emittierter `PendingShot` ab `p` eine eigene AABB; drei der fünf neuen `p`-Vertragstests scheitern. `/tmp/navpoint-muzzle-origin.bCtWIt/after-origin-initial.log:7-15`: Dieselben fünf Tests bestehen unter `p`. Das beweist interne `p`-Konsistenz, aber keine GLB-/Mesh-Freiraumfreigabe.

### Kontrollierte Isolation ausschließlich in `/tmp`

Arbeitskopie: `/tmp/navpoint-independent-review/work`; Target: `/tmp/navpoint-independent-review/target`; reproduzierbares Skript: `/tmp/navpoint-independent-review/run_isolation.sh`. Aufruf je Variante:

`cargo test --locked --offline -p navpoint-simulation --test weapon_behaviour -- --nocapture`

„alt“/„migriert“ bezieht sich nur auf `weapon_behaviour.rs`; alle übrigen Dateien bleiben konstant.

| Produktion + Testdatei | Ergebnis | Log unter `/tmp/navpoint-independent-review/results/` |
|---|---:|---|
| `before` + alt | 43/43 ok | `01_before_before.log` |
| geparkt `current` + alt | **36 ok, genau dieselben 7 Failures** | `02_current_before.log` |
| `before` + migriert | 42 ok, 1 Failure: unabhängiger PD-Emitted-Ray-Hit | `03_before_current.log` |
| geparkt `current` + migriert | 43/43 ok; dieselben `PD_LOW`-Werte wie im Original-Log | `04_current_current.log` |
| **nur Originänderung `o → p`** + alt | **36 ok, exakt dieselben 7 Failures** | `05_p_only_before.log` |
| voller Refactor, aber Origin wieder `o` + alt | 43/43 ok | `06_refactor_o_before.log` |

Die Variante `p_only` ändert nur die beiden Origin-Funktionen; `refactor_o` behält dagegen den gesamten geparkten Refactor und dreht nur den Origin zurück. Damit ist für dieses Testbinary der Originwechsel hinreichend und innerhalb des vollständigen Patches notwendig für die sieben Failures. Die Aussage zur Refaktorisierung gilt nur für dieses Binary, nicht als globale Äquivalenzprüfung.

### Zuordnung der sieben Tests

- **Fünf zielpositionsabhängige Tests:** `a_turret_counts_a_station_that_is_after_the_ship_as_an_enemy`, `an_emp_torpedo_kills_turrets_and_drive`, `defend_is_the_default_and_answers_attackers_only`, `launchers_on_turrets_wait_for_the_order_in_every_mode`, `my_target_takes_the_selection_and_falls_back_to_defending`. Alt schlagen fehl, weil kein Schuss/Schaden erfolgt; die Migration verlegt NPC/station auf `standard_clear_point(200/300/400)` bzw. zusätzlich `+X*60`. Damit ist eine Unverträglichkeit der alten Fixtures mit `p` belegt. **Der konkrete `FireBlockReason`/Target-Acquisition-Pfad ist in den Logs nicht festgehalten**; daraus folgt nicht automatisch, dass jede neue Blockade ein Produktionsdefekt ist.
- **`the_holks_large_mounts_stand_clear_of_its_hull_and_see_out`:** Alt scheitert direkt an `!blocked(deck, Vec3::new(0.0,0.05,-1.0))`. Die Migration ersetzt diese Richtung durch `0.1` und entfernt damit die bisherige `0.05`-Erwartung aus der Prüfung. Das ist eine Assertion-/Fixture-Änderung, kein unveränderter Regressionstest.
- **`point_defense_of_scout_and_standard_fires_low_ahead_and_abeam`:** Alt verlangt in allen sechs Fällen einen Schuss unter `<5°` und scheitert zuerst bei Scout voraus ohne Schuss. Der migrierte, umbenannte Test verlangt bei `initial_hit.is_some()` stattdessen `lowest == f32::MAX || lowest >= 5.0`; kein Low Shot wird dann akzeptiert. In keiner getesteten Kombination sind die ursprüngliche Low-Fire-Erwartung und die neue unabhängige No-own-AABB-hit-Prüfung gemeinsam erfüllt. Das grüne `p+migriert` entsteht daher auch durch die geänderte Erwartung.
- **Gegenbefund zu `o`:** `03_before_current.log` meldet unter historischer Produktion einen tatsächlich emittierten PD-Strahl mit unabhängigem f64-Hit `Some((1, 6.562384…, 12.774106…))`. Das ist ein Beleg gegen eine unqualifizierte `o`-Freigabe, aber nur gegen die **Simulations-AABBs**, nicht gegen das sichtbare GLB-Mesh.

## 3. `p`, historisches `o` und sichtbare GLB-Muzzles

### Bestätigte Fakten

1. **Simulation:** `definitions.rs:11-12` bezeichnet `local_position` bereits als Muzzle Offset. `hardpoints.rs:255-260` berechnet `muzzle_world_position` aus `p`; `turrets.rs:965-971,1069-1078` verwendet sie für Zieloffset/Distanz und `PendingShot`. Der geparkte Patch änderte primär die **Okklusion** von rotierendem `o` auf `p`, nicht den bereits vorhandenen Shot-Ursprung. Fixed Mounts nutzten schon vorher `p`.
2. **Historischer Bericht:** `/tmp/navpoint_final_report.md:86-110` und `/tmp/navpoint_final_summary.json` beschreiben den geparkten `p`-Stand (`weapon_geometry.rs` `b3b2b31d…`). Ihre Formulierung „aktuell im Code“ ist nach der Wiederherstellung überholt; der Repo-Stand hat `dde55a6b…` und wieder `o` für rotierende Okklusion.
3. **Direkter GLB-Abgleich:** `/tmp/navpoint-independent-review/glb-node-check.log` dekodiert `/home/gerd/Navpoint/assets/runtime/weapons/weapon.pulse_turret.base.m.lod0.glb`. Der Rest-Emitter ist waffenlokal `[0,1.82,-3]`. Am T0 lauten laut Meshbericht `p=(-22,11.94,-48)`, `o=(-22,13.44,-48)`, sichtbarer Pulse-M-Muzzle `(-22,13.7600000823,-51)`. Also ist weder `p` noch `o` dieser Emitter; `o` verfehlt ihn zusätzlich tangential. Über das Inventar beträgt der Restabstand zum alten `o` etwa `1.332–5.374` Einheiten.
4. **Waffen- und animationspezifisch:** Das T0-Inventar enthält **1–12 `MUZZLE_`-Knoten je Waffe** (`/tmp/navpoint-independent-review/muzzle-count-distribution.txt`, aus `/tmp/navpoint_muzzle_envelopes.json`). Der Viewer mittelt deren `GlobalTransform`-Positionen für visuelle Strahlen (`crates/game/src/ordnance.rs:150-164`, `combat_beams.rs:136-158`), während die Simulation `p` verwendet. Yaw/Pitch verändert die echten Nodes; Simulations-, Viewer- und Manifest-Pitchdomänen sind laut Meshbericht unterschiedlich.
5. **Keine Freiraumfreigabe:** `/tmp/navpoint-muzzle-origin.bCtWIt/coverage-before-after.md` zeigt beispielsweise `Kompass` Covered `958→821`, SelfOccluded `50→187`, und `Lotse` `850→701`, `86→235`. Das ist ein diskretes AABB-Raster, keine Runtime- oder Mesh-Coverage. Der Meshbericht bewertet alle Kandidaten als **NO-GO**, den Mirror als definitiven statischen NO-GO; bereits bei T0/R500 gibt es 416 diskrete Fälle „p-AABB frei, aber LOD0-Hit“. Kontinuierliche Full-3D-Waffen-Sweeps und dynamische Pfade bleiben offen. Muzzle-Punkt-Hüllen und Vertex-Y-Minima sind keine Kollisions-Clearance.

### Optionsbewertung

| Option | Bewertung | Voraussetzungen |
|---|---|---|
| **1: `p` konsequent, neue Sockets/Visuals** | Derzeit **nicht empfehlen**. `p` hat einen Simulationsvertrags-Anker, ist aber ein statischer Mount-Punkt und repräsentiert die waffenspezifischen animierten Emitter nicht. Neue Sockets allein würden Simulation und sichtbare Barrel-Enden nicht angleichen; ein Visual-Redesign wäre eine große Inhaltsänderung bei offenem Mesh-NO-GO. | Ausdrückliche Entscheidung für `p` als alleinigen logischen und visuellen Emitter; neu konstruierte Sockets/Visuals über den gesamten Animationsraum; kontinuierliche Mesh-/Dynamik-Sweeps und unveränderte Bestands-Runtime-Tests. |
| **2: waffen-/mountspezifischer tatsächlicher `MUZZLE_`-Vertrag** | **Bestes Zielbild, aber noch nicht produktiv freigebefähig.** Es entspricht den Released Assets und der bisherigen Viewer-Verwendung und vermeidet den beliebigen universellen `1.5`-Offset. | Autoritative Muzzle-Daten in Simulation/Content statt Viewer-`GlobalTransform` als Simulationswahrheit; eindeutige Regel für 1–12 Nodes pro Schuss; deterministische Aim/Muzzle-Kopplung und Frame-/Pitch-Parität; kontinuierliche Full-3D-Sweeps über alle kompatiblen Waffen und dynamischen Keep-outs; unabhängige 60-Hz-Emitted-Ray-, Target-, Turning-, Energie- und Ammo-Tests; reproduzierbare GLB-/Manifest-Erzeugung. |
| **3: vorerst nur unabhängige Beweistests** | **Klare Sofort-Empfehlung.** Bestands-Fixtures und Assertions bleiben unverändert; `p`, `o` und GLB-Muzzles werden getrennt vermessen. Bekannte Hits bleiben sichtbare Review-Blocker statt durch Zielverlegung oder bedingte Erwartungen grün gerechnet zu werden. | Unabhängiges f64-Orakel für tatsächliche `PendingShot`/PD-Strahlen gegen Simulations-AABBs, separate GLB-Node-/TRS-Prüfungen und ausdrücklich dokumentierte offene `o`/`p`-Sicherheitsfrage. Keine Produktivkoordinaten, Assets oder Bestands-Testmigrationen. |

## Offene Unsicherheiten

- Für die fünf zielpositionsabhängigen Failures und den genauen PD-Gate-Pfad fehlen Gate-Logs; keine weitergehende Defektzuordnung ist belegt.
- AABB-Treffer sind nicht mit sichtbaren Mesh-Treffern gleichzusetzen. Kontinuierliche Full-3D-Sweeps, dynamische Kopplungen und eine vollständige Bevy-Viewer-Runtime-Prüfung wurden nicht nachgeholt; dieser Review dekodierte GLB-Nodes und prüfte Code/Messdaten, ohne ein gerendertes Szenario zu fahren.
- Die grünen `final-*`-Logs des ursprünglichen Agenten betreffen den migrierten geparkten Stand und heben die obigen Kontrollbefunde nicht auf.

**Repo-Integrität:** Keine Repo-Edits, Commits, Asset-/Mount-Migrationen oder Bestands-Teständerungen. Sämtliche neuen Skripte, Kopien, Builds und Logs liegen unter `/tmp/navpoint-independent-review`.
