# Galeone – read-only GLB-Vermessung

> **Integrationsvermerk des Hauptagenten, 01.01.2027:** Der folgende Bericht ist die fachliche Messgrundlage des read-only Subagenten `turret-mesh-measure`. Das Original `/tmp/navpoint_final_report.md` hatte 158 Zeilen, 20.165 Bytes und SHA-256 `7233f71742f87b3ac120c0c502dfc759ef96a4d8d9f49354b1b05501f41786e7`. Diese Repository-Kopie stellt lediglich Titel und diesen Vermerk voran; der Messtext darunter bleibt unverändert und hat daher einen anderen Gesamtdatei-Hash.
>
> **Zeitlicher Vorbehalt:** Die Messung entstand parallel zum später unterbrochenen `p`-Origin-Versuch. Aussagen in Abschnitt 5 und 9, der „aktuelle Code/Vertrag“ verwende `p=local_position`, beschreiben ausschließlich diesen geparkten Zwischenstand. Nach dem selektiven Restore verwendet der Working Tree wieder Shot/Muzzle `p=local_position`, aber für rotierende Mounts die historische Eigenschiff-Okklusion `o=p+local_up*1.5`. Die frühere Nutzerentscheidung `p` ist nicht still zurückgenommen; nach Regressionen und Mesh-Befunden hat der Nutzer nun ausdrücklich **„MUZZLE-Vertrag spezifizieren“** gewählt. Die produktive Umsetzung bleibt bis zur Spezifikationsreview und gesonderten Freigabe blockiert. Details und aktuelle Hashes stehen in [status-turret.md](../status-turret.md) §§16–24.
>
> Die geometrischen GLB-Messwerte sind davon getrennt zu bewerten. **Alle Kandidaten T0–T3 und der gespiegelte T1 bleiben NO-GO.** Weder dieser Bericht noch diskrete AABB-/Ring-/Posen-Samples sind eine Produktivfreigabe, ein kontinuierlicher Vollkugel- oder Runtime-Nachweis. Temporäre JSON-Nachweise unter `/tmp` sind Arbeits-Evidence, keine bereits committeten Repository-Assets.

## Ergebnis

**NO-GO für jede Produktivkoordinaten- oder Asset-Übernahme.** Die Hashes sind in Ordnung, aber Hüllen-/Ringkontakte, diskrete Okklusionsblocker und nicht geschlossene kontinuierliche Waffen-/Dynamik-Sweeps bleiben bestehen. T0–T3 sind Messanker, keine freigegebenen Endkoordinaten. Der gespiegelte T1 bei `x=22` ist zusätzlich ein **definitiver statischer NO-GO**.

Der Hauptbefundindex liegt in `/tmp/navpoint_final_summary.json`; die vollständigen Assets-, Skript- und Ergebnis-Hashes liegen in `/tmp/navpoint_final_hashes.json`. Alle folgenden Werte sind Messwerte; gekürzte Dezimaldarstellung ersetzt nicht die vollen Floatwerte in den JSON-Dateien.

## 1. Integrität und GLB-Dekodierung

| Datei | Bytes | SHA-256 | Manifest |
|---|---:|---|---|
| `assets/blender/fleet_v3/ship.concept.07.karawane.blend` | 520983 | `31fc9d0f56a5c2f8c8138fbe3b729216ab7a5b5892d83ee475c6f842b9054ed3` | Hash OK; das Manifest enthält kein Source-Bytefeld |
| `assets/runtime/fleet_v3/ship.concept.07.karawane.lod0.glb` | 996880 | `8d8c3d61e0cd66874569bb16afc4e4c9a5b7a0cfbf805561815c5b7d84d30f58` | Hash+Bytes OK |
| `assets/runtime/fleet_v3/ship.concept.07.karawane.lod1.glb` | 693592 | `05f528ab68021446afd2a88f5d680a8e778043f89ec6991b10f27c387ab09af5` | Hash+Bytes OK |
| `assets/runtime/fleet_v3/ship.concept.07.karawane.lod2.glb` | 250764 | `d6ef06a7d2a294fdb0194addad6fd8e13818e04f67993ebe90981250159de177` | Hash+Bytes OK |
| `assets/runtime/fleet_v3/ship.concept.07.karawane_collision.glb` | 9612 | `e4c68e0ee173f2d070d16c7f87c22247016838319045e996256ae1b596dbcd86` | Hash+Bytes OK |
| `assets/runtime/m2_ships/cargo.container.m2.light.lod0.glb` | 48480 | `1183334e72461b4d84a543a19a97f37147fa6a28b716537aaefde384c7fcb4a7` | Hash+Bytes OK |

Das **64-Modell-Messinventar** (32 M; L nur an T0/T1 bzw. am analytischen Mirror) und alle **12 zusätzlich vermessenen dynamischen Assets** bestehen SHA-256/Bytegrößenprüfung; Triangle-Zahlen und Bounds wurden ebenfalls dekodiert und verglichen. Die vier Preview-Hashes stimmen ebenfalls; für Source und Previews enthält das Manifest keine Bytegrößen, daher werden dort nur die tatsächlich gelesenen Bytes in `/tmp/navpoint_final_hashes.json` ausgewiesen.

LOD0: JSON-Chunk Offset `20`, Länge `3888`; BIN-Chunk Offset `3916`, Länge `992964`; 13 Accessors, 14 BufferViews inklusive expliziter/default `byteStride`; Node-TRS/Matrizen gelesen. Dekodiert wurden **7472 Triangles** (`Engine=360`, `Hull=6336`, `Window=776`) und Bounds exakt `min=(-30,-20.100000381469727,-92.23999786376953)`, `max=(30,17.613168716430664,78.5999984741211)`. Vier Nodes (Root und drei Material-Meshes) haben identische TRS; Materialien sind `doubleSided=true`. Original-Objektnamen gehen im GLB verloren: `TurretDeck`, `RecessWall`, `RcsBlock` usw. sind deshalb **räumliche Generator-Zuordnungen**, keine GLB-Metadaten.

Parser/Nachweis: `/tmp/navpoint_glb.py` (`c7cdad26577bd95260f9cdf68f2ddd157333392664738895f4809c768eef6650`), `/tmp/mesh_distance.py` (`9016c15015d7cbd80c60346a5817ea8a4fbc2ce158af46360d72f79e9bf65f9a`). Weitere Skript-Hashes stehen in der Hashdatei.

## 2. Anker- und Ringstrahlen

Methode: double-sided Möller–Trumbore gegen alle LOD0-Triangles, `t=0` eingeschlossen; geometrische CCW-Normale nicht zum Strahl umgedreht. `signed_gap=dot(hit_point-p,U)` unabhängig von der Strahlrichtung. Alle genannten Treffer liegen auf Node `LOD0__NP3_Hull`, Material `NP3_Hull`.

| Anker / Strahl | `hit_point` | geometrische Normale | `N·U` | signed gap | `t` | Bauteil / globaler Triangle |
|---|---|---|---:|---:|---:|---|
| T0 `+U` | `(-22,12.1200008392334,-48)` | `(0,1,0)` | 1 | `+0.1800008392334` | 0.1800008392334 | TurretDeck, Komp.127, Tri.4994 (zweiter koplanarer Tri.5016) |
| T0 `-U`, nearest | `(-22,11.9399995803833,-48)` | `(0,1,0)` | 1 | `-0.0000004196167` | 0.0000004196167 | merged Hull, Komp.2, Tri.501 |
| T0 `-U`, nächster Ringboden | `(-22,11.9200000762939,-48)` | `(0,-1,0)` | -1 | `-0.0199999237061` | 0.0199999237061 | TurretDeck, Komp.127, Tri.4997 |
| T1 `+U` und `-U` | `(0,-19,-48)` | `(0,-1,0)` | 1 | `0` | 0 | merged Hull, Komp.2, Tri.471 |
| T2 `+U` und `-U` | `(-28,3,58)` | `(-1,0,0)` | 1 | `0` | 0 | merged Hull, Komp.2, Tri.1439 |
| T3 `+U` und `-U` | `(28,3,58)` | `(1,0,0)` | 1 | `0` | 0 | merged Hull, Komp.2, Tri.1431 |
| Mirror `+U` | `(22,-19.1200008392334,-48)` | `(0,-1,0)` | 1 | `+0.1200008392334` | 0.1200008392334 | RecessWall/Containerberth, Komp.68, Tri.3697 |
| Mirror `-U` | `(22,-18.9400005340576,-48)` | `(0,1,0)` | -1 | `-0.0599994659424` | 0.0599994659424 | RecessWall/Containerberth, Komp.68, Tri.3695 |

Gegenüberliegende Innenhits: T1 bei `(0,11.9399995804,-48)` mit gap `-30.9399995804`; T2/T3 jeweils auf der anderen Seitenwand mit gap `-56`. Diese Innenhits sind keine Freiraummessung.

**Ringfuß-Diagnostik (keine kontinuierliche Footprint-Abdeckung):** pro Radius 65 Offsets (Mitte plus 32 Winkel auf `R/2` und `R`) und beide Richtungen, also 130 Strahlen. Bei T0 treffen bei `R=1.3` alle 65 `+U`-Strahlen den Ring mit gap `0.1800008392`; bei `R=1.55` und `1.75` sind es 33/65, die übrigen verfehlen ihn. Alle 65 `-U`-Strahlen treffen dort die Hull mit gap ungefähr `-4.196e-7`. Bei T1/T2/T3 sind alle 130/130 Strahlen je Radius Zero-Gap-Hulltreffer mit `N·U=1`. Beim Mirror haben alle `+U`-Samples gap `0.1200008392/N·U=1`, alle `-U`-Samples gap `-0.0599994659/N·U=-1`; kein Zero-Gap-Sample. Radien `1.3/1.55/1.75` sind Samples, kein Beweis für jeden Winkel.

Der gemeinsame Ring wurde nur als starre In-Memory-Transformation der vorhandenen Komp.127 hypothesisiert. Er belegt entlang `U` etwa `[-0.02,+0.18]`; M/L-Mount belegt `[0,0.4]`/`[0,0.55]`. Eine additive Überlappung ist daher zu prüfen, aber `distance=0` allein beweist weder Eindringtiefe noch einen Blocker.

## 3. Kandidatenbewertung

`Rest M/L` bezeichnet das Minimum der **bewegten** `PIVOT_YAW+PIVOT_PITCH`-Triangles gegen den vollständigen aktuellen Schiff-LOD0 bei Yaw=Pitch=0; der statische Mount ist ausgeschlossen, damit intentional foot contact nicht maskiert. Es ist kein Yaw-/Pitch-Sweep. `Dynamik` zählt physikalische `p`-Treffer bzw. potentielle Rest-AABB-Overlaps in den domänenbeschrifteten Zusatz-Hüllen, nicht den bereits separat vermessenen Schiffsrumpf.

| Kandidat | Rest M / L (u) | Dynamik `p` / volle AABB | A/B R=500: `p` frei+Mesh / historisch `o` frei+actual-`p`-Mesh | Entscheidung |
|---|---|---|---|---|
| T0 | `0.2199990773` / `0.3699990535` | `0 / 0` | `416 / 484` von 1024 | **NO-GO**: Ringkontakt, A/B-Blocker, M/L-Sweeps offen |
| T1 | `0.3999999166` / `0.5499998927` | `0 / 0` | `0 / 43` von 1028 | **NO-GO**: Zero-Gap-Hullkontakt, A/B-Blocker, Sweeps offen |
| T2 | `0.3999999166` / – | `0 / 0` | `0 / 276` von 1429 | **NO-GO**: Zero-Gap-Seitenkontakt, A/B-/RCS-Prüfung und M-Sweeps offen |
| T3 | `0.3999999166` / – | `0 / 0` | `0 / 276` von 1429 | **NO-GO**: wie T2 |
| Mirror T1 `x=22` | `0.2799990773` / `0.4299990535` | `5 / 64 potentielle Vollfälle` | `0 / 349` von 1028 | **definitiver NO-GO**: strict-interior RecessWall-/Containerkontakte |

T0-Minima: `weapon.mine.base.m` bzw. `weapon.missile.base.l` gegen TurretDeck. T1/T2/T3-Minima: `weapon.mine.base.m` gegen merged Hull; T1-L: `weapon.missile.base.l`. Mirror-Minima: M-Mine bzw. L-Missile gegen RecessWall. Die Null-AABB-Zahlen bei T0–T3 sind **keine Freiraumfreigabe**: voll dynamische Pfade und kontinuierliche Posen sind nicht damit abgedeckt.

### RCS T2/T3

Die globale Restmessung über alle fünf hinteren RCS-Komponenten und AABB-Pruning ergab für tatsächlich akzeptierte M-Waffen minima **0.6825142950 u (T2)** und **0.6825141907 u (T3)**, jeweils Autocannon-Varianten gegen `RcsBlock` (Komp.570/571). Der kleinste konservative AABB-Paarwert ist separat **0.2539819479 u** (Autocannon gegen `RcsNozzle_Y-`); sein exakter Paar-Triangleabstand ist `0.7335334303` bzw. `0.7335332841` und darf nicht mit dem globalen Minimum verwechselt werden.

Für die vier **hypothetischen** L-Pulse-Varianten beträgt das globale Restminimum **0.0200002193 u** gegen `RcsBlock` (T2 Zeuge u.a. `(-28.7250000238,5.2799999714,59.2199999094)` gegen `(-28.7250000238,5.3000001907,59.2199999094)`; T3 entsprechend Z=59.1000000238). Das ist ein positiver Triangleabstand, **kein nachgewiesener Triangle-Kontakt**. L ist an T2/T3 wegen `large_turrets=2` derzeit nicht akzeptiert; der Befund ist ein kritischer Messwert für eine etwaige L-Erweiterung, aber ohne Sweep ist weder Kontakt noch Freiraum bewiesen. Kein RCS-Yaw-/Pitch-Sweep wurde daraus abgeleitet. 248 exakte RCS-Witnesses wurden unabhängig geprüft, ohne Fehler.

## 4. Gespiegelter T1 – direkte Container-/RecessWall-Triangles

Vermessen wurde `cargo.container.m2.light` an Berth 5, Modellursprung `(24.2,-13.95,-53)`, nicht nur eine Box.

- Visuelle AABB: `x=18.0000001907..30.3999998093`, `y=-19.1000000954..-6.3749997139`, `z=-65..-41`.
- Simulations-Shape-AABB: `x=18.4..30`, `y=-18.95..-6.65`, `z=-65..-41`.
- `p=(22,-19,-48)` liegt in der visuellen AABB (Y-Grenzabstand etwa `0.1000000954`), aber **0.05 u außerhalb** der Simulationsbox in Y. Die Container-Ray-Parity ist an `p` durchgehend gerade (`[2,4,0,0,6]`); daraus wird kein Volumen-Enthaltensein behauptet. Die RecessWall-Parity ist dagegen in fünf generischen Richtungen ungerade (`[1,1,1,1,1]`), und die ±U-Strahlen bracketieren `p` wie oben gemessen.

Direkte Ergebnisse:

| Ziel / Mesh | volle M | volle L | bewegte M (Rest) | bewegte L (Rest) |
|---|---|---|---|---|
| RecessWall Komp.68 | **32/32 strict-interior, distance 0** | **32/32 strict-interior, distance 0** | min `0.2799990773`, kein Restkontakt | min `0.4299990535`, kein Restkontakt |
| tatsächliches Container-GLB | min `0.0499999404`, kein strict-interior-Kontakt | **32/32 strict-interior, distance 0** | min `0.3605551457` | min `0.4499999166` |

Beispiel M→RecessWall: Quellknoten `LOD0__Mount__NP3_Hull`, Quell-Triangle 0, Ziel `LOD0__NP3_Hull` globaler Triangle **3697**, strict-interior-Punkt `(21.7214265259,-19.1200008392,-49.2253563856)`, `segment_t=0.4285745913`. Beispiel L→Container: Quell-Triangle 5, Ziel-Triangle **87**, Punkt `(21.3522728142,-19.1000000954,-46.4235580075)`, `segment_t=0.2597403591`.

Der hypothesisierte gemeinsame Ring hat zum RecessWall distance `0` mit zwei strict-interior-Witnesses; zum tatsächlichen Container beträgt die gemessene Distanz `9.536743164e-7` bei AABB-Overlap, **ohne** strict-interior-Witness. Das wird nicht als Container-Durchdringung ausgegeben. Insgesamt 194 strict-interior-Witnesses wurden unabhängig gegen Quelle/Ziel geprüft: 0 Fehler, maximale Flächenabweichung `8.88e-14`.

## 5. Muzzle `p`, historisches `o`, GLB-Muzzles und Pitch

Der entschiedene Simulationsvertrag ist aktuell im Code `p=local_position`; `muzzle_world_position` und `occlusion_origin_local` verwenden ihn. `o=p+U*1.5` ist nur noch historische Vergleichsgröße, `||o-p||=1.5`. Aktuelle Hashes: `weapon_geometry.rs` `b3b2b31df8691afc3198cc9d508be1f9dec5b78ff97b4091efda7c44424df657`, `hardpoints.rs` `447748a5402858165a441c0ec143e28f74b14014b9244225dd644bb8baae3129`, `turrets.rs` `c067255279a515f3e96c76becc6ea9bb34457a12184677108eb38693dbc42031`.

Ein visueller GLB-`MUZZLE_*`-Knoten ist **nicht** der Simulationsmuzzle `p`. Für `weapon.pulse_turret.base.m` lauten die Restpositionen beispielsweise T0 `(-22,13.7600000823,-51)`, T1 `(0,-20.8200000823,-51)`, T2 `(-29.8200000823,3,55)`, T3 `(29.8200000823,3,55)` und Mirror `(22,-20.8200000823,-51)`. Über das kompatible Inventar reicht die restliche Outward-Gap von `1.2000000775` bis `3.0899999440`; der Abstand zum alten `o` reicht bei T0/T1/Mirror von `1.3319756946` bis `5.3738742396`, bei T2/T3 (nur M) bis `4.0626225025`. Damit ist `o` kein universeller visueller Muzzle-Nachweis.

Repräsentative analytische Full-Yaw/Pitch-Muzzlepunkt-Hüllen (Outward-Gap, keine Mesh-Kollisionshülle):

| Waffe | Rest gap / tangential / Abstand zu altem `o` | Simulation `[-π/18,1.1]` | Viewer `[-π/18,1.0]` | GLB-Manifest `[0,1]` |
|---|---|---|---|---|
| Pulse M | `1.8200000823 / 3.0 / 3.0170184044` | `1.2995113162..4.5100142632` | `1.2995113162..4.3582039544` | `1.8200000823..4.3582039544` |
| Pulse L | `1.4500000477 / 3.8568898963 / 3.8572139774` | `0.9637851585..3.9453806134` | `0.9637851585..3.8061187650` | `1.4500000477..3.8061187650` |

Die Pulse-L-Zeile gilt als Messinventar für T0/T1 und den analytischen Mirror; an T2/T3 ist sie **hypothetisch und nicht akzeptiert** (`large_turrets=2`).

Pitch-Domänen sind damit explizit getrennt: Simulation `-10°..63.025357°`, Viewer `-10°..57.295780°` (die tatsächliche Viewer-Untergrenze ist `arc.min_pitch`, nicht 0), Manifest/Builder `0..57.295780°`. Alle 64 Manifeste haben `PIVOT_PITCH=[0,1]` und Yaw `[-3.1416,3.1416]`. Muzzle-Validierung: maximaler Restfehler gegen gerundete Manifeste `4.4707775e-05`, 144 unabhängige animierte Node-TRS-Checks mit maximal `4.9650683e-16`, keine unresolved Muzzle-Kurve.

Zusätzlich wurden **jeder Weapon-Vertex** in seiner echten Node-Gruppe für lokale Y extrema berechnet (Yaw-unabhängig): kein bewegter Vertex liegt in einer der drei Domänen unter der Mount-Ebene. Minima der bewegten Vertices:

| Größe | Simulation | Viewer | GLB-Manifest |
|---|---|---|---|
| M | `0.1147192346` (`mine.base.m`, Pitch 1.1) | `0.1337174740` (`mine.base.m`, Pitch 1.0) | `0.1337174740` |
| L | `0.1834358552` (`mine.base.l`, Pitch 1.1) | `0.2167160943` (`torpedo.siege.l`, Pitch 0.9619904719) | `0.2167160943` |

L-Mine allein liegt bei `0.2433668619` in Viewer/Manifest. Diese lokalen Y-Werte sind **keine Keep-out-Clearance**. Als Gegenbeispiel für domänenübergreifendes Lesen: `weapon.mining_beam_turret.wide.l` hat PITCH-Group-Minimum `0.6205272219` bei `-10°` versus `1.3720000386` bei Manifest `0°`, Differenz `-0.7514728167`.

## 6. Achsenabhängige Okklusions-A/B

Methode: Ziel `R*d` ab Schiffursprung, Richtung und volle 3D-Distanz ab actual `p`; historisches `o` wird mit derselben emittierten Richtung und `p`-Distanz nur verglichen. Neun `GALEONE.hull`-AABBs, unverändert `SELF_OCCLUSION_MIN_T=0.35` und `SELF_OCCLUSION_INFLATION=0.25`; `beam_hull` und Kollisions-Spheres wurden nicht verändert. Doppel-seitige LOD0-Strahlen protokollieren Rohhits und Hits nach `0.35`. 24 zufällige Strahlen wurden gegen den GLB-Parser validiert. Das 2522-Raster ist eine diskrete Diagnose, keine kontinuierliche Vollkugel.

Die Tabelle nutzt AC-Referenz bei R=300 und `turret_pulse_m` bei R=500; L-Zeilen sind in der JSON bei T0/T1 ebenso enthalten. `p frei+Mesh` = p-AABB frei, aber LOD0-Hit nach 0.35. `o frei+p-Mesh` = historischer Okklusionsursprung wäre AABB-frei, der tatsächliche emittierte p-Strahl trifft trotzdem.

| Anker | R300 eligible | p frei+Mesh | o frei+p-Mesh | R500 eligible | p frei+Mesh | o frei+p-Mesh |
|---|---:|---:|---:|---:|---:|---:|
| T0 | 1049 | 406 | 482 | 1024 | 416 | 484 |
| T1 | 1042 | 0 | 4 | 1028 | 0 | 43 |
| T2 | 1380 | 0 | 294 | 1429 | 0 | 276 |
| T3 | 1380 | 0 | 294 | 1429 | 0 | 276 |
| Mirror | 1042 | 0 | 354 | 1028 | 0 | 349 |

Bei T0 sind alle 416 R500-`p frei+Mesh`-Fälle TurretDeck; die 484 historischen Origin-Blocker bestehen aus 459 TurretDeck- und 25 merged-Hull-Treffern. T1 sind 43 merged-Hull-Treffer, Mirror 349 RecessWall-Treffer. T2/T3 enthalten jeweils 56 `RcsBlock`- und 18 `RcsNozzle`-Treffer neben Hull-/anderen Komponenten. Die Gegengröße `old frei / new blockiert und p-Mesh` beträgt R300/R500: T0 `76/68`, T1 `4/43`, T2/T3 `294/276`, Mirror `354/349`. `newly free old blocked` ist in allen ausgewerteten Fällen 0; daraus wird keine Origin-Verbesserung oder Coverage Prozentzahl abgeleitet.

## 7. Dynamische Keep-outs und Beweisgrenzen

`/tmp/navpoint_keepout_envelopes.json` enthält **733 domänenbeschriftete Hüllen** und **17 ausdrücklich offene Fälle**: 80 Container, 21 Kapsel, 8 Drohnen plus 8 Klappen, Deckbucht/Türen/Craft, 20 RCS, 8 Radiatoren, 20 Airlock-Primitive, 12 Linsen, 36 Projektorklappen, 232 Beam- und 232 Grip-Rahmen-Hüllen sowie 32 Viewer-Decoy- und 16 Simulationsmarker-Hüllen. Viewer und Simulation, visuelle GLB-Geometrie und Code-Shapes werden nicht vermischt. Projektorstrahlen/Rahmen sind zero-thickness Gizmos; Decoy-Marker sind nicht als solide Keep-outs gewertet.

Unabhängige Posenprüfung `/tmp/navpoint_keepout_validation.json`: **7179 Checks, 0 Verletzungen**, maximale AABB-Überschreitung `2.22e-16` (Container/Grips, Kapseln, Drohnen/Klappen, Projektoren, kontinuierliche und Zufalls-Frame-Decoys). Die statischen pipes/Masten/Bridge sind in der vollständigen LOD0-Restmessung enthalten; es wurde keine separate geschätzte AABB-Clearance ausgegeben.

Offen bleiben insbesondere: vollständige Sektor-Rückholung mit `advance_containers`, vierpunkt `ship_grip`, Visibility/Beam-Zuordnung und Carried-History; Kapsel-World-Frame/`clamp_motion`/Salvage-Routing; Simulations-Deck-Docking; Airlock-Kopplungsbrücken; Decoy-Owner-/Cloud-Drift; und alle kontinuierlichen full-3D-Waffen-Triangle-Sweeps. Die existing IDs, Ordnung, `large_turrets=2`, Loadouts und Arcs bleiben unverändert.

## 8. Präzise nächste Messaufträge

1. **Kontinuierliche full-3D-Sweeps:** jede tatsächlich kompatible M-Waffe auf T0–T3 und L auf T0/T1 über volle Yaw- und getrennte Simulations-/Viewer-/Manifest-Pitchdomänen gegen vollständigen LOD0 und jeden dynamischen Pfad. Unresolved Intervalle nicht als frei zählen.
2. **Dynamische Kopplungen:** komplette Container-Recall-History, Kapsel-/Salvage- und Deck-Dockingpfade, Airlock-Bridges sowie Owner-/Cloud-Decoys im World-Frame nachmessen.
3. **Okklusion:** achsenabhängige lokale Boxaufteilung und kontinuierliche Richtungs-/Intervallzertifizierung bei actual `p`; dieselben LOD0-A/B-Strahlen und `R=300/500` nach jeder Geometrieänderung wiederholen. `0.35/0.25`, `beam_hull` und Spheres nicht zur Prozentverbesserung ändern.
4. **Runtime-Abnahme:** unabhängige Emitted-Ray-Tests für alle Referenz-IDs bei actual `p` gegen historisches `o`, einschließlich 60-Hz-`step`, Aim/Turning, Energie, Munition und Target Selection. Dieses Raster ist kein Runtime-Nachweis.
5. Erst nach bestandenen Messungen minimale Generator-/Frame-Änderungen und reproduzierbare GLB-/Manifest-Neuerzeugung planen. Keine Appends, Arc-Änderungen oder Produktivkoordinaten vorher.

## 9. Evidence-Dateien und Repo-Zustand

Wichtige Ergebnis-Hashes (vollständige Liste inklusive aller Skripte in `/tmp/navpoint_final_hashes.json`):

| Datei | SHA-256 |
|---|---|
| `/tmp/navpoint_final_summary.json` | `63e62828f7acf9f8df682dc44c9f134e05063e975c9c2da0d814c04f421a0308` |
| `/tmp/navpoint_anchor_hits.json` | `cb348d1aa2f9ebf78bf4ba6e65bbf86261d4416087a0e3fd2aec8deaa32b4bbf` |
| `/tmp/navpoint_mirror_container.json` | `9a61e4d88c6b5383f8520bb8e4125ff6cefaa67e1bd70fd0b38cbb33b96a3f4a` |
| `/tmp/navpoint_keepout_envelopes.json` | `fbb1f21b86a7b3201a4faa129ed900e06f7245643a448a8ce95d6ae9507daf79` |
| `/tmp/navpoint_occlusion_ab_summary.json` | `bc107df8ebb2c694fe82dd2ef513587ab587a92801e3e0bbdbd8cc939a9c03ca` |
| `/tmp/navpoint_rcs_global_rest.json` | `858c346c829dc22fc0e6239a78688b27475d3307a6c91c16ac3852c8e4b64f27` |
| `/tmp/navpoint_static_rest_moving.json` | `5f6fefb675326ddb32306500e8d83da9dda61c2308ac731f6b9446913a682ff9` |

Repo-HEAD beim Abschluss: `cd514c553d04a792c3eb8e0756bd5aadbcd6f858`. `git status --short` zeigt fremde/konkurrierende Änderungen an `STATUS.md`, `crates/simulation/src/lib.rs`, `weapon_geometry.rs`, `crates/simulation/tests/fleet.rs`, `shields_and_turrets.rs`, `ship_verification.rs`, `docs/ship-verification.md` sowie untracked `turret_coverage.rs`, `turret_intervals.rs`, `turret_origin_safety.rs`, `turret_runtime_parity.rs`, `docs/turret-coverage.md` und `status-turret.md`. Diese Subagent-Arbeit hat **keine Repo-Datei verändert** und keine Builds, Tests, Generatoren oder Blender-Läufe ausgeführt; temporäre Parser/Skripte und Ergebnisse liegen ausschließlich unter `/tmp`. `status-turret.md` wurde nicht verändert; die Integration und ein etwaiger Dokumentationsabgleich bleiben beim Hauptagenten.
