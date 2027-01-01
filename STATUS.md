# Status

Stand: 01.01.2027. Diese Datei wird nach jedem abgeschlossenen Schritt nachgeführt. Branch: `devel`.

## In Arbeit

- **Turret-Coverage und Mount-Neuverteilung:** Der Nutzer hat **„MUZZLE-Vertrag spezifizieren“** gewählt. Die eine ausdrücklich zu Ende geführte unabhängige Review ist abgeschlossen: **NO-GO für den vollen V1-Entwurf**, GO nur für eine überarbeitete reduzierte V0-Spezifikation und später einen synthetischen `N=P=1`-Piloten ([Review](docs/turret-muzzle-contract-review.md), [Entwurf](docs/turret-muzzle-contract-spec.md)). Eine V0-Umsetzung oder ein produktiver Rollout ist dadurch nicht beauftragt; Mount-, Arc-, Modell-, Asset- und Save-Migrationen bleiben gesondert freizugeben. Der Origin-Audit hat mit sechs Kontrollläufen gezeigt, dass schon nur `o → p` mit unveränderten Bestands-Tests exakt die sieben Failures erzeugt ([Audit](docs/turret-origin-review.md)). Der Working Tree bleibt auf dem restaurierten Vor-Origin-Stand; fokussierte Tests (43/21/3/7), vollständiger Workspace-Test, Workspace-Build und Clippy mit `-D warnings` sind grün. Galeone bleibt **NO-GO für T0–T3 und den gespiegelten T1** ([Messbericht](docs/turret-galeone-measurement.md)). Verbindlicher Stand: [status-turret.md](status-turret.md) §§16–24. **Der Nutzer hat Commit/Push des gesamten Turret-Stands auf `devel` ausdrücklich freigegeben; nach erfolgreichem Push ist der bestätigte Rechner-Shutdown vorgesehen.**

## Hier geht es weiter

Abläufe, Befehle und was je Schritt fertig sein muss: [docs/orders.md](docs/orders.md).

| Nr. | Schritt | Inhalt | Stand |
|---|---|---|---|
| 6 | Befehle 4: Arbeit | Bauen (Baustellen stellen Lieferaufträge), Minen legen, Bergen. | freigegeben, nicht begonnen |
| – | Bedienung der Befehle | siehe „Später (beauftragt, zurückgestellt)“ | freigegeben, zurückgestellt |
| – | NPC-Händler als Frachter | braucht eine Station mit Frachtterminal in einem zweiten Sektor; Vorschlag: Handelsstation in AMBER | Entscheidung offen |

Die Befehle gelten auch für die eigenen Schiffe des Spielers. Alle Flüge und Befehle werden samt Fortschritt im Spielstand gespeichert und laufen nach dem Laden unverändert weiter.

## Später (beauftragt, zurückgestellt)

- Bedienung und Darstellung der neuen Befehle und des Gassammelns im Spiel (Tasten, Touch, Anzeige der Gaswolken). Bisher gibt es nur Regeln und Speicherung in der Simulation; im Spiel kann niemand einen Befehl geben.

## Später (noch nicht beauftragt)

- Credits, Preise, Kaufen und Verkaufen (`docs/trade-concept.md` §6 und §8.3)
- Förderschiffe für Eis, Silikat und Rohkristall samt Rohstoffbörse statt des festen Zuflusses
- Modul- und Reaktorpreise als Daten

## Erledigt seit den Waffen (30.12.2026–01.01.2027)

- **Turret-Coverage-Planung:** Der Read-only-Subagent `coverage-planner` hat Ist-Analyse, Optionen und einen schrittweisen Plan mit Abnahmekriterien geliefert. Kernempfehlung: erst Anforderungsmatrix und Runtime-Parität an bekannten Lücken, danach kontinuierliche 0°-Intervallmessung; keine Produktivänderung umgesetzt ([Plan](docs/turret-coverage.md#planung-und-empfehlung-read-only-subagent)).
- **Polier und Bau:** Vom Nutzer ausdrücklich als in Ordnung bestätigt („Polier sieht gut aus und Bau auch in Ordnung“). Die zuvor erfolgreichen Format-, Build-, Workspace-Test- und Clippy-Läufe sowie die zwei Code-Reviews bleiben als Nachweise dokumentiert.
- Kombinierte Turret-Coverage gemessen und dokumentiert: statische Union aller drehbaren Fassungen über 2.522 AABB-Rasterrichtungen je Klasse plus separate 0°-Union über 72 Azimute für alle 26 Klassen. Golden-Tests, unabhängige mathematische Review, Format, Workspace-Build, vollständiger Workspace-Test und Clippy sind erfolgreich. Die Werte zeigen keine lückenlose Vollkugelabdeckung; horizontale Ausnahmen sind Lotse 65/72, Holk 70/72, Polier 68/72 und Sperber 0/72 (ohne drehbare Fassung). Keine Balance-, Turmpositions- oder Produktiv-Feuerregeländerung ([Messung](docs/ship-verification.md)).
- Dokumentationsabgleich am 01.01.: Aktuelle Ist-Aussagen zu Holk-Start, F5/F9, Zufall, GLB-Runtime, Gas, Handel und Polier korrigiert; historische Test-, APK-, Snapshot- und Performance-Nachweise ausdrücklich getrennt. Abschließende Read-only-Review ohne Blocker; `trade_balance.py --check-doc` erfolgreich. Der destruktive Migrationsfehlerpfad ist oben als offener Punkt dokumentiert.
- Befehle 2: Frachtfahrt, Handel, Schürfen und Gas sammeln als Befehle, auch für eigene Schiffe, samt Speicherung ([docs/orders.md](docs/orders.md) §5b)
- Handel beim Andocken: Brett mit Bestand und Aufträgen (`F1`–`F4`, Touch), eigene Frachtaufträge vom Annehmen bis zur Lieferung, gestreuter Startbestand ([docs/orders.md](docs/orders.md) §7)
- Befehle 1 (Leitstelle, Fliege nach, Docke an, Warten) und Befehle 3 (Haltungen, Patrouille, Bewachen, Eskortieren, Angreifen, Flucht) in der Simulation, samt Speicherung ([docs/orders.md](docs/orders.md) §5a)
- Flüge in nicht geladenen Sektoren rechnen mit den Grenzen ihres Sektors
- Schilde werden gespeichert
- Auftragsbrett und sichtbare Frachter aller Größen mit Containertausch am Frachtterminal (NPC-Händler noch nicht als Frachter)
- Gas sammeln: Gaswolken und NPC-Sammler in der Simulation (Darstellung und Bedienung zurückgestellt)
- Wechselbare Reaktoren, höhere Hüllen, Stationstürme mit eigener Energie
- Trefferzufall für M- und L-Waffen gegen kleine Ziele
- Alle 26 Schiffe als Simulationsklassen, Material und Bauzeit je Schiff, Prüfung je Schiff ([Ergebnis](docs/ship-verification.md))
- Kleine Schiffe docken mit dem Bug über eine Harmonika-Brücke
- Neue Werft mit offenen Docks, Bauschiff Polier, große Baudrohne
- Bauen: Aufträge, Material, Traktorstrahlen, Auslieferung, Animation, Bedienfeld, Übernehmen und Umsteigen
- Balance: Deck-Türme 10° nach unten, schnellere und stärkere Punktverteidigung, 4 Täuschkörperwerfer am Amboss
- Handel: Konzept mit balancierten Rezepten, Güter und Rezepte in der Datenbank, laufende Stationsproduktion

## Offen und ungeprüft

- **Turret-Coverage:** Messung und Read-only-Planung/Empfehlung liegen vor ([Plan](docs/turret-coverage.md#planung-und-empfehlung-read-only-subagent)); die Umsetzung ist beauftragt und wird in [status-turret.md](status-turret.md) geführt. Die statische Messung bleibt ein 5°-AABB-Raster, kein Mesh-/Laufzeittest; 72/72 bei 0° beweist keine kontinuierliche 360°-Abdeckung. Die `p`-Implementierung ist geparkt und der historische Vor-Origin-Code wiederhergestellt, ohne die Nutzerentscheidung still zurückzunehmen. Offen sind eine etwaige Beauftragung der reduzierten V0-Arbeit, spätere Designentscheidungen für Multi-Stroke/reale Polier-Aktivierung/Alt-Save-Migration und gesonderte Umsetzungsfreigaben, Partitionvalidator-/Numerikblocker, echte 2D-Vollkugel- und Referenzmatrix, unabhängige Mehrschritt-Runtime-/PD-Nachweise sowie kontinuierliche Galeone-Triangle-/Dynamik-Sweeps. Sämtliche bisherigen Galeone-Kandidaten sind NO-GO ([Messbericht](docs/turret-galeone-measurement.md)). Vollkugel-Anforderungsmatrix, Save-/Generator-Parität und die Mount-Neuverteilung für L/XL/XXL einschließlich Polier sind nicht abgenommen.
- **Save/Migration:** Bei `PersistenceError::Migration` löscht der aktuelle F5-Pfad Content-, Save- und Infrastruktur-Datenbanken samt Sidecars, bevor er neu öffnet. Externe Backups sind nötig; eine datenerhaltende Migration und Wiederherstellung sind offen ([Details](docs/persistence.md) §5.12).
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

## Angenommen, änderbar

- Fehlende Rohstoffe fließen den Stationen ohne Quelle zu.
- Die Handelsstation ist nur Endknoten (der Planet verbraucht), kein allgemeiner Markt.
- Weitere Annahmen zum Handel: `docs/trade-concept.md` §9.
