# Kombinierte Turret-Coverage

Stand: 01.01.2027, Branch `devel`, Arbeitsbasis `cd514c5`. Dieser Bericht dokumentiert den Stand vor der ausdrücklich freigegebenen Delivery; verbindliche Delivery- und Shutdown-Anweisungen stehen in [status-turret.md](../status-turret.md) §24.

**Aktueller Stand (01.01.2027):** Die Prüfschritte und die Mount-Neuverteilung sind beauftragt. Verbindlich bleiben L/XL/XXL einschließlich Polier, Türme oben/seitlich/unten, Vollkugel, minimale Arc-Anpassungen und eine eigene PD-Matrix für Polier. Die finale Galeone-Vermessung ist abgeschlossen, aber für alle Kandidaten **NO-GO** ([Messbericht](turret-galeone-measurement.md)). Der erste `p`-Origin-Umsetzungsversuch wurde nach sieben Bestands-Failures unterbrochen und geparkt; der verifizierte Vor-Origin-Stand ist wiederhergestellt; die fokussierte Baseline mit 43/21/3/7 Tests, der vollständige Workspace-Test, Workspace-Build und Clippy mit `-D warnings` sind bestanden. Das ist keine fachliche Abnahme. Der Nutzer hat nach der erneuten Vorlage ausdrücklich **„MUZZLE-Vertrag spezifizieren“** gewählt. Der read-only Subagent `turret-muzzle-spec` hat einen Entwurf zu autoritativen Muzzle-Daten, der Regel für 1–12 Knoten, Frame-/Pitch-Parität und Machbarkeitstests geliefert ([Spezifikationsentwurf](turret-muzzle-contract-spec.md)); die unabhängige Review ist abgeschlossen: **NO-GO für den vollen V1-Entwurf**, GO nur für eine überarbeitete reduzierte V0-Spezifikation und später einen synthetischen `N=P=1`-Piloten ([Review](turret-muzzle-contract-review.md)). Der unabhängige Origin-Audit hatte mit sechs Kontrollläufen isoliert, dass schon nur `o → p` die sieben Bestands-Failures erzeugt ([Review](turret-origin-review.md)). Die Review ist keine produktive Umsetzungsfreigabe und beauftragt keine V0-Umsetzung: Mount-, Arc-, Modell-, Asset- und Save-Migrationsänderungen bleiben gesondert freizugeben. Commit/Push des gesamten dokumentierten Turret-Stands auf `devel` ist dagegen ausdrücklich freigegeben (§24). Maßgeblich ist [status-turret.md](../status-turret.md) §§16–24; die späteren Planungs- und Freigabevermerke in diesem Dokument beschreiben den früheren Entscheidungsstand und sind insoweit historisch.

Die ausführliche Klassentabelle und die Herleitung stehen in [Funktionsprüfung je Schiff](ship-verification.md#kombinierte-turret-coverage-union-aller-drehbaren-fassungen). Der Projektstand und die offenen Punkte stehen in [STATUS.md](../STATUS.md).

## Ergebnis

Die neue Messung bildet für jede der 26 Schiffsklassen die **Union aller drehbaren Fassungen**. Feste Waffen werden nicht mitgezählt. Pro Klasse werden 2.522 statische Richtungen auf groben Eigenschiff-AABBs geprüft; zusätzlich wird die Union auf 72 Azimuten bei 0° Elevation ausgewertet.

| Schiff | Größe | Drehbare Fassungen | Vollkugel-Raster abgedeckt | `OutsideAllArcs` | `SelfOccluded` | 0°-Union |
|---|---|---:|---:|---:|---:|---:|
| Horizont | L | 5 | 42,55 % (1073/2522) | 1442 | 7 | 72/72 |
| Holk | L | 4 | 93,30 % (2353/2522) | 118 | 51 | 70/72; 2 selbstverdeckt |
| Galeone | L | 4 | 41,63 % (1050/2522) | 1442 | 30 | 72/72 |
| Seeadler | XL | 8 | 38,94 % (982/2522) | 1442 | 98 | 72/72 |
| Horst | XXL | 8 | 40,60 % (1024/2522) | 1442 | 56 | 72/72 |
| Zisterne | L | 4 | 41,91 % (1057/2522) | 1442 | 23 | 72/72 |
| Albatros | L | 4 | 41,44 % (1045/2522) | 1442 | 35 | 72/72 |
| Polier | XL | 2 | 37,03 % (934/2522) | 1442 | 146 | 68/72; 4 selbstverdeckt |

Weitere horizontale Ausnahmen sind **Lotse mit 65/72** (7 selbstverdeckt) und **Sperber mit 0/72**, weil der Sperber keine drehbare Fassung besitzt. Die vollständigen Werte aller 26 Klassen stehen in [ship-verification.md](ship-verification.md#kombinierte-turret-coverage-union-aller-drehbaren-fassungen).

**Antwort auf die 360°-Frage:** Alle rotierenden Türme haben einen vollen Gierwinkel. Daraus folgt aber keine lückenlose kombinierte Abdeckung aller Richtungen. Die Vollkugelmessung weist Arc- und Eigenschiff-Verdeckungslücken aus; auch horizontal bleiben beim Holk und Polier diskrete Verdeckungslücken. Eine kontinuierliche 360°-Abdeckung ist durch das Raster nicht bewiesen.

Turmpositionen, Feuerbögen und Produktiv-Feuerregeln wurden für die Messung **nicht verändert**.

## Metrik und Beweisgrenzen

- Schiffslokale Koordinaten: `-Z` vorn, `+Y` oben, `+X` rechts.
- Raster: 72 Azimute (`0°`, `5°`, …, `355°`) auf den Elevationen `-85°` bis `+85°` in 5°-Schritten; Nadir und Zenit werden je einmal gezählt. Das ergibt `35 × 72 + 2 = 2.522` gleich gewichtete Stichproben.
- Für jede Richtung werden die Mount-Rahmen einschließlich `local_direction` und `local_up` sowie die jeweiligen Gier- und Pitch-Grenzen geprüft.
- Eigenschiff-Verdeckung verwendet die statischen `self_occlusion_boxes` mit denselben 0,35 u Startfreigabe und 0,25 u Inflation wie der Weapon-Solver.
- `Covered` bedeutet: mindestens eine drehbare Fassung liegt im Arc und sieht frei. `OutsideAllArcs` bedeutet: keine drehbare Fassung enthält die Richtung. `SelfOccluded` bedeutet: mindestens eine Fassung enthält sie, aber alle darin liegenden Fassungen sind verdeckt.
- Range, installierte Waffen, Munition, Energie, Drehdynamik, Zielverfolgung sowie andere Schiffe und Stationen sind ausgeschlossen.
- Die Prozentwerte sind Anteile des diskreten Rasters, **keine raumwinkelgewichteten Flächenanteile**. Das 5°-Raster kann schmale Lücken zwischen Stützstellen übersehen; grobe AABBs sind kein Mesh-Test. Die Messung ist kein Laufzeittest und keine Aussage über Treffwahrscheinlichkeit.

Reproduktion einschließlich horizontaler Union und Elevationslücken:

```bash
cargo test -p navpoint-simulation --locked --test ship_verification combined_turret_coverage_measures_every_ship_deterministically -- --nocapture
```

## Nachweise der ursprünglichen statischen Messung (historischer Stand)

Die folgenden Erfolgsaussagen beziehen sich auf die frühere statische 2.522-Sample-Messung, nicht auf den aktuellen, weiterhin reviewblockierten Intervall-/Origin-/Runtime-Stand.

- Unabhängige Read-only-Review ohne mathematischen Blocker; die 26 ursprünglichen Tabellenzeilen wurden unabhängig nachgerechnet.
- Golden-Tests für alle 26 Klassen, Prozentwerte und horizontale Union; zusätzliche Tests für Raster, Pole, Kardinalrichtungen, Mount-Achsen, Pitch-Grenzen und Union.
- Maschineller Abgleich: 26 `COVERAGE`- und 26 `HORIZONTAL`-Zeilen stimmen mit der Klassentabelle überein.
- Erfolgreich auf dem finalen Code-Stand:

```text
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked       # Exit 0
cargo clippy --workspace --all-targets --locked -- -D warnings
git diff --check
```

Der fokussierte Coverage-Test besteht mit 7/7 Tests.

## Planung und Empfehlung (Read-only-Subagent)

Der Subagent `coverage-planner` hat den aktuellen Arbeitsbaum gelesen. Er hat keine Dateien verändert und keine Builds oder Tests ausgeführt. Die folgende Planung ist eine Entscheidungsgrundlage, keine Umsetzung.

### Klare Empfehlung

**Zuerst die Anforderungsmatrix klären und die Runtime-Parität an den bereits bekannten Lücken prüfen; danach die kontinuierliche horizontale 0°-Union intervallweise bestimmen.** Mesh-Tests sowie Arc-, Positions- oder Feuerregeländerungen sind nicht der erste Schritt. Eine Produktivänderung erfordert eine separate ausdrückliche Freigabe.

Begründung:

- Die diskrete statische Union ist bereits gemessen und als Golden-Regression sinnvoll. Ein lediglich feineres Prozentraster würde die offene Frage nicht lösen.
- Im statischen Modell ist lückenlose Vollkugelabdeckung durch `OutsideAllArcs`-Samples bereits widerlegt. Das ist kein Laufzeitbeweis.
- Bei den 22 Klassen mit 72/72 horizontalen Samples können schmale Okklusionsintervalle zwischen den 5°-Stützstellen liegen. Diese Klassen brauchen eine Intervallprüfung, keine vorschnelle Positionskorrektur.
- Die niedrigen Vollkugelwerte vieler Dorsalklassen entstehen wesentlich durch das begrenzte Pitch-Band. Sie sind kein alleiniges Ranking für falsch positionierte Einzeltürme.
- Endlich viele Laufzeitschüsse beweisen ebenfalls keine kontinuierliche Abdeckung; sie prüfen aber das tatsächliche Verhalten von `FireBlockReason`, Reichweite, Drehung und Nachbarübernahme.

### Zu prüfendes Paritätsrisiko

Statische Messung und Laufzeitsolver verwenden nicht automatisch denselben Strahl:

- Die statische Messung prüft eine schiffslokale Richtung ohne Zielentfernung und verwendet `occlusion_origin_local`.
- `muzzle_world_position` verwendet `local_position`; bei rotierenden Mounts verschiebt `occlusion_origin_local` den Okklusionsursprung zusätzlich um `local_up * 1.5`.
- Der Laufzeitsolver berechnet Zielrichtung und Distanz vom Muzzle, prüft Selbstverdeckung aber vom erhöhten Okklusionsursprung. Die Zielwahl erfolgt je Mount unabhängig.

Das ist ein **zu prüfendes Paritätsrisiko, kein nachgewiesener Defekt**. Vor geometriebasierten Produktivänderungen müssen statische und Laufzeitfälle als Match, Definitionsdifferenz oder Defekt klassifiziert werden. Auch Energie, Feuerbereitschaft und automatische Nachbarübernahme sind von der statischen Union nicht abgeleitet.

### Optionen und Prioritäten

| Option | Bewertung | Grenze / Freigabe |
|---|---|---|
| **A. Headless-Laufzeittests** | **Erster empfohlener Schritt.** Direkter Solver und `navpoint_simulation::step` an bekannten Lücken, mit definierter Waffe, Reichweite, Ladung und Zielposition. | Neuer Testcode braucht Freigabe; ein entdeckter Produktivfehler braucht eine separate Fix-Freigabe. |
| **B. Kontinuierliche 0°-Messung** | **Zweiter empfohlener Schritt.** Deterministische Intervallpartition über `[0°, 360°)` statt nur 72 Stützstellen. | Simulationscode, Tests und Doku brauchen Freigabe; Definitionen und Feuerregeln bleiben unverändert. |
| **C. Mesh-/Asset-Pilot** | Nur bei konkretem AABB-/Asset-Verdacht. Prüft, ob grobe Boxen reale Freiräume versperren oder Meshwege übersehen. | Kein Nachweis des Laufzeit-Feuerverhaltens; gesonderte Freigabe für Skripte/Assets und eventuell neue Abhängigkeiten. |
| **D. Arc-/Positionsänderungen** | Nur nach bestätigter Verletzung einer ausdrücklich festgelegten Anforderung, zunächst an einer Klasse/einem Piloten. | Balance-, Selbstbeschuss-, Landeunterseiten-, Asset- und Save-/Indexrisiken; jede Änderung braucht separate Freigabe. |
| **E. Blindspots akzeptieren** | Sinnvoll, wenn Schilde, feste Waffen oder das Rollenkonzept Lücken bewusst abdecken. | Ausdrückliche Nutzerentscheidung und sichtbare Dokumentation erforderlich. |

Von einer Schwächung von `SELF_OCCLUSION_MIN_T`, `SELF_OCCLUSION_INFLATION` oder der No-Fire-Prüfung nur zur Verbesserung der Prozentwerte ist abzuraten.

**Prüfprioritäten:** Zuerst die Anforderungsmatrix und die Ausnahme Sperber (keine drehbare Fassung) klären. Danach **Lotse** (ein Mount, 65/72), **Holk** (Seitenmounts, 70/72) und **Polier** (68/72, reine Punktverteidigung) prüfen. Polier wird mit definierten Raketenanflügen und Interceptions bewertet, nicht mit Schiffsziel-Coverage. Anschließend **Seeadler/Horst** und die übrigen 72/72-Klassen intervallweise prüfen. Die gemeinsamen Dorsal-Pitch-Lücken sind zuerst eine Arc-/Designfrage.

### Schrittplan und Abnahmekriterien

| Schritt | Inhalt und Abnahme | Freigabe |
|---|---|---|
| **0. Anforderungsmatrix** | Festlegen: horizontale oder Vollkugelanforderung, Klassen/Rollen, Spieler/NPC, Mount-Fähigkeit versus Standard-Loadout, Zielentfernungen, Sperber-/Polier-Ausnahmen und akzeptable Selbstverdeckung. Jede Klasse erhält einen eindeutigen Prüfmaßstab. | **Nutzerentscheidung erforderlich; keine Implementierungsfreigabe.** |
| **1. Runtime-Parität** | Direkter Solver und `step` mit 60 Hz an Lückenmitten sowie Arc-/AABB-Grenzen ±ε. Protokolliert werden Heading/Roll, Waffe, Range, Loadout, Aim und Ladung. Erwartete `OutsideArc`/`SelfOccluded`-Fälle feuern nicht und beschädigen nie das Eigenschiff; freie Nachbarfälle feuern nachweisbar. Jede Abweichung wird als Match, Definitionsdifferenz oder Defekt klassifiziert. | **Freigabe für neuen Testcode erforderlich; bislang nicht erteilt.** Ein Produktivfix braucht eine separate Freigabe. |
| **2. Kontinuierliche 0°-Messung** | Deterministische Intervallpartition je Mount und Klasse mit `Covered`, `OutsideAllArcs`, `SelfOccluded` und gegebenenfalls `Unresolved`. Arc-Grenzen, Naht bei ±π, AABB-Übergänge und beide Mount-Achsarten einbeziehen. Synthetische Lücken unter 5° müssen gefunden werden; ungeklärte Intervalle dürfen nicht als „kontinuierlich abgedeckt“ ausgegeben werden. Bestehende 2.522er-Goldens bleiben unverändert. | **Freigabe für Simulationscode, Tests und Doku erforderlich; bislang nicht erteilt.** Keine Definitions- oder Feuerregeländerung. |
| **3. Befund bewerten / optional Mesh-Pilot** | Jede Lücke als akzeptierter Blindspot, AABB-Artefakt, Laufzeitdefekt oder Anforderungslücke einstufen. Mesh-Pilot nur bei konkretem AABB-/Asset-Verdacht. Aus Mesh- oder Interstellar-Pilot-Analysen wird kein `runtime_verified` abgeleitet. | **Freigabe jeweils für Doku beziehungsweise Mesh-/Asset-Arbeit erforderlich; bislang nicht erteilt.** Blindspot-Akzeptanz ist eine Nutzerentscheidung. |
| **4. Eventuelle Produktivänderung** | Nur für bestätigte Anforderungsverletzungen, eine Klasse/ein Pilot gleichzeitig. Vorher-nachher-Vergleich mit denselben Intervall- und Laufzeittests; No-Fire, freie Landeunterseite, reproduzierbare Assets und Workspace-Tests bleiben Abnahmebedingung. `ship_model_data.rs` nicht direkt von Hand ändern. | **Ausdrückliche separate Freigabe für jede Arc-, Positions-, Loadout-, Feuerregel- oder Asset-Änderung.** Commit und Push brauchen ebenfalls eine eigene Freigabe. |

### Offene Entscheidungen für den Nutzer

1. Soll eine **kombinierte kontinuierliche 360°-Feuerabdeckung** verlangt werden, oder genügen volle Yaw-Beweglichkeit, No-Fire-Selbstschutz und 360°-Schilde mit dokumentierten Blindspots?
2. Gilt die Anforderung für **alle Mounts theoretisch**, für das **Standard-Loadout** oder für eine **benannte Waffe, Reichweite und Zielklasse**?
3. Sind **Sperber ohne Turm** und **Polier mit reiner Punktverteidigung** ausdrücklich aus der jeweiligen Union ausgenommen?
4. Ist das Holk-Muster mit seitlichen `local_up=±X`-Mounts designkonform und übertragbar, insbesondere hinsichtlich `design.md` §3.2 und der hardpointfreien Landeunterseite?

---

## Offene Punkte laut `STATUS.md`

Der folgende Anhang bündelt die offenen Punkte aus [STATUS.md](../STATUS.md) sowie die für Polier und Turret-Coverage relevanten Erledigt-Punkte. Maßgeblich bleibt die STATUS-Datei; diese Übersicht ist eine Momentaufnahme und keine eigenständige Priorisierung. Links wurden für die Ablage unter `docs/` angepasst.

### In Arbeit

- **Turret-Coverage und Mount-Neuverteilung:** Verbindlich bleiben L/XL/XXL einschließlich Polier, Türme oben/seitlich/unten, Vollkugel, minimale Arc-Anpassungen und Polier-PD-Matrix. Der Nutzer hat **„MUZZLE-Vertrag spezifizieren“** gewählt; `turret-muzzle-spec` hat einen read-only Entwurf zu Datenmodell, Mehr-Muzzle-Regel, Frame-/Pitch-Parität und Machbarkeitstests geliefert ([Entwurf](turret-muzzle-contract-spec.md)), dessen unabhängige Review abgeschlossen ist: voller V1-Entwurf NO-GO, nur reduziertes V0 und später `N=P=1` als GO ([Review](turret-muzzle-contract-review.md)). Der `p`-Origin-Versuch bleibt geparkt, der verifizierte Vor-Origin-Stand wiederhergestellt und die fokussierte Baseline grün. Die Spezifikation ist keine Umsetzungsfreigabe; produktive Mount-, Arc-, Modell- und Asset-Änderungen bleiben blockiert. Origin-Audit: [Review](turret-origin-review.md), verbindlicher Stand: [status-turret.md](../status-turret.md) §§16–24.

### Erledigt

- **Turret-Coverage-Planung:** Der Read-only-Subagent `coverage-planner` hat Ist-Analyse, Optionen und einen schrittweisen Plan mit Abnahmekriterien geliefert. Kernempfehlung: erst Anforderungsmatrix und Runtime-Parität an bekannten Lücken, danach kontinuierliche 0°-Intervallmessung; keine Produktivänderung umgesetzt ([Plan](turret-coverage.md#planung-und-empfehlung-read-only-subagent)).
- **Polier und Bau:** Vom Nutzer ausdrücklich als in Ordnung bestätigt („Polier sieht gut aus und Bau auch in Ordnung“). Die zuvor erfolgreichen Format-, Build-, Workspace-Test- und Clippy-Läufe sowie die zwei Code-Reviews bleiben als Nachweise dokumentiert.

### Hier geht es weiter

- **Schritt 6 – Befehle 4: Arbeit:** Bauen (Baustellen stellen Lieferaufträge), Minen legen, Bergen; freigegeben, nicht begonnen.
- **Bedienung der Befehle:** siehe „Später (beauftragt, zurückgestellt)“; freigegeben, zurückgestellt.
- **NPC-Händler als Frachter:** braucht eine Station mit Frachtterminal in einem zweiten Sektor; Vorschlag Handelsstation in AMBER; Entscheidung offen.

### Später (beauftragt, zurückgestellt)

- Bedienung und Darstellung der neuen Befehle und des Gassammelns im Spiel (Tasten, Touch, Anzeige der Gaswolken). Bisher gibt es nur Regeln und Speicherung in der Simulation; im Spiel kann niemand einen Befehl geben.

### Später (noch nicht beauftragt)

- Credits, Preise, Kaufen und Verkaufen (`trade-concept.md` §6 und §8.3).
- Förderschiffe für Eis, Silikat und Rohkristall samt Rohstoffbörse statt des festen Zuflusses.
- Modul- und Reaktorpreise als Daten.

### Offen und ungeprüft

- **Turret-Coverage:** Die statische Messung bleibt ein 5°-AABB-Raster; 72/72 bei 0° beweist keine kontinuierliche Abdeckung. Der `p`-Origin-Versuch ist geparkt und der historische Vor-Origin-Code wiederhergestellt, ohne die Nutzerentscheidung still zurückzunehmen. Offen sind eine etwaige Beauftragung der reduzierten V0-Arbeit, spätere Designentscheidungen und gesonderte Umsetzungsfreigaben, Intervallvalidator-/Numerikblocker, echte 2D-Vollkugel- und Referenzmatrix, Mehrschritt-Runtime-/PD-Nachweise sowie kontinuierliche Galeone-Triangle-/Dynamik-Sweeps. Alle bisherigen Galeone-Kandidaten sind NO-GO ([Messbericht](turret-galeone-measurement.md)). Save-/Generator-Parität und die Mount-Neuverteilung für L/XL/XXL einschließlich Polier sind nicht abgenommen; Details stehen in [status-turret.md](../status-turret.md) §§16–24.
- **Save/Migration:** Bei `PersistenceError::Migration` löscht der aktuelle F5-Pfad Content-, Save- und Infrastruktur-Datenbanken samt Sidecars, bevor er neu öffnet. Externe Backups sind nötig; eine datenerhaltende Migration und Wiederherstellung sind offen ([Details](persistence.md) §5.12).
- **NPC-Händler** steuern noch die alten Prototyp-Stationen; als Frachter brauchen sie eine Station mit Frachtterminal in einem zweiten Sektor (Entscheidung zur Welt).
- **NPC-Kapseln** verschwinden beim Sektorwechsel; sie werden nicht mit dem Sektor verpackt.
- **Händler ohne Befehl** steuern weiter die Stationsmitte an, nicht den Anflugpunkt der Leitstelle.
- **Auftragsbrett:** Frachter lassen nicht dringende Aufträge `300 s` für den Spieler liegen; der Wert ist gesetzt, nicht im Spiel erprobt. Lohn gibt es noch keinen.
- **Befehligte Schiffe** bekommen Frachtaufträge nur in Sektoren mit Frachtern. Die erste Frachtfahrt einer Klasse, die kein Frachter ist, kann etwa 0,5 s stocken; beim Verdrahten der Bedienung die Halteplätze dieser Klassen vorberechnen.
- **Geladener Spielerauftrag** hat keine Frist: Bleibt der Container liegen, bestellt der Empfänger erst nach `F4` neu.
- **Frachter** geben einen Containertausch nach 3 Minuten auf, wenn ein Schiff im Weg steht.
- **Im Spiel von Hand erprobt:** Polier und Bau sind vom Nutzer ausdrücklich als in Ordnung bestätigt. Die übrigen neuen Schritte und Schiffsfunktionen sowie nicht ausdrücklich bestätigte Detailprüfungen bleiben manuell offen. Headless-/Workspace-Tests und frühere Bildschirmfotos ersetzen diese Abnahme nicht.
- **Android:** seit diesen Änderungen kein APK gebaut und nichts auf dem Gerät geprüft.
- **Kompatible alte Spielstände** laden, bekommen aber weder Polier noch Baumaterial noch die neuen Schürfer. Der destruktive Migrationsfehlerpfad oben ist davon ausgenommen; nicht kompatible Stände werden nicht still migriert.
- **`Tab`** (Testtaste) entfernt das gesteuerte Schiff, auch ein übernommenes.
- **Bauanimation:** Drohnen aus der Ferne kaum sichtbar; große Drohnen tragen eine flache Platte statt des Bauteils.
- **Punktverteidigung:** Am langen Amboss kann eine Rakete das andere Rumpfende treffen, bevor sie in Reichweite ist.
- **Alte Turm-Modelle** unter `assets/runtime/reference/` haben keinen Generator; ob sie weg sollen, ist nicht entschieden.
- **`CLAUDE.md`** beschreibt den Stand der Waffen und Türme nicht mehr richtig.

### Angenommen, änderbar

- Fehlende Rohstoffe fließen den Stationen ohne Quelle zu.
- Die Handelsstation ist nur Endknoten (der Planet verbraucht), kein allgemeiner Markt.
- Weitere Annahmen zum Handel: [trade-concept.md](trade-concept.md) §9.
