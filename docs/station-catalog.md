# Stationskatalog für Navpoint – 22 Rollen

- **Status:** Reine Designvorlage, nicht implementiert, nicht gebaut und nicht gerätetestet.
- **Umfang:** Genau **22 logische Rollentypen**, nicht 22 zwingende physische Stationen in einem Sektor.
- **Wirtschaftlicher Bezug:** [Handels- und Produktionskonzept](trade-concept.md).
- **Aussehen, Docks und Türme:** [Stationsdesign](station-design.md).
- **Sektorverbindungen:** [Jumpgates und Sektorverbindungen](jumpgates.md).

Passagierdienste, physische Stationskomplexe, Jumpgates, Gatepaare und Routen sind **keine zusätzlichen Katalogrollen**. Die Nummern 1–23 (9 ist frei) bleiben deshalb auch dann stabil, wenn mehrere Rollen an einem gemeinsamen Standort untergebracht werden.

## 1. Passagierdienste als Standardfunktion

Es gibt **kein eigenes Passagierterminal**. Die Regel lautet stattdessen:

> **Ein Passagierdienst ist an jeder bemannten Station vorgesehen. Automatisierte oder ausdrücklich eingeschränkte Ausnahmen werden in der jeweiligen Tabellenzeile markiert.**

Der Passagierdienst umfasst Docking, Wartebereich, Ein- und Aussteigen, Grundversorgung und Passagierkontrakte. Er ist ein wiederverwendbarer Stationsdienst und keine eigene Stationsart. Er erzeugt keine automatische Simulation von Besatzung oder Lebenserhaltung. Militärische und automatisierte Anlagen können den Zugang auf Besatzung, berechtigte Personen oder Transitpassagiere beschränken.

Die Spezialfunktionen Siedlung/Hydroponik und Medizin bleiben eigene Rollen; sie sind nicht mit einem allgemeinen Passagierterminal gleichzusetzen.

## 2. Die 22 Rollen

| Nr. | Stationsrolle | Zivile Funktion | Konkrete militärische Nutzung | Passagierdienst |
|---:|---|---|---|---|
| **1** | **Handelsstation** | Preisbildender Warenmarkt, Warenlager und Warenkontrakte. | Militärische Beschaffung, Versorgungskontrakte und Geleitaufträge über denselben Markt. | Standard, wenn bemannt |
| **2** | **Werft** | Schiffbau, Rumpf-/Modulreparatur, Umrüstung und Modulmontage; baut Rumpfsektionen sowie Repair-, Construction-, Hangar- und Production-Module. | Bau, Reparatur und Umrüstung militärischer Schiffe. | Standard, wenn bemannt |
| **3** | **Raffinerie** | `ore -> alloy`, `ice -> water`, `silicate -> silicon`, Panzerplatten, `salvage`-Verwertung. | `alloy`, `water` und `silicon` für militärische Rümpfe, Munition und Elektronik. | Standard, wenn bemannt |
| **4** | **Gasraffinerie** | `gas -> fuel`, `water + gas -> coolant`; als zweite Station das Chemiewerk mit `polymer`, `nutrients`, `propellant`, `bio_extract`. | `fuel` und `coolant` für Flottenversorgung und militärische Modulfertigung. | Standard, wenn bemannt |
| **5** | **Modulwerk** | Zwei Stationen: Industriewerk (`structure`, `power_cell`, Triebwerke, Generatoren, Cargo, Mining-Werkzeuge) und Elektronikwerk (`wafer`, Optik, `electronics`, Sensorik, Capacitoren und Utility-Module). Waffen kommen aus Rolle 11. | Fertigung militärischer Triebwerke, Generatoren, Sensorik und anderer Module. | Standard, wenn bemannt |
| **6** | **Fracht- und Umschlagterminal** | Unpreislicher Massengutumschlag, Sortierung, Lagerung und Transfer; keine eigene Preisbildung. | Militärischer Fracht- und Truppenumschlag sowie Versorgungslogistik. | Standard, wenn bemannt |
| **7** | **Tank- und Versorgungsdepot** | Spezialisierter Puffer für `fuel`, `water`, `coolant` und `power_cell`; später direkter Schiff-zu-Schiff-Transfer. | Betankung und Versorgung militärischer Flotten. | Standard mit Sicherheitsauflagen |
| **8** | **Rohstoffbörse** | Kauft `ore`, `ice`, `silicate` und `gas` von Förderschiffen, lagert und verkauft weiter; fördert und verarbeitet nicht selbst. | Rohstoffversorgung für militärischen Bau, Munition und Treibstoff. | Standard, wenn bemannt |
| **9** | *(in Rolle 8 aufgegangen)* | Gas sammeln Schiffe; die Station dazu ist die Rohstoffbörse. Die Nummer bleibt frei. | – | – |
| **10** | **Bergungs- und Recyclingstation** | Verlustbehaftete Wrackdemontage in `salvage` sowie begrenzte geborgene Materialien oder Modulinstanzen. | Bergung und Wiederverwendung militärischer Wracks und Module. | Standard, wenn bemannt |
| **11** | **Arsenal / Munitions- und Verbrauchsmaterialwerk** | Herstellung von Waffen der Größen S und M, Munition, Raketen und Repair-Kits; außerdem Nachladeleistungen. Keine allgemeine Rumpfreparatur. | Munitionsversorgung, Nachladen und Verbrauchsmaterial für militärische Verbände. | Besatzung/berechtigte Personen |
| **12** | **Forschungs- und Vermessungszentrum** | Vermessungsdaten von Schiffen oder Sensoren; mit Elektronik und Energie zu Vorkommens-/Routeninformationen und Forschungsfreischaltungen. | Aufklärung, Routeninformationen und Forschung an militärischer Technik. | Standard, wenn bemannt |
| **13** | **Siedlungs- und Hydroponikstation** | Siedlung, Wohnraum, Nachfrage nach `food` und `water`, Arbeitskräfte und lokale Kontrakte. | Garnison, Verpflegung, Rekrutierung und lokale Versorgungslogistik. | Standard/zentral |
| **14** | **Medizinische Station** | Medizinische Versorgung von Besatzung und Passagieren; stellt Medikamente aus Bio-Extrakt, Polymer und Wasser her. | Verwundetenbergung, Evakuierung und Wiederherstellung von Besatzungen. | Standard/zentral |
| **15** | **Kommunikations- und Navigationsrelais** | Kommunikation, Navigation, Jumpgate-/Routeninformationen und Notrufe. | Frühwarnung, Führungsunterstützung und Koordination von Patrouillen und Geleiten. | Automatisiert/eingeschränkt |
| **16** | **Verteidigungsstation** | Dedizierte stationäre Gebietsverteidigung mit Türmen, Munition und Energie. | Physische Gebietsverteidigung und Blockaden; **keine** Zoll-, Maut- oder Jumpgate-Regelkompetenz. | Besatzung/eingeschränkt |
| **17** | **Polizeistation** | Lokaler Polizeivollzug: Patrouillen, Kontrollen und Verfolgung im zugewiesenen Bezirk. | Anti-Piraterie, Basissicherheit und Unterstützung von Geleiten; keine eigene Sektor-Zollpolitik. | Standard, wenn bemannt |
| **18** | **Flottenstützpunkt** | Flottenbereitstellung, militärische Logistik sowie Patrouillen-/Eskortenkommandos. | Militärische Einsatzbereitstellung und Geleitführung; Werft-, Depot- und Nachladefunktionen nur über ausdrückliche Bündel mit Rollen 2/7/11. Keine Sektorhoheit. | Besatzung/berechtigte Personen |
| **19** | **Fraktionshauptquartier** | Verwaltung einer großen Fraktion, Diplomatie, Fraktionskasse und fraktionsweite Rahmenrichtlinien. | Strategische Führung und fraktionsweite Logistik; kein paralleles sektor-lokales Zoll- oder Jumpgate-Register. | Berechtigte Personen |
| **20** | **Sektorhauptquartier** | **Genau eine autoritative logische Richtlinieninstanz pro Sektor** für Sicherheits-/Kontrollrichtlinien, Zoll, Jumpgate-Berechtigungen und Maut. | Sektorweite Sicherungs- und Kontrollkoordination; ersetzt nicht die physische Ausführung durch Rollen 16–18. | Berechtigte/eingeschränkte Personen |
| **21** | **Farmstation** | Zieht aus `water`, `nutrients` und Energie `crops`, `fiber` und `herbs` und macht daraus `food`; keine Siedlung. | Verpflegung von Garnisonen und Flotten. | Standard, wenn bemannt |
| **22** | **Ausstatter** | Verkauf, Ankauf und Einbau von Waffen und Modulen für Schiffe der Klassen S und M, Nachladen; keine eigene Fertigung und kein Schiffbau. | Umrüsten militärischer Schiffe bis Klasse M. | Standard, wenn bemannt |
| **23** | **Manufaktur** | Luxusgüter aus eigenen Ketten: Edelbrand, Delikatessen, Parfüm, Mode, Schmuck, Holo-Kunst. | Keine eigene; versorgt Stäbe und Diplomatie. | Standard, wenn bemannt |

### Kardinalität und Zuständigkeit

- **Rolle 19:** Empfohlen wird genau ein autoritatives logisches Hauptquartier **je großer Fraktion**. Physische Außenstellen oder zusätzliche Gebäude erzeugen kein zweites fraktionsweites Zuständigkeitsregister.
- **Rolle 20:** Es gibt **genau eine autoritative logische Richtlinieninstanz je Sektor**. Redundante Gebäude oder eine Polizeistation erzeugen kein zweites Sektor-HQ und keine zweite Zollpolitik.
- **Rolle 17:** Polizeistationen sind lokale Ausführungsstellen. Sie können dem Sektorhauptquartier melden oder mit ihm gebündelt werden, besitzen aber keine eigene sektorweite Zoll- oder Jumpgate-Richtlinie.
- **Rolle 18:** Ein Flottenstützpunkt besitzt keine Sektorhoheit und doppelt Werft-, Depot- oder Arsenalfunktionen nicht stillschweigend.

## 3. Physische Bündel – keine zusätzlichen Rollen

| Bündel | Enthaltene Rollen | Verbindliche Abgrenzung |
|---|---|---|
| **Raffineriekomplex** | **3 + 4** | Ein gemeinsamer Standort mit zwei logischen Linien oder zwei getrennte Stationen. Rezepte, Inventare, Preise und Energie bleiben getrennt. Für `water + gas -> coolant` ist eine atomare reservoirübergreifende Reservierung oder ein interner Transfer nötig. |
| **Handels- und Logistikzentrum** | 1 + 6 | Markt und unpreislicher Transit bleiben getrennte Bestandsführungen; Passagiere sind Standarddienst, keine Terminalrolle. |
| **Industriekomplex** | 5 + 11 | Module sowie Waffen und Verbrauchsmaterialien auf getrennten Linien; das Handelskonzept schlägt getrennte Stationen vor. |
| **Werft-/Bergungskomplex** | 2 + 10 | Bau/Reparatur und Wrackdemontage bleiben getrennte Prozesse. |
| **Gaskomplex** | 8 + 4 | Gasankauf und Raffination bleiben getrennt und sind vom Raffineriekomplex 3 + 4 zu unterscheiden. |
| **Siedlungszentrum** | 13 + 1, optional 14 | `food`-Nachfrage, Markt und medizinische Versorgung können am selben Standort liegen. |
| **Sicherheitszentrum** | 20 + 17, optional 16/18 | Nur Rolle 20 besitzt die sektorweite Richtlinienhoheit; Polizei, Verteidigung und Flottenstützpunkt führen ausdrückliche Aufgaben aus. |
| **Flottenversorgungskomplex** | 18 + 2/7/11 | Der Stützpunkt koordiniert; die eigentlichen Werft-, Depot- und Nachladeleistungen kommen aus den ausdrücklich gebündelten Rollen. |

**Jumpgates sind keine eigene Stationsrolle.** Ihre physischen Endpunkte, Links, Transitregeln und die Zusammenarbeit mit Rolle 20 stehen in [Jumpgates und Sektorverbindungen](jumpgates.md).

## 4. Militärische Nutzung ohne Rollenvermischung

Die militärische Spalte beschreibt einen konkreten Unterstützungs- oder Einsatznutzen, nicht lediglich eine mögliche Selbstbewaffnung jeder Station. Insbesondere bleiben:

- **Rolle 16** für dedizierte stationäre Gebietsverteidigung und physische Blockaden zuständig,
- **Rolle 17** für lokalen Polizeivollzug,
- **Rolle 18** für Flottenbereitstellung und militärische Kommandos,
- **Rolle 19** für fraktionsweite Rahmenrichtlinien,
- **Rolle 20** für die einzige sektorweite Richtlinien- und Zollinstanz.

Rollen 16–19 erhalten nur ausdrücklich delegierte Ausführungs- oder Leserechte. Sie führen keine parallelen Zoll-, Maut- oder Berechtigungsregister. Langlebige Module werden installiert und nicht wie Munition verbraucht; Modulersatz erfolgt nur bei Schaden, Verlust oder ausdrücklich definiertem Verschleiß.

## 5. Jumpgate-Kontrolle durch das Sektorhauptquartier

Rolle 20 verwaltet je Sektor ein **versioniertes Richtlinienregister** für Sicherheit, Zoll, Jumpgate-Berechtigungen und Maut. Physische Jumpgate-Endpunkte besitzen stabile Endpunkt-IDs; ihre Verbindung besitzt eine separate Link-ID. Ladung, Abklingzeit, Kapazität und Auslastung bleiben Gate-Zustand und werden durch das Sektorhauptquartier nicht überschrieben.

Die genaue Transit- und Buchungsregel steht im [Jumpgate-Konzept](jumpgates.md). Kernpunkt: Das Ausgangs-HQ prüft Ausreise und Blockade und erhebt **genau eine Transitmaut**; das Ziel-HQ prüft Einreise und Zoll, erhebt aber keine zweite Transitmaut.

## 6. Umsetzung und Beweisgrenze

Dieser Katalog ist ein Zielbild, kein Umfangversprechen für den nächsten Slice. Der erste Handelsslice bleibt bei zwei Stationen mit vorhandenem `ore`/`alloy`, Credits, atomaren Preisangeboten und Pending Output. Neue Stationsmechaniken werden zuerst in der Simulation mit Headless-Tests spezifiziert und erst danach dargestellt.

Alle Stationsnamen, Rollen, militärischen Nutzungen, Passagierregeln und Zuständigkeitsmodelle sind Navpoint-Konzepte. Sie sind keine Behauptung über implementierte Navpoint-Funktionen oder über Interstellar Pilot. Die vorhandene Analyse-Coverage und ihre Runlogs werden durch dieses Dokument nicht verändert.
