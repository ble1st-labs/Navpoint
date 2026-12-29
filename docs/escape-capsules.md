# Rettungskapseln und Cockpit-Trennmodule

- **Status:** Verbindliche Designregel, gebauter Graybox-Pilot (`graybox`) und implementierte, headless getestete **Prototyp-Ejection** in Simulation und App. Bergung, vollständige Zustandsmaschine, Save/Load und Runtime-/Gerätenachweis bleiben offen.
- **Erster Asset-Pilot:** Gruppe `scout_capsule` mit `ship.m2.scout` und integrierter Cockpit-Kapsel sowie `utility.escape_capsule.scout` als eigenständigem Review-/Schnittstellenasset, jedoch nicht als zweite Kapsel am Scout.
- **Zugehörige Regeln:** `design.md` Abschnitte 4.1, 4.7 und 7 sowie `docs/ship-design-proposals.md`.
- **Beweisgrenze:** Die Graybox-GLB-Assets und ihre Review-Zustände sind nicht in die App integriert. Die Ejection verwendet die vorhandene prozedurale Darstellung; ein modellierter Anker verändert keine vorhandene `HardpointDefinition`.

## 1. Verbindliche Zuordnung nach Schiffsgröße

| Schiffsgruppe | Max. Crew | Rettungskonzept & Kapselanzahl (immer >= Max. Crew) |
|---|---:|---|
| **Klein (`1.0×`, `22–34 u`): Jäger (`04–06`), Kurier (`09`), Scout, Standard** | `1–2` | **1×** individuelle Cockpit-Kapsel (`2` Plätze, `utility.escape_capsule.<schiff>`). |
| **Korvetten / Kanonenboote (`1.6×`, `51–68 u`): `13`, `18–22`** | `8` | Feste mehrstufige Kommandobrücke (kein Escape Pod) + **1×** `utility.escape_capsule.medium` (`8` Plätze, konisch-oktogonaler Druckkapsel-Stil). |
| **Mittel (`2.2×`, `97–130 u`): `08`, `10`, `11 Schürfer`, `12`, `14`, `29`, `30`** | `16` | Feste mehrstufige Kommandobrücke + **2×** `utility.escape_capsule.medium` (`16` Plätze). |
| **Mittel – Werft-/Bauschiffe (`2.2×`, `114–131 u`): `01`, `02`, `03`** | `24` | Feste Kommandobrücke + **3×** (`01`, `03` dorsal, `24` Plätze) bzw. **4×** (`02 Reparaturwerft` seitlich `±X`, `32` Plätze inkl. 1 Reservekapsel) `utility.escape_capsule.medium`. |
| **Groß (`2.6×–2.7×`, `151–184 u`): Fregatten (`15–17`), Karawane, Hauler, Tanker (`23–24`)** | `24–32` | Feste Kommandobrücke + **2×** `utility.escape_capsule.large` (`32` Plätze; bei Hauler, `07`, `15`, `17`, `23` als seitliche `±X`-Ausstoßbuchten, bei `16`, `24` dorsal). |
| **Capital – Zerstörer (`3.0×`, `224–228 u`): `27`, `28`** | `64` | Feste Gefechtsbrücke + **4×** `utility.escape_capsule.large` seitlich `±X` (`2 BB / 2 StB`, `64` Plätze, dunkle Militärvariante). |
| **Capital – Träger (`3.0×`, `245–264 u`): `25`, `26`** | `80` | Feste Trägerinsel / Zitadelle + **6×** `utility.escape_capsule.large` seitlich `±X` (`3 BB / 3 StB`, `96` Plätze = 1 Reservekapsel, dunkle Militärvariante; Flugdeck bei `25 Kronenträger` 100 % frei). |

**Militär-Farbvariante:** Alle Kampfschiffe (`ship.m2.standard` als gepanzerte Druckluke ohne Doppel-Cockpit-Visier, `13`, `15–22`, `25–30`) verwenden auf denselben Schnittstellen und Geometrien eine dunkle Militär-Ausführung (`dark_steel` / `steel` mit `hazard`-Markierung), während zivile und Industrieschiffe bei `pearl` bleiben. Seitliche `±X`-Kapselbuchten besitzen eigene `Q_PORT`/`Q_STBD`-Anker-Quaternions und seitliche Trennkorridore (`[-1, 0, 0]` / `[1, 0, 0]`), die pro Bucht gegen die Rumpf-BVH geprüft werden.

## 2. Gemeinsame Schnittstelle, individuelle Form

Alle Kapseln verwenden dieselbe funktionale Trennschnittstelle:

- Führung und Verriegelung,
- Energie- und Datentrennstelle,
- Notsender und eindeutige Kapselkennzeichnung,
- dokumentierter lokaler Anker mit Position, Richtung und Quaternion.

Die äußere Form bleibt schiffs- und familienspezifisch: **gemeinsame Schnittstelle, individuelle Silhouette** (kein gemeinsames Schiffskit). Bei kleinen Schiffen zählt das Cockpitmodul zur Signatur des Schiffes.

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

**Stand v3:** Die Simulation lässt bei Zerstörung auch das Spielerschiff in die Kapsel wechseln; die Kapsel driftet `600` Schritte (`10 s`) nach `+Y`, bremst in den letzten `180` Schritten per Gegenschub ab und hält dann ihre Position. Die App lädt für Scout (Cockpit), Schürfer (`2× medium`) und Holk (`2× large` neben der Brücke) die Kapsel-GLBs, lässt den Rumpf als reines Darstellungs-Wrack zurück und zeigt Schubdüsen-Partikel. Der Modellviewer hat für jedes Schiff einen Auswurfknopf; nicht neu gebaute Schiffe nutzen Platzhalter-Positionen. Der Kapselzustand wird nicht gespeichert. Die folgenden Absätze beschreiben den früheren NPC-Prototyp.

**Cockpit-Kapseln der kleinen Schiffe:** Kompass, Depesche, Sperber, Hornisse, Maulwurf, Schwalbe, Storch und Habicht haben keine Kapselmulde mehr; ihre Cockpitsektion ist selbst die Kapsel (`utility.escape_capsule.<modul>` unter `assets/runtime/escape_capsules/`, Daten aus `LAYOUT["cockpit"]`, siehe [Schiffsmodelle](ship-models.md)). Sie fasst alle an Bord (Hornisse bis `8`, Schwalbe `1 + 6`, Storch `2 + 4`, Habicht `2 + 2` mit vorderer Kabine), startet nach `+Y` und hinterlässt ein dunkles Schott. Der Biber trägt eine mittlere Kapsel bündig unter einer Luke im Mitteldeck. Die Tabelle in Abschnitt 1 nennt für die übrigen Schiffe noch den Entwurfsstand; die gebauten Kapselzahlen stehen in den Schiffsmodulen.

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

### Schürfer (`mining_capsule`, `2.2×`, `110 u`) und standardisierte Flotten-Rettungskapseln (`escape_capsules`)

- **Schürfer (`ship.concept.11.schuerfer`):** Auf Mittelklasse-Maßstab `2.2×` (`109.5 × 37.0 × 17.0 u`) skaliert; feste mehrstufige Kommandobrücke (kein Brücken-Escape-Pod) und **2× `utility.escape_capsule.medium`** (`16` Plätze für `16` Max-Crew) bündig in separaten Rumpfbuchten (`SEPARATED__Bulkhead` + `SEPARATED__Bulkhead_1`). Die vier Hardpoints stammen exakt aus dem angepassten `MINER_HARDPOINTS`.
- **Standardisierte Star-Wars-Stil-Kapseln (`escape_capsules`):**
  - `utility.escape_capsule.medium` (`EscapeCapsuleMedium.Interface.V1`, `8` Plätze, `~6.3 × 4.1 × 1.8 u`): konisch-oktogonale Druckkapsel mit Hitzeschutz-Nase, bündigen Spantenringen, oktogonalem Oberdeck-Einstiegsluk, kleinem Sichtschlitz, RCS-Blöcken, Hazard-Trennkragen, Notbake und Heck-Schubring. Geteilt von allen 16 mittelgroßen Schiffen (`1×` bis `3×` pro Schiff).
  - `utility.escape_capsule.large` (`EscapeCapsuleLarge.Interface.V1`, `16` Plätze, `~9.8 × 6.2 × 2.7 u`): schweres 16-Mann-Rettungsboot im selben Stil. Geteilt von allen 11 Groß- und Capital-Schiffen (`2×` bis `6×` pro Schiff).
- **Gesamter Graybox-Bestand (`assets/manifest.json`, 19 Gruppen):** 33 individuelle Schiffs-Grayboxes (kein Kit, landefähige Unterseiten, Turrets nur auf `+Y` mit echten Boolean-Vertiefungen) + 8 eigenständige Rettungskapsel-Assets (`scout`, `standard`, `sturmpfeil`, `pfeil`, `spaehpfeil`, `kurier`, `medium`, `large`). Alle 15 aktualisierten Gruppen bestehen Build, Persistent-Reopen (`inspect_sources.py`) und automatische `validate.py`-Prüfung (**23.423 bestandene Checks, 0 Geometrie-/Manifest-/Kollisions-/Recess-Fehler**; `visual-review.json` und `reproducibility.json` bleiben als offene Review-/Repro-Gates ausgewiesen). Keine Runtime- oder Gerätefreigabe abgeleitet.

## 8. Offene Entscheidungen

- Zuordnung separater Kapseln bei Mittelschiffen;
- produktive Freigabe der Runtime-Trennrichtung und kontinuierlicher freier Trennkorridor im vollen 3D-Raum;
- vollständige Zustandsmaschine, Bergung, Besatzungs- und Fehlerregeln sowie Save/Load des Kapselzustands;
- Android-/Geräte-Laufzeitnachweis der neuen Ejection;
- Atlasgröße, Texeldichte und tatsächliche Draw Calls auf dem Galaxy A15;
- Anzahl und Position zusätzlicher Kapseln bei großen Schiffen erst mit dem Besatzungskonzept.
