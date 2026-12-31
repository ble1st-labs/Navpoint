# Befehle, Abläufe und geplante Schritte

Stand: 31.12.2026. **Plan, noch nicht umgesetzt**, soweit nicht anders vermerkt. Reihenfolge und Fortschritt stehen in [STATUS.md](../STATUS.md), Aufträge und Frachter im [Handelskonzept](trade-concept.md) §5.8 bis §5.10 und §8.

## 1. Regeln für alle Befehle

- Die Befehle gelten für NPC-Schiffe **und für die eigenen Schiffe des Spielers**.
- **Alle Flüge und Befehle werden gespeichert**, samt Fortschritt, Warteschlange und unterbrochenem Auftrag. Nach dem Laden läuft alles identisch weiter. Nachweis je Schritt: speichern, laden, weiterrechnen ergibt dasselbe wie ohne Speichern.
- Regeln entstehen zuerst in `crates/simulation` mit Headless-Tests, danach Darstellung und Bedienung (Tastatur und Touch).
- In nicht geladenen Sektoren wird nach Zeit und auf den Grenzen **des jeweiligen Sektors** gerechnet, nicht geflogen wie im geladenen.

**Zurückgestellt:** Die Bedienung und Darstellung der neuen Befehle im Spiel (Tasten, Touch, Anzeige der Gaswolken) kommt später. Die Schritte 3 bis 7 liefern vorerst nur Regeln und Speicherung in der Simulation.

## 2. Bausteine

Jeder Befehl ist eine Folge aus: fliegen, durchs Tor springen, anfliegen, halten, andocken, Container tauschen, Werkzeug benutzen, folgen, angreifen.

## 3. Leitstelle

Jede Station bekommt eine Leitstelle mit **zentralem Anflugpunkt**. NPCs fliegen ihn an und bekommen dort einen Liegeplatz oder einen Halteplatz am Frachtterminal; ist alles belegt, warten sie. Kein NPC steuert mehr die Stationsmitte an. Frachter belegen nie einen Liegeplatz.

## 4. Befehle

| Befehl | Ablauf | Ende |
|---|---|---|
| Fliege nach | Route über Tore, am Ziel halten | angekommen |
| Docke an | Leitstelle rufen, Liegeplatz, andocken | angedockt |
| Warten | Position halten | neuer Befehl |
| Frachtfahrt | Auftrag vom Brett, volle Container holen, liefern, leere mitnehmen | geliefert |
| Handel | Frachtfahrten wiederholen, die dringendste zuerst | Abruf |
| Schürfen | zum Asteroiden, abbauen bis voll, abliefern, zurück | Abruf oder Feld leer |
| Gas sammeln | zur Gaswolke, ansaugen bis die Tanks voll sind, abliefern | Abruf |
| Bauen | Polier oder Amboss zum Bauplatz, Lieferauftrag aufs Brett, bauen | Bau fertig |
| Minen legen | Gebiet anfliegen, im Muster legen | Vorrat verbraucht |
| Bergen | Wrack, Container oder Kapsel holen und abliefern | geborgen |
| Patrouille | Wegpunkte abfliegen, Feinde in Reichweite bekämpfen, zurück auf die Route | Abruf |
| Bewachen | beim Schützling bleiben, Angreifer abfangen, nicht weit verfolgen | Abruf oder Ziel weg |
| Eskortieren | in Formation mitfliegen und verteidigen | Ziel angekommen |
| Angreifen | auf Waffenreichweite gehen und feuern | Ziel zerstört oder verloren |

## 5. Haltung bei Angriff

| Haltung | Reaktion | Standard für |
|---|---|---|
| Friedlich | flieht zur nächsten Station oder Wache | Schürfer, Gassammler |
| Verteidigen | schießt zurück und führt den Auftrag weiter | Frachter |
| Aggressiv | verfolgt innerhalb einer Leine | Patrouille, Bewacher |

Rangfolge: **Überleben** (bei wenig Hülle zurückziehen) vor **Reaktion** vor **Auftrag**. Ein unterbrochener Auftrag wird danach fortgesetzt. Werte für Leine, Rückzugsschwelle und Reichweiten legt der Kampfschritt fest.

## 6. Geplante Schritte

| Nr. | Schritt | Fertig, wenn |
|---|---|---|
| 0 | Auftragsbrett und Frachter (umgesetzt) | jede Frachtergröße tauscht an jedem Terminal; die Wirtschaft läuft über mehrere Stunden ohne Stillstand |
| 1 | Flüge in nicht geladenen Sektoren | Händler, Patrouillen, Schürfer, Frachter und Kapseln kommen in ihrem Sektor an |
| 2 | Handel beim Andocken | Lageranzeige und eigene Frachtaufträge (§7) |
| 3 | Befehle 1: Grundlagen | Leitstelle, Fliege nach, Docke an, Warten, Befehle an eigene Schiffe |
| 4 | Befehle 2: Wirtschaft | Frachtfahrt, Handel, Schürfen laufen über das Befehlssystem |
| 5 | Befehle 3: Kampf | Haltungen, Patrouille, Bewachen, Eskortieren, Angreifen, Flucht |
| 6 | Befehle 4: Arbeit | Bauen mit Lieferaufträgen, Minen legen, Bergen |
| 7 | Befehle 5: Gas (Regeln umgesetzt, ohne Darstellung) | Gaswolken im Sektor, Gassammler liefern statt des festen Zuflusses |

## 7. Handel beim Andocken (Schritt 2)

- **Anzeige:** angedockt oder im Fangfeld des Terminals Bestand und Ziel je Gut sowie die Liefer- und Abholaufträge. Tastatur und Touch.
- **Eigene Aufträge:** annehmen und zurückgeben. Ein angenommener Auftrag bleibt 10 Minuten reserviert. Der Absender füllt einen Container und gibt ihn an den Spieler; gebucht wird, wenn er beim Empfänger in der Zelle steht. Passt kein Großcontainer an das Schiff, sagt die Anzeige das.
- **Startbestand:** je Gut zwischen einer Stunde Bedarf und dem Ziel gestreut, damit früh Aufträge entstehen.

## 8. Später, noch nicht beauftragt

- Credits, Preise, Kaufen und Verkaufen ([Handelskonzept](trade-concept.md) §6); erst dann werden Aufträge bezahlt.
- Modul- und Reaktorproduktion samt Preisen als Daten.
- Förderschiffe für Eis, Silikat und Rohkristall samt Rohstoffbörse; bis dahin fließen diese Güter den Stationen ohne Quelle zu.
