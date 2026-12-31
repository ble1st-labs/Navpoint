# Status

Stand: 31.12.2026. Diese Datei wird nach jedem abgeschlossenen Schritt nachgeführt. Branch: `devel`.

## In Arbeit

| Schritt | Inhalt |
|---|---|
| Auftragsbrett und Frachter | Jede Station meldet, was geliefert und was abgeholt werden muss. Frachter aller Größen tauschen Container am Frachtterminal (ohne Liegeplatz, mit Manövrieren). NPC-Händler fahren ebenso als Frachter. |
| Befehle: Grundlagen und Kampf (parallel, eigene Projektkopie) | Schritte 3 und 5 der Warteschlange: Leitstelle, Fliege nach, Docke an, Warten, Haltungen, Patrouille, Bewachen, Angreifen, Flucht. |
| Gas (parallel, eigene Projektkopie) | Schritt 7 der Warteschlange: Gaswolken und Gassammler. |

## Warteschlange

Abläufe, Befehle und was je Schritt fertig sein muss: [docs/orders.md](docs/orders.md).

| Nr. | Schritt | Inhalt |
|---|---|---|
| 1 | Flüge in nicht geladenen Sektoren | NPC-Bewegung wird dort auf die Grenzen des geladenen Sektors beschnitten. Auf die eigenen Grenzen umstellen und testen. |
| 2 | Handel beim Andocken | Lageranzeige, Auftragsbrett, eigene Frachtaufträge des Spielers. |
| 3 | Befehle 1: Grundlagen | Leitstelle mit zentralem Anflugpunkt je Station; Fliege nach, Docke an, Warten. |
| 4 | Befehle 2: Wirtschaft | Frachtfahrt, Handel, Schürfen. |
| 5 | Befehle 3: Kampf | Haltungen Friedlich, Verteidigen, Aggressiv; Patrouille, Bewachen, Eskortieren, Angreifen, Flucht. |
| 6 | Befehle 4: Arbeit | Bauen (Baustellen stellen Lieferaufträge), Minen legen, Bergen. |
| 7 | Befehle 5: Gas | Gas sammeln; dafür braucht es zuerst Gaswolken. |

Die Befehle gelten auch für die eigenen Schiffe des Spielers. Alle Flüge und Befehle werden samt Fortschritt im Spielstand gespeichert und laufen nach dem Laden unverändert weiter.

## Später (beauftragt, zurückgestellt)

- Bedienung und Darstellung der neuen Befehle und des Gassammelns im Spiel (Tasten, Touch, Anzeige der Gaswolken). Zuerst entstehen nur Regeln und Speicherung in der Simulation.

## Später (noch nicht beauftragt)

- Credits, Preise, Kaufen und Verkaufen (`docs/trade-concept.md` §6 und §8.3)
- Gassammler als Rohstoffquelle statt festem Zufluss
- Modul- und Reaktorpreise als Daten

## Erledigt seit den Waffen (30./31.12.)

- Wechselbare Reaktoren, höhere Hüllen, Stationstürme mit eigener Energie
- Trefferzufall für M- und L-Waffen gegen kleine Ziele
- Alle 26 Schiffe als Simulationsklassen, Material und Bauzeit je Schiff, Prüfung je Schiff ([Ergebnis](docs/ship-verification.md))
- Kleine Schiffe docken mit dem Bug über eine Harmonika-Brücke
- Neue Werft mit offenen Docks, Bauschiff Polier, große Baudrohne
- Bauen: Aufträge, Material, Traktorstrahlen, Auslieferung, Animation, Bedienfeld, Übernehmen und Umsteigen
- Balance: Deck-Türme 10° nach unten, schnellere und stärkere Punktverteidigung, 4 Täuschkörperwerfer am Amboss
- Handel: Konzept mit balancierten Rezepten, Güter und Rezepte in der Datenbank, laufende Stationsproduktion

## Offen und ungeprüft

- **Im Spiel von Hand erprobt** ist von den neuen Schritten noch nichts; belegt sind sie durch Tests und einzelne Bildschirmfotos.
- **Android:** seit diesen Änderungen kein APK gebaut und nichts auf dem Gerät geprüft.
- **Alte Spielstände** laden, bekommen aber weder Polier noch Baumaterial noch die neuen Schürfer.
- **`Tab`** (Testtaste) entfernt das gesteuerte Schiff, auch ein übernommenes.
- **Bauanimation:** Drohnen aus der Ferne kaum sichtbar; große Drohnen tragen eine flache Platte statt des Bauteils.
- **Punktverteidigung:** Am langen Amboss kann eine Rakete das andere Rumpfende treffen, bevor sie in Reichweite ist.
- **Alte Turm-Modelle** unter `assets/runtime/reference/` haben keinen Generator; ob sie weg sollen, ist nicht entschieden.
- **`CLAUDE.md`** beschreibt den Stand der Waffen und Türme nicht mehr richtig.

## Angenommen, änderbar

- Fehlende Rohstoffe fließen den Stationen ohne Quelle zu.
- Die Handelsstation ist nur Endknoten (der Planet verbraucht), kein allgemeiner Markt.
- Weitere Annahmen zum Handel: `docs/trade-concept.md` §9.
