# Interstellar Pilot: Analyse-Runlog

## Verbindliches Verfahren

Jeder Analyse-Lauf erhält eine eindeutige ID nach `NNN-kurzer-name`. Vor dem nächsten fachlichen Lauf werden die Ergebnisse des vorherigen Laufs dokumentiert und validiert. Ein Lauf ohne semantische Auswertung wird ausdrücklich als Inventar- oder Reproduktionslauf bezeichnet.

Pro Lauf werden festgehalten:

- Ziel, Umfang und ausdrückliche Nicht-Ziele,
- Eingabe- und Ausgabe-Hashes sowie Werkzeug- und Skriptstand,
- bearbeitete Funktions-IDs und Überladungen,
- neuer Status je Funktion und konkrete semantische Ergebnisse,
- Korrekturen früherer Befunde,
- offene direkte, virtuelle und dynamische Abhängigkeiten,
- Validierung und Coverage-Änderung.

Rohe Assembly-Dumps, APKs, SQLite-Caches und sonstige Binärdateien bleiben außerhalb des Repositories. Der Katalog unter [`analysis/interstellar-pilot/catalog/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/catalog/) ist die führende maschinenlesbare Funktionsliste; dieses Runlog erklärt die fachlichen Läufe.

## Lauf 001 – `001-full-catalog`

**Zeitpunkt:** 2026-12-24T19:21:03Z
**Typ:** vollständiges Metadaten-Inventar, keine semantische Methodenanalyse
**Ergebnis:** abgeschlossen und validiert

### Ziel und Nicht-Ziel

Ziel war ein stabiler Ausgangsbestand für alle folgenden Läufe. Nicht Ziel war, aus Methodennamen bereits Spielverhalten abzuleiten. Entsprechend wurden in diesem Lauf null Funktionen semantisch verifiziert.

### Ergebnis

| Merkmal | Anzahl |
|---|---:|
| Typen | 8.972 |
| Funktionsdeklarationen inklusive Überladungen | 74.073 |
| Deklarationen mit RVA | 70.872 |
| Eigener Spielcode (`game`) | 19.434 |
| Davon mit RVA | 19.227 |
| Einbezogene Drittbibliotheken (`third_party`) | 1.334 |
| Externe Framework-Bibliotheken (`external`) | 53.305 |
| Anfänglich `inventory` | 20.768 |
| Als `excluded` aus dem eigenen Spielcode-Scope ausgenommen | 53.305 |

Die Domänen des eigenen Spielcodes sind:

| Domäne | Funktionen |
|---|---:|
| Engine | 8.793 |
| UI | 5.244 |
| Savegames | 3.539 |
| Sonstiger eigener Code | 1.521 |
| Test-UI | 335 |
| Common | 2 |

`excluded` bedeutet hier ausschließlich, dass Unity-, System- und sonstige Framework-Interna nicht als eigentlicher Spielcode nachanalysiert werden. Ihre Verwendung durch spieleigene Funktionen bleibt Teil der Analyse. Drittbibliotheken bleiben zunächst inventarisiert und werden an konkreten Aufrufstellen bewertet.

### Workstream-Kandidaten

Die heuristischen Tags dienen nur der Auswahl späterer Läufe:

| Workstream | Kandidaten |
|---|---:|
| UI | 5.579 |
| Savegames | 3.968 |
| Fraktionen | 3.133 |
| KI | 3.585 |
| Sektoren | 2.224 |
| Wirtschaft | 2.180 |
| Komponenten | 1.012 |
| Identität | 788 |
| Docking | 537 |
| Seeding | 366 |
| Construction | 175 |
| Fleet Spawning | 153 |
| Faction Spawning | 61 |
| Random Events | 16 |

Diese Zahlen sind **keine Coverage-Aussagen**. Ein Tag aus einem Typ-, Methoden- oder Signaturnamen beweist weder Relevanz noch verstandenes Verhalten.

### Eingaben

| Eingabe | SHA-256 |
|---|---|
| `ip2-metadata.db` | `33ed9bf197724560a6d4011c72846375d28582a9f28e124e431bf3bd19a99c1c` |
| `dump.cs` | `66fb6a0fcbf654a22689660f47688fda8e035310d245f8326057d583fc5f0685` |
| ARM64-`libil2cpp.so` | `e2d06208f45a4791b9aba06b98cf6a98422fb4413d6a4904785563a0ac629641` |
| `script.json` | `cf1d969b90330b4e973cb87da4e65e8709be95b4fcc3e845b72a297b4cfde79b` |

Die analysierte APK bleibt die bereits dokumentierte Version 2.0.61/Build 2061 mit APK-SHA-256 `37fc995e33a160d0d1667fc9d1d7d78854cefd4c5dba0c3a53a4c6b0a9f27dc7`.

### Erzeugte Dateien und Prüfung

- [`functions.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/catalog/functions.tsv): 74.073 eindeutige Funktions-IDs, Überladungen getrennt.
- [`types.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/catalog/types.tsv): 8.972 eindeutige Typ-IDs.
- [`summary.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/catalog/summary.json): Zählungen, Scope-Definitionen, Ein- und Ausgabe-Hashes.
- [`Laufsummary`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/runs/001-full-catalog/summary.json): identische unveränderliche Laufreferenz.
- Neu: `build_function_catalog.py` und `validate_catalog.py`.

Ausgeführt:

```bash
python3 analysis/interstellar-pilot/scripts/build_function_catalog.py \
  --root /tmp/ip2-analysis \
  --out analysis/interstellar-pilot/catalog \
  --run-id 001-full-catalog

python3 analysis/interstellar-pilot/scripts/validate_catalog.py \
  analysis/interstellar-pilot
```

Ergebnis: `status: OK`; IDs, Typreferenzen, RVA-Zählung, Scope-, Domänen-, Status- und Workstream-Summen sowie Ausgabe-Hashes wurden geprüft.

## Lauf 002 – `002-game-call-graph`

**Zeitpunkt:** 2026-12-24
**Typ:** statischer nativer Direct-/Tail-Call-Graph
**Ergebnis:** abgeschlossen und validiert; keine virtuellen Targets aufgelöst

### Ziel und Nicht-Ziel

Alle nativen Instruktionen der `il2cpp`-Section wurden stromartig gelesen. Erfasst wurden nur Aufrufbeziehungen mit einer Funktion aus dem eigenen Spielcode als Quelle. Nicht Ziel war eine semantische Auswertung der aufgerufenen Methoden oder eine Auflösung indirekter virtueller Aufrufe.

### Ergebnis

| Merkmal | Anzahl |
|---|---:|
| Gelesene native Instruktionen | 8.059.430 |
| Eigene Funktionen mit RVA | 19.227 |
| Eigene Funktionen mit mindestens einer erfassten Call-Site | 15.665 |
| Direkte Call-Sites | 159.384 |
| Tail-Call-Sites | 8.818 |
| Aggregierte Direct-/Tail-Kanten | 93.770 |
| Kanten mit verwalteter Zieldeklaration | 38.847 |
| Kanten ohne verwaltete Zieldeklaration | 54.923 |
| Indirekte Call-Sites | 11.449 |
| Indirekte Tail-Call-Sites | 907 |

`call-edges.tsv` aggregiert mehrere Calls zwischen demselben Quell-RVA, Ziel-RVA und Call-Kind. `indirect-sites.tsv` enthält die noch aufzulösenden `blr`-/`br`-Stellen. Fehlende verwaltete Zieldeklarationen können externe native Funktionen, PLT-Ziele oder nicht aus den Metadaten zuordenbare Adressen sein; sie werden nicht automatisch als Fehler oder externe Bibliothek interpretiert.

### Dateien und Prüfung

- [`call-edges.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/call-graph/call-edges.tsv)
- [`indirect-sites.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/call-graph/indirect-sites.tsv)
- [`summary.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/call-graph/summary.json)
- [`Laufsummary`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/runs/002-game-call-graph/summary.json)
- Neu: `build_call_graph.py` und `validate_call_graph.py`.

Ausgeführt:

```bash
python3 analysis/interstellar-pilot/scripts/build_call_graph.py \
  --root /tmp/ip2-analysis \
  --catalog analysis/interstellar-pilot/catalog \
  --out analysis/interstellar-pilot/call-graph \
  --run-id 002-game-call-graph

python3 analysis/interstellar-pilot/scripts/validate_call_graph.py \
  analysis/interstellar-pilot
```

Ergebnis: `status: OK`. Kanten- und Site-Zahlen, Call-Kinds, Quellen-Scopes, Funktions-IDs und Ausgabe-Hashes wurden geprüft. Der Katalogtest aus Lauf 001 blieb ebenfalls `OK`.

## Lauf 003 – `003-docking-core`

**Zeitpunkt:** 2026-12-24T19:36:27Z
**Typ:** semantische statische Docking-Kernanalyse plus Unity-Asset- und Settings-Export
**Ergebnis:** abgeschlossen und validiert; 72 `static_verified`, 5 `partial`, kein `runtime_verified`

### Ziel und Nicht-Ziele

Untersucht wurden Docking an Stationen und Schiffen, Bay-Auswahl und Kapazität, Spieler-HUD, Fraktionspermissions, Flotten-/Dock-Orders, Parenting und Aktivierung, Undock-Positionen samt Kollisionsfinder sowie serialisierte Hangar-Hierarchien. Nicht Ziel waren die vollständigen Docking-UI-Screens, dynamische Android-Tests, eine Implementierung oder die Behauptung, alle heuristischen Docking-Kandidaten seien bereits abgearbeitet.

### Funktionsergebnis

Die ursprünglichen 72 ausgewählten Kern-, Visual- und Bay-Funktionen wurden um fünf direkte Undock-/Bounds-Abhängigkeiten ergänzt. [`functions.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/runs/003-docking-core/functions.tsv) enthält anschließend **77 eindeutige Funktionen** mit Metadatenabgleich gegen den Zentralkatalog:

| Status | Anzahl |
|---|---:|
| `static_verified` | 72 |
| `partial` | 5 |
| **Summe** | **77** |

Die fünf partiellen Funktionen sind `Faction.RequestDock(Unit,Faction)` (`0x20c6be4`), `Fleet.TryToDockControllerAtNavpoint` (`0x1f79ce4`), `Unit.OnUnitActive` (`0x1f41e30`), `Unit.OnUnitInactive` (`0x1f420d8`) und `ActiveUnit.UpdateVisibility` (`0x1f25cbc`). Ihre offenen virtuellen, visuellen oder verzweigten Abhängigkeiten stehen je Funktion in der TSV und im [Docking-Fachbericht](interstellar-pilot-docking.md).

Zentrale neu belegte Regeln:

- Docking verwendet für Stationen und Schiffe denselben `UnitHangar`/`UnitHangarBay`-Kern.
- `GetBestUnoccupiedBay` nimmt die erste freie Bay und prüft nicht deren eigenes `MaxHullType`.
- Die Gruppenkapazitätsprüfung verwendet strikt `count < availableBays.Count` und lehnt damit exaktes Füllen ab; der einzelne Docking-Pfad kann die letzte Bay dennoch verwenden.
- `RefreshUnoccupiedBays` rekonstruiert auch `dockedShips`, nicht nur die freien Bays.
- Angedockte Einheiten sind nach `CalculateShouldBeActive` nicht normal aktiv; ihr logisches GameObject kann trotzdem mit `localPosition=Vector3.zero` an der Bay geparentet sein.
- `GetUndockRotation` verwendet Bay-Rotation oder nachweislich `Quaternion.identity=(0,0,0,1)`.
- Der sichere Undock-Pfad verwendet `GameController.NonOVerlappingUnitsMask`, sechs Richtungen pro Ring und beim Aufruf vier Ringe. Der Wrapper fällt bei keinem freien Kandidaten auf die ursprüngliche Position zurück.
- Die HUD-Texte wurden als `Dock Denied` und `No available bays in hangar` entschlüsselt.

### Korrekturen früherer Notizen

- `RequestDockByAttitude` hat **keinen ausgewerteten direkten Spielerfraktions-Freigabezweig**: Der Rückgabewert von `get_IsPlayerFaction` wird nicht verwendet. Maßgeblich sind Neutrality `-1`, ziviler Requestor, fehlende Attitude oder `attitude >= -0.4f`.
- `level10` PathID `454` ist `Bay_20_Cruiser` mit **BayId `20` und `Cruiser`**. **BayId `170` mit `Frigate`** gehört zu PathID `495`. Der Hangar `457` hat im Export 16 Bays und Maximum `Battleship`.
- `SetParentToDockingBay` setzt nachweislich `Vector3.zero`; `GetUndockRotation` verwendet nachweislich Quaternion `(0,0,0,1)`.
- Die Kollisionsmaske ist `GameController.NonOVerlappingUnitsMask` (`GameController+0x2D4`).
- Die in einer früheren Antwort genannte RVA für `ComponentBay.CancelUpgrade` war falsch. Der Metadatenwert ist **`0x2123A54`**, nicht `0x21234A54`.

### Hangar- und Settings-Exporte

| Ausgabe | Ergebnis |
|---|---:|
| `UnitHangar` | 187 |
| `UnitHangarBay` | 2.817 |
| `ActiveUnitHangarBay` | 7 |
| Bay-Dekodierung | 2.817 `exact` |
| Unaufgelöste Parents/Roots | 0/0 |
| Exportfehler | 0 |
| Docking-Settings | 8 sequenziell exakte Zielfelder |

Die Bay-Anzahlverteilung über die Hangar-Instanzen ist `3×15`, `6×14`, `8×5`, `16×103`, `20×50`; die Summe ergibt 2.817 Bays. Die sieben `ActiveUnitHangarBay`-Marker liegen unter `ActiveUnitShipyard`; ihre Codeverwendung bleibt offen und wird nicht mit dem nachgewiesenen `UnitHangarBay`-Undockpfad gleichgesetzt.

Acht Defaultwerte wurden aus `DefaultGameSettings` (`sharedassets0.assets#5639`) exportiert. Das Gesamtobjekt bleibt partiell, weil der Decoder später bei `RandomTitles` mit `ValueError: Ungültige Stringlänge 1634038343 bei Offset 1800` stoppt. Die bereits gelesenen primitiven Zielfelder sind davon getrennt als `exact_sequential_field` markiert.

### Fehlversuche und Limits

1. Der erste Hangar-Export brach vor der Ausgabe mit `AttributeError: 'list' object has no attribute 'items'` ab. Ursache war `sorted(target_rows.items())` auf einer Liste. Korrigiert wurde zu `target_keys.items()`. Aus dem Fehlversuch wurden keine fachlichen Ergebnisse übernommen.
2. Der erste Lauf zur Erzeugung der Run-`functions.tsv` stoppte bei `M008644`, weil die Arbeitseingabe `public void FindBays()` und der Katalog `public void FindBays() { }` enthielt. Die dabei entstandene unvollständige Datei wurde überschrieben; angewendet wurde kein Katalog-Status aus diesem Fehlversuch. Die zweite Erzeugung verglich die Deklarationen ohne die optionale Klammernotation, schrieb die katalogseitigen Deklarationen; Ergebnis: 77 Zeilen, 72/5-Statusverteilung.
3. Private Laufzeitreferenzen von `UnitHangar`/`UnitHangarBay` sind nicht serialisiert und wurden nicht mit `include_private=True` aus Assets dekodiert. Korrekt ist `include_private=False`; Laufzeitbeziehungen stammen aus dem nativen Code.
4. Der `RandomTitles`-Decoderstopp ist als Limit gespeichert, nicht als erfolgreicher Voll-Export des Settings-Objekts.

### Dateien, Hashes und Anwendung auf den Katalog

Neu sind der [Docking-Fachbericht](interstellar-pilot-docking.md), [`export_hangar_assets.py`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/scripts/export_hangar_assets.py), [`export_docking_settings.py`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/scripts/export_docking_settings.py), [`validate_docking.py`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/scripts/validate_docking.py), [`apply_run_functions.py`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/scripts/apply_run_functions.py) sowie die Docking- und Run-Ausgaben.

Wichtige SHA-256-Werte:

| Datei | SHA-256 |
|---|---|
| Run-`functions.tsv` | `3d0409636d81414eba23e0c045e7e5f95fd74bd1990ac65329ee001bfd435ea9` |
| Katalog-`functions.tsv` nach Lauf 003 | `ac4ca68bac5677d4a5a88eb142aac4a6fa2f6f758f76b59bc4eac3bc44216327` |
| `hangars.tsv` | `a14d6e64df3cf5424b40ddc49b40d8546f3b3dab7068d17a5e33dae9715b728b` |
| `hangar-bays.tsv` | `83a57ef57f56e118ea20b6b592383aa197c2dd02a3a531538d3fd2d3af9e9cd5` |
| `active-undock-points.tsv` | `38a6a09905dfccc0800ac7ca87084ae98b6e8d56ff11e415c303e187c18e0481` |
| `settings.tsv` | `98619e93594a39da0cae560a1c0d8e06c3dcb555cc0423ee8a176a85b0df8a9f` |

Eingabe-Hashes:

| Eingabe | SHA-256 |
|---|---|
| ARM64-`libil2cpp.so` | `e2d06208f45a4791b9aba06b98cf6a98422fb4413d6a4904785563a0ac629641` |
| `data.unity3d` | `fc00f7f135d75ab6d0a7f6a2d421588079611ee5f4c7b36fc66b434dd5c65e2a` |
| `asset-cache.sqlite` | `8cb831af4b13022436818e8802d25cac3cb0d3ae24bc4cc2130a09675dc4040c` |
| `ip2-metadata.db` | `33ed9bf197724560a6d4011c72846375d28582a9f28e124e431bf3bd19a99c1c` |

Ausgeführt wurden die beiden Exporter, anschließend:

```bash
python3 analysis/interstellar-pilot/scripts/apply_run_functions.py \
  analysis/interstellar-pilot \
  --run-id 003-docking-core \
  --run-type docking_core

python3 analysis/interstellar-pilot/scripts/validate_catalog.py \
  analysis/interstellar-pilot
python3 analysis/interstellar-pilot/scripts/validate_call_graph.py \
  analysis/interstellar-pilot
python3 analysis/interstellar-pilot/scripts/validate_outputs.py \
  analysis/interstellar-pilot
python3 analysis/interstellar-pilot/scripts/validate_docking.py \
  analysis/interstellar-pilot --root /tmp/ip2-analysis
```

Alle vier Validatoren meldeten `status: OK`. Der Docking-Validator prüfte zusätzlich die tatsächlichen Eingabe-Hashes (`inputs_checked: true`), die 77 Run-Funktionen, Asset-Beziehungen, Bay-Verteilung, die korrigierten PathIDs und alle acht Settings.

### Delivery- und Wiederholungsprüfung nach Sandbox-Neustart

**Zeitpunkt:** 2026-12-25T06:52:25Z

Nach dem Sandbox-Neustart waren die Repository-Dateien vollständig vorhanden, die externen Arbeits-Eingaben unter `/tmp/ip2-analysis` und `/tmp/ip2-docking` jedoch nicht mehr. Alle vier Validatoren wurden mit den wiederhergestellten Repository-Ausgaben erneut ausgeführt und meldeten wieder `status: OK`; der Docking-Validator meldete diesmal korrekt `inputs_checked: false`, weil die externen Originaldateien fehlten. Die frühere Prüfung mit `inputs_checked: true` bleibt oben dokumentiert. Für weitere native oder Asset-Analysen werden die Eingaben erneut benötigt.

`SHA256SUMS` wurde auf 56 Textdateien erweitert. Der erste `sha256sum -c`-Aufruf erfolgte irrtümlich vom Repository-Root und konnte die relativen Pfade nicht auflösen. Der korrekte Aufruf aus `analysis/interstellar-pilot` heraus prüfte anschließend alle **56 Einträge erfolgreich**:

```bash
cd analysis/interstellar-pilot
sha256sum -c SHA256SUMS
```

## Lauf 004 – `004-navpoint-concept-review`

**Zeitpunkt:** 2026-12-26T07:02:07Z
**Typ:** read-only Dokumenten- und Konzeptabgleich, keine neue Originalcode-Analyse
**Ergebnis:** abgeschlossen und validiert; keine Funktionsstatus- oder Coverage-Änderung, kein `runtime_verified`

### Ziel und Nicht-Ziele von Lauf 004

Verglichen wurden die 30 Navpoint-Schiffsvorschläge in zwölf Klassen aus `docs/ship-concepts.md` mit den vorhandenen lokalen Interstellar-Pilot-Dokumenten. Ziel war eine nachvollziehbare Trennung zwischen statisch dokumentierten Originalmechaniken, nur partiell ableitbaren Analogien und eigenen Navpoint-Konzepten.

Nicht Ziel waren eine neue Dekompilierung, eine Änderung des Funktionskatalogs, eine Navpoint-Implementierung, dynamische Tests oder eine Hochstufung vorhandener Originalaussagen zu `runtime_verified` oder zu implementierten Navpoint-Features.

### Eingaben und Werkzeugstand

| Eingabe | Eindeutiger Stand / SHA-256 |
| --- | --- |
| Konzeptbasis `3e5b665a2a199a596576d615a2ad39d36ba405fd:docs/ship-concepts.md` vor dem Vergleichsabschnitt | `72a223d5e80225cd6b157f78237cd9374f629d4f08dfbf82744a4d06b847b40a` |
| Sortiertes SHA-256-Manifest aus `docs/analysis/README.md` und den acht fachlichen Markdown-Dateien unter `docs/analysis/interstellar-pilot/` ohne das Runlog; anschließend SHA-256 über die Manifestzeilen | `3a873ecfc026bc6bea9dd6c5139b956eef8808fe71b6b787002d4acdef2d44e0` |
| Bereits dokumentierte Original-APK 2.0.61/2061, nur als Referenz, nicht erneut verarbeitet | `37fc995e33a160d0d1667fc9d1d7d78854cefd4c5dba0c3a53a4c6b0a9f27dc7` |

Gelesen wurden das Konzeptdokument, `docs/analysis/README.md` und alle neun Dateien unter `docs/analysis/interstellar-pilot/`; das Runlog diente zusätzlich als Formatreferenz. Verwendet wurden die drei read-only Subagenten `ip-compare-combat`, `ip-compare-economy` und `ip-compare-special` sowie manuelle `read_file`- und `grep`-Stichproben. Ein direkt ausgeführter Python-Validator prüfte Dokumentstruktur und Links. Es wurden keine Skripte, Kataloge oder Binärdateien erzeugt oder verändert.

### Funktionsumfang und Statustrennung

Es wurden **keine neuen Funktions-IDs oder Überladungen semantisch bearbeitet**. Die folgende Trennung bezieht sich auf diesen Dokumentenabgleich und verändert keine Katalogeinträge:

| Kategorie | Ergebnis in diesem Lauf |
| --- | --- |
| `inventory` | Konzeptdokument und lokale Dokumentationsbasis gelesen und als Vergleichseingaben inventarisiert; keine neue Funktionsinventarisierung. |
| `partial` | Zahlreiche Schiffsideen besitzen nur Baustein- oder Analogie-Übereinstimmungen. Diese sind im Konzeptdokument als **P** gekennzeichnet; daraus entstehen keine neuen `partial`-Funktionsstatus. |
| `static_verified` | Keine neue Funktion auf diesen Status gesetzt. Zentrale bereits vorhandene Textaussagen zu Reichweite/Arc, Hull-Flags, Mining, Stationsarten, Cloak und Schiffshangars wurden stichprobenartig gegen die lokalen Dateien geprüft. |
| `runtime_verified` | **0 neu und insgesamt unverändert 0.** Es fanden keine dynamischen Original- oder Navpoint-Tests statt. |
| `excluded` | APK, Assembly, Unity-Assets und Gerätetests waren für diesen reinen Dokumentenvergleich ausgeschlossen. Der Katalog-`excluded`-Stand bleibt unverändert. |
| `blocked` | Kein neuer technischer Blocker. **NF** bedeutet ausschließlich „im lokalen Dokumentenkorpus nicht gefunden“ und wird nicht als `blocked` oder als nachgewiesene Nicht-Existenz im Original gewertet. |

### Zentrale Ergebnisse

- Die stärksten statischen Anknüpfungspunkte sind Asteroiden-Mining, CargoTrader und Courier, Turrets/Firing Arcs, Missiles und Point Defence, Cloak/Detection Radius, schiffsseitige Hangars sowie Flotten-/Eskortenlogik.
- Die 30 konkreten Navpoint-Namen und ihre F/T/M/U-Layouts sind in den Originaldokumenten nicht belegt. Funktionsanalogien werden deshalb nicht als Bestätigung eigener Original-Schiffsklassen interpretiert.
- **Gassammler**, treibstoffspezifische **Tankschiffe**, universelle **U-Hardpoints**, **Glaskannen** als Archetyp und eine vollständige **Minenabwehr** bleiben eigene Navpoint-Konzepte beziehungsweise nur partielle Ableitungen.
- Der dokumentierte originale Reichweitenpfad verwendet X/Z ohne Y und strikte Grenzen. Navpoint verwendet dagegen verbindlich vollen 3D-Abstand einschließlich Y und inklusive Grenzen.
- Die originale Doku beschreibt zufällige Schadensmodelle und Schilde; das aktuelle Navpoint-M2 verwendet deterministischen Schaden pro Salve und besitzt noch keine Projektile oder Schildsegmente.
- Die originale Geschwindigkeitsformel verwendet Masse, aber eine allgemeine Cargo-Ladung→`Unit.Mass`-Kopplung wurde im Korpus nicht gefunden. Navpoints ausdrückliche `total_mass`- und `mass_factor`-Regel ist eine eigene M2-Festlegung.

### Ausgabe, Hashes und Validierung

Der Vergleich ist im Abschnitt **„Abgleich mit der Interstellar-Pilot-Dokumentation“** in [`docs/ship-concepts.md`](../../ship-concepts.md) gespeichert.

| Ausgabe | SHA-256 |
| --- | --- |
| `docs/ship-concepts.md` inklusive Konzepten und Vergleich | `bdf00e63fe348d5022bd388066c70d4bbebb6a56caa1d0613aba5a7f1fb00806` |

Validiert wurden zwölf Klassen, 30 fortlaufend nummerierte und eindeutige Schiffe, jeweils 30 Rollen-/Funktions-/Hardpoint-Felder, lokale Linkziele, das Fehlen nachgestellter Leerzeichen und `git diff --check`. Zentrale Fundstellen wurden zusätzlich manuell in den Komponenten-, Docking-, APK- und Wirtschaftsdokumenten gelesen. Katalogvalidatoren wurden nicht ausgeführt, weil weder Katalog noch maschinelle Nachweise geändert wurden.

**Coverage-Änderung:** keine. Der Stand bleibt `20.691 inventory`, `5 partial`, `72 static_verified`, `0 runtime_verified` und `53.305 excluded`. Frühere Befunde wurden nicht korrigiert oder umgewertet; offene virtuelle, dynamische und Ende-zu-Ende-Abhängigkeiten bleiben in der bestehenden Restliste.
