# Status

Stand: 01.01.2027. Diese Datei wird nach jedem abgeschlossenen Schritt nachgeführt. Branch: `devel`.

## In Arbeit

- **Polier im Modellviewer:** Wachstationsbau und zugehörige Viewer-Funktionen sind implementiert. Format, Build, vollständiger Workspace-Test und Clippy sind auf dem aktuellen Stand erfolgreich; zwei unabhängige Code-Reviews fanden nach Korrekturen keinen Blocker mehr. Die manuelle Sichtabnahme durch den Nutzer ist noch offen.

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

- **Save/Migration:** Bei `PersistenceError::Migration` löscht der aktuelle F5-Pfad Content-, Save- und Infrastruktur-Datenbanken samt Sidecars, bevor er neu öffnet. Externe Backups sind nötig; eine datenerhaltende Migration und Wiederherstellung sind offen ([Details](docs/persistence.md) §5.12).
- **NPC-Händler** steuern noch die alten Prototyp-Stationen; als Frachter brauchen sie eine Station mit Frachtterminal in einem zweiten Sektor (Entscheidung zur Welt).
- **NPC-Kapseln** verschwinden beim Sektorwechsel; sie werden nicht mit dem Sektor verpackt.
- **Händler ohne Befehl** steuern weiter die Stationsmitte an, nicht den Anflugpunkt der Leitstelle.
- **Auftragsbrett:** Frachter lassen nicht dringende Aufträge `300 s` für den Spieler liegen; der Wert ist gesetzt, nicht im Spiel erprobt. Lohn gibt es noch keinen.
- **Befehligte Schiffe** bekommen Frachtaufträge nur in Sektoren mit Frachtern. Die erste Frachtfahrt einer Klasse, die kein Frachter ist, kann etwa 0,5 s stocken; beim Verdrahten der Bedienung die Halteplätze dieser Klassen vorberechnen.
- **Geladener Spielerauftrag** hat keine Frist: Bleibt der Container liegen, bestellt der Empfänger erst nach `F4` neu.
- **Frachter** geben einen Containertausch nach 3 Minuten auf, wenn ein Schiff im Weg steht.
- **Im Spiel von Hand erprobt** sind die neuen Schritte weiterhin nicht vollständig. Beim Polier stehen die Sichtprüfung von Wachstation und fünf Baudrohnen, die Knopflayouts bei 75–125 % sowie die übrigen Schiffsfunktionen noch zur Nutzerbestätigung aus. Headless-/Workspace-Tests und frühere Bildschirmfotos ersetzen diese Abnahme nicht.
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
