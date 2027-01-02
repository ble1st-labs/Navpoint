# Status Turret-Coverage und Mount-Neuverteilung

Stand: 2027-01-02, fortlaufend. Branch: `devel`. Diese Datei ist die dauerhafte Arbeits- und Entscheidungsgrundlage für die Turret-Arbeit. Sie wird bei jedem Teilschritt aktualisiert, damit ein Context-Compaction keinen Stand verliert. Maßgeblich sind die ausdrücklichen Nutzerentscheidungen und die jeweils tatsächlich nachgewiesenen Code-/Teststände, nicht ältere Planungen.

## 1. Verbindlicher Nutzerauftrag und spätere Präzisierungen

Ursprünglicher Wortlaut:

> die empfehlung 1 -3 so gut, von subagenten erledigen lassen, zu entscheidene punkte: 1. turrets auf unterseite und der rest, 2 empfehlung, 3 ja, 4 ja turrets seitlich auch in ordnung. bei den größeren schiffe turrests oben, an den seiten und unten, mounts neuverteilung, modelle nicht großartig verändern. hierüfr soll der agent ein status-turret.md pfegen mit entschiedungen und anforderungen, damit durch compacten nichts verlorengeht

Nach Rückfragen hat der Nutzer ausdrücklich ausgewählt:

- **Klassenumfang:** `L, XL und XXL`.
- **Polier:** `Mit PD-Matrix umbauen`.
- **Zielumfang:** `Vollkugel`.
- **Feuerbögen:** `Minimal anpassen`.
- **Originvertrag nach der Runtime-Review:** `Muzzle p vereinheitlichen` wurde ausdrücklich ausgewählt. Zuerst unabhängige Emitted-Ray-Tests, danach Zielrichtung/Distanz, Eigenschiff-Okklusion und Shot gemeinsam ab tatsächlichem Muzzle `p=local_position`; Sicherheitskonstanten bleiben unverändert. **Diese Nutzerentscheidung ist nicht zurückgenommen.** Ihre erste Implementierung wurde nach Bestandsregressionen und neuen Mesh-Befunden jedoch unterbrochen, geparkt und der Working Tree auf den verifizierten Vor-Origin-Stand zurückgesetzt. Die erneute Umsetzungswahl ist in Abschnitt 19 dokumentiert; der Nutzer hat in Abschnitt 21 die **Spezifikation** eines echten `MUZZLE_`-Vertrags beauftragt. Bis zur Spezifikationsreview und gesonderten Umsetzungsfreigabe ist der historische Codevertrag nur ein dokumentierter Review-Zwischenstand, keine stille neue Designentscheidung.

## 2. Verbindliche Entscheidungen und Anforderungen

### Freigegebener Umfang

- Die Empfehlung beziehungsweise der Schrittplan **1–3** soll von Subagenten bearbeitet werden: Runtime-Parität, kontinuierliche 0°-Intervallmessung und Befundbewertung/optionaler Mesh-Pilot.
- Die Mount-Neuverteilung ist ausdrücklich als Produktivarbeit beauftragt. Sie gilt für **L/XL/XXL einschließlich Polier**. Minimale, begründete Feuerbogen-Anpassungen sind erlaubt, wenn die Neuverteilung allein nicht ausreicht; jede solche Änderung muss einzeln dokumentiert und getestet werden.
- **Delivery-Rhythmus nach neuer ausdrücklicher Nutzerentscheidung am 02.01.2027:** Nach jedem großen Schritt werden unabhängige Review und vollständiger Workspace-Lauf grün abgewartet; danach wird direkt auf `devel` committed und `origin/devel` gepusht. Tags und Releases bleiben gesondert freizugeben. Vor jedem Commit/Push werden Status, Diff, fremde/generierte Dateien und der aktuelle Remote-Stand geprüft.

### Zielbild und Klassenmatrix

| Klasse / Rolle | Verbindliche Behandlung |
|---|---|
| **Horizont (L), Holk (L), Galeone (L), Zisterne (L), Albatros (L), Seeadler (XL), Horst (XXL)** | Mounts auf **Oberseite, Seiten und Unterseite** neu verteilen. Ziel ist kontinuierliche **Vollkugelabdeckung** gegen die noch einzutragende Referenzmatrix für Schiffsziele. Vorhandene Mount-IDs und Save-Ordinale möglichst erhalten; keine großen Rumpf- oder Silhouettenumbauten. |
| **Polier (XL)** | Ebenfalls umbauen, aber **nicht** in die normale Anti-Schiff-Turret-Union einrechnen. Eigene Matrix aus benannter Point-Defense-Waffe, Reichweite und Zielklasse **anfliegende Rakete**; geometrische Vollkugelprüfung der PD-Fassungen plus Laufzeit-Anflug-/Interception-Tests einschließlich Zeit bis zum Einschlag. Die zuvor vom Nutzer bestätigte Baufunktion bleibt erhalten und ist gesondert zu regressionstesten. |
| **Sperber (S)** | Aus der rotierenden Mount-Union und der Vollkugelpflicht ausgenommen. Die zwei festen Bugwaffen bleiben bestehen; es wird kein Turm nur für die Metrik hinzugefügt. Fixed-Forward-Verhalten und No-Fire-Selbstschutz bleiben geprüft. |
| **Übrige S/M-Klassen** | Keine Mount-Neuverteilung im aktuellen Großschiffauftrag. Sie bleiben in der Ist-Messung und im Prüfbacklog; insbesondere Lotse mit 65/72 horizontalen Samples. Aus 72/72 wird kein kontinuierlicher Nachweis abgeleitet. |
| **Amboss (M)** | Nicht stillschweigend als Großschiff behandeln, obwohl er lang ist. Eine Aufnahme wäre eine separate Designentscheidung; das bekannte Langschiff-PD-Problem bleibt offen. |

- **Entscheidung 1 / Positionen:** Ventrale Türme sind für den freigegebenen Großschiffumfang ausdrücklich zugelassen und gefordert. Seitliche Turrets einschließlich `local_up=±X` sind ebenfalls ausdrücklich in Ordnung; das Holk-Muster darf übertragen werden.
- **Entscheidung 2 / Bewertungsmaßstab:** Die Empfehlung des `coverage-planner` wird übernommen: eine **referenzierte Zielmatrix** ist die Designabnahme. Die theoretische All-Mount-Union bleibt diagnostische Obergrenze; das Standard-Loadout wird separat mit tatsächlich installierten/aktiven Waffen gemessen und ist keine stille Abnahmegrundlage. Mount-Neuverteilung impliziert keine Loadout-Änderung.
- **Entscheidung 3 / Ausnahmen:** Sperber und Polier sind aus der jeweiligen normalen Union ausgenommen, wie oben präzise beschrieben. Polier wird trotzdem im eigenen PD-Pfad umgebaut und geprüft.
- **Entscheidung 4 / Seitentürme:** Das Holk-Muster ist designkonform im Sinne der neuen Nutzerentscheidung und übertragbar, sofern Hüllenkontakt, Feuerraum, Lande-/Docking-Freiraum und Darstellung nachgewiesen werden.
- **Modelle/Assets:** Nur minimale, funktional notwendige lokale Anpassungen (Socket, bündige Vertiefung, Kollisions-/Okklusionsdaten und erforderliche LOD-/Manifest-Ausgaben). Keine großflächige Neuerstellung der Rümpfe. Keine Türme auf Containern/Tanks oder in deren Auswurfwegen. Binäre Assets nur unter `assets/`, mit stabiler ID, Herkunft/Lizenz, Manifest und Prüfsumme.

### Referenzmatrix und Beweisarten

Vor der Abnahme muss die Matrix je Klasse/Rolle, Mount-Typ und Mount-Größe konkrete kompatible **Referenzwaffen-IDs, Zielklasse, Zielradius `R` und Reichweite** nennen. Der read-only Vorschlag des `turret-reference-scout` steht in [Abschnitt 9](#9-referenzmatrix--vorschlag-turret-reference-scout); er ist noch durch Hauptagent und Implementierungsagenten zu verifizieren und kein bereits bestandener Test.

- **Geometrisch:** Jede kompatible Referenzfassung wird mit der benannten Waffe bestückt und ideal ausgerichtet gedacht. Zielpunkt ist `ship_origin + R * direction`. Je Mount werden Muzzle-Offset, volle 3D-Distanz, Feuerarc und Eigenschiff-Okklusion bis zum selben Zielpunkt ausgewertet. `Covered` bedeutet: mindestens eine Referenzfassung dürfte auf dieses Ziel feuern.
- **Laufzeit:** Dieselbe Referenzbestückung zusätzlich über `navpoint_simulation::step` bei 60 Hz, einschließlich Drehdynamik, Energie, Munition und Zielwahl. Endlich viele Schüsse beweisen keine kontinuierliche Abdeckung und keine rechtzeitige Interception.
- **Vollkugel:** kontinuierliche Abdeckung der gesamten Richtungssphäre einschließlich Polen. **Horizontal:** nur die kontinuierliche Ebene `direction.y = 0`; sie ist ein notwendiger Teil, aber kein Vollkugelnachweis.
- Feste Waffen werden gesondert bewertet. Utility- und Minenmounts zählen nicht stillschweigend als Anti-Schiff-Abdeckung.
- Die bisherigen **2.522-/72-Sample-Werte** bleiben Ist-Diagnose und werden nicht als Abnahmegrenzen übernommen. Goldens unveränderter Klassen bleiben erhalten; für geänderte Klassen wird ein Vorher-/Nachher-Vergleich dokumentiert.
- Statische Coverage, kontinuierliche Intervalle, Runtime-Feuerverhalten und Mesh-/Asset-Prüfung sind getrennte Nachweisarten. Keine wird durch eine andere ersetzt oder als `runtime_verified` umetikettiert.

## 3. Verbindliche technische Randbedingungen

- `crates/simulation` enthält Zustand und Regeln headless mit Bevy ECS; `crates/game` enthält Darstellung und Eingabe. Neue Mechaniken zuerst in der Simulation mit Headless-Tests, danach Darstellung.
- `navpoint_simulation::step` bleibt die gemeinsame Simulationsgrenze; fester Schritt **60 Hz**; aktive Sektorlogik verwendet `Vec3`, **Y ist Höhe**, Reichweiten/Docking prüfen den vollen 3D-Abstand.
- Zufall, Zeiten und Eingaben bleiben deterministisch und testkontrollierbar.
- Keine Schwächung von No-Fire-Selbstschutz, `SELF_OCCLUSION_MIN_T`, `SELF_OCCLUSION_INFLATION` oder Okklusionsprüfungen, nur um Coverage-Prozentwerte zu verbessern.
- Die bisherige `design.md`-Regel „Türme ausschließlich oben / Unterseite hardpointfrei“ kollidiert mit der neuen Entscheidung. Für **L/XL/XXL einschließlich Polier** hat die neuere Nutzerentscheidung Vorrang; für die übrigen Klassen wird sie nicht stillschweigend aufgeweicht. `design.md`, `docs/ship-models.md` und die ältere Hardpoint-Empfehlung müssen nach der Umsetzung ausdrücklich auf den neuen Geltungsbereich angepasst werden, ohne historische Analyse umzudeuten.
- `ship_model_data.rs`, `ship_layout_data.rs`, `container_rig_data.rs`, Runtime-GLBs und Manifeste sind generiert und werden nicht direkt als primäre Quelle von Hand geändert. Vor jeder Generierung werden Python-Quellen, GLB-/Kollisionsstand und reproduzierbare Ausgabe geprüft.
- Keine neuen Abhängigkeiten ohne technischen Grund; Dokumente auf Deutsch, Code-Bezeichner auf Englisch; rustfmt und Clippy ohne Warnungen.

## 4. Read-only Befunde der Subagenten

### `coverage-planner` – abgeschlossen

Die oben übernommene Referenzmatrix stammt aus seiner Präzisierung. Er hat keine Dateien verändert und keine Builds/Tests ausgeführt. Die konkreten Referenzwaffen-/Radiuswerte sind anschließend als read-only Vorschlag des `turret-reference-scout` in Abschnitt 9 eingetragen und weiterhin zu verifizieren.

### `turret-mount-scout` – abgeschlossen, Befunde noch im Implementierungsreview zu verifizieren

- Bei den modellgenerierten Klassen sind `local_direction=-Z` und `local_up=+Y` derzeit global in `crates/simulation/src/fleet.rs::mount` hart codiert. Das Python-`LAYOUT` beziehungsweise `Socket` enthält nur ID/Art/Position. Für oben/seitlich/unten müssen **Generator-Schema, Simulationsdefinition und Darstellungsrotation gemeinsam erweitert** werden; eine Positionsänderung allein reicht nicht.
- Aktuell existiert kein ventraler Turret mit `local_up=-Y`. Negative Y-Positionen einzelner Fixed-Mounts sind nicht automatisch eine ventrale Montageachse. Holk besitzt bereits das akzeptierte `±X`-Seitenmuster.
- Baseline der betroffenen Klassen (alte statische Goldenwerte, keine neue Laufzeitmessung):

| Klasse | Heutige rotierende Mounts | Sonstige Mounts | Alte Vollkugel / horizontal |
|---|---:|---|---|
| Horizont | 5 | 2 Fixed | 42,55 % / 72/72 |
| Holk | 4 | 2 Fixed | 93,30 % / 70/72 |
| Galeone | 4 | – | 41,63 % / 72/72 |
| Seeadler | 8 (6 Turrets + 2 Launcher) | 4 Fixed | 38,94 % / 72/72 |
| Horst | 8 | – | 40,60 % / 72/72 |
| Zisterne | 4 | – | 41,91 % / 72/72 |
| Albatros | 4 | – | 41,44 % / 72/72 |
| Polier | 2 PD | – | 37,03 % / 68/72; normale Union ausgenommen |

- **Save-/Ordinalrisiko:** Bestehende IDs und Ordinale nicht umsortieren. `export_ship_sim_data.py` erzeugt die Reihenfolge Fixed → Turret → Missile; ein neuer Turret kann sonst Launcher-Ordinale verschieben. Persistenz prüft ID und Ordinal, und `fill_missing_hardpoints` erlaubt nur Anhängen. `Handling.large_turrets` hängt bei generierten Klassen derzeit an der Turret-Reihenfolge; eine Umordnung darf die L-Fähigkeit nicht unbemerkt wandern lassen.
- **Generator-/Okklusionsrisiko:** `export_ship_sim_data.py::under_a_turret` schneidet derzeit nur die Y-Oberkante einer Box zu. Für `±X` und `-Y` muss der Cut achsenabhängig korrigiert und getestet werden; sonst entstehen falsche Blindspots oder gefährliche Freigaben.
- **Persistenz-/Schema-Risiko:** Der SQL-Content speichert Position/Richtung/Arc, aber derzeit nicht `local_up` und `min_pitch`. Definitionsänderungen verändern den Content-Hash. Eine Schemaerweiterung braucht eine datenerhaltende Migration; der bestehende destruktive F5-Migrationsfehlerpfad darf nicht als Migrationsstrategie verwendet werden. Gespeicherte schiffslokale Aim-Richtungen brauchen nach Frame-/Arc-Änderungen eine explizite Validate-/Clamp-/Reset-Regel.
- **Darstellungsrisiko:** Artikuliertes GLB und Cuboid-Fallback müssen für D/B/S/V (`+Y`, `±X`, `-Y`) gleichseitig geprüft werden. `weapon_assets.rs::MAX_TURRET_PITCH` und der Blender-Waffen-Builder weichen derzeit von den Simulationslimits ab; `export_ship_layouts.py` schreibt derzeit identitätsbasierte Turret-Einträge. Muzzle-/Beam-Ursprünge und große Waffen im Viewer/Showroom sind mitzuprüfen.
- **Lande-/Mesh-Risiko:** Seeadler/Horst haben ventrale Container/Kapseln, Albatros Bauchcontainer und Deckbuchten. Buchten, Containerwege, Kapseln, Drohnen, Fahrwerk, Projektoren und Dock-Anflug sind Keep-out-Zonen. Ein Mesh-/Lande-Freiraumnachweis fehlt derzeit; große Klassen haben meist kein Fahrwerk, weshalb vorhandene Gear-Tests nicht ausreichen.
- **Sicherer Generator-Workflow:** Python-`LAYOUT`/Schiffsquelle → `build_ships.py` (`.blend`, Runtime-/Kollisions-GLB, Manifeste) → `check_models.py` → `export_ship_layouts.py` und `export_ship_sim_data.py` → gegebenenfalls `--merge` → Format/Tests. Legacy Holk/Dachs/Amboss haben manuelle Synchronisationsdateien (`definitions.rs`, `fleet_manifest_data.rs` usw.) und brauchen einen gesonderten Pfad. Kein Export vor dem zugehörigen Rebuild.
- Empfohlene Pilotreihenfolge nach den Mess-/Runtime-Schritten: **Galeone** (einfachster Generator-Pilot), **Holk** (Legacy/Seitenmuster), **Seeadler** (Fixed/Turret/Launcher-Mischung), **Horst** (viele Mounts/Buchten), danach die übrigen L-Klassen und **Polier im eigenen PD-Pfad**. Diese Reihenfolge ist eine Arbeitsempfehlung, keine nachträgliche Einschränkung der freigegebenen Klassen.

## 5. Aktueller Arbeitsstand und Dateizustand

- Vor diesem Auftrag waren die kombinierte statische Coverage-Messung, ihre Tests und Doku bereits implementiert und erfolgreich geprüft, aber uncommitted: `crates/simulation/src/turret_coverage.rs`, Änderungen an `crates/simulation/src/lib.rs`, `weapon_geometry.rs`, `crates/simulation/tests/ship_verification.rs`, `docs/ship-verification.md`, `STATUS.md` und `docs/turret-coverage.md`.
- Die bisherige Messung bleibt erhalten: 2.522 Richtungen je Klasse sowie 72 horizontale Azimute. Ihre Golden-Werte dürfen durch die neue Intervallmessung nicht stillschweigend ersetzt werden.
- `status-turret.md` wurde neu angelegt und enthält jetzt die präzisierten Nutzerentscheidungen sowie die Scout-Befunde.
- Von diesem neuen Auftrag wurden **noch keine Mount-Positionen, Feuerbögen, Feuerregeln oder Modelle geändert**. Die beiden read-only Subagenten haben keine Builds/Tests ausgeführt.
- Zuletzt vor diesem Auftrag nachgewiesener Bestandscode: `cargo fmt --all -- --check`, `git diff --check` und der fokussierte Test `cargo test -p navpoint-simulation --locked --test ship_verification combined -- --nocapture` mit **7 passed, 0 failed**. Frühere vollständige Workspace-Build-/Test-/Clippy-Läufe sind im bisherigen Verlauf dokumentiert; sie gelten nicht automatisch für künftige Änderungen.

## 6. Arbeitspakete und Verantwortung

1. **Anforderungsmatrix vervollständigen:** konkrete Referenzwaffen-IDs, Zielradien, Reichweiten und Zielklassen je betroffener Klasse/Mount-Größe eintragen; Standard-Loadout separat ausweisen.
2. **Runtime-Parität (Subagent):** direkter Solver und `step` mit 60 Hz an Lückenmitten sowie Arc-/AABB-Grenzen ±ε; Heading/Roll, Waffe, Range, Loadout, Aim und Ladung protokollieren. Erwartete `OutsideArc`/`SelfOccluded`-Fälle feuern nicht und beschädigen nie das Eigenschiff; freie Nachbarfälle feuern nachweisbar. Abweichungen als Match, Definitionsdifferenz oder Defekt klassifizieren.
3. **Kontinuierliche Messung (Subagent):** deterministische Intervallpartition über `[0°, 360°)` und für die Vollkugelforderung geeignete Elevationsintervalle je Mount/Klasse mit `Covered`, `OutsideAllArcs`, `SelfOccluded`, gegebenenfalls `Unresolved`. Arc-Grenzen, Naht bei ±π, Pole, AABB-Übergänge und alle Mount-Achsarten einbeziehen. Synthetische Lücken unter 5° müssen gefunden werden; ungeklärte Intervalle nicht als abgedeckt ausgeben. Bestehende 2.522er-Goldens bleiben unverändert.
4. **Befunde bewerten / optional Mesh-Pilot:** Lücken als akzeptierten Blindspot, AABB-Artefakt, Laufzeitdefekt oder Anforderungslücke einstufen. Mesh nur bei konkretem AABB-/Asset-Verdacht; aus Mesh-/Interstellar-Pilot-Analysen kein `runtime_verified` ableiten.
5. **Mount-Neuverteilung (Subagent):** zuerst Pilotklassen, dann die übrigen freigegebenen Klassen. Generator-Schema und Frame-Achsen gemeinsam mit Simulation/Darstellung erweitern; IDs/Ordinale, Loadouts, akzeptierte Größen, Persistenz und Content-Hash ausdrücklich behandeln. Nur minimale Arc-Änderungen und lokale Modellanlagen, jeweils mit Vorher-/Nachher-Messung.
6. **Integrierte Review:** unabhängiger Read-only Review der Simulation, Persistenz, Generatoren und Darstellung; danach vollständige Workspace-Abnahme und Doku-Abgleich. Diese Statusdatei nach jedem abgeschlossenen Teilschritt mit echten Dateipfaden, Testergebnissen und Restrisiken fortschreiben.

## 7. Offene Arbeitspunkte (keine stillschweigenden neuen Nutzerentscheidungen)

- Konkrete Referenzwaffen-IDs, Zielradien `R`, Reichweiten und Zielklassen eintragen; insbesondere Holk-Standard-Loadout und Polier-PD-Matrix getrennt ausweisen.
- Je Klasse eine konkrete Soll-Verteilung oben/seitlich/unten und die Behandlung vorhandenener Fixed-/Launcher-Mounts festlegen, ohne Save-Ordinale zu brechen.
- Generator-/Frame-Schema, achsenabhängige Okklusion, Persistenzmigration und Darstellungs-Fallbacks vor dem Massenrollout lösen.
- Lande-/Docking-/Mesh-Freiraum und lokale Asset-Auswirkungen je Pilot nachweisen; keine große Modelländerung als Nebeneffekt akzeptieren.
- Nach jedem Produktivschritt prüfen, ob die Vollkugelmatrix tatsächlich erfüllt ist; verbleibende Lücken offen ausweisen statt Prozentwerte zu schönen.
- `STATUS.md`, `docs/turret-coverage.md`, `docs/ship-verification.md`, `design.md`, `docs/ship-models.md` und gegebenenfalls `docs/ship-hardpoint-surface-recommendation.md` nach dem tatsächlichen Stand aktualisieren.

## 8. Abnahme und Kommunikation

Nach Codeänderungen ausführen:

```bash
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
git diff --check
```

Für Asset-/Generatoränderungen zusätzlich die reproduzierbaren Build-/Export-/Check-Kommandos und Manifestprüfungen ausführen. Android wird nicht als getestet behaupten, solange kein APK-/Gerätenachweis vorliegt. Dem Nutzer werden Entscheidungen, tatsächlich geänderte Klassen/Dateien, Testergebnisse und verbleibende offene Punkte berichtet. Niemals eine nicht erfolgte Laufzeit-, Viewer- oder Geräteprüfung als erfolgt darstellen.

## 9. Referenzmatrix – Vorschlag `turret-reference-scout`

Status: read-only Vorschlag vom 01.01.2027, noch durch Hauptagent und Implementierungsagenten zu verifizieren. Er ist eine feste, kompakte Messstichprobe aus vorhandenen Waffen, keine Produktiv- oder Standard-Loadout-Änderung und noch kein Coverage-Ergebnis. `R` ist der origin-zentrierte Prüfradius des virtuellen Zielpunkts in `u`, nicht der physikalische Kollisionsradius. `H_AABB` ist nur der maximale Eckabstand der statischen Eigenschiff-AABBs vom Schiffursprung, kein Mesh-Nachweis.

### Normale Schiffsziel-Referenzen

`R_AC = 300` für Autocannon-Referenzen, `R_STD = 500` für die übrigen genannten Referenzen. Die Reichweiten stehen in Klammern.

| Code / Mount | Vorhandene Referenzwaffen-IDs (Reichweite) | Ziel / Steuerung | `R` |
|---|---|---|---:|
| **F-M** Fixed M | `weapon.autocannon.base.m` (450), `weapon.pulse_laser.base.m` (650), `weapon.heavy_laser.base.m` (900), `weapon.railgun.base.m` (1300), `weapon.missile.base.m` (1200, Werfer) | Schiff; Fixed/Werfer manuell | AC 300; übrige 500 |
| **F-L** Fixed L | `weapon.autocannon.base.l` (550), `weapon.pulse_laser.base.l` (800), `weapon.heavy_laser.base.l` (1100), `weapon.railgun.base.l` (1600), `weapon.missile.base.l` (1500), `weapon.torpedo.base.l` (2000) | Schiff; Fixed/Werfer manuell | AC 300; übrige 500 |
| **T-M** drehbar M ohne ID-Whitelist | `weapon.autocannon_turret.base.m` (450), `turret_pulse_m` (650), `weapon.pulse_turret.long.m` (910), `weapon.defense_pulse.base.m` (650), `weapon.missile.base.m` (1200) | Schiff; Direktwaffen im Turretmodus, Werfer manuell; NPC gesondert | AC 300; übrige 500 |
| **T-L** drehbar L ohne ID-Whitelist | `weapon.autocannon_turret.base.l` (550), `turret_pulse_l` (800), `weapon.pulse_turret.long.l` (1120), `weapon.defense_pulse.base.l` (800), `weapon.missile.base.l` (1500), `weapon.torpedo.base.l` (2000) | wie T-M | AC 300; übrige 500 |
| **L-M/S** dedizierter Launcher M, Swarm-Whitelist | `weapon.swarm.base.m`, `weapon.swarm.hunter.m`, `weapon.swarm.area.m`, `weapon.swarm.dense.m` (jeweils 800) | Schiff; dedizierter Werfer manuell | 500 |
| **L-M/M** dedizierter Launcher M, Missile-Whitelist | `weapon.missile.base.m`, `weapon.missile.tracker.m`, `weapon.missile.breaker.m`, `weapon.missile.hardened.m` (jeweils 1200) | Schiff; dedizierter Werfer manuell | 500 |

Die Tabelle erweitert keine Mount-Rechte: `accepted_module_types`, `accepted_sizes`, `accepted_weapon_ids`, `compatible_hardpoint_types` und `fits_mount()` bleiben maßgeblich. `DefensePulse` wird nicht allein wegen seines Namens als Point Defense behandelt; seine Anti-Schiff-Rolle ist ein separater Reviewpunkt. Fixed Waffen werden nie zur rotierenden Union addiert. Utility, Mining-Beams und Minenleger zählen nicht stillschweigend als Anti-Schiff-Abdeckung.

### Klassen und tatsächlicher Standardbestand

| Klasse | Theoretische Referenzcodes | Tatsächlicher Bestand bei `ModuleInventory::new(class)` | `H_AABB` ca. |
|---|---|---|---:|
| Horizont | F-M: `horizont_fixed_0/1`; T-M/T-L: `horizont_turret_0/1/2`; T-M: `horizont_turret_3/4` | 2× `weapon.pulse_laser.base.m` + 5× `turret_pulse_m`, installiert, alle `active=false` | 110,23 |
| Holk | External/T-M: `hauler_external_defense` (`+Y`), `hauler_defense_port` (`-X`), `hauler_defense_stbd` (`+X`); F-M/F-L: `hauler_bow_port/stbd`; nur T-L: `hauler_deck_heavy` | **Keine Waffen-Einträge in `HAULER_LOADOUT`; alle sechs Hardpoints leer/inaktiv.** Default-Felder sind keine installierten Waffen. | 89,11 |
| Galeone | T-M/T-L: `galeone_turret_0/1`; T-M: `galeone_turret_2/3` | 4× `turret_pulse_m`, installiert, alle `active=false` | 93,14 |
| Zisterne | T-M/T-L: `zisterne_turret_0/1`; T-M: `zisterne_turret_2/3` | 4× `turret_pulse_m`, installiert, alle `active=false` | 118,43 |
| Albatros | T-M/T-L: `albatros_turret_0/1`; T-M: `albatros_turret_2/3` | 4× `turret_pulse_m`, installiert, alle `active=false` | 117,26 |
| Seeadler | F-M: `seeadler_fixed_0…3`; T-M/T-L: `seeadler_turret_0…3`; T-M: `seeadler_turret_4/5`; dedizierte Launcher: `seeadler_missile_0/1` | 4× `weapon.pulse_laser.base.m` + 6× `turret_pulse_m` + 2× `weapon.missile.base.m`, installiert, alle `active=false` | 126,94 |
| Horst | T-M/T-L: `horst_turret_0…5`; T-M: `horst_turret_6/7` | 8× `turret_pulse_m`, installiert, alle `active=false` | 197,15 |
| Polier | Nur PD-M: `polier_turret_0/1`; keine normale Schiffsziel-Referenz | 2× `weapon.point_defense.base.m`, installiert, beide `active=false` | 132,06 nur für PD-Geometrie |

Bei M/L-fähigen Türmen ist die Standardwaffe trotzdem durchgehend das M-Modell `turret_pulse_m`, nicht automatisch `turret_pulse_l`. Seeadler-Launcher akzeptieren nur die acht `L-M`-IDs aus `LAUNCHERS_M`, keinen L-Torpedo und keine Minenwerfer. Bei den acht Klassen gibt es keine externen Utility-Hardpoints; interne U-Slots sind keine Waffenmounts.

### Radiusbegründung und Messvorschrift

Für jeden Mount mit `p = local_position` und Zielpunkt `q = R * direction` gilt:

```text
distance = length(q - p)                 // volle 3D-Distanz ab Muzzle
aim_direction = normalize(q - p)         // für Arc, nicht direction allein
occlusion_origin = p + local_up * 1.5    // nur rotierende Mounts
```

Der Scout rechnet konservativ mit `H_max = 197,150` (Horst) und `p_max = 123,881` (Seeadler Fixed): `300 + 123,881 < 450`, `300 - 123,881 > 5`, `500 + 123,881 < 650` und `500 - 123,881 > 5`. Das ist eine normative Annahme für vergleichbare Messungen, kein Reichweitenmaximierungstest. Reichweitengrenzfälle werden zusätzlich muzzle-lokal mit `distance = weapon.range ± ε` geprüft.

### Polier – eigene PD-Matrix

- **Statischer PD-Arc-Test:** muzzle-lokaler Prüfradius `R_PD = W` (`200` oder `100`), Zielpunkt `muzzle + R_PD * direction`. Ein gemeinsamer origin-zentrierter Radius für beide Polier-Mounts und alle Richtungen ist mit den vorhandenen Reichweiten nicht sinnvoll; das beweist keine Unmöglichkeit gerichteter PD-Abdeckung.
- **Laufzeit-PD-Test:** origin-zentrierte Anflugbahnen mit tatsächlicher Projektilposition, Muzzle-Offset, Arc, Okklusion und Kollisionskugeln. Eigenschiff-Okklusion über AABBs und Projektil-Einschlag über Kollisionskugeln nicht vermischen.
- **Anflugannahmen:** normierter Start `D0 = 900 u`, gerader terminaler Endanflug auf den Ursprung, keine Täuschkörper/Ausweichbewegung. Bugbeispiel `R_impact = 130 u`; für andere Richtungen `R_impact(direction)` aus `collision::hull_spheres(Polier)` und der tatsächlichen Bahn berechnen.
- **Anfliegende Referenzen:** `weapon.missile.base.s/m/l` mit `v = 500 u/s`, 7 HP; `weapon.swarm.base.m`/`weapon.swarm.dense.m` mit `v = 550 u/s`, 4/8 HP; optional Stressfälle `weapon.torpedo.base.l` mit `v = 250 u/s` und `weapon.torpedo.light.l` mit `v = 375 u/s`, jeweils 14 HP. Analytisches Bugbeispiel `t_impact = (900 - 130) / v`: 1,54 s für Missile, 1,40 s für Swarm, 3,08 s für Torpedo, 2,05 s für leichten Torpedo.
- **Kompatible PD-Waffen auf beiden Polier-Mounts:** `weapon.point_defense.base.m` (`W=200`, Schaden 10, Ladung 0,50 s, Cooldown 0,28 s, Magazin 120), `weapon.point_defense.laser.m` (`200`, 10, 0,70/0,28 s, Energie), `weapon.point_defense.flak.m` (`200`, 16 plus Blast 30, 1,00/0,28 s, Magazin 120), `weapon.point_defense.close.m` (`100`, 10, 0,30/0,28 s, Magazin 120). Installierter Standard ist nur `weapon.point_defense.base.m`, zunächst inaktiv.
- **Laufzeitabnahme:** `t_aim = theta / 6.0` (`POINT_DEFENSE_TURN_RATE = 6 rad/s`), `t_first_kalt ≈ max(charge_time, t_aim)`, `t_follow = max(charge_time, cooldown)`, `t_intercept = t_acquire + t_first + (n-1) * t_follow`; Abnahme `t_intercept < t_impact` mit 60-Hz-Quantisierung, tatsächlichem freiem Arc-/Okklusionsweg und ohne Schild-/Hullschaden. Diese Formeln sind Prüffälle/Annahmen, kein Ersatz für echte `step`-Tests. Kaltstart, Precharge, Verfolgung außerhalb der Reichweite, mehrere Raketen und richtungsabhängige Einschlagzeiten bleiben zu prüfen. Der vorhandene Polier-Test mit vorgehaltener Ladung beweist keinen Kaltstart oder eine kontinuierliche Vollkugel.

### Noch zu klärende technische Punkte aus diesem Scout

Spieler versus NPC-Zielwahl, DefensePulse-Katalogsemantik, konkrete Arc-/Achsenänderungen, Mesh-Freiraum, kontinuierliche Intervalle, Muzzle-/Okklusionsparität, Energie/Munition/Drehdynamik und manuelle Launcher-Auslösung. Keine dieser offenen Fragen wird durch die Tabellen als erledigt betrachtet.

## 10. Historischer Layoutplan – Vorschlag `turret-layout-planner` (durch Abschnitt 11 korrigiert)

Status: read-only Plan, keine Dateien/Builds/Tests. **Noch nicht implementierungsfreigegebener Koordinatensatz.** `TM` bedeutet ausdrücklich „zu vermessen“; die genannten z-Werte sind nur Suchanker aus dem bisherigen Mount, keine freigegebenen Endkoordinaten. Vor Source-Eingriffen müssen LOD0-Triangles und `_collision.glb` nach tatsächlicher Hüllfläche, Socket-Vertiefung, Barrel-Origin `local_position + U*1.5`, Waffenhüllkurven und Keep-out-Zonen vermessen werden.

### Frame- und Positionsvorschlag

Für rotierende Kandidaten ist `local_direction D=-Z` als tangentiale Ruh-Ausrichtung vorgesehen; `local_up U` ist die nach außen zeigende Mount-Normale: `+Y` dorsal, `-Y` ventral, `-X` Backbord, `+X` Steuerbord. D und U dürfen nicht parallel sein. Die Darstellung soll denselben Restframe verwenden (`+Y` Identity, `-X` +90° um Z, `+X` -90° um Z, `-Y` 180° um Z), nicht eine separate Optiklogik erfinden.

- **Galeone-Pilot:** `galeone_turret_0@0` dorsal unverändert; `turret_1@1` ventral `TM[z=-48]`; `turret_2@2` Backbord `TM[z=58]`; `turret_3@3` Steuerbord `TM[z=58]`. Reserve `turret_4@4` nur nach konkretem Restintervall, nicht präventiv.
- **Horizont:** Fixed `F0/F1@0/1` unverändert; `T0@2` und `T2@4` dorsal, `T1@3` ventral `TM[z=-72]`, `T3@5`/`T4@6` seitlich `TM[z=57]`. Reserve `T5@7` nur nach Befund.
- **Holk (Legacy):** `hauler_external_defense@0` vom bisherigen Dorsalplatz zu ventralem Spine `TM[z=23.4]`; `hauler_defense_port@1`/`stbd@2` bleiben `±X`; Fixed Bug `@3/@4` und Heavy `@5` dorsal/unverändert. Reserve `hauler_defense_aux_0@6` nur nach Befund; `HAULER_LOADOUT` bleibt unverändert.
- **Zisterne:** `T0@0` dorsal; `T1@1` ventral `TM[z=-75]`; `T2@2`/`T3@3` seitlich `TM[z=108]`. Keine Mounts auf Tanks. Reserve `T4@4` nur nach Befund.
- **Albatros:** `T0@0` dorsal; `T1@1` ventral `TM[z=-80]`; `T2@2`/`T3@3` seitlich `TM[z=78]`. Bauchcontainer, zwei Deckbuchten, Kapseln/Drohnen und Heckflügel sind Keep-outs. Reserve `T4@4` nur nach Befund.
- **Seeadler:** Fixed `F0..F3@0..3` unverändert; `T0@4` dorsal, `T1@5` ventral `TM[z=-60]`, `T2@6`/`T3@7` dorsal, `T4@8`/`T5@9` seitlich `TM[z=60]`; Launcher `M0@10`/`M1@11` bleiben dorsal und ordinalstabil. Ein etwaiger neuer Turret wäre **`T6@12` erst nach `M1@11`**, niemals durch naives Anhängen an die Turret-Liste mit Ordinal 10.
- **Horst:** `T0@0` dorsal, `T1@1` ventral `TM[z=-108]`, `T2@2`…`T5@5` dorsal, `T6@6`/`T7@7` seitlich `TM[z=108]`. Acht Flankbuchten, Drone-Lifts, Runway/Island, Kapseln und Container sind zu prüfen. Reserve `T8@8` nur nach Befund.
- **Polier (nur PD):** `polier_turret_0@0` dorsal und `turret_1@1` ventral `TM[z=106]` als minimaler Baseline-Vorschlag. Der Plan nennt zusätzlich `T2/T3` seitlich, widerspricht sich aber selbst mit „keine präventiven Reserve-Mounts“. Diese Zusatzmounts sind **nicht als notwendig bestätigt** und dürfen erst nach einem messbaren PD-Restintervall und ausdrücklicher Hauptagent-Review eingebaut werden; Baufunktion und Drohnenauswurf bleiben Regressionstests.

### Ordinale, Größen und Loadouts

Bestehende ID-/Ordinal-Prefixe bleiben unverändert. Neue Mounts nur als Suffix mit explizitem Crosswalk und `standard_issue=false`; keine automatischen neuen Standardloadout-Einträge. Die positionsabhängige `Handling.large_turrets`-Zählung soll durch explizite ID-Listen ersetzt werden: Horizont T0–T2, Galeone T0–T1, Seeadler T0–T3, Horst T0–T5, Zisterne/Albatros T0–T1 als M+L; Holk Heavy bleibt L, Polier bleibt PD-M. Neue Suffix-Mounts standardmäßig nur M beziehungsweise PD-M. Fixed- und Seeadler-Launcher-Arcs bleiben zunächst unverändert; Arc-Änderungen nur nach einem kontinuierlichen `OutsideAllArcs`-Befund und einzeln dokumentierter Review. `SelfOccluded` wird niemals durch Arc-Vergrößerung oder abgeschwächte Okklusion „behoben“.

### Winkelmathematik – nur ein eingeschränkter Nachweis

Die Hauptagent-Nachrechnung präzisiert die Planformel: Bei vollem Yaw hängt der lokale Pitch nur von `d·U` ab (`pitch = asin(d·U)`). Für ein Gegenpaar `±U` mit `lower <= 0 <= upper` ist die ideale Winkelunion `|d·U| <= sin(upper)`; die asymmetrische Untergrenze beeinflusst die Überlappung, nicht diese äußere Schranke. Mit `b=sin(1.1)≈0.891>1/sqrt(2)` (und bei Holk `sin(0.9)≈0.783>1/sqrt(2)`) können vier Mounts mit orthogonalen Achsenpaaren `±Y` und `±X` die Richtungssphäre **rein winklig** abdecken: Wären sowohl `|d·Y|>b` als auch `|d·X|>b`, wäre `d_x²+d_y²>2b²>1`, unmöglich. Eine unabhängige 5°-Stichprobe dieser vier Frames ergab 0 Lücken in 2.522 Richtungen; das ist nur eine zusätzliche Stichprobe, kein Ersatz für den analytischen Beweis oder die Intervallmessung.

**Diese Rechnung enthält keine Positionen, Okklusion, Zielradien, Reichweiten, installierten Waffen, Energie, Drehdynamik oder Zielwahl.** Sie beweist daher weder die geforderte Referenzmatrix-Vollkugel noch Laufzeit-Feuerbereitschaft. Der Layoutplan wurde zur Klärung dieser Beweisgrenze, der Polier-Zusatzmounts und des Persistenzumfangs an den Subagenten zurückgegeben; die korrigierte Antwort ist in Abschnitt 11 eingearbeitet.

### Generator-/Persistenzvorschlag mit Reviewvorbehalt

Der Plan schlägt ein erweitertes Socket-Schema (`direction`, `up`, `standard_issue`), ein append-sicheres `append_sockets`-Register, achsenabhängige Okklusionsschnitte, explizite Large-ID-Listen, Frame-Validierung, Cuboid-/GLB-Frame-Parität und eine additive Persistenzmigration vor. Das ist ein **Vorschlag, keine bereits verifizierte Notwendigkeit**: Vor Implementierung ist zu prüfen, welche SQLite-/PostgreSQL-/Revisionbestandteile im Workspace tatsächlich existieren und welcher minimale Änderungsbedarf aus den neuen Frames folgt. Keine 0001-Migration nachträglich verändern, keine alten Holk-`±X`-Frames pauschal auf `+Y` zurücksetzen, keine destruktive Migration und keine stillschweigende Aim-Clampung. Alle generierten Dateien und Binärassets bleiben reproduzierbar aus den Python-Quellen zu erzeugen.

## 11. Korrigierte Layout-Baseline nach `turret-layout-planner` Turn 2

Dieser Abschnitt hat Vorrang vor den noch stehenden Einzelvorschlägen in Abschnitt 10. Der Subagent hat erneut ausschließlich read-only gearbeitet; keine Dateien, Builds oder Tests.

### Verbindliche Baseline für die nächste Implementierung

- **Nur Bestands-IDs neu positionieren/ausrichten.** Keine Baseline-Appends, keine präventiven Reserve-Mounts und keine Arc-Änderung vor einem kontinuierlichen Messbefund. Galeone bleibt der erste Pilot; alle `TM`-Koordinaten bleiben unvermessen und dürfen nicht als Endwerte in Code oder Assets übernommen werden.
- **Polier:** `polier_turret_2` und `polier_turret_3` sind aus der Baseline gestrichen. Zuerst werden die zwei Bestandsmounts `polier_turret_0/1` und zulässige minimale Arc-Varianten gemessen. Eine Vier-Mount-Anordnung `+Y/-Y/+X/-X` ist nur eine bedingte Option, wenn ein konkretes Restintervall bleibt und keine kleinere zulässige Lösung nachgewiesen ist. Ein Append würde dann einzeln, ordinal-sicher und mit eigenem Loadout-/Persistenznachweis erfolgen.
- **Persistenz minimum:** ID-/Ordinal-Prefix als Regressionstest; geänderten SQL-Seed nach dem vorhandenen Verfahren in `content.rs::RELEASED_CONTENT_HASHES` führen; vorhandene Content-DBs nicht neu befüllen. Rotierende gespeicherte Aims in `restore.rs` und `inactive.rs` gegen die aktuelle Definition validieren; ungültige Aims deterministisch auf `local_direction` zurücksetzen und Target/Trigger löschen, gültige Aims bitgleich belassen. Keine neue Save-Revision, keine neuen inaktiven `definition_id`-Spalten und kein SQLite-/PostgreSQL-Schema `v2` für diesen Auftrag.
- **Frameweitergabe:** Python-`LAYOUT` → `Socket` → `fleet.rs::mount`, dazu achsenabhängige Okklusions- und Präsentationskorrekturen. Solange keine Mounts angehängt und die Reihenfolge unverändert bleibt, sind kein `append_sockets`, kein Viewer-Crosswalk, kein `standard_issue`-Schema und keine sofortige Umstellung von `Handling.large_turrets` auf ID-Listen erforderlich.
- **Offenes Kompatibilitätsrisiko:** `slots` enthält `local_up` und `min_pitch` derzeit nicht; deren Änderungen sind daher nicht zuverlässig durch den SQL-Content-Hash abgedeckt. Das muss in Kompatibilitätstests und Doku ausdrücklich behandelt werden. Ein vollständiges SQL-Abbild über eine datenerhaltende Migration ist optionale, separate Persistenzarbeit und keine Voraussetzung für die Layout-Neuverteilung. Der destruktive F5-Fehlerpfad ist keinesfalls eine Strategie.

### Korrigierte Winkelherleitung

Für identische Gegenpaar-Arcs mit `a=sin(10°)≈0,173648`, `b=sin(upper)` und vollem Yaw gilt in `t=d·U`:

```text
A(U)  = [-a, b]
A(-U) = [-b, a]
A(U) ∪ A(-U) = [-b, b]    // weil 0 < a < b < 1 und die Intervalle überlappen
```

Für generierte Mounts ist `b=sin(1.1)≈0,891207`, für Holk `b=sin(0.9)≈0,783327`. Bei tatsächlich vorhandenen, identisch bestückten Paaren `±Y` und `±X` lautet die Winkelunion daher `covered ⇔ |d.y| ≤ b oder |d.x| ≤ b`. Eine ungedeckte Richtung müsste `|d.x|>b` und `|d.y|>b` erfüllen, also `d_x²+d_y²>2b²>1` – unmöglich. Zenit/Nadir werden von den `±X`-Mounts mit `t=0` winklig akzeptiert, der horizontale Äquator von den `±Y`-Mounts; die inklusive Yaw-Grenze `π` schließt die Naht ein.

Diese Aussage gilt **nur für identische Arcs auf dem Gegenpaar und volle Yaw-Beweglichkeit**. Bei unterschiedlichen Arcs muss die allgemeine Intervallunion geprüft werden. Sie enthält weiterhin keine Positionen, Okklusion, Zielradien, Reichweiten, installierten Waffen, Energie, Drehdynamik oder Zielwahl und ist kein Referenzmatrix-/Laufzeitnachweis.

### Polier-Mathematik nur als Optionsprüfung

Der Subagent zeigt rechnerisch, dass zwei oder drei achsnormale Mounts mit unveränderten Arcs nicht die volle Sphäre winklig abdecken können; vier verschiedene Achsen `+Y/-Y/+X/-X` wären unter diesen Zusatzbedingungen minimal. Weil minimale Arc-Änderungen ausdrücklich erlaubt sind und noch keine kontinuierliche Kandidaten-/Mesh-/Laufzeitmessung vorliegt, beweist das **nicht** die Notwendigkeit zweier Zusatzmounts. Erst messen, dann die kleinste zulässige Lösung wählen.

## 12. Intervall-Implementierung `turret-interval` – REVIEW BLOCKIERT, Nachkorrektur in Re-Review

- **Dateien:** `crates/simulation/src/turret_coverage.rs` und neue `crates/simulation/tests/turret_intervals.rs`. Keine Produktivdefinitionen, Arcs, Loadouts, Feuerregeln, Modelle oder bestehenden Tests/Dokumente vom Subagenten geändert; kein Commit/Push.
- **Neue API:** `measure_turret_intervals`, `measure_combined_turret_intervals`, `measure_horizontal_turret_intervals`; Berichte mit `TurretIntervalStatus::{Covered, OutsideAllArcs, SelfOccluded, Unresolved}`, Point-/Open-Zellen, Mount- und Union-Partitionen sowie `is_continuously_covered()` und Azimutbreiten. Die alte Sampling-API und 2.522er-/72-Goldens bleiben bestehen.
- **Algorithmus laut Implementierung:** analytische Sinusgleichungen für Arc- und AABB-Ereignisse, Frame-Behandlung für `+Y`, `±X` und synthetischem `-Y`, Near-Clearance/Inflation, Naht und Pole; deterministische Point-/Open-Partition. Drei Zeugen je Open-Zelle sind Konsistenzprüfungen, nicht alleinige Beweisgrundlage. Wurzelcluster/tiny cells/widersprüchliche Zeugen werden `Unresolved`; `is_continuously_covered()` verlangt ausnahmslos Covered in jeder Zelle.
- **Vom Hauptagenten reproduziert:** `cargo test -p navpoint-simulation --locked --test turret_intervals` = **12 passed, 0 failed**; `cargo test -p navpoint-simulation --locked --test ship_verification combined` = **7 passed, 0 failed, 20 filtered out**; `cargo clippy -p navpoint-simulation --locked --test turret_intervals -- -D warnings` und `git diff --check` erfolgreich.
- **Tests laut Subagent und Code:** 2°-Arc-Lücke bei 182,5°, schmale AABB-Verdeckung, ±π-Naht, inklusive Arc-Punkte, `±X`, synthetischem `-Y`, Pole, Zero-Yaw, invalide Geometrie, alle 26 Klassen und 48 variierte Paritätsfälle.
- **Noch keine Vollkugelabnahme:** bisher feste Elevationszeilen, keine zweidimensionale Elevationsintervallpartition und keine raumwinkelgewichtete Flächenmessung. Referenzwaffen, Zielradien, Reichweiten, Loadouts, Laufzeit-Aim und Polier-PD sind nicht enthalten. Sperber-/Polier-Rollenfilter müssen bei der Integration ausdrücklich angewendet werden.
- **Unabhängige Review `coverage-review`: BLOCKIERT, nicht abgenommen.** Die grünen Tests widerlegen die folgenden Codebefunde nicht:
  1. **Near-Pole-False-Covered:** `DirectionPath::new` snappt Elevationen innerhalb `4*f64::EPSILON` um ±π/2 auf exakte Pole und überspringt Events. Beim dokumentierten Gegenbeispiel (dorsaler Zero-Yaw-Mount, `elevation = FRAC_PI_2 - 2*f64::EPSILON`, `azimuth = FRAC_PI_2`) meldet die Implementierung durchgehend `Covered`, während die tatsächliche Near-Pole-Richtung wegen ihres horizontalen Anteils OutsideAllArcs ist. Nur exakte Pole dürfen degeneriert behandelt werden; Near-Pole-Unsicherheit muss `Unresolved` liefern. Regressionstests für beide Pole und `+Y`, `±X`, `-Y` sind erforderlich.
  2. **Kein Kontinuumsbeweis für Open-Zellen:** Drei gleiche f32-Zeugen in einer aus idealisierten f64-Sinusoiden gebildeten Zelle beweisen nicht, dass kein Übergang dazwischen liegt. Entweder gleiche Präzisionsbasis mit rigorosen Fehlerbounds oder konservativ `Unresolved`; bis dahin darf das Prädikat nicht als Kontinuumsbeweis ausgegeben werden.
  3. **Prädikat/Partition nicht gekapselt:** Öffentlich mutierbare Reports können z. B. nur `[Point(0, Covered)]` enthalten und trotzdem `is_continuously_covered() == true` liefern. Konstruktion und Prädikat müssen eine lückenlose `[0,2π)`-Partition validieren; Point-/Open-/Pol-Sonderfälle gesondert behandeln.
  4. **`status_at` und Nahtcluster nicht durchgehend konservativ:** Point-Toleranz `1e-12` kann eine benachbarte Unresolved-Open-Zelle durch Covered überschreiben; die Punktdistanz ist nicht zirkulär. Wurzeln nahe `0` und `2π` werden nicht zirkulär geclustert. Exakte/konservative Zuordnung und Naht-Regressionstests sind erforderlich.
  5. **Gemeinsame Geometriequelle fehlt:** `0.35`, `0.25`, `1e-8` und die Fernendpunktberechnung sind derzeit zahlengleich, aber in `weapon_geometry.rs` und `turret_coverage.rs` dupliziert. Crate-sichtbare Konstanten sowie gemeinsame `inflated_bounds`-/Far-Endpoint-Helfer sind vor Abnahme einzuführen, ohne die Sicherheitswerte zu ändern.
  6. **Frame-/Elevationvalidierung:** `validate_hardpoint_rest` akzeptiert bei rotierenden Mounts auch parallele/nicht orthonormale Achsen; der Basis-Helper kann still einen Fallback wählen. Ungültige Frames müssen `Unresolved` werden. Elevationen außerhalb `[-π/2,+π/2]` brauchen eine definierte Ablehnung oder Semantik. Kartesische Erwartungswerte statt nur Parität gegen denselben Helper sind zu ergänzen.
- **Weiterhin fehlende Anforderung:** feste Elevationszeilen sind keine zweidimensionale Vollkugelpartition und keine Referenzmatrix mit Waffe, `R`, Muzzle-Parallaxe, `arc_for(weapon)`, tatsächlicher Distanz und runtime-gleicher Okklusion. Die aktuelle API ist höchstens eine Fixed-Row-Diagnose und darf nicht für die geforderte Vollkugelabnahme verwendet werden. Der Subagent erhält die Review zur Korrektur; Mount-Implementierung und Produktivübernahme bleiben blockiert, bis diese Punkte und die anschließende Review geklärt sind.

### Nachkorrektur `turret-interval` Turn 2 – weiterhin nicht abgenommen

- Der Subagent reproduzierte die vier Review-Gegenbeispiele zunächst mit **4/4 fehlgeschlagenen Tests** und baute danach den Pfad um: kein Epsilon-Snapping mehr; nur exakte `±FRAC_PI_2` sind Pole, Near-Pole-Zeilen mit `|cos(elevation)| < 1e-8` werden vollständig `Unresolved`.
- Open-Zellen verwenden jetzt einen gemeinsamen f64-Pfad mit auswärts gerundeten Intervallen, Fehlerpads, korrelierten Sinusoid-Extrema und konservativen Arc-/AABB-Entry-/Exit-Bounds statt drei f32-Zeugen. Nicht uniform bewiesene Zellen bleiben `Unresolved`.
- `turret_interval_partition_is_valid` prüft die vollständige `[0,2π)`-Partition; private Zertifizierungs-Snapshots invalidieren nachträgliche öffentliche Report-Mutationen. Pol-Partitionen benötigen einen uniformen Status. `status_at` und Root-Cluster sind zirkulär; nicht exakte Anfragen in der `1e-12`-Punktnähe werden konservativ `Unresolved`.
- Elevation außerhalb `[-π/2,+π/2]` wird abgelehnt. Parallele, nicht normierte, nicht orthogonale und nicht endliche Frames werden ohne Production-Fallback zu `Unresolved`; kartesische Erwartungen und unabhängige testseitige f64-Orakel wurden ergänzt.
- **Vom Hauptagenten reproduziert:** `cargo test -p navpoint-simulation --locked --test turret_intervals` = **21 passed, 0 failed**; `cargo test -p navpoint-simulation --locked --test ship_verification combined` = **7 passed, 0 failed, 20 filtered out**; Clippy für `turret_intervals` und `git diff --check` erfolgreich.
- **Weiterhin offen:** gemeinsame Okklusionshelper in `weapon_geometry.rs`; das `1e-12`-Trig-Pad ist eine dokumentierte Engineering-Annahme, kein plattformunabhängiger libm-/Realarithmetik-Formalbeweis. Keine 2D-Elevationspartition, keine Referenzmatrix mit Waffe/`R`/Muzzle-Parallaxe/`arc_for(weapon)`/tatsächlicher Distanz, keine Polier-PD- oder Sperber-Rollenintegration. Der neue f64-Pfad verwendet in `interval_occlusion_origin` noch das alte `p+local_up*SHIP_TURRET_BARREL_HEIGHT`; die inzwischen entschiedene Muzzle-`p`-Vereinheitlichung muss hier und in der Legacy-Messung ausdrücklich nachgezogen und neu reviewed werden. Die unabhängige Re-Review durch `coverage-review` läuft; der Gesamt auftrag bleibt blockiert.

## Subagenten-Protokoll turret-runtime

**Umfang und Dateizustand.** Schritt 1 wurde als Headless-Testpaket in der neuen Datei `crates/simulation/tests/turret_runtime_parity.rs` implementiert. Untersucht wurden `fire_control.rs`, `turrets.rs`, `hardpoints.rs`, `weapon_geometry.rs`, die vorhandenen Waffen-/Turret-Tests und die öffentliche `navpoint_simulation::step`-Grenze. Von diesem Subagenten wurde **keine** Produktivdatei, Mount-Definition, Feuerbogen, Loadout, Feuerregel, Persistenz oder Modell geändert; es gibt keine neuen Abhängigkeiten und keinen Commit/Push. Die bereits vorhandenen uncommitted Coverage-Änderungen blieben unangetastet. Während des Laufs erschienen fremde Änderungen an `turret_coverage.rs`, die neue `crates/simulation/tests/turret_intervals.rs` und die Statusabschnitte 9–12; sie wurden nicht überschrieben.

**Messaufbau und Protokoll.** Der direkte Anti-Schiff-Pfad wird mit `solve_weapon` und `solve_ship_weapons` geprüft. Für Polier wird bewusst der öffentliche `solve_ship_weapons`-Pfad mit `TargetKind::Object` verwendet, weil `solve_weapon` fest auf Schiffsziele (`TargetKind::Vessel`) ausgelegt ist; dafür wurde keine produktive Helper-API ergänzt. Jeder Laufzeitfall führt genau einen öffentlichen `step` mit `fixed_delta_seconds = 1/60 s` aus; der Test prüft diesen Wert ausdrücklich. Die Fixture ist headless und deterministisch. Der Owner steht im Ursprung und ist als inaktiver NPC mit `PlayerShip` registriert, damit die modulare Waffenphase läuft, ohne dass Player-Flight das Heading verändert.

- Reale Fälle verwenden `yaw=0.37`, `pitch=-0.19`, `roll=0.23` (Radiant). Der Zielpunkt ist `local_to_world_direction(direction, heading) * D` mit `D=240 u` für Lotse/Holk und `D=180 u` für Polier. Das ist ein Testabstand, keine neue Referenzmatrix- oder Zielradiusentscheidung. Je Mount wird `aim_direction = world_to_local_direction(target - muzzle)` gesetzt; Module sind aktiv, Mount enabled/triggered, Cooldown 0 sowie Ladung und Magazin voll. Standard- und installiertes Test-Referenzloadout werden getrennt ausgegeben; die Referenzbestückung existiert nur im Testfixture.
- **Lotse:** Standard `fixed_pulse` + `turret_pulse`; geprüft wird der rotierende Mount Index 1 mit `turret_pulse` (Range 500, Charge 12, Ammo 0). SelfOccluded-Lückenmitte Azimut 180°, freie Nachbarn 160°/200°.
- **Holk:** Standardloadout ohne Waffen; Testreferenz Index 0/1/2 mit `turret_pulse_m` (Range 650, Charge 22, Ammo 0), Index 5 mit `turret_pulse_l` (Range 800, Charge 36, Ammo 0). SelfOccluded-Lückenmitte Azimut 165°, freie Nachbarn 150°/210°; die `±X`-Seitenmounts werden mit ihrem eigenen Frame geprüft.
- **Polier:** beide PD-Mounts Index 0/1 mit `weapon.point_defense.base.m` (Range 200, Charge 5, Ammo 120). Ziel ist eine mit `weapon.missile.base.s` erzeugte, auf den Owner ausgerichtete anfliegende Rakete, nicht ein Schiffsziel. SelfOccluded-Lückenmitte Azimut 17,5°, freie Nachbarn 5°/40°. Die PD-Matrix, Kaltstart und rechtzeitige Interception über den ganzen Anflug sind damit **nicht** abgenommen.
- Die Ausgabe mit `--nocapture` protokolliert je Fall `PARITY`, `LOADOUT`, `MOUNT`, `ACQUISITION`, `ORIGIN_CHECK` und bei abweichender Origin-Hypothese `ORIGIN_SENSITIVITY`: Heading/Roll, Waffe und Range, Standard-/Testloadout, Aim, Munition/Ladung, Welt- und schiffslokale Zielposition, Muzzle-/Okklusionsursprung, direkte und `step`-Feuerindices sowie Hull-/Shield-Änderungen. Beispielhafte Lückenmitten-Zielpositionen sind Lotse `Vec3(85.225876, 45.32613, 219.73187)`, Holk `Vec3(137.7427, 57.68803, 187.88039)` und Polier `Vec3(-12.668556, -20.303541, -178.40201)`; alle weiteren exakten Vektoren stehen in den genannten Protokollzeilen.

**Arc-/AABB-Grenzen.** Zusätzlich existieren ausschließlich testlokale synthetische Fixtures, keine Produktivdefinitionen. `ARC_CLASS` hat einen Fixed-Mount im Ursprung mit Yaw ±0,4 rad, Pitch −0,3/+0,3 rad, Range 10–500 und `fixed_pulse` (Range 500, Charge 8, Ammo 0). Getestet werden positive/negative Yaw-, Pitch-/Lower-Pitch- und Min-/Max-Range-Grenzen exakt sowie mit `ε_angle=0,001 rad` beziehungsweise `ε_range=0,01 u`. `AABB_CLASS` hat einen rotierenden Mount im Ursprung mit `local_up=+Y`, Barrel-Ursprung `(0,1.5,0)` und einer Box `min=(-2,0,-10)`, `max=(-0.25,3,-5)`; mit der vorhandenen Inflation 0,25 liegt deren `max.x` exakt bei 0. Ziele `(x,0,-20)` mit `x=-0,01/0/+0,01` ergeben erwartet `SelfOccluded`/`SelfOccluded` (inklusive Grenze)/`Free`. Diese Fälle verwenden Heading 0 für numerisch eindeutige Grenzen; die realen Fälle decken Roll und Frame-Transformation ab.

**Echte Testergebnisse.** Final auf dem aktuellen Stand ausgeführt:

```text
rustfmt --edition 2024 crates/simulation/tests/turret_runtime_parity.rs       passed
cargo fmt --all -- --check                                                   passed
cargo clippy -p navpoint-simulation --locked --test turret_runtime_parity -- -D warnings
                                                                                 passed
cargo test -p navpoint-simulation --locked --test turret_runtime_parity       3 passed, 0 failed
cargo test -p navpoint-simulation --locked --test turret_runtime_parity -- --nocapture
                                                                                 3 passed, 0 failed
cargo test -p navpoint-simulation --locked --test shields_and_turrets         8 passed, 0 failed
cargo test -p navpoint-simulation --locked --test ship_verification combined_turret_coverage_measures_every_ship_deterministically -- --nocapture
                                                                                 1 passed, 0 failed, 26 filtered out
git diff --check                                                              passed
```

Die Protokollzusammenfassungen lauten `AABB total=3: Match=3`, `Arc/Range total=18: Match=18` und `reale Klassen total=15: Match=7, Definitionsdifferenz=8, Defekt=0`. Insgesamt also **36 Fälle: 28 Match, 8 Definitionsdifferenz, 0 Defekt**. Alle erwarteten OutsideArc-/SelfOccluded-Mounts feuerten nicht; alle geforderten freien Nachbarn feuerten in direktem Solver und `step`. In keinem Fall gab es ein `HullDamaged`-/`ShieldDamaged`-Ereignis gegen das Eigenschiff oder einen Hull-/Shield-Rückgang. Die Coverage-Gegenprobe bestätigte weiterhin Lotse 65/72, Holk 70/72 und Polier 68/72 horizontal.

**Klassifizierte Befunde.** Die acht Definitionsdifferenzen sind keine stillschweigend behobenen Produktivfehler:

1. Sechs freie Nachbarfälle sind origin-sensitiv: Lotse `outside-free-neighbor` (Mount 1), Holk `free-neighbor-before-az150` (Mounts 2 und 5), Holk `free-neighbor-after-az210` (Mounts 1 und 5) sowie Polier `free-neighbor-before-az5`, `free-neighbor-after-az40` und `outside-free-neighbor` (jeweils Mount 0). Der definierte Barrel-Ursprung ergibt `Free` und beide Laufzeitpfade feuern nachweisbar; die alternative Muzzle-Ursprungs-Hypothese ergäbe `SelfOccluded`. Das ist als `review=open` protokolliert, **nicht** als vorab bewiesener Bug und nicht durch eine Regeländerung „korrigiert“.
2. Holk `outside-arc-counterexample`: Die statische origin-zentrierte Union meldet `OutsideAllArcs`, die konkrete Muzzle-/Mount-Frame-Auswertung lässt dagegen Mount 2 feuern; direkter Solver und `step` stimmen mit dem Runtime-Oracle überein. Ursache und Bewertung bleiben ein Definitions-/Messgrößenunterschied, kein stillschweigender Produktivfix.
3. Polier `outside-arc-counterexample`: Direkte Vorgabe `direct_auto={0,1}`, nach der PD-Zielakquisition in `step` `step_auto={}`. OutsideArc-Ziele werden dort vor dem Solver herausgefiltert; beide Pfade feuern nicht und das Eigenschiff bleibt unverletzt. Das ist eine dokumentierte Akquisitions-/Definitiondifferenz.

**Offene Punkte und Konflikte.** Die Origin-Hypothesen brauchen eine gesonderte fachliche Bewertung zusammen mit Mesh-/AABB-Daten; aus ihnen wird weder ein Defekt noch eine Freigabe abgeleitet. Kontinuierliche Vollkugel-, vollständige Polier-PD-/Interception-, Energie-Kaltstart- und Mount-Neuverteilungsnachweise bleiben offen. Ein zwischenzeitlicher Clippy-Lauf scheiterte an fremd hinzugekommenen ungenutzten Imports in `turret_coverage.rs`; diese fremde Datei wurde nicht von diesem Subagenten verändert. Nach der fremden Bereinigung war der oben genannte finale Clippy-Lauf grün. Vollständige Workspace-Build-/Test-/Clippy-Läufe wurden für dieses Paket nicht ausgeführt und werden nicht als erfolgt behauptet.

## 13. Runtime-Review `turret-runtime-review` – REVIEW BLOCKIERT / Sicherheitsfrage offen

Die unabhängige Review stuft das Paket als brauchbare **Ein-Tick-Rauchprobe**, nicht als Runtime-/PD-Abnahme ein. Der Hauptagent hat `cargo test -p navpoint-simulation --locked --test turret_runtime_parity -- --nocapture` selbst erfolgreich reproduziert: 3 Tests, 36 PARITY-Zeilen, Summaries 3/3, 18/18 und 15 Fälle mit 7 Match/8 Definitionsdifferenz/0 Defekt. Das bestätigt die Testausführung, nicht die Vollständigkeit der Beweisführung.

### Festgestellte Grenzen und Blocker

- **Polier-Pfad:** Wie das Agentenprotokoll bereits offenlegt, gibt es einen direkten `solve_ship_weapons`-Aufruf getrennt von `step`, aber keinen direkten PD-Einzelaufruf von `solve_weapon`; dieser ist fest auf `TargetKind::Vessel` ausgelegt. Der PD-Pfad erreicht `solve_mount(..., TargetKind::Object)` über `solve_ship_weapons`. `DirectRun.details` bleibt für Polier leer, und die Blockgründe werden nicht gegen `FireBlockReason` assertiert. Wenn `select_targets` ein OutsideArc-Ziel vorher verwirft, blockiert `step` mit `NoTarget`, bevor Arc/Okklusion erreicht wird; das ist keine bestandene Arc-Parität.
- **Oracle-Abhängigkeit:** `gate_for_from_origin` verwendet weitgehend dieselben Frame-, Arc-, Rotations-, Range- und AABB-Helfer wie der Produktions-Solver. Gemeinsame Geometriefehler können daher in Fixture, Oracle, direktem Pfad und `step` gleichzeitig unsichtbar bleiben. Die 21 synthetischen Grenzfälle haben feste Erwartungen; die realen Klassen haben dagegen weitgehend kein unabhängiges Soll. Kartesische Erwartungswerte, eine testlokale unabhängige Geometrie und Mutationstests fehlen.
- **Nur ein vorbereiteter Tick:** Aim ist exakt vorausgerichtet, Ladung/Magazin voll, Cooldown 0 und bei PD `auto_target` bereits gesetzt. Ein `step` beweist weder Kaltstart noch drehratenbegrenzte Verfolgung, Energieallokation, Verbrauch über mehrere Ticks, rechtzeitige Interception oder eine No-PD-Einschlagkontrolle. Projektil-HP/`ProjectileIntercepted`, resultierende Ladung/Munition/Cooldown und die tatsächliche Einschlagzeit werden nicht assertiert.
- **Klassifikation zu permissiv:** Neue Akquisitions-, Origin- oder Static/Runtime-Differenzen werden automatisch als Definitionsdifferenz gezählt, solange die engen Feuerindex-Assertions grün bleiben. Falsche Blockgründe, unerwartetes OutOfRange/AimTolerance/Other und fehlende Interception können so unentdeckt bleiben. Ein verbindliches Szenarienmanifest mit ausdrücklich reviewten Ausnahmen und Fail-bei-neuer-Differenz fehlt. Auch die Aim-Toleranz verwendet im Oracle `+1e-5` statt der produktiven Ulp-Regel.
- **Sicherheitsblocker Originvertrag:** `muzzle_world_position` und `PendingShot.muzzle_position` verwenden `p=local_position`; die Eigenschiff-Okklusion verwendet bei rotierenden Mounts `o=p+local_up*1.5`. Unter dem aktuellen Codevertrag wird der tatsächlich emittierte Strahl ab `p` nicht auf Eigenschiff-AABBs geprüft. Die sechs origin-sensitiven Fälle sind deshalb **keine erledigten harmlosen Differences und keine Sicherheitsfreigabe**. Ein physischer Defekt ist damit noch nicht allein bewiesen, aber ein offener SafetyBlocker/ReviewOpen ist erforderlich. Für jeden Schuss muss unabhängig geprüft werden, ob `PendingShot.muzzle_position + PendingShot.direction * t` bis zum Ziel eine Own-AABB schneidet.
- **Scope:** Der Hauptagent sieht aktuell keine neuen Produktivdateien außer den bereits vorher vorhandenen Coverage-Änderungen; ein Git-Diff allein beweist wegen fremder uncommitted Arbeit keine Attribution. Vor späteren Fixes werden Vorher-/Nachher-Hashes und selektive Diffs gesichert.

### Erforderliche Korrekturen und Entscheidung

1. PD-Einzeltests crate-intern gegen `solve_mount(..., TargetKind::Object)` oder einen ausdrücklich freigegebenen Wrapper `solve_point_defense_weapon`; jeden Gate auf den erwarteten `FireBlockReason` abbilden. `select_targets` separat testen und akquisitionsbedingtes `NoTarget` nicht als Solver-Arc-Parität zählen.
2. Unabhängige kartesische Frame-/Arc-/Slab-Geometrie und Mutationstests; reale Szenarien nicht anhand desselben Oracles als frei auswählen. Exakte Aim-Toleranz und rotierende Reale-Klassen-Grenzen ±ε ergänzen.
3. Mehrschritt-Tests mit `charge=0`, Rest-Aim und `auto_target=None`; pro Tick Aim, Charge, EnergyState, Ammo, Cooldown, Projektilposition/HP und Events protokollieren. Unabhängige Impact-Zeit aus Bahn und `collision::hull_spheres`, `ProjectileIntercepted` vor Impact, durchgehend kein Owner-Schaden, No-PD-Kontrolle, Energiemangel, Folgeschuss und mehrere Raketen.
4. **Nutzerentscheidung vor einem Produktivfix am Originvertrag:** (A) empfohlener Minimalfix: tatsächlicher Muzzle `p` für Zielrichtung/Distanz, Okklusion und Shot gemeinsam verwenden; (B) Shot-/Visualgeometrie vollständig auf Barrel-Origin `o` umstellen und Zielrichtung/Distanz neu berechnen; (C) aktuellen Vertrag mit ausdrücklich akzeptiertem Risiko dokumentieren (nicht empfohlen). Keine Sicherheitskonstante abschwächen. Bis zur Entscheidung werden keine produktiven Feuergeometrien geändert.

**Entscheidung inzwischen getroffen:** Der Nutzer hat **Variante A – `Muzzle p vereinheitlichen`** ausgewählt. Freigegeben ist der Minimalweg mit unabhängigen Emitted-Ray-Tests vor der Produktivänderung und anschließender gemeinsamer Verwendung von `p=local_position` für Zielrichtung/Distanz, Eigenschiff-Okklusion und Shot. `SELF_OCCLUSION_MIN_T=0.35`, `SELF_OCCLUSION_INFLATION=0.25` und die übrige No-Fire-Logik bleiben unverändert. Diese Entscheidung ändert noch keine Mount-Positionen, Arcs, Loadouts oder Modelle. Ein Implementierungsagent muss die Auswirkungen auf statische Goldens, Darstellung und bestehende Tests ausdrücklich vorlegen; alte Werte dürfen nicht stillschweigend überschrieben werden.

## 14. Galeone-Mesh-Pilot `turret-mesh-pilot` – NO-GO für Produktivkoordinaten

Der read-only Pilot hat keine Dateien geändert und keine Builds/Tests/Generatoren ausgeführt. **Produktive Übernahme von Koordinaten oder Assets: NO-GO. Weitere read-only Triangle-Vermessung: GO.** Die vorhandenen LOD0-/Kollisions-GLB konnten mit den dem Explore-Agenten verfügbaren Mitteln nicht binär dekodiert werden. Die folgenden Werte stammen aus Python-, Manifest-, generierten Daten und Laufzeitformeln, nicht aus einer neuen Triangle-Vermessung. PNG-Previews und Manifeste sind kein `viewer: checked`-/`device: checked`-Nachweis.

### Nur analytische Messanker, keine Endkoordinaten

| ID | Messanker `p*` | Ziel-`U` | Formel-Ursprung alt `O*=p*+U*1.5` | Vorbehalt |
|---|---|---|---|---|
| `galeone_turret_0` | `(-22, 11.94, -48)` | `+Y` | `(-22, 13.44, -48)` | Bestehender Deckpunkt; L-Waffensweep offen |
| `galeone_turret_1` | `(0, -19, -48)` | `-Y` | `(0, -20.5, -48)` | Mittellinien-Bodenkandidat; lokaler Triangle-Kontakt nach `finish()` offen |
| `galeone_turret_2` | `(-28, 3, 58)` | `-X` | `(-29.5, 3, 58)` | Backbord-Seitenanker; RCS-/Waffensweep ungeklärt |
| `galeone_turret_3` | `(28, 3, 58)` | `+X` | `(29.5, 3, 58)` | Steuerbord-Seitenanker; RCS-/Waffensweep ungeklärt |

- Ein einfaches Spiegeln von T1 auf `(22,-19,-48)` kollidiert mit dem Steuerbord-Container-Keep-out (`x=18.4..30`, `y=-18.95..-6.65`, `z=-65..-41`); der Mittellinienanker umgeht diesen einen Befund, ist aber nicht freigegeben.
- Für T2/T3 bei `(±28,3,58)` beträgt der konservative Ruhe-AABB-Abstand zum Heck-RCS-Block rechnerisch nur **0,02 u** bei überlappenden X/Z-Bereichen. Das ist kein Triangle-Abstand und ein konkreter Messblocker.
- Der vorhandene `common.turret_deck()`-Ring ist additiv und steht etwa **0,18 u proud**, nicht bündig versenkt. Der L-Slewring ist radial größer als der Schiffsring. Eine lokale, achsenorientierte Vertiefung muss vermessen werden; keine globale Turmvergrößerung.
- Simulationspitch `-10°..+1.1 rad`, Waffenmanifeste/Viewer derzeit `0..+1.0 rad` und Builder-Checks nur positive Winkel passen nicht zusammen. Hüllkurven für Simulation und Darstellung müssen getrennt berechnet werden; keine Arc-Änderung vor Messbefund.
- Die visuelle Muzzle-Höhe variiert in der Referenzstichprobe etwa **1,30–2,70 u**, zusätzlich mit erheblichen Z-Offsets. `p+U*1.5` ist daher kein universeller visueller Muzzle-Nachweis. Wegen der neuen Nutzerentscheidung ist nun der tatsächliche Muzzle `p` zu vermessen und mit dem alten `o` nur als Vergleichsgröße zu führen.

### Vor einem Galeone-Eingriff erforderlich

1. Eingabe-SHA-256/Bytegrößen gegen `ship.concept.07.karawane.asset.json` prüfen und GLB JSON+BIN, Accessors, byteStrides und Node-TRS mit einem geeigneten read-only Parser lesen.
2. Hüllenkontakt und Ringfußabdruck mit Strahlen entlang `±U` gegen LOD0-Triangles messen; `hit_point`, Normale, `normal·U`, signed gap und Bauteilname ausgeben. Erst danach `p*` bestätigen oder verwerfen.
3. Alle tatsächlich kompatiblen M-Waffen auf T0–T3 und L-Waffen auf T0/T1 über volle Yaw-/Pitch-Hüllkurven gegen Rumpf und Keep-outs prüfen. Unresolved Intervalle nicht als frei zählen. IST-Muzzle `p` gegen altes `o` und GLB-`MUZZLE_*` messen.
4. Dynamische Keep-outs durchspielen: zehn Container auf Viewer-/Hold-/Release-/Rückholwegen, Deckbucht/Türen, vier Kapseln, vier Drohnen samt Klappen/Bob, Radiatoren, Projektorstrahlen/Grips, Decoys, Airlocks, RCS, pipes, Masten und Bridge.
5. Achsenabhängige Okklusions-A/B-Messung gegen dieselben LOD0-Strahlen und Referenzmatrix `R=300/500`; jede neu freie Richtung, die ein Triangle weiterhin trifft, ist ein Blocker. Lokale Boxaufteilung statt großflächiger Face-Freigabe; `beam_hull`, Kollisions-Spheres und Sicherheitskonstanten nicht zur Prozentverbesserung ändern.
6. Erst nach bestandenen Messungen minimale Änderungen in `galeone.py`, `common.py`, `export_ship_sim_data.py`, `export_ship_layouts.py`, `fleet.rs` und Frame-Validierung planen. Bestands-IDs `galeone_turret_0..3`, Ordnung, `large_turrets: 2`, Loadouts und Arcs zunächst unverändert; generierte Dateien/GLBs/Manifeste reproduzierbar neu erzeugen.

Der folgende Messagent darf temporäre Parser unter `/tmp` verwenden, aber keine Repo-Dateien oder Assets verändern. Die getrennte kontinuierliche Vollkugel-, Referenzmatrix- und Laufzeitabnahme bleibt davon unberührt.

## 15. Intervall-Re-Review Turn 3 – weiterhin BLOCKIERT

Die unabhängige Re-Review bestätigt die nahe Pole- und alten Naht-/Mutations-Gegenbeispiele als behoben beziehungsweise konservativ behandelt, blockiert den Stand aber weiterhin:

1. **Origin-False-Covered unter dem entschiedenen `p`-Vertrag:** `interval_occlusion_origin`, Far-Bound, Events, Zertifizierung, Testorakel/Fixtures und Legacy-Messung verwenden noch `o=p+local_up*1.5`. Reproduziertes Beispiel: voller Arc, `p=(0,0,0)`, `U=+Y`, Richtung `+Y`, rohe AABB `x,z=[-1,1]`, `y=[1.51,1.55]`, Near `0.35`, Inflation `0.25`. Alter Origin `o=(0,1.5,0)` ergibt Clear/Covered; entschiedener Muzzle `p=(0,0,0)` ergibt Intersection nach Near und damit SelfOccluded. Der Abstand zur Near-Grenze ist `0.05`, also kein Pad-Fall. Dieser Fall wird als Regressiontest verlangt.
2. **Partitionvalidator unvollständig:** `turret_interval_partition_is_valid` akzeptiert `Point(0,Covered), Open(0,1,Covered), Open(1,2π,Covered)` ohne Point bei `1`. Vor jeder Open-Zelle muss ein vorhergehender Point verlangt werden; negativer Regressionstest erforderlich. Private Snapshots bleiben erhalten.
3. **Numerik weiter nicht formal geschlossen:** `INTERVAL_PARAM_REL_ERROR=1e-12` deckt keine f32-Runtime-Rundung ab. `Interval::exact`, Nullradius-Zweige und berechnete exakte Pol-/Yaw-Werte umgehen teilweise die auswärts Gerundete Hülle; Pads/Guards sind Engineering-Annahmen, kein plattformunabhängiger libm- oder Realarithmetikbeweis. Betroffene Zellen müssen bis zur Klärung `Unresolved` bleiben. Reale-Klassen-Tests verlangen derzeit keine Mindestzahl aufgelöster Zellen; ein vollständig unresolved Pfad könnte diesen Teil bestehen.
4. **Weiterhin offen:** gemeinsame crate-sichtbare Sicherheitskonstanten und `inflated_bounds`/Origin-/Far-Endpoint-Helper, echte 2D-Elevationspartition inklusive Polkappen und die Referenzmatrix mit Waffe, `R`, Muzzle-Parallaxe, `arc_for(weapon)` und tatsächlicher Distanz. Die 21/7 grünen Tests sind keine Vollkugel- oder Runtime-Abnahme.

**Historische Implementierungsreaktion – durch Abschnitt 16 überholt:** Nach der Nutzerentscheidung `Muzzle p vereinheitlichen` sollte ein Origin-Fix-Agent test-first unabhängige Emitted-Ray-Tests und den obigen False-Covered-Fall reproduzieren, danach Runtime, Legacy und Intervallpfad gemeinsam auf `p` umstellen und eine gemeinsame Geometriequelle einführen. Dieser Versuch wurde tatsächlich gestartet, aber nach neuen Regressionen und Mesh-Befunden unterbrochen; sein Stand ist geparkt und nicht mehr im Working Tree. Die folgenden Abschnitte 16–19 sind der aktuelle Stand. Mount- und Modelländerungen bleiben blockiert.

## 16. Origin-Versuch unterbrochen, geparkt und selektiv zurückgesetzt

Der Agent `turret-origin-fix` wurde ausdrücklich unterbrochen. Es lief danach kein Cargo-/Rustc-Prozess mehr. Sein gesamter Stand ist unter `/tmp/navpoint-origin-review-20270101T175933Z` gesichert; `/tmp/navpoint-origin-review-current` zeigt auf das Parkverzeichnis. Dort liegen `current/` (damaliger `p`-Stand einschließlich `turret_origin_safety.rs`), `before/` (verifizierte Vor-Origin-Dateien), `SHA256SUMS` und `tracked-origin.patch`. Die ursprünglichen Vorher/Nachher-Logs und Tabellen liegen zusätzlich unter `/tmp/navpoint-muzzle-origin.bCtWIt`.

Tatsächlich ausgeführte Test-first-Nachweise des Agenten, **keine aktuelle Produktivabnahme**:

- Vorher `/tmp/navpoint-muzzle-origin.bCtWIt/before-origin-safety-v2.log`: `turret_origin_safety` mit **2 passed, 3 failed**. Fehlschläge waren `occlusion_origin_is_exact_local_position_for_rotating_mount`, `review_case_emitted_pending_shot_must_not_cross_own_aabb` und `review_case_sampling_and_intervals_use_decided_muzzle_origin`. Ein unabhängiger f64-Slab fand am emittierten Muzzle einen Own-AABB-Treffer mit `entry=1.2599999904632568`, `exit=1.7999999523162842`.
- Additional schlug der unabhängige Runtime-Emitted-Shot-Test fehl: `/tmp/navpoint-muzzle-origin.bCtWIt/before-runtime-independent-v2.log`.
- Nach der ersten `p`-Umstellung `/tmp/navpoint-muzzle-origin.bCtWIt/after-origin-initial.log`: **5 passed, 0 failed**, mit `ORIGIN_REVIEW|legacy=SelfOccluded|interval_zero=Some(SelfOccluded)|interval_one=Some(SelfOccluded)`. Das beweist nur diese neuen Fälle, nicht den Gesamtvertrag.

Der vollständige Simulationslauf unter dem geparkten Stand endete dagegen mit Exit 101; `weapon_behaviour` hatte **36 passed, 7 failed**. Betroffen waren:

1. `a_turret_counts_a_station_that_is_after_the_ship_as_an_enemy`
2. `an_emp_torpedo_kills_turrets_and_drive`
3. `the_holks_large_mounts_stand_clear_of_its_hull_and_see_out`
4. `defend_is_the_default_and_answers_attackers_only`
5. `launchers_on_turrets_wait_for_the_order_in_every_mode`
6. `my_target_takes_the_selection_and_falls_back_to_defending`
7. `point_defense_of_scout_and_standard_fires_low_ahead_and_abeam`

Gleichzeitig hatte der Agent Bestands-Fixtures und Assertions verändert, unter anderem Holk-Zielrichtung `0.05 → 0.1`, mehrere Standardziele durch `standard_clear_point(...)` ersetzt und eine PD-Erwartung mit `f32::MAX` abgeschwächt. In `fleet.rs` wurde die alte Target-Entity vor `despawn` aus `TestSector` und `SectorRegistry` entfernt; der spätere unabhängige Audit präzisiert ausdrücklich, dass dadurch **kein Target aus der Szenario-Auswahl entfernt** wurde. Diese Änderungen konnten Regressionen verdecken und wurden **vollständig zurückgenommen**. Sie dürfen nicht wiederholt werden. Der anschließende read-only Audit `turret-origin-audit` hat die Ursache mit sechs Kontrollläufen isoliert: Schon **nur `o → p`** erzeugt mit den unveränderten Bestands-Tests exakt dieselben sieben Failures; der Refactor mit weiterhin `o` nicht. Details und Beweisgrenzen stehen in Abschnitt 20.

Wiederhergestellt wurde nur der verifiziert betroffene Vor-Origin-Stand. `fleet.rs` kam aus `HEAD`; `shields_and_turrets.rs` und `weapon_behaviour.rs` waren vor dem Restore per `cmp` gegen `HEAD` verifiziert. `turret_origin_safety.rs` ist bewusst **nicht** im Repository, sondern nur im Parkverzeichnis erhalten. Der aktuelle Working Tree verwendet wieder:

- Shot/Muzzle: `p = local_position`;
- rotierende Eigenschiff-Okklusion: historisch `o = p + local_up * SHIP_TURRET_BARREL_HEIGHT`, mit `SHIP_TURRET_BARREL_HEIGHT = 1.5`.

Die ausdrückliche Nutzerentscheidung `p` ist damit im aktuellen Code **noch nicht umgesetzt**. Das ist ein dokumentierter Review-Zwischenstand nach dem Restore, keine Rücknahme der Nutzerentscheidung und keine Freigabe des historischen Vertrags.

Aktuelle SHA-256-Werte nach dem Restore:

```text
dde55a6b14d9a3a54806ef52ef1eb9a9ba64fd3e18a5b999281188e8212fa097  crates/simulation/src/weapon_geometry.rs
758c69f475419965e83164d7884177dae7937c257ac286659cc43becbcc37849  crates/simulation/src/turret_coverage.rs
96bd5b847ad40f9bf06ac8ea686c481d4ff815c9e1b9591709ff263ab499aa8c  crates/simulation/tests/ship_verification.rs
3b48ed1850b3cbec3315e0eb38552d4dc3432be7408d8acb0218d1bdd4be95f1  crates/simulation/tests/turret_intervals.rs
2e1b6a411a4127362ed4e0c51a2c2ccce4b5662104c82f1594106ce2439b1782  crates/simulation/tests/turret_runtime_parity.rs
a180a91f469e860439e7d2f96d4f0e0a5b07849c80d987410c39044c9826be6f  crates/simulation/tests/shields_and_turrets.rs
e4a8d57039ad266149f23a1d692eb244546249438210f71ed6fc0325290754f5  crates/simulation/tests/weapon_behaviour.rs
```

Das geparkte `p`-Patch-Paket nicht wholesale reaktivieren. Insbesondere keine Bestands-Ziele oder Assertions zur Grünen migrieren und keine Mount-/Modelländerungen vor der Spezifikationsreview und gesonderten Umsetzungsfreigabe vornehmen.

## 17. Finale Galeone-GLB-Messung – abgeschlossen, aber NO-GO

Der generische read-only Agent `turret-mesh-measure` hat die GLBs mit temporären Parsern tatsächlich dekodiert und vermessen. Er hat keine Repo-Dateien, Assets, Generatoren oder Builds verändert oder ausgeführt. Der vollständige Bericht liegt als [docs/turret-galeone-measurement.md](docs/turret-galeone-measurement.md) im Repository; sein Original lag unter `/tmp/navpoint_final_report.md`.

Evidence-Integrität:

```text
7233f71742f87b3ac120c0c502dfc759ef96a4d8d9f49354b1b05501f41786e7  /tmp/navpoint_final_report.md (158 Zeilen, 20165 Bytes)
63e62828f7acf9f8df682dc44c9f134e05063e975c9c2da0d814c04f421a0308  /tmp/navpoint_final_summary.json (117872 Bytes)
3a1fab00634c4310d7cd762f4e613bbfa3c8998334ed7ffb13e0c18e5ec06a49  /tmp/navpoint_final_hashes.json
```

**Ergebnis: NO-GO für T0, T1, T2, T3 und den gespiegelten T1. Keine Produktivkoordinaten oder Assets freigeben.**

| Messanker | `p` | `U` | Zentraler Befund |
|---|---|---|---|
| T0 `galeone_turret_0` | `(-22,11.94,-48)` | `+Y` | Ringkontakt; oberer Gap `+0.1800008392334`, unterer Ringboden `-0.0199999237061`; A/B-Blocker und Sweeps offen |
| T1 `galeone_turret_1` | `(0,-19,-48)` | `-Y` | Zero-Gap-Hullkontakt; diskrete Ringdiagnose 130/130 Treffer je Radius |
| T2 `galeone_turret_2` | `(-28,3,58)` | `-X` | Zero-Gap-Seitenkontakt; 130/130; A/B-/RCS-Prüfung und Sweeps offen |
| T3 `galeone_turret_3` | `(28,3,58)` | `+X` | wie T2 |
| Mirror T1 | `(22,-19,-48)` | `-Y` | definitiver statischer NO-GO: strict-interior RecessWall-/Containerkontakte |

A/B R500, Spalte `p frei+Mesh / historisch o frei+actual-p-Mesh`: T0 `416/484` von 1024, T1 `0/43` von 1028, T2 `0/276` von 1429, T3 `0/276` von 1429, Mirror `0/349` von 1028. `newly free old blocked = 0` in allen ausgewerteten Fällen; daraus folgt keine Origin-Verbesserung.

Weitere abgegrenzte Befunde:

- Acceptierte M-Waffen haben an T2/T3 einen minimalen RCS-Triangleabstand von `0.6825142950 u` beziehungsweise `0.6825141907 u`. Hypothetische, dort nicht akzeptierte L-Pulse haben `0.0200002193 u`: positiver Abstand, aber weder Kontakt- noch kontinuierlicher Freiraumbeweis.
- Für `weapon.pulse_turret.base.m` liegen sichtbare GLB-`MUZZLE_*`-Restpositionen beispielsweise bei T0 `(-22,13.7600000823,-51)`, T1 `(0,-20.8200000823,-51)`, T2 `(-29.8200000823,3,55)` und T3 `(29.8200000823,3,55)`. Weder `p` noch das historische `o=p+U*1.5` ist damit universell als sichtbarer Muzzle nachgewiesen.
- Pitch-Domänen bleiben getrennt: Simulation `[-π/18,1.1]` = `-10°..63.025357°`, Viewer `[-π/18,1.0]` = `-10°..57.295780°`, GLB/Builder `[0,1]` = `0°..57.295780°`.
- `/tmp/navpoint_keepout_envelopes.json` enthält 733 domänenbeschriftete Hüllen und 17 ausdrücklich offene Fälle. Die Posenprüfung mit 7179 Checks und 0 Verletzungen beweist keine Triangle-Kollisionsfreiheit oder kontinuierliche Clearance.
- Offen bleiben insbesondere kontinuierliche full-3D-Waffen-Triangle-Sweeps, vollständige Sektor-Container-Rückholung, Kapsel-/Salvage- und Deck-Dockingpfade, Airlock-Bridges und Decoy-Owner-/Cloud-Drift.

**Wichtiger Integrationsvorbehalt:** Der Bericht entstand parallel zum geparkten Origin-Versuch. Seine Formulierungen in Abschnitt 5 und 9, der „aktuelle Vertrag/Code“ sei `p`, beschreiben nur jenen Zwischenstand. Nach dem Restore gilt wieder der in Abschnitt 16 beschriebene historische Codevertrag. Die geometrischen Asset-Messwerte bleiben davon getrennt zu bewerten. Die Repo-Kopie trägt einen entsprechenden Vermerk und hat deshalb einen eigenen Datei-Hash.

## 18. Post-Restore-Baseline tatsächlich verifiziert

Nach dem Restore wurde der bisher nicht sichtbare Verifikationslauf erneut ausgeführt. Ergebnis: **Exit 0** für alle folgenden fokussierten Prüfungen:

```text
cargo test -p navpoint-simulation --locked --test weapon_behaviour
# 43 passed; 0 failed

cargo test -p navpoint-simulation --locked --test turret_intervals
# 21 passed; 0 failed

cargo test -p navpoint-simulation --locked --test turret_runtime_parity
# 3 passed; 0 failed

cargo test -p navpoint-simulation --locked --test ship_verification combined
# 7 passed; 0 failed; 20 filtered out

cargo fmt --all -- --check
# Exit 0

git -C /home/gerd/Navpoint diff --check
# Exit 0
```

Das bestätigt die technische Wiederherstellung der Baseline. Es ist **keine fachliche Abnahme**: Die Review-Blocker an Origin, Partitionvalidator, Numerik, fehlender 2D-Vollkugelpartition, Referenzmatrix, Runtime-Tiefe und Mesh-Sweeps bleiben bestehen.

**Workspace-Test – regulär bestanden:** Nach zwei Vordergrundaufrufen, die jeweils allein am 300-s-Werkzeuglimit mit Returncode `-9` gestoppt wurden, lief derselbe Befehl als Hintergrundprozess `process-be7fe8f259fa-8e5cd9f79a51c9c35d32c4d8` zu Ende. Ergebnis: **Exit 0**. Log: `/tmp/navpoint-workspace-test-post-restore.log`, 1346 Zeilen/77.323 Bytes, SHA-256 `a890ab84a04d64e11c7c0116fed6bf46cf367ae237b3aee0f01a93bf18a8fb22`. Es enthält 82 Zeilen `test result: ok`, keinen `FAILED`-/Failure-Scan-Treffer und erfolgreiche Doc-Tests mit jeweils 0 Tests. Die früheren Timeouts waren daher keine fachlichen Testfailures. Auch dieser grüne Gesamtlauf ist keine fachliche Abnahme der weiterhin reviewblockierten Origin-/Intervall-/Mesh-Fragen.

**Build und Clippy – regulär bestanden:** `cargo build --workspace --locked && cargo clippy --workspace --all-targets --locked -- -D warnings` wurde als Hintergrundprozess `process-be7fe8f259fa-0dc44cf5a1603cfaf000b325` mit **Exit 0** beendet. Log `/tmp/navpoint-build-clippy-post-restore.log`: 6 Zeilen/434 Bytes, SHA-256 `ee6c7c4bcc1c1cf613ebb2f717ce076f89fbffec1b83aab87539d4d980541ed9`; kein Warning-/Error-Scan-Treffer. Build dauerte 22,24 s, Clippy 10,82 s nach bereits vorhandener Test-/Build-Vorbereitung. Zusammen mit Format, `git diff --check`, fokussierten Tests und dem vollständigen Workspace-Test ist die technische Baseline vollständig grün; die fachliche Abnahme bleibt davon ausdrücklich getrennt.

HEAD bleibt `cd514c553d04a792c3eb8e0756bd5aadbcd6f858` auf `devel`. Kein neuer Commit und kein Push.

## 19. Entscheidungsgrundlage vor weiteren Produktivänderungen

Wegen der sieben Bestands-Failures, der Coverage-Rückgänge im geparkten Versuch und der gemessenen Abweichung zwischen `p`, `o` und sichtbaren `MUZZLE_*`-Knoten wurde die **Umsetzung** der bisherigen `p`-Entscheidung erneut vorgelegt. Der unabhängige Audit `turret-origin-audit` empfahl vor der Nutzerwahl auf Basis seiner Kontrollläufe ausdrücklich: **zunächst Option 3 (nur unabhängige Beweistests), mittelfristig Option 2 (tatsächlicher waffen-/mountspezifischer `MUZZLE_`-Vertrag); Option 1 sei derzeit nicht freigebefähig.** Der Nutzer hat anschließend **Option 2 – `MUZZLE-Vertrag spezifizieren` – ausgewählt**; Umfang und laufender Subagent stehen in Abschnitt 21. Zur Entscheidung stand nicht, die Sicherheitsprüfung abzuschwächen, sondern welcher physikalische Muzzle-Vertrag konsistent spezifiziert und nachgewiesen wird:

1. **`p=local_position` konsequent weiterverfolgen:** Zielrichtung/Distanz, Eigenschiff-Okklusion und Shot gemeinsam ab `p`; dafür Sockets und visuelle Muzzles neu auslegen und alle Regressionen ohne Testmigration ursächlich beheben.
2. **Tatsächlichen waffen-/mountspezifischen GLB-`MUZZLE_*`-Vertrag spezifizieren:** Simulation, Okklusion, Shot und Darstellung auf denselben nachweisbaren Austrittspunkt ausrichten; Datenquelle, Generator, Save-/Frame-Auswirkungen und Fallbacks zuerst festlegen.
3. **Vorerst nur unabhängige Beweistests ohne Produktivänderung:** historischen Vertragsstand bis zur Klärung belassen, Origin-/Intervall-/Runtime-Nachweise unabhängig härten und keine Mounts oder Modelle ändern.

Auch nach der Auswahl der Spezifikation bleiben produktive Mount-, Arc-, Modell- und Asset-Änderungen bis zur Review der Spezifikation und einer gesonderten Umsetzungsfreigabe blockiert. Unabhängig davon bleiben die nicht originabhängigen Intervallblocker aus Abschnitt 15 (fehlender Point vor Open-Zellen, ungepaddete Exact-/Nullradius-/Pol-Zweige, f32-Fehlerhülle und fehlende Mindestzahl aufgelöster Zellen) offen. Nach der Origin-Klärung sind gemeinsame Geometriehelper, echte 2D-Elevationspartition inklusive Polkappen, Referenzmatrix und mehrschrittige 60-Hz-Runtime-/PD-Tests in dieser Reihenfolge zu schließen. Abschließende unabhängige Re-Reviews und die volle Workspace-Abnahme sind erforderlich.

## 20. Unabhängiger Origin-Audit `turret-origin-audit` – abgeschlossen

Der vollständige Bericht liegt unter [docs/turret-origin-review.md](docs/turret-origin-review.md); das Original ist `/tmp/navpoint-independent-review/report.md` mit SHA-256 `1a8e92e3aeb677adbef3d750eb415106076aac073f5450ef76eb0788397048bd`. Der Agent hat keine Repo-Dateien verändert. Sämtliche Kontrollkopien, Builds, Skripte und Logs liegen unter `/tmp/navpoint-independent-review`; das reproduzierbare Isolationsskript ist `run_isolation.sh`.

### Integrität und kontrollierte Isolation

- Alle acht Dateien in `before/` sind im Repo byte-identisch mit dem wiederhergestellten Stand; keine entspricht dem geparkten `current/`. `turret_origin_safety.rs` fehlt im Repo wie beabsichtigt.
- Der geparkte Produktionsdiff ändert primär bei rotierenden Mounts die Okklusion `o → p` und führt gemeinsame Geometriehelper ein. Hardpoint-Koordinaten, Arcs, Loadouts und Assets werden nicht geändert.
- Sechs Kontrollläufe verwendeten ausschließlich temporäre Kopien und ein separates Target-Verzeichnis:

| Produktion + `weapon_behaviour.rs` | Ergebnis | Log |
|---|---:|---|
| `before` + original | 43/43 ok | `results/01_before_before.log` |
| geparkt `current` + original | **36 ok, exakt dieselben 7 Failures** | `results/02_current_before.log` |
| `before` + migriert | 42 ok, 1 unabhängiger PD-Sicherheitsfailure | `results/03_before_current.log` |
| geparkt `current` + migriert | 43/43 ok | `results/04_current_current.log` |
| **nur `o → p`** + original | **36 ok, exakt dieselben 7 Failures** | `results/05_p_only_before.log` |
| voller Refactor, Origin wieder `o` + original | 43/43 ok | `results/06_refactor_o_before.log` |

Für dieses Testbinary ist der Originwechsel damit hinreichend und innerhalb des vollständigen Patches notwendig für die sieben Failures. Die Refactor-Aussage gilt nur für dieses Binary, nicht als globale Äquivalenzprüfung. Die späteren Migrationen haben die ursprünglichen Failures nicht verursacht; sie haben zusammen mit `p` erst den grünen Endstand durch geänderte Fixtures/Assertions hergestellt.

### Was weiterhin nicht bewiesen ist

- Bei fünf zielpositionsabhängigen Tests ist die Unverträglichkeit der alten Ziele mit `p` belegt. Der konkrete `FireBlockReason`/Target-Acquisition-Pfad fehlt in den Logs; nicht jeder neue Block ist damit automatisch als Produktionsdefekt klassifiziert.
- Beim Holk ersetzt die Migration die bisherige `0.05`-Richtung durch `0.1`. Beim PD-Test akzeptiert die migrierte Erwartung bei anfänglicher Okklusion sogar `lowest == f32::MAX`. Das sind keine unveränderten Regressionstests.
- **Auch `o` ist nicht sicherheitsfreigegeben:** `03_before_current.log` findet unter historischer Produktion einen tatsächlich emittierten PD-Strahl mit unabhängigem f64-Treffer gegen eine eigene Simulations-AABB. Das ist kein nachgewiesener sichtbarer GLB-Mesh-Treffer, aber ein offener SafetyBlocker.
- Für Pulse M beträgt der waffenlokale sichtbare Rest-Emitter `[0,1.82,-3]`. Am T0 gilt `p=(-22,11.94,-48)`, `o=(-22,13.44,-48)`, sichtbarer GLB-Muzzle `(-22,13.7600000823,-51)`. Weder `p` noch `o` ist der sichtbare Emitter.
- Das T0-Inventar enthält **1–12 animierte `MUZZLE_`-Knoten je Waffe**. Der Viewer mittelt deren `GlobalTransform`-Positionen für visuelle Strahlen, während die Simulation `p` verwendet. Viewer-`GlobalTransform` ist nicht ohne Weiteres als autoritative Simulationswahrheit zulässig.
- Die Coverage-Verschlechterungen stammen aus diskreten AABB-Rastern und sind weder Runtime- noch Mesh-Coverage. Kontinuierliche Full-3D-Sweeps, dynamische Pfade und eine gerenderte Viewer-Runtime-Prüfung bleiben offen.

### Audit-Empfehlung vor der Nutzerwahl

1. **Jetzt Option 3:** nur unabhängige Beweistests ohne Produktivänderung; Bestands-Fixtures und Assertions unverändert lassen, `p`, `o` und GLB-Muzzles getrennt prüfen und bekannte Hits als Review-Blocker sichtbar halten.
2. **Mittelfristig Option 2:** tatsächlicher waffen-/mountspezifischer `MUZZLE_`-Vertrag als schlüssigstes Zielbild. Voraussetzungen: autoritative Simulations-/Content-Daten, eindeutige Regel für mehrere Muzzles pro Schuss, deterministische Aim-/Muzzle-Kopplung, Frame-/Pitch-Parität, kontinuierliche Sweeps und unabhängige 60-Hz-Emitted-Ray-/Runtime-Tests.
3. **Option 1 derzeit ablehnen:** globales `p` mit neuen Sockets/Visuals repräsentiert die waffenspezifischen animierten Emitter nicht und wäre bei offenem Mesh-NO-GO eine große Inhaltsänderung.

Die Empfehlung ersetzte die ausdrückliche Nutzerentscheidung nicht. Vor ihrer Auswahl wurden keine produktiven Änderungen und kein wholesale Reapply des geparkten Patchs vorgenommen. Der Nutzer hat nicht die unmittelbare Option 3, sondern die Spezifikation nach Option 2 gewählt; der dadurch beauftragte, eng begrenzte Arbeitsauftrag steht in Abschnitt 21. Nicht originabhängige Intervallreparaturen brauchen weiterhin einen ebenso klar abgegrenzten eigenen Auftrag.

## 21. Nutzerentscheidung: `MUZZLE-Vertrag spezifizieren` – Review abgeschlossen

Der Nutzer hat auf die erneute Entscheidungsvorlage ausdrücklich **„MUZZLE-Vertrag spezifizieren“** ausgewählt. Damit ist die Spezifikation eines tatsächlichen waffen-/mountspezifischen `MUZZLE_`-Vertrags beauftragt, **nicht** deren sofortige produktive Umsetzung.

Freigegebener aktueller Umfang:

1. autoritative waffen-/mountspezifische Muzzle-Daten und ihre Datenquelle in Simulation/Content spezifizieren;
2. eine eindeutige deterministische Regel für **1–12 `MUZZLE_`-Knoten pro Schuss**, Aim-/Muzzle-Kopplung und Fallbacks festlegen;
3. Frame-/Transform-, Yaw-/Pitch- und Viewer-/GLB-/Manifest-Parität einschließlich der unterschiedlichen Pitch-Domänen klären;
4. Integration in `navpoint_simulation::step` bei 60 Hz sowie Persistenz/Content-Hash/Save-Kompatibilität bewerten;
5. einen konkreten Headless-Machbarkeits- und Testplan mit unabhängigem f64-Orakel, Mehrschritt-Runtime-Tests und getrennten statischen-/Intervall-/Runtime-/Mesh-Nachweisen liefern;
6. Restentscheidungen und eine minimale Rollout-Reihenfolge nennen. L/XL/XXL einschließlich Polier-PD bleibt der Zielumfang, Sperber bleibt ausgenommen; eine Mount-Neuverteilung ist nicht Teil dieses Spezifikationsauftrags.

Dafür wurde der read-only Subagent **`turret-muzzle-spec`** beauftragt und hat seinen Entwurf abgeschlossen. Er hat keine Repo-Dateien verändert, keine produktiven Mounts/Modelle/Assets/Arcs/Loadouts geändert, keine Bestands-Tests migriert, keine Generatoren/Builds ausgeführt und keine Commits/Pushes erzeugt. Temporäre Analysen liegen unter `/tmp`. Sein Ergebnis ist in Abschnitt 22 integriert und wurde durch den unabhängigen read-only Agenten **`turret-muzzle-spec-review`** geprüft; das Ergebnis steht in Abschnitt 23.

**Aktuell unverändert:** Der Working Tree verwendet noch den restaurierten historischen Vertrag aus Abschnitt 16. Es gibt keine neue Produktivimplementierung und keinen wholesale Reapply des geparkten `p`-Patchs. Produktive Mount-, Arc-, Modell- und Asset-Änderungen erfordern nach der Spezifikationsreview eine **gesonderte ausdrückliche Umsetzungsfreigabe**. Für diese Delivery hat der Nutzer Commit/Push des gesamten Turret-Stands auf `devel` ausdrücklich freigegeben (Abschnitt 24); jede spätere Delivery braucht wieder eine eigene Freigabe. Die technische Baseline einschließlich vollständigem Workspace-Test, Build und Clippy ist in Abschnitt 18 abgeschlossen dokumentiert; das ersetzt die Spezifikations- und Fachreview nicht.

## 22. MUZZLE-V1-Spezifikationsentwurf – Review abgeschlossen: V1 NO-GO

Der vollständige Entwurf liegt als [docs/turret-muzzle-contract-spec.md](docs/turret-muzzle-contract-spec.md). Das Original `/tmp/navpoint-muzzle-contract-spec.md` hat 282 Zeilen/34.147 Bytes und SHA-256 `407e8bae1c2d1f9d5a0380d47465fa20e5e248ebda23dbb86c424d5b87340cda`. Die Repo-Kopie hatte **zum Reviewzeitpunkt** SHA-256 `8e1b7d77aa2061f1d9c5764ce7f9f3f682fa3111840c16adb965aa06e297752a`; nach dem Ergebnisvermerk in ihrer Integrationsnotiz lautet ihr aktueller Hash `11221a79cc984fe0ef1dfbcdab552ae71aab65d07d6be83ad1d606595bbfc554`. **Die unabhängige Review bewertet den Entwurf als vollständige V1-Spezifikation mit NO-GO. Nur eine überarbeitete, reduzierte V0-Spezifikation und später ein synthetischer `N=P=1`-Pilot werden als GO eingestuft. Der Entwurf ist keine abgenommene Spezifikation und keine Produktivfreigabe.**

Neue read-only Evidence des Spec-Agenten:

- 158 Waffenmanifeste mit 277 Muzzles: 60 Fixed-, 36 Launcher- und 62 Turret-Modelle; beobachtete Anzahlen 1, 2, 3, 4, 6, 8, 9 und 12; 261 Richtungen `-Z` und 16 Minenrichtungen `+Z`.
- 72 Hierarchien `Mount>MUZZLE` und 205 `Mount>PIVOT_YAW>PIVOT_PITCH>MUZZLE`; nach Agentenangabe Einheitsskalen und konsekutive Namen.
- `/tmp/navpoint_muzzle_frame_check.json`: 40 Yaw-/Pitch-Richtungsfälle ohne f64-Abweichung und 25 direkte Pulse-M-GLB-TRS-Vergleiche mit maximal `1,90e-15` Positionsfehler.
- Nicht ausgeführt wurden Builds, Bestands-Tests, Generatoren, Blender, gerenderter Viewer, Gerätetests oder PostgreSQL. Statische GLB-TRS-Prüfung ist kein gerenderter Runtime-Nachweis.

Kern des Vorschlags:

1. Autoritative node-lokale TRS als exakte f32-Bits aus den Waffenquellen/GLBs in eine generierte `weapon_muzzle_data.rs`; Viewer-`GlobalTransform` niemals als Simulationsquelle.
2. Explizite Weapon-/Asset- und Mount-/Contract-Bindings mit `Legacy` als Default und V1 zunächst nur für freigegebene Mounts.
3. `N` Muzzles und `P=max(1,weapon.projectiles)` nicht gleichsetzen; Round-Robin `muzzle_ordinal(j)=(s+j) mod N`, parallele Rig-Richtung statt Positionsmittelung oder individueller Konvergenz, atomare Volley-Gates.
4. `p` nur noch als Aim-Referenz; Zielrichtung, volle Distanz, Arc, Aim und Okklusion je tatsächlichem Muzzle-Strahl. Fehlende/ungültige Sets sollen `InvalidWeapon`/No-Fire statt stillem `p`-/`o`-/Mittelwert-Fallback erzeugen.
5. Instant Luck/Schaden einmal je Volley, Projektile in Stroke-Reihenfolge; PD/Mining/Sustained zunächst `P=1`, Minen-`+Z` gesondert.
6. `PendingVolley`, transaktionales Resolve, `shot_contract_hash`, additive Content-/Runtime-Sidecars und explizite Alt-Save-Regeln; Pitch-Assets und kontinuierliche Mesh-/Dynamik-Sweeps als GO-Gates.
7. Erster realer Pilot frühestens Polier-PD nach bestandener Asset-/Mesh-Prüfung; Galeone bleibt ausgeschlossen.

Zur unabhängigen Prüfung gegeben waren insbesondere die Frame-/Arc-Formeln, `P` versus tatsächliche Delivery-/Schadenssemantik, die Balance und Testwirkung atomarer Mehr-Strahl-Gates, die 60-Hz-Selection-/Energy-/Resolve-Transaktion, die Notwendigkeit und Minimalität der SQL-Sidecars sowie Generator-/Pitch-/Legacy-Bindings. Die Review hat in allen diesen Bereichen Blocker oder Präzisierungen festgestellt und eine kleinere Stufenlösung vorgeschlagen; siehe Abschnitt 23.

Vom Spec-Agenten benannte Punkte waren Volley-Semantik, Minen-Handling, Pitch-/Asset-Limits, Persistenz-/Alt-Save-Regeln und pro-Mount-Rollout-Gate. Die Review kommt zum Ergebnis, dass **für das reduzierte V0 und einen synthetischen `N=P=1`-Piloten keine dieser Entscheidungen jetzt blockiert**; Multi-Stroke, reale Polier-Aktivierung und automatische Alt-Save-Migration bleiben gesonderte spätere Entscheidungen. Die Korrekturen sind in Abschnitt 23 integriert. Produktion, Bestands-Tests, Mounts, Arcs, Modelle, Assets und Save-Schemata bleiben unverändert; eine V0-Umsetzung ist durch diese Dokumentation nicht automatisch beauftragt.

## 23. Unabhängige MUZZLE-V1-Review – abgeschlossenes Ergebnis

Der vollständige dokumentierte Befund liegt unter [docs/turret-muzzle-contract-review.md](docs/turret-muzzle-contract-review.md). Urteil: **NO-GO für den vollen V1-Entwurf; GO nur für eine überarbeitete reduzierte V0-Spezifikation und später einen synthetischen Headless-Piloten mit `N=P=1`. Produktiver Rollout und Galeone bleiben NO-GO.** Dies war die eine vom Nutzer ausdrücklich zu Ende geführte Spezifikationsreview; vor der Delivery findet keine weitere Review statt.

Die zehn Blocker in Kurzform:

1. **Delivery-Semantik:** `P=max(1,weapon.projectiles)` und pauschaler Instant-Schaden bilden den Bestand nicht ab. Projektilanzahl ist aktuell nur für Swarm bestimmt; PD, Mining, Sustained/Cutter und Nicht-Swarm-Projektil brauchen eine explizite Matrix.
2. **Balance:** Der atomare Parallel-Volley ist keine reine Geometriekorrektur. Das reale Swarm-Gegenbeispiel `/tmp/navpoint-review-swarm-counterexample.py` ergibt `blocked=10/12; atomic_volley_fires=False`; Node 0 hat Aim-Fehler `0.040036115` bei Toleranz `0.035`, nur Nodes 4/5 bestehen. Das ist eine statische Python-/GLB-/Code-Rechnung, kein Rust-Test.
3. **Strahlsemantik:** Frames müssen eindeutig schiffs-/mount-/world-lokal benannt werden. `ray_end=m+a*d` ist generell nicht `target_point`; zielbasierter abstrakter Treffer und echter Strahltreffer müssen getrennt festgelegt werden.
4. **60-Hz-Step:** Ein gemeinsames volles `eval_volley` für Selection, Energy und Solve ist nicht minimal. Basic-Charge-Gates, Tracking und Current-Aim-Fire-Gates bleiben getrennt; Results werden nach Owner-Flight neu berechnet. Stationen bleiben Legacy.
5. **Resolve/RNG:** Post-shot-Ammo-Parität für `scatters_past`, RNG-Verbrauch bei finalem No-Fire und stabile aggregierte `HullDamaged`-Semantik sind zu festlegen. `MuzzleVolleyEvent` ist für einen Headless-Piloten nicht nötig.
6. **Dispatch/Bindings:** `WeaponContext` enthält keine `class_id`/Contract-Version; öffentliche Legacy-Solver und Stationspfade können das Binding nicht auflösen. 158 Manifeste versus 156 Weapon-Definitions sind die zwei station-only Modelle. Aliase und Station-only-Assets brauchen ausdrückliche Behandlung.
7. **Knotenklassifikation:** Die Behauptung, ein Mittelpunkt sei nie ein `MUZZLE_`-Knoten, ist widerlegt. PD Base erzeugt drei sichtbare Rohre, aber nur einen zentralen logischen Knoten `(0,1.2,-2.25)`; logische Emitter und sichtbare Barrel-Enden sind getrennt zu vermessen.
8. **Polier-Pitch:** Alle 98 artikulierten Manifeste deklarieren `[0,1]`, generierte Simulation `-π/18..1.1`. Nach der eigenen Voll-Arc-Regel ist Polier vor jedem Mesh-GO nicht V1-fähig. Kein Intersection-Clamp und keine Arc-Schwächung.
9. **Content-Hash:** Eine neue Tabelle in `CONTENT_CHECKSUM_TABLES` verändert den Hash auch bei null Rows und kann Bestandscontent vor der Manifestvalidierung ablehnen. Sidecar-/Schema-Migration für V0/V1 verschieben; fehlender Vertragseintrag bedeutet Legacy.
10. **Serial/Stowed/Sustained:** Mount- versus Waffen-Serial, Active/Inactive/Stowed und Beam-Follow sind widersprüchlich. Für `N=1` tragen die vorgeschlagenen Serial-/Beam-Sidecars keine Information und sind overengineering.

Tragfähig bleiben die geprüfte Transformbasis `R_m=[r|u|-f]`, `r=f×u`, Fixed `R_m=I`, `R_h=Ry*Rx*Rz`, GLB-Yaw `φ=-ψ`, die Pulse-M-Node-TRS-Gegenprobe, das reproduzierte Inventar (158 Manifeste/277 Muzzles/98 artikulierte Limits), autoritative statische node-lokale TRS mit explizitem Binding und Legacy-Default sowie die Trennung von `N` und `P`. Shot, Okklusion und Viewer sollen langfristig dieselbe autoritative Strahlquelle verwenden; Sicherheitskonstanten und No-Fire bleiben unverändert.

Empfohlene Stufen, **nicht automatisch beauftragt**:

- **V0:** korrigierte Delivery-/Frame-/Treffer-Spezifikation und reine testlokale Geometrie mit f64-Orakel; keine Step-, Save-, Viewer-, Generator- oder Produktiv-Asset-Änderung.
- **V1:** synthetischer Headless-Pilot nur mit testseitigem Binding und `N=P=1`, separater V1-Einstieg, bestehender Phasenfolge, ein `PendingShot` je logischem Volley; keine SQL-Sidecars oder Multi-Stroke-Volleys.
- **V1+:** realer Polier-PD-Pilot erst nach gesonderter Umsetzungsfreigabe, Pitch-/Asset-Entscheidung sowie Node-to-visible-barrel-/Mesh-/Clearance-Nachweis.
- **V2:** erst später Multi-Muzzle, Minen `+Z`, Mehrknoten-Sustained, Stationen/Aliase, volle L/XL/XXL-Matrix sowie Viewer-/Content-/PostgreSQL-Arbeit.

Für V0 und den synthetischen `N=P=1`-Piloten blockiert laut Review keine der fünf ursprünglichen Nutzerentscheidungen jetzt. Multi-Stroke-Volley/Balance, Minen, reale Polier-Pitch-/Asset-Aktivierung und automatische Alt-Save-V1-Migration bleiben spätere ausdrückliche Entscheidungen. Legacy-Default und kein Produktionsmount-Umschalten folgen dagegen direkt aus der Projektkonvention.

Review-Grenzen: keine neuen Rust-Tests, Builds oder gerenderten Viewer-/Geräteläufe; keine vollständigen Legacy-Frame-/Viewer-Alias-Prüfung, kontinuierlichen Mesh-/Dynamik-Sweeps, PostgreSQL-Migration oder plattformübergreifende Bit-Identität. Die grüne technische Baseline stammt aus Abschnitt 18 und wurde vom Reviewer nicht erneut ausgeführt.

## 24. Explizite Delivery- und Shutdown-Freigabe

Nach Abschluss genau dieser einen Review hat der Nutzer angewiesen, den Stand zu dokumentieren und auf `devel` zu pushen, keine zwei Reviews durchzuführen und den Rechner auszuschalten. In der anschließenden ausdrücklichen Klärung hat der Nutzer bestätigt:

1. **Review:** genau die bereits laufende `turret-muzzle-spec-review` zu Ende führen; keine zusätzliche Review.
2. **Push-Umfang:** den **gesamten Turret-Stand** committen und auf `devel` pushen, einschließlich der derzeit geänderten/untracked Simulations-, Test- und Dokumentationsdateien.
3. **Shutdown:** nach erfolgreichem Push das Betriebssystem herunterfahren. Bei Commit-/Push-Fehler bleibt der Rechner an und der Fehler wird gemeldet.

Die Delivery ist eine Sicherung des dokumentierten Analyse-/Teststands, **keine fachliche Abnahme und keine Freigabe für V0/V1, Mounts, Arcs, Modelle, Assets oder Save-Migrationen**. Vor dem Commit ausgeführte mechanische Checks: `cargo fmt --all -- --check` Exit 0, `git diff --check` Exit 0 und keine fehlenden relativen Dokumentlinks. Status/Diff enthalten genau die 14 vorgesehenen Turret-/Statusdateien; keine generierten Schiffdaten, Assets oder fremden Dateien. Seit den grünen vollständigen Workspace-Test-, Build- und Clippy-Läufen in Abschnitt 18 wurden nur Doku-/Statusdateien ergänzt, kein Simulationscode mehr verändert. Nach erfolgreichem Push wird der Clean-Status und die Übereinstimmung von `HEAD` und `origin/devel` verifiziert; erst danach folgt der ausdrücklich bestätigte Shutdown.

## 25. Ausführungsbeauftragung am 02.01.2027

Der Nutzer hat nach Vorlage des Phasenplans ausdrücklich **alle technischen Phasen einschließlich V2** beauftragt. Die verbindlichen Anforderungen und späteren Diff-Gates stehen in [docs/turret-execution-matrix.md](docs/turret-execution-matrix.md): Türme ab L auf Ober- und Unterseite, optional zwei seitliche Türme bei größeren Schiffen und weitere zulässige Mounts; Sperber ausgenommen, Polier nur als PD, Holk gesondert sowie ausnahmslos kein Eigenschuss und kein Eigentreffer.

Phase 0 wurde auf `48994ad3e8132a9e3d64ef38614754e3b2870a07` unabhängig wiederholt: fokussierte Tests 43/21/3/7 bestanden; vollständiger Workspace-Test 82 Suiten mit 848 bestandenen Tests, 0 Fehlschlägen und 2 ignorierten Tests; Format, Workspace-Build, Clippy mit `-D warnings` und `git diff --check` jeweils Exit 0. Log während der Ausführung: `/tmp/navpoint-plan-phase0.log`, SHA-256 `324a69a86fa7245ae4520d3cee2f5e8e8c78af25c1642e3577af8db4be158e6d`.

Diese neue Beauftragung hebt die fachlichen NO-GO-Befunde nicht auf. Reduced V0 und der synthetische Pilot bleiben auf ihren engeren Umfang begrenzt. Konkrete Asset- und Save-Migrationsdiffs einschließlich generierter Ausgaben, Manifeste, Hashes und Restore-/Inactive-Pfade werden vor ihrer Ausführung gesondert vorgelegt. Galeone bleibt bis zu neuen kontinuierlichen Mesh-/Dynamiknachweisen NO-GO. Zum Zeitpunkt dieses Abschnitts lag für Commit, Push, Tags oder Releases keine neue Freigabe vor; die spätere, ausdrücklich geklärte Delivery-Regel ist in Abschnitt 31 dokumentiert.

## 26. TRS-V0-Teilpaket – implementiert und unabhängig GO

Das eng begrenzte Paket aus [docs/turret-muzzle-contract-v0.md](docs/turret-muzzle-contract-v0.md) ist umgesetzt: neue reine Geometrie in `crates/simulation/src/muzzle_contract_v0.rs`, neue synthetische Integrationstests in `crates/simulation/tests/muzzle_contract_v0.rs` und in `crates/simulation/src/lib.rs` netto nur `pub mod muzzle_contract_v0;`. Zulässig sind ausschließlich `[Muzzle]` und `[Yaw, Pitch, Muzzle]`; die Auswertung verwendet exakte kardinale Rotationen und `DVec3` nach dem f32→f64-Cast. Ray, Swept, Binding, Delivery, Resolve, ECS/`step`, Persistenz, Viewer und reale Assets bleiben ausgeschlossen.

Die unabhängige statische Review `trs-review` ergab **GO ohne konkreten Defekt im engen Vertrag**. Der Leitagent wiederholte den fokussierten Test mit **14/14 bestanden**, Clippy mit `-D warnings` sowie TRS-Formatprüfung jeweils Exit 0; anschließend waren auch Gesamt-`cargo fmt --all -- --check` und `git diff --check` Exit 0. Der Implementierungslauf hatte zuvor einen Rot-Nachweis mit 0/14 bestandenen Tests. Logs liegen unter `/tmp/navpoint-trs-v0/`.

Der unabhängige Reviewvertrags-Hash war `ecda639fd7c83d0cfd5ca1f0582c05d006ecf67bbec97d853a04f9859f81035a`. Nach alleinigem Status-/Evidenzvermerk wurde der ursprüngliche Inhalt maschinell restauriert und byte-identisch mit 7.731 Bytes sowie genau diesem Hash bestätigt; der aktuelle Dokumentenhash ist in `/tmp/navpoint-trs-v0/parent-contract-hash-evidence.txt` festgehalten. Die normativen §§1–7 wurden nicht geändert. Optionale Review-Anmerkungen zu weiteren Negativtests sind keine festgestellten Defekte. Der spätere gemeinsame Workspace-Lauf nach Root Phase A/B und Ray V0 ist in Abschnitt 31 nachgewiesen; aus dem TRS-Paket allein folgt weiterhin kein `runtime_verified` oder Produktiv-GO.

## 27. Coverage-Validator und Numerik – fortlaufende unabhängige Reviews

Die erste Nachreview `coverage-review-2` beanstandete D1 (gerundete innere Point-Queries), D2 (Root-Kollaps durch Zwischenrundung) und D3 (nicht einheitliche f32-Orakel sowie künstliche Far-Injektion). Der Bericht liegt unter `/tmp/navpoint-phase2-interval-validator/REVIEW2_NOGO.md`. `coverage-fix` bearbeitete ausschließlich `turret_coverage.rs` und `turret_intervals.rs`; Rot-/Grün-Logs und Diff-Scans liegen unter `/tmp/navpoint-phase2-interval-validator/review3/`.

Der Leitagent bestätigte nach der ersten Korrektur **32/32** Integrationstests und **5/5** relevante Lib-Reviewtests sowie Clippy, Gesamtformat und Diff-Check jeweils Exit 0 (`/tmp/navpoint-phase2-interval-validator/parent-review3/`). Der Assertion-Scan fand keine migrierte Original-Assertion; die einzigen drei Original-Deletezeilen ersetzten die von D3 beanstandeten f64-Orakelkonstanten durch exakte f32-nach-f64-Eingänge. Die 2.522-/72-Goldens und Sicherheitskonstanten blieben unverändert.

Das anschließende unabhängige Re-Review schloss **D1 und D3**, fand aber weitere konkrete **D2-Blocker in der Root-Berechnung**. Zunächst erzeugte die inexakte abschließende `rem_euclid`-Normalisierung bei `sin=-1`, `cos=+0`, `constant=-0.9` exakte Events bei `p=4.261362168588427` und `q=5.1634157921809525` statt der um `2^-51` versetzten Wurzeln (`/tmp/navpoint-phase2-interval-validator/REVIEW3_NOGO.md`). Nach der Korrektur bestätigte der Leitagent 32/32 Integrationstests und 7/7 Lib-Reviewtests (`parent-review4/`). Das nächste Review wies innere Roots mit inexakter roher Subtraktion, aber exakter Normalisierung nach (`/tmp/navpoint-phase2-interval-validator/REVIEW4_NOGO.md`); die verallgemeinerte Bedingung für jede inexakte Roh- oder Normalisierungsoperation wurde anschließend mit 32/32 Integrationstests und 11/11 Lib-Reviewtests bestätigt (`parent-review5/`).

Das vierte Review fand schließlich die davor liegende, noch ungeprüfte Operation `c = equation.constant - target`: Bei `a=0.9`, `b=+0`, `constant=0.1`, `target=1.0` beträgt das TwoSum-Residuum `+2^-55`; die Rundung erzeugt ein scheinbares tangentiales Doppelroot-Event bei `π/2`, obwohl die exakte rationale Ausgangsgleichung dort `+2^-55` statt null ergibt (`/tmp/navpoint-phase2-interval-validator/REVIEW5_NOGO.md`). Auch hier wird kein finales falsches `Covered` ohne Subject-Kontext behauptet; der Defekt ist die nicht konservative Root-/Event-Zertifizierung. Weil aufeinanderfolgende Reviews jeweils eine weitere Operation derselben Kette fanden, werden **keine weiteren isolierten Nachpatches** mehr ausgeführt. `root-strategy` hat die vollständige Operations-, Fehlerfortpflanzungs- und Early-out-Analyse unter `/tmp/navpoint-root-strategy/report.md` abgeschlossen. Das Urteil lautet **NO-GO für weitere Einzelpatches und für einen Drop-in unter allen heutigen Assertions**; empfohlen ist Strategie C mit Default-Ambiguität und eng bewiesenen Exact-Ausnahmen. Zusätzlich gefunden wurden unter anderem Clamp-/Divisions-Gegenbeispiele, hypot-Overflow und eine zu optimistische `exact_mul`-Underflowprüfung. Bis zu einer geklärten Vertragssemantik und einer systemisch geschlossenen Lösung bleibt dieses Teilpaket **nicht abgenommen**. D1/D3 und der Bestandsschutz hatten in den letzten Reviews keine Regression; Origin, gemeinsame Helper, echte 2D-Partition, Rollenmatrix und formale Fehlerbounds bleiben separat offen.

## 28. Nutzerklärung und getrennte Ray-/Swept-Arbeit

Der Nutzer bat nach der Entscheidungsvorlage um eine verständliche Erklärung des konkreten Blockers. Die Antwort erläutert das Rundungsproblem am Beispiel `0.1 - 1.0`: Die gerundete Differenz kann ein scheinbares Tangentialevent bei `π/2` erzeugen, obwohl die exakte rationale Ausgangsgleichung dort `+2^-55` statt null ergibt. In der Nähe einer Tangente kann ein kleiner Zahlenfehler eine viel größere Winkelabweichung verursachen. Verbindlich bleibt deshalb: Nicht durchgehend Bewiesenes wird `Unresolved`, niemals `Covered` oder `Clear`.

Der Nutzer hat nach der Alt/Neu-Erklärung ausdrücklich **„auf die neue umstellen / migrieren“** entschieden und verlangt, die alten Code-Aufrufstellen zu ermitteln und auf die neue API einzustellen. Gewählt ist damit der kompatible Migrationsweg: Die alten Funktionen bleiben ausdrücklich Legacy-Diagnostik; neue `*_certified`-Funktionen erhalten einen root-freien Default-deny-Kern und werden an den zugeordneten Aufrufstellen verwendet. Weitere isolierte Root-Patches sind nicht Gegenstand dieser Migration.

Zuvor hatte der Nutzer unabhängig davon **„Ray und Swept weiter“** gewählt. `ray-spec-writer` hat [docs/turret-muzzle-ray-v0.md](docs/turret-muzzle-ray-v0.md) als **SPEC REVIEW READY** mit SHA-256 `91e08b6888f53c2b02d7b52a36e9bbe0aee5541bdbcf090f9f0a3e026b3fe0de` abgeschlossen; Die erste `ray-spec-review` beanstandete eine nicht totale Derived-Error-Priorität und ein für ±1-ULP-Mutationen nicht exaktes f64-Testorakel (`/tmp/navpoint-ray-v0/REVIEW1_NOGO.md`). Nach der Korrektur bewertet die zweite unabhängige Review die Spezifikation mit **GO ausschließlich als Grundlage für eine später separat zu prüfende Implementierung**. Der archivierte Spec-Stand hatte SHA-256 `a416f61c2d9ff0b47befbddda9dfc49d1f301647e59c2d515b1d84128999ffe8`; die geometrischen Slab-Regeln §§7.1–7.3 blieben byte-identisch. Die spätere Implementierung, F1-Korrektur, aktuelle Dokumentenhashes und Delivery-Regeln sind in Abschnitt 31 fortgeschrieben. ECS/`step`, Binding, Viewer, produktive Mounts, Assets und Saves waren und bleiben nicht Bestandteil des Ray-Pakets. Swept folgt als eigenes Paket nach Ray; der synthetische Pilot bleibt ein separates Gate.

## 29. Root-Migration – Inventar und Phase A

Das maschinelle Inventar liegt unter `/tmp/navpoint-root-migration/call-sites-initial.txt`. `measure_turret_intervals` wird innerhalb des Modules vom Combined-Wrapper aufgerufen; `measure_horizontal_turret_intervals` baut auf diesem Wrapper auf. Außerhalb von `turret_coverage.rs` existieren keine Game- oder sonstigen Produktionsaufrufe. Die übrigen externen Aufrufe stehen im Wesentlichen in `crates/simulation/tests/turret_intervals.rs`; Report-, Breiten-, Continuity- und Lookup-Verwendungen sind im Inventar ebenfalls erfasst.

`/tmp/navpoint-root-migration/assessment.md` bewertet einen root-freien adaptiven Zellkern mit **GO ausschließlich für Implementierung und unabhängige Review**. Verbindlich sind neue Zellguard vor jeder Auswertung, faire deterministische Verfeinerung, vollständige Unresolved-Budgetreste, ein neuer normalisierungsprüfender Default-deny-Lookup, Point-/Open-Konsistenz, Pole-Regeln, Mount-Permutationsinvarianz und ein Tamper-Snapshot erst nach der finalen Partition. Die statische Datenbasis umfasst 26 Klassen, 64 rotierende Mounts, 187 Boxen und 90 Mount-/Union-Partitionen; eine ungebremste tiefe Verfeinerung ist daher kein zulässiger Weg.

Der read-only Architekturagent `root-strategy` konnte die Implementierung aus Rollengründen nicht selbst ausführen und hat keine Repo-Dateien geändert. Der separat mit Schreib- und Testrechten ausgestattete `root-migration-impl` erhält für Phase A ausschließlich `turret_coverage.rs`, die neue `turret_intervals_certified.rs` und Evidence unter `/tmp/navpoint-root-migration/implementation/`. Die bestehende `turret_intervals.rs`, `lib.rs`, Game-, Cargo-, Asset- und Save-Dateien bleiben in dieser Phase unverändert. Die eigentliche Migration der in assessment.md §4 zugeordneten Calls erfolgt erst nach Parent-Prüfung und unabhängigem GO; Expected Values und Legacy-Goldens dürfen nicht zur Grünen migriert werden.

## 30. Root-Migration Phase A/B – eng begrenztes GO und abgeschlossene Call-Migration

**Phase A:** Nach mehreren NO-GO-Runden mit konkreten Reproduktionen hat `root-certified-review-4` die aktuelle root-freie API abschließend mit **GO ausschließlich für die dokumentierte enge Phase-A-API** bewertet ([Report](/home/gerd/tmp/navpoint-root-certified-review-4/final-review.md), SHA-256 `b13acdb9f9271b7b55979ec430284842e09b0bea5220a8ed82237715806930bb`). Geschlossen sind insbesondere die Pole-/Global-Budget-Trennung, die `exact_mul`-Domäne, Mount-Metadaten-Tamper, Rotationsklassifikation sowie die zweistufige Boundary aus Rotationsprüfung aller Mounts, AABB-Prüfung aller Boxen und Geometrieprüfung ignorierter Mounts. Rotierende Geometrie und Elevation/Pfad bleiben in den bestehenden Core-Guards. Die Prior-Repros enden ohne Default-deny-Verletzung; 28 certified und 28 damalige Legacy-Metrikzeilen blieben byte-identisch. Current Source-SHA-256: `b8dfb5cafdb3ee4c73f7fbb62ebc6bb3bb7b499709cf25062e7d6e5d35252bec`; certified Testdatei: `e613cf8d3d54a6cab1259c6561a2d5d9031db2ecc14b48374f98291c4e170416`.

**Phase B:** Der parent-geprüfte Plan und seine ausdrückliche Autorisierung liegen unter `/home/gerd/tmp/navpoint-phase-b/07-phase-b-plan.md` und `09-parent-authorization.md`. Angewendet wurde exakt `04-proposed.diff`: **16 Ersetzungen in 11 Tests**, ein neuer Import und ein ausgewiesener rustfmt-Zeilenumbruch. Die migrierte `crates/simulation/tests/turret_intervals.rs` hat SHA-256 `3c1a262d1f15b1d36b63f28f86a3159193fc4f7363412519e14051773a8dec37`. Eine unabhängige Scan- und Testreview (`phase-b-migration-review`, [Report](/home/gerd/tmp/navpoint-phase-b-review/final-review.md)) bestätigt **GO nur für diese Call-Migration**: keine Argument-, Fixture-, Assertion-, Oracle-, Expected-Value-, Golden- oder Fallzahländerung; **42 externe alte API-Calls bleiben bewusst Legacy**. Direct-f32-Parität, Root-Events, gemeinsame Lookup-Verträge, beide reale Klassen-Horizontalaufrufe, fünf alte REVIEW-2/3-Produktivaufrufe, Sampling und sämtliche 2.522-/72-Goldens bleiben erhalten. Es gibt keine Game-/Produktionsaufrufe außerhalb `turret_coverage.rs`; alte Wrapper und analytische Root-Pfade werden nicht umgeleitet.

Unabhängig frisch wiederholt wurden: migrierte Intervall-Suite **32/32**, separate certified Suite **38/38**, Simulation-Lib **40/40**, `ship_verification` **27/27**, Runtime-Parität **3/3**, Clippy für Lib und beide Intervall-Targets sowie `cargo fmt --all -- --check` und `git diff --check`, jeweils Exit 0. Alle **26 retained legacy INTERVAL-Zeilen** und alle **28 separate certified Zeilen** sind direkt byte-identisch. Die migrierten NUMERIC-Ergebnisse wechseln ausdrücklich die Messdomäne, ohne Reports oder Assertions zu ändern:

```text
NUMERIC_ARC|reports=864|covered_cells=49044|unresolved_cells=163818
NUMERIC_AABB|reports=384|covered_cells=63096|occluded_cells=8648|unresolved_cells=27328
```

Die 24+24 deterministischen Fälle und 864/384 Mutationsreports bleiben erhalten. Die elf migrierten Tests sind byte-identische certified-Duplikate: **keine neue Coverage**, und an den 16 Messstellen entfällt die bisherige Legacy-Root-Ausführung; die ausdrücklich retained Legacy-Evidenz bleibt davon unberührt. Zwei Verifikationsstopps betrafen nur parallele Ausgabereihenfolge und Single-Thread-Libtestpräfixe. Die finale prefix-aware Extraktion (`35-prefix-aware-verify.py` und Log) bewahrt Record-Bytes und Originalreihenfolge; direkte Vergleiche bestanden ohne Sortieren oder Normalisieren. Parent-Restprüfungen liegen in `36-parent-remaining-checks.log` und `36-parent-integrity.txt`.

**Workspace-Nachweis:** Der separate vollständige Lauf nach Phase A/B ist ebenfalls grün: Build, **84 Test-Ergebnisblöcke mit 931 bestandenen Tests, 0 Fehlschlägen und 2 ignorierten**, Clippy mit `-D warnings`, Format und Diff-Check jeweils Exit 0 ([Log](/home/gerd/tmp/navpoint-post-phase-b-workspace.log), SHA-256 `775768958902776c57b962d4e925da1e2ecb58484c794eec9459d13779a6ec75`).

**Grenzen:** Die Phase-A/B-Reviews sind weder Produktivcoverage- noch Runtime-/f32-Paritäts-, formaler Real-/libm-, Gesamtplan- oder Class-L-Oben-/Unten-Freigaben; der grüne Workspace-Lauf ersetzt diese Beweisarten nicht. Engineering-Pads, Budgets und f64-Stichproben bleiben keine formalen oder erschöpfenden Kontinuitätsbeweise; Unresolved-Reste werden nicht als Coverage-Erfolg gewertet. Echte 2D-Vollkugel-/Referenzmatrix, unabhängige Mehrschritt-Runtime-/PD-Nachweise, Swept-Implementierung (Ray V0 siehe Abschnitt 31), produktive Mounts sowie Asset-/Save-Migrationen bleiben separate Pakete mit eigenen Diff- und Review-Gates.

## 31. Ray V0 – F1-Korrektur, eng begrenztes GO, Workspace und Delivery-Rhythmus

**Verbindliche neue Delivery-Entscheidung:** Der Nutzer hat am 02.01.2027 auf Rückfrage ausdrücklich **direkt auf `devel`** statt nur auf einem Feature-Branch entschieden. Nach jedem großen Schritt werden zuerst unabhängige Review und vollständiger Workspace-Lauf grün abgewartet; erst danach wird committed und `origin/devel` gepusht. Die Delivery dieses Ray-Schritts war bis zum Erreichen dieser Gates gesperrt. Tags und Releases sind weiterhin nicht freigegeben. Vor dem Push wird `origin/devel` erneut gefetcht und auf unerwartete Remote-Änderungen geprüft.

**Implementierungsumfang:** Neu sind `crates/simulation/src/muzzle_ray_v0.rs` (SHA-256 `6b8f45088d4654a5f20e97db87c860f4f0adbef1835e7e5e2b780712eab50da3`) und `crates/simulation/tests/muzzle_ray_v0.rs` (SHA-256 `60b9b2427023ed0f94df156529559fb8dbe95b0fd8bffdd57628fc11cd37681e`); `lib.rs` erhielt netto genau `pub mod muzzle_ray_v0;` und hat aktuell SHA-256 `49dea7acebd0f973eff38d4aa7272871200c241d8b357170c298f95290d94306`. Das aktuelle Ray-Dokument einschließlich Status/Evidenz hat SHA-256 `7195d4659f94998c715ef4acfedd1b7fd5f75e01518b5ced76c92b9b4c41208c`; die normative Ray-Spezifikation §§3–10 blieb gegenüber dem Archiv mit SHA-256 `a416f61c2d9ff0b47befbddda9dfc49d1f301647e59c2d515b1d84128999ffe8` byte-identisch (gemeinsamer Section-Hash `ea7d0295a8a6d3cef9345be622d86aa5f3988c873e5f12ffe13644457da29743`). Keine neuen Abhängigkeiten und keine ECS/`step`-, Binding-, Delivery-, Save-, SQL-, Viewer-, Generator-, Asset- oder produktiven Mount-Änderungen.

**Erste Implementierungsreview – NO-GO und behobener Blocker F1:** `/home/gerd/tmp/navpoint-ray-implementation/review/final-review.md` reproduzierte bei `origin=(0,0,0)`, `direction=(1,0,0)`, `min_t=max_t=3`, AABB `min=(1,-1,-1)`, `max=(2,1,1)` fälschlich `Err(InvariantViolation)` statt exakt `Miss/Outside/raw Span[1,2]/accepted Empty`. Vier neue Regressionstests deckten Post-Exit, negative Raw-Werte hinter dem Ursprung, Equal-Bound-Punkte vor/an/innerhalb/nach beiden Span-Endpunkten und Raw-Point-Kontrollen ab. Vor der Korrektur waren sie nachweisbar mit **16 bestanden/3 fehlgeschlagen** rot. Die minimale Upper-Containment-Korrektur auf `bound <= exit` machte den Originalfall und alle Kontrollen grün; an benachbarten Vergleichen wurde kein weiterer Richtungsfehler gefunden.

**Fresh Review – GO nur für Ray V0:** `ray-v0-implementation-review-2` bewertete die oben identifizierten finalen Hashes nach eigener Falsifikationsarbeit mit **GO ausschließlich für die statische Headless-Ray-V0-Implementierung** ([Report](/home/gerd/tmp/navpoint-ray-implementation/review-2/final-review.md), Report-SHA-256 `1d50ee169bb60a1b7d4586c92c550c7cf5566c37276c71cf36c8b66d1872d07d`). Bestätigt wurden 19/19 Ray-Tests, 40/40 Simulation-Lib-Tests, die Matrix **252 = G 231/I 5/D 16** mit 16 erlaubten Klasse-G-`Unresolved`, beide speziellen Tangenzmutationen, neun Equal-Bound-Kontrollen, 48.000 Prior-Seed- und 7.633 neue adversarielle Fixtures, 25.000 Arbitrary-Bit-Abfragen mit unabhängiger G/I/D-Klassifikation, 76 Validierungs-/Prioritätsfälle, 26 aufgelöste geometrische Kernfixtures und 4.193 unabhängige BigInt/Fraction/algebraische Orakel-Vektoren. Kein neuer Blocker wurde gefunden. Dirigierte und randomisierte Proben sind dennoch kein erschöpfender Formalbeweis über alle f64-Bitmuster, Subnormal-/Signed-Zero-Kombinationen oder bounded-i128-Zertifikatsgrenzen.

**Parent-Workspace-Nachweis:** Nach der Korrektur liefen `cargo fmt --all -- --check`, `cargo build --workspace --locked`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings` und `git diff --check` jeweils mit Exit 0. Auswertung: **85 Test-Ergebnisblöcke (82 Running + 3 Doc-tests), 950 bestanden, 0 fehlgeschlagen, 2 ignoriert, 0 measured**. Log `/home/gerd/tmp/navpoint-ray-implementation/parent/fix-1-workspace.log`, SHA-256 `41e2224d20b8719c97ef94d0fe3a50dc3ce4ed62df228b815d4373f33e5d031a`; maschinelle Zusammenfassung `fix-1-workspace-summary.txt` im selben Verzeichnis, Ende `FIX_1_WORKSPACE_OK`.

**Grenzen und nächster Schritt:** `Unresolved` und Error bleiben unbekannt und werden niemals zu `Clear`, `Covered` oder Nichtkontakt. Das Ray-GO ist weder Gesamt-V0- noch `runtime_verified`-, Produktiv-, Asset- oder Save-GO. **Swept ist das nächste separate Paket** und wird nicht still aus Ray abgeleitet: konsistentes Parametermodell, Face-parallel-Regeln, rohes versus akzeptiertes `min_t`, Start-inside, Tangency, Nullsegmente und Moving-Owner-Integration brauchen eigene Spezifikation, Headless-Tests und Review. Danach folgen die übrigen Safety-/2D-/Runtime-Nachweise und der synthetische `N=P=1`-Pilot mit eigenen Gates. Das durable Ziel „Plan vollendet und Türme oben und unten ab Schiffsklasse L“ bleibt aktiv; **R-01 und die produktiven Mount-/Asset-/Save-Arbeiten sind nicht als erledigt abgehakt**.
