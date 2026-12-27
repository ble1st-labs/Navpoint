# Rettungskapseln und Cockpit-Trennmodule

- **Status:** Verbindliche Designregel, gebauter Graybox-Pilot (`graybox`) und implementierte, headless getestete **Prototyp-Ejection** in Simulation und App. Bergung, vollständige Zustandsmaschine, Save/Load und Runtime-/Gerätenachweis bleiben offen.
- **Erster Asset-Pilot:** Gruppe `scout_capsule` mit `ship.m2.scout` und integrierter Cockpit-Kapsel sowie `utility.escape_capsule.scout` als eigenständigem Review-/Schnittstellenasset, jedoch nicht als zweite Kapsel am Scout.
- **Zugehörige Regeln:** `design.md` Abschnitte 4.1, 4.7 und 7 sowie `docs/ship-design-proposals.md`.
- **Beweisgrenze:** Die Graybox-GLB-Assets und ihre Review-Zustände sind nicht in die App integriert. Die Ejection verwendet die vorhandene prozedurale Darstellung; ein modellierter Anker verändert keine vorhandene `HardpointDefinition`.

## 1. Verbindliche Zuordnung nach Schiffsgröße

| Schiffsgruppe | Rettungskonzept |
|---|---|
| **Jäger, Scouts und kleine Schiffe mit Cockpit** | Das vollständige Cockpit-Modul ist die Rettungskapsel. Druckkabine, Sitz, Canopy, wesentliche Avionik, Notsender und Trennmechanismus bilden eine Einheit. Eine zweite externe Kapsel ist nicht vorgesehen. |
| **Größere Schiffe mit fester Brücke** | Die Brücke bleibt fest verbaut. Separate Rettungskapseln werden bündig in die Hülle integriert, möglichst nahe an Brücke und Fluchtwegen. Die Zuordnung der Mittelschiffe ist noch nicht entschieden. |
| **Träger und besondere Arbeitsschiffe** | Zusätzliche Kapseln können bei Hangar-, Werft- oder Besatzungsbereichen sinnvoll sein. Anzahl und Position werden erst mit dem Besatzungs- und Klassenkonzept festgelegt. |

## 2. Gemeinsame Schnittstelle, individuelle Form

Alle Kapseln verwenden dieselbe funktionale Trennschnittstelle:

- Führung und Verriegelung,
- Energie- und Datentrennstelle,
- Notsender und eindeutige Kapselkennzeichnung,
- dokumentierter lokaler Anker mit Position, Richtung und Quaternion.

Die äußere Form bleibt schiffs- und familienspezifisch. Damit folgt die Kapsel dem Hybrid-Kit: **gemeinsame Schnittstelle, individuelle Silhouette**. Bei kleinen Schiffen zählt das Cockpitmodul zu den ein bis zwei Signatur-Baugruppen des Schiffes.

`escape_capsule` ist ein eigener katalogseitiger Anker und **kein F/T/M/U/E-Hardpoint**. Er besitzt keine Waffen-Whitelist und wird nicht als `HardpointDefinition` ausgegeben. Der Blender-Anker bleibt `catalog_proposal`; die separate Prototyp-Ejection der App verwendet ihn nicht als Runtime-GLB-Anker. Die stabilen Asset- und Objekt-IDs werden in den jeweiligen Jobs und Manifesten festgehalten.

**Pilot-Konventionen:** Die Interface-ID ist schiffsspezifisch und in Job/Manifest festgehalten. Der Scout verwendet `ScoutCockpit.Interface.V1`: Am Scout liegt `escape_capsule` am Asset-Root bei `(0, 1.2, -2)`, am eigenständigen Asset unter `CAPSULE` bei `(0, 0, 0)`. Der Schürfer verwendet dagegen `SchuerferBridgeCapsule.Interface.V1` mit dem Anker `(0, 4.15, -1.2)` für die integrierte Brückenkapsel. Beide verwenden die Einheitsquaternion `[0, 0, 0, 1]` und kanonisch `-Z` als Asset-Richtung. Die Asset-Prüfung verwendet `+Y` als vorläufigen Trennkorridor; der App-Prototyp driftet ebenfalls fest nach `+Y`, ohne daraus eine produktive Freigabe abzuleiten. Der Scout verwendet die nominale 28-Unit-M2-Baseline, nicht die archivierte 40-Unit-Abweichung.

## 3. Geometrie in beiden Zuständen

### Angedockt

- Die Kapsel bildet einen bündigen Teil der geschlossenen Außenhülle.
- Canopy und Trennfuge liegen bündig ein; keine aufgeschraubten Außenringe oder klotzigen Zusatzrahmen.
- Bei Jägern bleibt die tropfenförmige Bubble-Canopy erhalten, jedoch opak/getönt und ohne Transparent-Pass.
- Die Kapsel berührt die tragende Hülle nachweisbar und verändert nicht die vorhandenen Simulations-Hardpoints. Die Scout-Aussparung folgt als geschlossener `loft_z`-Cutter der Druckschale mit 0,025 World Units umlaufendem geometrischem Spalt; eine rechteckige Grobaussparung ist nicht mehr verwendet.

### Nach der Trennung

- Hinter der Kapsel schließt eine gepanzerte **Schottwand** den Rumpf. Es bleibt kein offenes Cockpitloch und keine offene Skelettstruktur.
- Schiff und Kapsel besitzen getrennte, jeweils geschlossene Kollisionshüllen.
- Die Trennrichtung wird pro Schiff im vollen 3D-Raum gegen Bugwaffen, Turmrotation, Triebwerke, Sensoren und Kollision geprüft.
- Für den Scout ist `+Y` bei dorsal liegendem Cockpit asset-seitig eine **vorläufige Annahme**. Der separate App-Prototyp nutzt derzeit feste `+Y`-Drift, aber keine kontinuierliche Kollisions- oder Korridorfreigabe und keine optisch nachträglich veränderte Hardpoint-Position.

## 4. Detail- und Performance-Regeln

- Geometrie wird für die Kapselsilhouette, die Druckschale, die Canopy, die Schottwand und die Trennschnittstelle verwendet.
- Panels, Verschleiß, kleine Verriegelungen und Warnmarkierungen kommen bevorzugt aus Trimsheet, Normal Map, ORM und Decals.
- Emissive bleibt auf Notsender und funktionale Anzeigen beschränkt.
- Nur Kapseln mit aktiver Trennfunktion bleiben zur Laufzeit separate Nodes. Nicht trennbare Kapseln werden mit der statischen Hülle nach Material zusammengeführt.
- Die separate Kapsel besitzt eigene `LOD0`–`LOD2` und eine grobe Kollisionshülle. LOD2 bewahrt die erkennbare Kapselform statt nur automatisch zu dezimieren.
- Dauerhafte Physik, Partikel und transparente Effekte sind nicht Bestandteil des Basisassets.
- Materialzahl, GLB-Primitive und tatsächliche Draw Calls werden vor weiterer Dreiecksreduktion geprüft. Primitive sind keine Runtime-Messung; verbindlich ist der Bevy-0.20.1-Lauf auf dem Zielgerät.

## 5. Implementierter Prototyp und spielmechanische Grenze

Der reale `spawn_game_sector` bestückt das Spielerschiff jetzt mit `SCOUT_SHIP_CLASS`; `spawn_test_sector` und die NPC-Regressionen bleiben unverändert. In der App löst **X** oder **EJECT X** die Ejection ausschließlich beim aktuell ausgewählten `NpcShip` aus. Spieler, Stationen und bereits ausgejectete NPCs werden lokal abgelehnt. Der separate `EscapePodRequestQueue`-Request wird zu Beginn von `navpoint_simulation::step` vor den übrigen Kommandos verarbeitet.

Bei Erfolg wird **dieselbe Entität** mit `EscapePodEjected` markiert, statt ein NPC zu despawnen und eine neue Kapsel-Entität zu erzeugen:

- `ShipState.hull` wird null; alle Module und Hardpoints werden deaktiviert, Trigger und Waffen-Targets zurückgesetzt.
- Docking, Waypoint-, Aktivitäts-, Energie- und Waffenphasen werden für die markierte Entität übersprungen.
- Eine zentrale Kommandosperre lehnt alle bisherigen `SimulationCommand`-Varianten ab, die dieses NPC als Owner, Schiff, Station oder Target betreffen; das schließt aufgeschobene Fracht- und Reparaturrequests ein.
- Die Kapsel driftet deterministisch mit `6.0` World Units/s nach `+Y` und wird an den Sektorgrenzen begrenzt. Eine kontinuierliche Kollisionsprüfung findet nicht statt.
- Alle vorhandenen Hardpoint- und Stationsverteidigungs-Ziele auf das NPC werden in derselben Transaktion entfernt; das schließt unabhängige Ziel-Snapshots verstauter Waffen ein, damit ein Remounting sie nicht zurückbringen kann. Neue Referenzen werden zentral abgelehnt. Die Zielzyklus-Logik überspringt Kapseln und leitet den nächsten Treffer aus der aktuellen gefilterten Liste ab. Die App leert nur noch ihre eigene Auswahl.

Die App blendet alle direkten Nicht-Kapsel-Kinder einschließlich Rumpf und Hardpoint-Root sofort aus. Kapsel und Canopy bleiben als vorhandene **prozedurale Meshes** sichtbar und werden einmalig auf den Kapsel-Mount zentriert. Die Graybox-GLB-Assets, ihr getrennter Schottwand-Zustand und das eigenständige Kapsel-Review-Asset werden dabei nicht geladen.

Die Simulationstests `crates/simulation/tests/escape_pods.rs` und die App-Tests decken unter anderem Scout-Spawn, erfolgreiche und ungültige Ejection, Wiederholungsschutz, Command-Lockdown einschließlich deferred Cargo, ausbleibenden Beschuss des leeren Rumpfs, Determinismus, Target-Cleanup für Spieler/andere NPCs/Stationen, doppelt registrierte NPCs, den echten Keyboard-Pfad, Touch-Release, den gefilterten Zielzyklus und die Feedback-Reihenfolge ab. Mehrere Reconcile-Frames prüfen außerdem, dass Rumpf/Hardpoints verborgen und Kapsel-Transformationen stabil bleiben.

Bewusst noch nicht implementiert sind die Zustände

```text
attached → separating → free → recovered
```

sowie Bergung, Besatzungsregeln, ein kontinuierlicher freier Trennkorridor und Save/Load des Kapselzustands. Die Game-UI ist nicht mit Persistence verdrahtet. Der Prototyp hat keine Reichweiten-, Source-Player- oder Cooldown-Prüfung. Aus der Optik werden keine Besatzungszahl, Masse-, Energie- oder Reichweitenwerte abgeleitet; ein Android-/Geräte-Laufzeitnachweis steht noch aus.

## 6. Lieferumfang der Asset-Piloten

### Scout

1. **Integrierter Scout:** `ship.m2.scout` mit genau einer Cockpit-Kapsel, Trennfuge, Notsender und geschlossenem Schottwand-Ersatz für den getrennten Zustand.
2. **Unveränderte M2-Frames:** `scout_fixed_forward` und `scout_external_turret` bleiben exakt die Rust-`simulation_definition`.
3. **Eigenständiges Kapsel-Review-Asset:** `utility.escape_capsule.scout` mit derselben Builderfunktion und lokalen Interface-Koordinaten, eigenem Anker, LOD0–LOD2, Kollision, Previews und Manifesteintrag; keine zusätzliche Montage am Scout und keine Aussage über eine Serienfertigung.
4. **Beide Hüllenzustände:** Nachweise für angedockte Kapsel und geschlossenen Rumpf nach der Trennung; keine doppelt sichtbare Kapsel.
5. **Previews:** Scout in Drei-Quartal- und Seitenansicht, Kapsel-Nahansicht, getrennter Schottwand-Zustand, Hardpoint-/Anker-Debugview sowie separate Kapsel in Drei-Quartal-/Seitenansicht und Kollisionsansicht.
6. **Technische Prüfung:** geschlossene Zwei-Mannigfaltigkeits-Geometrie, Hüllenkontakt, endliche Bounds/Normalen, keine Degeneraten, LOD-/Kollisionsprüfung, Persistent-Reopen und Manifest-/Hash-Abgleich.
7. **Visuelle Prüfung:** Die finalen Bilder werden tatsächlich gesichtet. Ein alter `passed`-Bericht oder ein erfolgreicher Export allein gilt nicht als Freigabe.

Status bleiben `graybox` oder `in_review`. `implemented`, `runtime_verified` und `device_tested` werden nicht ohne eigenen jeweiligen Nachweis gesetzt.

## 7. Graybox-Iststand der Piloten

### Scout

- Scout: 2.952 / 1.344 / 604 Dreiecke in LOD0 / LOD1 / LOD2; 108 Kollisionsdreiecke. Die ersten beiden LODs liegen innerhalb der vorläufigen Richtwerte. LOD2 liegt mit 604 über der Arbeitshypothese 250–550; diese Abweichung ist ausgewiesen und keine Budget- oder Runtime-Freigabe.
- Eigenständige Kapsel: 468 / 212 / 104 Dreiecke; 12 Kollisionsdreiecke.
- Finaler Build und Persistent-Reopen sind für beide Assets bestanden. Der Validator meldet 755 bestandene Prüfungen und zwei Fehler zur noch ausstehenden Sichtprüfung der aktuellen finalen PNGs; der vollständige Stand liegt in `assets/manifest.d/scout_capsule/verification.json`.
- Die frühere Sichtprüfung aller elf Previews ist in `assets/manifest.d/scout_capsule/visual-review.json` als überholter Historienstand mit den damaligen Hashes erhalten. Der Nutzer bestätigte Schürfer, Scout und alle Waffenassets am 2026-12-27 visuell; nach den späteren Rebuilds ist eine erneute Prüfung der neuen finalen Bilder erforderlich. Der historische A/B-Befund von 2026-12-26 bleibt in `reproducibility-review-2026-12-26.json` erhalten. Der spätere A/B-Lauf nach der Ellipsoid-Kanonisierung ergab bei 19 identischen Inputs 8/8 bytegleiche GLBs und 11/11 bytegleiche PNGs; der aktuelle Nachweis liegt in `reproducibility.json`, BLEND-Container bleiben unterschiedlich.
- Der vorläufige +Y-Korridor wurde an vier Evaluierungsstellen (1,5 / 3 / 4,5 / 6 World Units) mit null BVH-Überschneidungen geprüft. Das ist eine diskrete Geometrieprüfung, kein kontinuierlicher Freiraum- oder Simulationsnachweis.
- Die elf Preview-Dateien des früheren Stands wurden gesichtet; die dabei beanstandeten schwarzen Rechteck-Panels auf den Flügeln wurden entfernt. Diese historische Sichtprüfung wird nicht auf die nach den späteren Rebuilds erzeugten PNGs übertragen.

### Schürfer

- Integrierte Brückenkapsel mit `SchuerferBridgeCapsule.Interface.V1` und Anker `(0, 4.15, -1.2)`; eigenständiges Review-/Schnittstellenasset `utility.escape_capsule.schuerfer`, keine zweite Laufzeitmontage und keine Serienfreigabe.
- Schürfer: 3.322 / 1.518 / 1.040 Dreiecke in LOD0 / LOD1 / LOD2; 72 Kollisionsdreiecke. Eigenständige Kapsel: 728 / 240 / 184 Dreiecke; 12 Kollisionsdreiecke. LOD2 liegt über der allgemeinen 500–1.000-Arbeitshypothese für mittlere Schiffe und ist keine Budgetfreigabe.
- Die vier Hardpoint-Transforms stammen exakt aus `MINER_HARDPOINTS`; Hülle, Utility-Sockets und Recesses wurden daran angepasst. Der Katalogeintrag bleibt `Concept`, die Concept-Klassenmetadaten referenzieren nicht `MINER_SHIP_CLASS`.
- Build und Persistent-Reopen sind bestanden. Die Mount-Regression prüft frisch und nach Reopen in allen LODs Frame-Kontakt, Socket-/Hüllenkontakt und den diskreten Mining-Strahlweg ab Muzzle-Offset 2,6 über 20 World Units.
- Der vorläufige +Y-Trennkorridor über 7 World Units ist diskret mit BVH-Samples geprüft; das ist kein kontinuierlicher Freiraum-, Simulations- oder Runtime-Nachweis. Getrennte Review-Collections werden nicht als Runtime-Zustand exportiert.
- Die aktuelle Reproduzierbarkeit und Sichtprüfung werden getrennt in `assets/manifest.d/mining_capsule/reproducibility.json` beziehungsweise `visual-review.json` geführt. Der A/B-Nachweis nach der Ellipsoid-Kanonisierung umfasst 21 identische Inputs sowie 8/8 Gruppen-GLBs und 10/10 Gruppen-PNGs; der Validator meldet 870 bestandene Checks und nur zwei offene Sichtprüfungs-Checks. Eine frühere Nutzerfreigabe wird nicht auf später erzeugte Hashes übertragen.

## 8. Offene Entscheidungen

- Zuordnung separater Kapseln bei Mittelschiffen;
- produktive Freigabe der Runtime-Trennrichtung und kontinuierlicher freier Trennkorridor im vollen 3D-Raum;
- vollständige Zustandsmaschine, Bergung, Besatzungs- und Fehlerregeln sowie Save/Load des Kapselzustands;
- Android-/Geräte-Laufzeitnachweis der neuen Ejection;
- Atlasgröße, Texeldichte und tatsächliche Draw Calls auf dem Galaxy A15;
- Anzahl und Position zusätzlicher Kapseln bei großen Schiffen erst mit dem Besatzungskonzept.
