# Befehle, Abläufe und geplante Schritte

Stand: 31.12.2026. **Plan**; was davon umgesetzt ist, steht in §6. Reihenfolge und Fortschritt stehen in [STATUS.md](../STATUS.md), Aufträge und Frachter im [Handelskonzept](trade-concept.md) §5.8 bis §5.10 und §8.

## 1. Regeln für alle Befehle

- Die Befehle gelten für NPC-Schiffe **und für die eigenen Schiffe des Spielers**.
- **Alle Flüge und Befehle werden gespeichert**, samt Fortschritt, Warteschlange und unterbrochenem Auftrag. Nach dem Laden läuft alles identisch weiter. Nachweis je Schritt: speichern, laden, weiterrechnen ergibt dasselbe wie ohne Speichern.
- Regeln entstehen zuerst in `crates/simulation` mit Headless-Tests, danach Darstellung und Bedienung (Tastatur und Touch).
- In nicht geladenen Sektoren wird nach Zeit und auf den Grenzen **des jeweiligen Sektors** gerechnet, nicht geflogen wie im geladenen.

**Zurückgestellt:** Die Bedienung und Darstellung der neuen Befehle im Spiel (Tasten, Touch, Anzeige der Gaswolken) kommt später. Die Schritte 3 bis 7 liefern vorerst nur Regeln und Speicherung in der Simulation.

## 2. Bausteine

Jeder Befehl ist eine Folge aus: fliegen, durchs Tor springen, anfliegen, halten, andocken, Container tauschen, Werkzeug benutzen, folgen, angreifen.

## 3. Leitstelle

Jede Station hat eine Leitstelle mit **zentralem Anflugpunkt** vor der Hülle. NPCs unter Befehl fliegen ihn an und bekommen dort einen Liegeplatz; ist alles belegt, warten sie auf einem der acht Halteplätze darüber. Die Halteplätze liegen bewusst nicht am Frachtterminal hinter der Station: Dort halten, warten und wenden die Frachter, die ihre eigenen Plätze haben und nie einen Liegeplatz belegen. Kein befehligtes Schiff steuert die Stationsmitte an; Händler ohne Befehl tun das noch.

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

Rangfolge: **Überleben** (bei wenig Hülle zurückziehen) vor **Reaktion** vor **Auftrag**. Ein unterbrochener Auftrag wird danach fortgesetzt. Ohne gewählte Haltung gilt die des Befehls: Patrouille, Bewachen und Eskortieren aggressiv, sonst Schürfer und Gassammler friedlich, alle anderen verteidigen.

Feind ist, wer das Schiff oder seinen Schützling kürzlich getroffen hat, wer als `Hostile` markiert in Reichweite ist und, für Wachen und Patrouillen der NPCs, wen eine Station des Sektors als Angreifer führt. Gekämpft wird nur im geladenen Sektor.

| Wert (`combat_orders.rs`) | |
|---|---:|
| Markierte Feinde bemerken | 400 |
| Leine Patrouille (von der Route) | 400 |
| Leine Bewachen / Eskorte (vom Schützling) | 300 / 250 |
| Leine sonst (vom Ausgangspunkt) | 500 |
| Rückzug unter Hüllenanteil | 30 % |
| Kampfabstand | 60 % der größten Waffenreichweite, 80 bis 300 |

## 5a. Stand der Umsetzung der Befehle

- Umgesetzt in der Simulation: Fliege nach, Docke an, Warten, Patrouille, Bewachen, Eskortieren, Angreifen, Flucht; Warteschlange bis 16 Befehle (ersetzen, anhängen, dazwischenschieben), Haltung wählen, abrufen.
- Befehlbar sind NPC-Schiffe und eigene geparkte Schiffe, nicht das gesteuerte Schiff und keine Frachter.
- Frachtfahrt, Handel, Schürfen und Gas sammeln: §5b.
- Alles wird samt Fortschritt gespeichert ([persistence.md](persistence.md) §3.15).
- Keine Bedienung und Darstellung im Spiel; sie ist zurückgestellt.

## 5b. Wirtschaftsbefehle (`commands_fleet/economy.rs`)

`Haul` (Frachtfahrt), `Trade` (Handel), `Mine` (Schürfen) und `Gas` (Gas sammeln) gelten für NPC-Schiffe und eigene geparkte Schiffe, im geladenen Sektor wie in den anderen. Fehlt die Ausrüstung, lehnt das Schiff mit `MissingEquipment` ab: für Frachtfahrt und Handel Containerplätze ohne fremde Containergröße, für Schürfen ein Bergbaulaser, für Gas ein Gasschöpfer.

- **Frachtfahrt und Handel** fahren wie die Frachter: dieselbe Auftragswahl, derselbe Halteplatz und Containertausch, mit denselben Warteschlangen am Terminal. Auf dem Brett steht `Carrier::Hauler(CONTRACT_CARRIER | Schiffsnummer)`. Befehligte Schiffe wählen vor den Frachtern; auch für sie bleibt ein nicht dringender Auftrag 300 s für den Spieler am Brett. Die Frachtfahrt endet mit der Lieferung, der Handel erst beim Abruf.
- **Abruf, Ersetzen, Zerstörung:** Nicht geladene Aufträge gehen zurück aufs Brett, geladene entfallen; die Ware bleibt in den Containern des Schiffs.
- **Am Terminal** (Wenden, Einfahrt, Tausch, Ausfahrt) gibt es wie im Liegeplatz keine Reaktion; ein neuer Befehl beginnt erst nach der Ausfahrt. Sonst unterbricht ein Angriff oder ein dazwischengeschobener Befehl die Fahrt, danach geht sie weiter.
- **Schürfen:** Abgebaut wird der genannte Asteroid, ist er leer, ein anderer des Sektors. Geliefert wird an die Station des Sektors, der der größte Anteil ihres Erzziels fehlt, sobald die Ladung zu 90 % voll ist und mindestens die Hälfte gebraucht wird. Der Befehl endet, wenn das Feld leer und die Ladung abgeliefert ist.
- **Gas:** wie beim NPC-Sammler; bis zum Abruf.
- Nimmt keine Station die Ladung, wartet das Schiff. In einem Sektor ohne Wirtschaftsstationen verkaufen befehligte Schiffe nicht.
- Befehligte Schiffe bekommen Aufträge nur in Sektoren mit Frachtern: Anderswo setzt das Brett reservierte Ware sofort von selbst in Marsch.
- NPC-Schürfer, die im blauen Sektor verkaufen, fliegen dafür den Anflugpunkt der Leitstelle an statt der Stationsmitte. Lieferschürfer und Gassammler übergeben wie bisher vor dem Frachtterminal.

## 6. Geplante Schritte

| Nr. | Schritt | Fertig, wenn |
|---|---|---|
| 0 | Auftragsbrett und Frachter (umgesetzt) | jede Frachtergröße tauscht an jedem Terminal; die Wirtschaft läuft über mehrere Stunden ohne Stillstand |
| 1 | Flüge in nicht geladenen Sektoren (umgesetzt) | Händler, Patrouillen, Schürfer, Gassammler, Frachter und befehligte Schiffe kommen in ihrem Sektor an; NPC-Kapseln gibt es dort nicht |
| 2 | Handel beim Andocken (umgesetzt) | Lageranzeige und eigene Frachtaufträge (§7) |
| 3 | Befehle 1: Grundlagen (Regeln umgesetzt, ohne Bedienung) | Leitstelle, Fliege nach, Docke an, Warten, Befehle an eigene Schiffe |
| 4 | Befehle 2: Wirtschaft (Regeln umgesetzt, ohne Bedienung) | Frachtfahrt, Handel, Schürfen laufen über das Befehlssystem |
| 5 | Befehle 3: Kampf (Regeln umgesetzt, ohne Bedienung) | Haltungen, Patrouille, Bewachen, Eskortieren, Angreifen, Flucht |
| 6 | Befehle 4: Arbeit (nicht begonnen) | Bauen mit Lieferaufträgen, Minen legen, Bergen |
| 7 | Befehle 5: Gas (Regeln umgesetzt, ohne Darstellung) | Gaswolken im Sektor, Gassammler liefern statt des festen Zuflusses |

## 7. Handel beim Andocken (Schritt 2)

- **Anzeige:** angedockt oder im Fangfeld des Terminals Bestand und Ziel je Gut sowie die Liefer- und Abholaufträge. Tastatur und Touch.
- **Eigene Aufträge:** annehmen und zurückgeben. Ein angenommener Auftrag bleibt 10 Minuten reserviert. Der Absender füllt einen Container und gibt ihn an den Spieler; gebucht wird, wenn er beim Empfänger in der Zelle steht. Passt kein Großcontainer an das Schiff, sagt die Anzeige das.
- **Startbestand:** je Gut zwischen einer Stunde Bedarf und dem Ziel gestreut, damit früh Aufträge entstehen.

Umgesetzt in `player_orders.rs` und `order_panel.rs`:

- **Brett:** `F1` oder `BRETT F1`, `F2` wählt, `F3` nimmt an, `F4` gibt zurück ([m2.md](m2.md)). Angenommen wird am Absender oder am Empfänger.
- **Holen:** abgelegt, im Fangfeld des Absenders, mit freiem Platz für einen Großcontainer und in Reichweite der Strahlen. Die eigenen Aufträge stehen an jedem Brett unten, mit dem nächsten Schritt.
- **Liefern:** beim Empfänger den Container abwerfen (`C`); gebucht wird, sobald er eingelagert ist. Ein Lohn folgt erst mit den Credits.
- **Zurückgeben:** Vor dem Laden wird der Auftrag wieder bereit, ebenso solange der Container den Absender nicht verlassen hat (auch wieder dort eingelagert). Danach verfällt er; die Ware bleibt im Container und der Empfänger bestellt neu.
- **Verlust:** Wer aussteigt, verliert geladene Aufträge; noch nicht geladene werden wieder bereit.
- **Frachter:** Einen nicht dringenden Auftrag lassen sie bis `300 s` nach seiner Entstehung am Brett (`BOARD_SECONDS`), damit der Spieler etwas findet; dringende nehmen sie sofort. Ohne diese Frist war im Mittel weniger als ein Auftrag im ganzen Sektor frei.

## 8. Später, noch nicht beauftragt

- Credits, Preise, Kaufen und Verkaufen ([Handelskonzept](trade-concept.md) §6); erst dann werden Aufträge bezahlt.
- Modul- und Reaktorproduktion samt Preisen als Daten.
- Förderschiffe für Eis, Silikat und Rohkristall samt Rohstoffbörse; bis dahin fließen diese Güter den Stationen ohne Quelle zu.
