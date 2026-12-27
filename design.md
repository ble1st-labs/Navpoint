# Navpoint – Game Asset Design

- **Dokumentstatus:** Designvorschlag und Arbeitsgrundlage für finale Game-Assets; noch keine Asset-Freigabe.
- **Umsetzungsstatus:** Die vorhandenen prozeduralen Low-poly-Modelle und der Modellviewer sind implementiert. Die in diesem Dokument beschriebenen finalen PBR-, LOD-, Animations-, VFX- und Audio-Assets sind **nicht** bereits umgesetzt.
- **Gestaltungsziel:** futuristisch, utilitarian und militaristisch – als industrielle Militärtechnik, nicht als Luxus-, Organic- oder Neon-Sci-Fi.
- **Verbindliche Formvorgabe:** Schiffe besitzen immer eine geschlossene Außenhülle (keine offenen Gitter-/Skelettkonzepte) und dürfen deutlich länger und gestreckter sein; militärische Schiffe erhalten eine klare Pfeilform. Hauler und Händler werden keine unbearbeiteten Rechteckklötze. Details und Ausnahmen stehen in Abschnitt 3.
- **Verbindliche Brücken-/Cockpit-Proportion:** Brücke oder Cockpit müssen zur Modellgröße passen. Jäger und leichte Scouts erhalten stromlinienförmige, tropfenförmige **Kampfjet-Cockpits (Bubble Canopy)** mit verglaster Haube und dünnen Bügeln direkt auf dem Rücken statt kastenförmiger Schiffsbrücken.
- **Verbindliche Rettungskapsel-Regel:** Bei Jägern und kleinen Schiffen ist das Cockpit selbst die Rettungskapsel. Größere Schiffe verwenden separate, bündig integrierte Kapseln. Angedockt und nach der Trennung bleibt jeweils eine geschlossene Hülle bestehen; Details stehen in Abschnitt 4.7 und [Rettungskapseln](docs/escape-capsules.md).
- **Verbindliche Kit-/Detail-Entscheidung:** Gemeinsames Core-Kit plus drei Familien-Kits und individuelle Hauptrümpfe/Signaturen, kein Einheitskit für alle Schiffe. Silhouette und Texturdetails haben Vorrang vor zusätzlicher Geometrie; Material-/Primitive-Reduktion hat Vorrang vor pauschaler Dreiecksreduktion. Details stehen in Abschnitten 4.1 und 7.
- **Verbindliche Turret-Zentrierung:** Auf kleinen Schiffen sitzen drehbare Türme mittig auf der Längsachse (`X = 0`).
- **Verbindliche Werftschiff-Regel:** Werftschiffe bauen an Werften; Reparatur- und Bergungsschiffe tragen externe Werkzeuge an Utility-Hardpoints auf einer geschlossenen industriellen Hülle (kein offenes Konzept).
- **Verbindliche Hardpoint-Integration:** Physische Aufnahmen werden vertieft und möglichst bündig in die Hülle eingesetzt, nicht als aufgeschraubte Außenringe oder Klotz-Anbauten ergänzt; Details in Abschnitten 4.2 und 5.1.
- **Verbindliche Spielentscheidung:** Mining-Laser zuerst, Bohrer später als kontaktbasiertes Spezialmodul und Gas über ein eigenes Scoop-System; Details in Abschnitt 4.6.
- **Beweisgrenze:** Dieses Dokument ändert keine Analyseaussagen und verlieht keinem Konzeptmodell den Status `implemented` oder `runtime_verified`.

## Verwandte Dokumente

- [Architektur und Simulationsgrenze](docs/architecture.md)
- [Vorhandener prozeduraler Modellkatalog](docs/procedural-model-catalog.md)
- [Schiffs-Designvorschläge und Stilfamilien](docs/ship-design-proposals.md)
- [Hardpoint-Empfehlung für Ober- und Unterseite](docs/ship-hardpoint-surface-recommendation.md)
- [Rettungskapseln und Cockpit-Trennmodule](docs/escape-capsules.md)
- [Schiffskonzepte](docs/ship-concepts.md)
- [Universelle Module, Waffen und Loadouts](docs/universal-loadouts.md)
- [Stationskatalog](docs/station-catalog.md)
- [Jumpgates und Sektorverbindungen](docs/jumpgates.md)
- [Performance-Messungen und A15-Baseline](docs/performance.md)
- [Repository- und Lieferregeln](AGENTS.md)

## 1. Ziele und Nicht-Ziele

### 1.1 Ziele

1. **Lesbare Silhouetten:** Schiffsklasse und Funktion sind bereits aus großer Entfernung erkennbar.
2. **Glaubwürdige Funktion:** Panzerung, Triebwerke, Radiatoren, Sensoren, Fracht und Waffenaufnahmen erklären die Form des Objekts.
3. **Modularität:** Gemeinsame Rahmen, Panzerplatten, Triebwerke, Sensoren und Waffenaufnahmen werden über viele Assets wiederverwendet.
4. **Simulationsnähe:** Hardpoints, Muzzles, Turret-Pivots und Docking-Ports entsprechen den vorhandenen Simulationsdefinitionen.
5. **Tauglichkeit für mobile Geräte:** Materialien, Draw Calls, LODs und Transparenz werden für das Samsung Galaxy A15 bewusst budgetiert.
6. **Reproduzierbarkeit:** Jedes Asset besitzt eine nachvollziehbare Quelle, einen Generator oder Exportweg, eine Lizenz und prüfbare Metadaten.

### 1.2 Nicht-Ziele

- Keine kopierten Schiffe, Waffen, Logos, Texturen oder Sounds aus bestehenden Franchises.
- Keine dekorativen Details ohne funktionale Aufgabe oder Beitrag zur Silhouette.
- Keine stillschweigende Erfindung fehlender Hull-, Masse-, Energie- oder Klassenbudgets.
- Keine Finalisierung aller 61 aktuellen Katalogeinträge, bevor Stil, Pipeline und Performance an einem Vertical Slice geprüft sind.
- Keine Vermischung von Viewer-Geometrie mit neuen Spielmechaniken.

## 2. Gestaltungsleitbild

### 2.1 Designprinzipien

| Prinzip | Konkrete Umsetzung |
|---|---|
| **Form folgt Funktion** | Triebwerke sitzen am Heck, Radiatoren an wärmekritischen Baugruppen, Sensoren mit freiem Sichtfeld, Fracht nahe dem Schwerpunkt |
| **Utility vor Dekoration** | Wartungsklappen, Austauschpanels, standardisierte Verbinder, sichtbare Befestigungen und Zugriffswege |
| **Militärische Robustheit** | Geschichtete Panzerung, geschützte Triebwerkssektionen, Turmdrehkränze und verstärkte Waffenrahmen |
| **Futuristische Technik** | Kompakte Impuls- oder Fusionstriebwerke, Magnetverschlüsse, aktive Kühlung und zurückhaltende Energieanzeigen |
| **Klassenlesenbarkeit** | Jede Klasse besitzt eine eigene Hauptsilhouette; Details dürfen diese nicht verwaschen |
| **Zurückhaltende Wirkung** | Emissive und Warnfarben markieren Funktionen und Gefahren, nicht dauerhafte Neonverkleidung |

### 2.2 Farbpalette

Die folgenden Werte sind die abgestimmte Materialpalette für Graybox- und Materialreviews (`scripts/blender/components.py`), optimiert für Kontrast vor dunklem Weltraumhintergrund (keine bereits gerätetesteten Endwerte).

| Rolle | Farbwert | Verwendung |
|---|---|---|
| Gunmetal | `#4C5660` | Strukturen, Rahmen und Standardpanzerung |
| Dark Steel | `#232A31` | Tiefe Baugruppen, Triebwerksgehäuse und Fugen |
| Military Olive | `#5B644C` | Alternative Fraktions- oder Tarnlackierung |
| Utility Sand | `#8A8271` | Arbeits- und Versorgungsschiffe (Konzeptrolle) |
| Warm Grey | `#C4C6BF` | Hellere Panels und Beschriftungsträger |
| Hazard Orange | `#E07E20` | Gefahrenbereiche, Arbeitsarme, Mining-Schutzbügel und Rettungsmarkierungen |
| Engine Cyan | `#5AD2F2` | Triebwerke und klar maskierte Energieanzeigen |
| Utility Blue | `#5282B8` | Utility-, Sensor- und wartungsbezogene Kennzeichnungen |
| Sensor / Canopy Glass | `#1F5B78` | Opakes, getöntes Hochglanzglas (Roughness `0.14`, kein Alpha-Overdraw) |
| Hostile Red | `#D94B4B` | Feindmarkierungen und kritische Warnsysteme (Konzeptrolle) |

Fraktionsfarben sollen bevorzugt als Lackpanels, Streifen und Beschriftungen erscheinen. Das gesamte Schiff nicht für jede Fraktion neu modellieren.

### 2.3 Materialien und Oberflächen

| Material | Startrichtung | Gestaltungshinweis |
|---|---|---|
| Gepanzerte Lackflächen | Überwiegend nicht metallisch wirkend, mittlere bis hohe Rauheit | Große, ruhige Panels; Abnutzung an Kanten und Verschraubungen sparsam einsetzen |
| Blankes Metall | Metallisch, mittlere Rauheit | Rahmen, Düsen, Arbeitsarme und unlackierte Verschleißzonen |
| Dunkel beschichtete Baugruppen | Dunkle BaseColor, kontrollierte Reflexionen | Triebwerks- und Waffentechnik nicht durchgehend spiegeln |
| Gummi und Dichtungen | Nicht metallisch, sehr rau | Docking-Kragen, Schwingungsdämpfer und Kabeldurchführungen |
| Emissive Technik | Kleine, klar maskierte Flächen | Triebwerkskerne, Sensoren und Statusleuchten; keine großflächigen Neonpanels |
| Glas und Sensoren | Kontrollierte Reflexion und Emission | Nur für Cockpits, Sensoroptik und Anzeigen mit funktionaler Begründung |

Abnutzung entsteht bevorzugt an Kanten, Wartungsöffnungen, Docking-Kontakten und Triebwerksnähe. Gleichmäßig verteiltes Rauschen über das gesamte Schiff vermeiden.

### 2.4 Markierungen und Beleuchtung

- Fiktive Fraktionskennungen, Seriennummern, Wartungsdatum und kurze Funktionsbeschriftungen verwenden.
- Warnstreifen nur an tatsächlich gefährlichen oder sich bewegenden Baugruppen einsetzen.
- Reale staatliche oder politische Hoheitszeichen nicht unverändert übernehmen.
- Neutrales Schlüssellicht, kühles Kantenlicht und eine schwache Umgebungsaufhellung als Ausgangsbasis für Preview-Render verwenden.
- Emissive Materialien im Viewer bei gleicher Beleuchtung prüfen; ein Modell darf nicht nur durch seine Leuchtflächen lesbar sein.

## 3. Silhouetten nach Schiffsklasse

Die folgenden Regeln geben den Klassen ein gemeinsames visuelles Vokabular, ohne jedes Schiff als Unikat zu behandeln.

| Klasse | Hauptsilhouette | Funktionale Details | Hardpoint- und Funktionslesbarkeit |
|---|---|---|---|
| **Standard** | Gestreckter Rumpf mit pfeilförmig zulaufender Nase, tragender Mittelstruktur, geschlossener Hülle und sichtbarem Heck | Modulare Panzerpanels, zwei Triebwerksgruppen, wartbare Seitenteile | Feste Aufnahmen sind bündig in Bug/Flügel eingelassen; der Turm sitzt mittig (`X = 0`) auf dem Rücken |
| **Scout** | Lange, leichte Pfeilform mit großem Heckantrieb und flachem, integriertem Cockpit | Minimale Panzerung, große Sensoren, kleine Radiatoren | Hohe Beschleunigung und geringe Masse; der Turm sitzt mittig (`X = 0`) |
| **Hauler** | Gestreckter, strömungsgeglätteter Frachtkörper statt Rechteckklotz mit konzentriertem vorderem Arbeitsbereich | Containerracks, Ladeklappen, geschützte Triebwerke | Frachtfunktion dominiert; Verteidigungsturm mittig (`X = 0`), sekundär |
| **Bauschiff** | Geschlossener, schwerer industrieller Rumpf (kein offenes Rahmen-/Skelettkonzept) | Geschützte Außenpanzerung, externe Kräne, Reparatur-/Bergungsarme und Modulanschlüsse | Externe Werkzeuge hängen sichtbar an Utility-Hardpoints; Werftschiffe bleiben funktional für Werft- und Wartungsaufgaben |
| **Jäger** | Ausgeprägte gepanzerte Pfeilform mit zulaufender Nase, flachem Cockpit/Canopy und starkem Heck | Kleine Tragflächen, große Triebwerke, wenige wartbare Panels | Keine überdimensionierte Schiffsbrücke; Vorderwaffen und Triebwerksachse bilden eine klare Linie |
| **Händler** | Gestreckter Transportkörper mit modularen Anordnungen statt unbearbeitetem Rechteckklotz | Container, Ladearme, Navigations- und Kommunikationsantennen | Fracht und Utility haben Vorrang vor Waffenoptik |
| **Schürfschiff** | Gestreckter Arbeitsbug mit Laser-Emitter, Sammler oder späterem Bohrer und voluminösem Heck | Erzbehälter, Förderwege, Staub- und Strahlenschutz | Mining- und Utility-Aufnahmen sind unmittelbar erkennbar |
| **Multiklass** | Gestreckter neutraler Grundrahmen mit standardisierten Wechselsektionen | Sichtbare Wechselverschlüsse und alternative Modulräume | Unterschiedliche Konfigurationen bleiben am selben Grundrumpf erkennbar |
| **Fregatte** | Lange Pfeilform mit geschichtetem Rumpf, Sensor- und Kommandoaufbau | Panzergürtel, Radiatoren, mehrere versorgte Baugruppen | Feste und drehbare Waffen sind entlang des Rumpfs verteilbar |
| **Korvette** | Wendiger Eskortenrumpf in klarer Pfeilform statt breitem Block | Kurze Panzerplatten, wendige Triebwerksanordnung | Point Defense und kurze Reichweiten sind optisch nachvollziehbar |
| **Kanonenboot** | Pfeilförmig zulaufender, verbreiterter Waffenrahmen mit dominanter Hauptwaffe | Rückstoßstrukturen, Missile-Racks und Munitionszuführungen | Glaskannone und Missile-Launcher besitzen unterschiedliche Silhouetten |
| **Tankschiff** | Gestreckte zylindrische oder kapselförmige Tanks mit schmalem Kontrollbereich | Tanks, Pumpen, Leitungen und thermische Abgrenzungen | Utility und Fracht dominieren; Panzerung schützt kritische Sektionen |
| **Träger** | Lange, pfeilförmig zulaufende Start- und Landeplattform mit kompaktem Brückenaufbau | Aufzüge, Fangsysteme, Hangaröffnungen und Versorgungsarme | Startbereich bleibt frei von unnötigen Aufbauten |
| **Zerstörer** | Massiver, langer Pfeilrumpf mit nach vorn konzentrierter Kampfstruktur | Schwere Panzerung, große Energieversorgung und schwere Waffenrahmen | Hauptbatterie und Begleitwaffen sind klar getrennt |
| **Minenabwehr** | Gestreckte Sensor- und Arbeitsplattform mit pfeilförmigem Bug und geschützten Suchsystemen | Minensuchgeräte, Räumsysteme und Utility-Ausleger | Utility- und Defense-Funktionen sind vorrangig sichtbar |

### 3.1 Individuelle Schiffs-Designvorschläge (alle 33 Katalogeinträge)

Jedes Schiff kombiniert wiederverwendbare Module aus Abschnitt 4.1 mit 1–2 eigenen Signatur-Baugruppen, damit alle 33 Schiffe aus der Ferne unverwechselbar bleiben und zugleich performant auf schwachen Android-Geräten (z. B. Crosscall Core-M6 / Adreno 613, Galaxy A15 / Mali-G57 MC2) laufen. Alle übrigen Concept-Einträge bleiben bis zur eigenen Umsetzung reine Designvorschläge (`CatalogProposal`), ohne Simulationswerte zu erfinden. Beim bereits integrierten Schürfer ist das Viewermodell weiterhin `Concept`; ausschließlich seine vier Hardpoint-Transforms referenzieren als benannte Ausnahme exakt `MINER_HARDPOINTS`. Das ist keine Hochstufung des Modells und keine zusätzliche Modul- oder Runtime-Freigabe.

| ID / Name | HP | Baukasten-Kern | Einzigartiges Silhouetten-Merkmal & bündige Hardpoint-Lage | Mobile-Ziel (LOD0) |
|---|---|---|---|---:|
| `ship.m2.standard` **Standard** | `2F·1T` | `K-BOW-A`, `K-BRG-LOW`, `K-WING-SW`, `K-ENG-BOX`, `K-RAD` | Kompakter Allzweck-Keil mit flacher Bunkerbrücke und niedriger Heckflosse; `F0` bündig im Bug, `F1` bündig an der Steuerbord-Flügelspitze (`X=13.5`), `T0` versenkt auf `X=0`. | ~3.500 |
| `ship.m2.scout` **Scout** | `1F·1T` | `K-BOW-A`, `K-CANOPY`, `K-WING-SW`, `K-ENG-POD` (×2), `K-FIN` | Langer Nadel-Pfeil mit geschlossenen Sichelflügeln **ohne aufgesetzte Rechteckpaneele**, integrierter Cockpit-Rettungskapsel mit opaker Bubble-Canopy und Zwillingsdüsen; `F0` im Nasenkegel, `T0` flach im Rückgrat (`X=0`). | ~2.800 |
| `ship.m2.hauler` **Hauler** | `1T` | `K-BOW-B`, `K-BRG-LOW`, `K-CARGO` (×8), `K-ENG-POD` (×2) | Gestreckter 66u-Frachter mit spitzem Arbeitsbug und 4 Container-Kapseln je Flanke; `T0` bündig auf glattem Rückendeck (`X=0`). | ~6.500 |
| `ship.concept.01.werft` **Werft** | `1T·4U` | `K-BOW-B`, `K-BRG-LOW`, `K-ENG-POD` (×2), `K-HP-U` (×4) | Geschlossenes fliegendes Trockendock-Deck mit massivem Portal-Brückenkran (Kastenprofile, kein Drahtgitter); `T0` auf Brücken-Rückenblock, `U0–U1` am Oberdeck, `U2–U3` an seitlichen Schultern. | ~7.500 |
| `ship.concept.02.reparaturwerft` **Reparaturwerft** | `2T·3U` | `K-BOW-B`, `K-BRG-LOW`, `K-ENG-POD` (×2), `K-HP-U` (×3) | Verbreiterter Werkstatt-Rumpf mit massiven Seiten-Bolstern und Front-Arbeitsplattform; `T0–T1` bündig auf zentralem Schutzdeck, `U0` vorn, `U1–U2` in stabilen Seiten-Bolstern. | ~7.800 |
| `ship.concept.03.bergungswerft` **Bergungswerft** | `1T·4U` | `K-BOW-C`, `K-BRG-LOW`, `K-ENG-POD` (×2), `K-HP-U` (×4) | Massiver, geschlossener Wrack-Zangen-Bug + schwere Heck-Sponsons als Schrottbunker; `T0` mittig auf Oberdeck, `U0–U1` innen an Bug-Zangen, `U2–U3` an Bug-Schultern. | ~7.500 |
| `ship.concept.04.sturmpfeil` **Sturmpfeil** | `2F·2M` | `K-BOW-A`, `K-CANOPY`, `K-WING-SW`, `K-ENG-POD` (×2) | Schwerer Jagdbomber-Keil mit breitem Schulteransatz und negativ gepfeilten Stummelflügeln; `F0–F1` in Bug-Wangen, `M0–M1` halbversenkt an Flügelwurzeln. | ~3.000 |
| `ship.concept.05.pfeil` **Pfeil** | `2F` | `K-BOW-A`, `K-CANOPY`, `K-WING-SW`, `K-ENG-POD` (×2), `K-FIN` | Ultraleichter Abfang-Delta mit flachem V-Leitwerk und eng anliegenden Zwillingsdüsen; `F0–F1` eng links/rechts der Nadelspitze. | ~2.400 |
| `ship.concept.06.spaehpfeil` **Spähpfeil** | `1F·2U` | `K-BOW-A`, `K-CANOPY`, `K-WING-SW`, `K-ENG-POD` (×1 groß) | Langstrecken-Aufklärer mit großem Einzel-Triebwerk, abgewinkelten Winglets und flachem Sensorgrat; `F0` unter/in der Nase, `U0–U1` bündig in Flügel-/Flanken-Pods. | ~2.800 |
| `ship.concept.07.karawane` **Karawane** | `2T·6U` | `K-BOW-B`, `K-BRG-LOW`, `K-CARGO` (×6), `K-ENG-POD` (×4) | Gegliederter Schwerlast-Zug mit 3 abgestuften Fracht-Sektionen unter Panzerspangen und 4er-Heckblock; `U0–U5` 3×2 seitlich, `T0–T1` auf Bug-Deck und Heck-Brücke (`X=0`). | ~8.000 |
| `ship.concept.08.kontor` **Kontor** | `1T·2U` | `K-BOW-B`, `K-BRG-LOW`, `K-CARGO` (×2), `K-ENG-POD` (×2) | Kompakter Küstenfrachter mit hochgesetzter Heck-Brücke und tiefem Arbeits-Mitteldeck; `U0–U1` als 2 Containerbuchten vor der Brücke, `T0` auf Brückendach (`X=0`). | ~4.500 |
| `ship.concept.09.kurier` **Kurier** | `1T·1U` | `K-BOW-A`, `K-CANOPY`, `K-WING-SW`, `K-CARGO` (×1), `K-ENG-POD` (×2 groß) | Gestreckter Hochgeschwindigkeits-Kurierjet mit übergroßen Triebwerksgondeln; `U0` als bündiger Bauch-Tresor-Pod, `T0` mittig hinter Cockpit (`X=0`). | ~2.800 |
| `ship.concept.10.vermessungsstern` **Vermessungsstern** | `1T·4U` | `K-BOW-A`, `K-BRG-LOW`, `K-ENG-POD` (×2), `K-RAD` | Asymmetrisches Forschungs-/Kartografieschiff mit stabilem Dorsal-Sensor-Querbalken (Utility-Blue); `U0–U1` an Bug-Flanken, `U2–U3` am Sensorbalken, `T0` vor Heckantrieb. | ~4.800 |
| `ship.concept.11.schuerfer` **Schürfer** | `1T·3U` | `K-BOW-C`, `K-BRG-LOW`, `K-CARGO` (Silos), `K-RAD`, `K-ENG-POD` (×2) | Erz-Katamaran mit Staubschild, zentralem Erz-Einzugskanal und gedrungenem Silo-Heck; `U0–U2` im Dreieck um den Bug-Einzug, `T0` auf Heck-Bunker. | ~5.200 |
| `ship.concept.12.gassammler` **Gassammler** | `1T·3U` | `K-BOW-B`, `K-BRG-LOW`, `K-TANK` (×3), `K-RAD`, `K-ENG-POD` (×2) | Breiter Ram-Scoop-Einlass-Diffusor vorn, Verdichter-Kragen und 3 lange Drucktanks dahinter; `U0–U2` bündig am vorderen Scoop-Kragen, `T0` auf Heck-Kabine. | ~5.400 |
| `ship.concept.13.wechselwerk` **Wechselwerk** | `4E` *(4F/4T)* | `K-BOW-A`, `K-BRG-LOW`, `K-ENG-BOX` (×2), `K-RAD`, `K-HP-E` (×4) | Symmetrischer Doppel-Holm-Kampfrahmen mit zwei parallelen Waffen-Sponsons; exakt 4 `K-HP-E`-Buchsen (je 2 pro Sponson) mit freiem Vorwärts- und 360°-Schussfeld. | ~4.600 |
| `ship.concept.14.allrounder` **Allrounder** | `1F·1T·3U` | `K-BOW-B`, `K-BRG-CIT`, `K-CARGO`, `K-ENG-POD` (×2) | Gestreckter Keilrumpf mit 3 deutlich abgesetzten Kassetten-Wechselbuchten (`U0–U2` links, rechts, dorsal); `F0` unter dem Bug, `T0` hinter kompakter Brücke. | ~4.800 |
| `ship.concept.15.dauerwache` **Dauerwache** | `2F·2T·3U` | `K-BOW-A`, `K-BRG-CIT`, `K-ENG-POD` (×3), `K-RAD` | Klassische Langstrecken-Pfeilfregatte mit Versorgungs-Mittelbau und 3er-Heckantrieb; `F0–F1` in Bug-Kasematten, `T0–T1` gestuft auf `X=0`, `U0–U2` im Mittelbau. | ~7.200 |
| `ship.concept.16.tiefenjaeger` **Tiefenjäger** | `2F·1T·2M·2U` | `K-BOW-A`, `K-BRG-CIT`, `K-ENG-BOX` (×2), `K-FIN` (Ventral-Kiel) | Schmaler U-Boot-Jäger mit markanter gepanzerter Ventral-Kielflosse; `F0–F1` im scharfen Bug, `M0–M1` seitlich mittschiffs, `T0` hinten dorsal, `U0–U1` in Bug-Kiel/Heck. | ~7.000 |
| `ship.concept.17.konvoischild` **Konvoischild** | `2T·2M·2U` | `K-BOW-A`, `K-BRG-CIT` (Radarpyramide), `K-ENG-POD` (×2), `K-RAD` | Breitschultrige Aegis-Eskortfregatte mit achteckigem Radar-Aufbau; `M0–M1` auf breitem Vorderdeck, `T0–T1` auf erhöhten Schulter-Sponsons, `U0–U1` an Radar-Sockel/Heck. | ~7.400 |
| `ship.concept.18.kuestenschwarm` **Küstenschwarm** | `1T·4M·1U` | `K-BOW-A`, `K-BRG-LOW`, `K-ENG-POD` (×2) | Kurzer, breiter Schnellboot-Keil mit abgewinkelten Schulter-Wangen; `M0–M3` 2×2 bündig an den Flanken, `T0` auf Brücken-Heck, `U0` im Heck-Bauch. | ~4.400 |
| `ship.concept.19.kuestenspeer` **Küstenspeer** | `2F·1T·1U` | `K-BOW-A`, `K-CANOPY` (2-Sitzer), `K-WING-SW`, `K-ENG-POD` (×2) | Schmaler, gestreckter Speer-Keil mit langer Zweisitzer-Canopy und Kurz-Canards; `F0–F1` entlang der Speer-Nase, `T0` hinter Cockpit (`X=0`), `U0` vor Antrieb. | ~3.800 |
| `ship.concept.20.tarnessel` **Tarnessel** | `1F·1T·2U` | `K-BOW-A` (facettiert), `K-BRG-LOW`, `K-ENG-BOX` (abgeschirmt) | Facettiertes Stealth-Dreieck mit einheitlichen Knickschott-Winkeln ohne abstehende Flossen; `F0` bündig im Bug, `T0` tief versenkt im Rücken, `U0–U1` in Seiten-Facetten. | ~3.600 |
| `ship.concept.21.glaskanne` **Glaskanne** | `4F·1T·2M` | `K-BOW-C`, `K-CANOPY`, `K-ENG-BOX` (klein), `K-RAD` (groß) | Gepfeilter Doppel-Gabel-Waffenrahmen um minimalen Cockpit-Kern + große offene Radiatoren; `F0–F3` paarig in den vorderen Waffenholmen, `M0–M1` außen an Wurzeln, `T0` hinter Cockpit. | ~4.600 |
| `ship.concept.22.salve` **Salve** | `1T·6M` | `K-BOW-A` (kurz), `K-BRG-LOW` (minimal), `K-ENG-BOX` (klein) | Fächerförmige Pfeilspitzen-Raketenbatterie mit minimalistischem Heckantrieb; `M0–M5` als 3×2 gestaffelte Fächer-Buchten auf beiden Schultern, `T0` mittig vor Heck. | ~4.400 |
| `ship.concept.23.aussenpostentank` **Außenpostentank** | `2T·6U` | `K-BOW-B`, `K-BRG-LOW`, `K-TANK` (×6), `K-ENG-POD` (×2) | Breites Depot-Schiff (Tri-Barrel-Großtank-Cluster mit Quer-Spanten); `U0–U5` 3×2 massive Transfer-/Andockbuchten an Flanken, `T0–T1` an Bug- und Heck-Schutzschild (`X=0`). | ~7.600 |
| `ship.concept.24.tanker` **Tanker** | `2T·4U` | `K-BOW-A`, `K-BRG-LOW`, `K-TANK` (×2 lang), `K-ENG-POD` (×3) | Schneller Flotten-Versorger mit 2 langen Tank-Röhren an schlankem Pfeil-Rückgrat + Transfer-Schultern mittschiffs; `U0–U3` 2×2 seitlich mittschiffs, `T0–T1` vorn/hinten. | ~6.800 |
| `ship.concept.25.kronentraeger` **Kronenträger** | `4T·8U` | `K-BOW-A`, `K-BRG-ISL` (Steuerbord), `K-HANGAR` (×3), `K-ENG-BOX` (×4) | Klassischer Flotten-Flugdeck-Träger mit pfeilförmigem Oberdeck und Steuerbord-Insel; `T0–T3` an 4 Eck-Sponsons unter Deckkante, `U0–U1` große Hangartore, `U2–U7` seitliche Galeriebuchten. | ~10.500 |
| `ship.concept.26.landungsfalke` **Landungsfalke** | `2T·6U` | `K-BOW-C` (Bug-Rampe), `K-BRG-ISL` (hinten), `K-HANGAR` (×2), `K-ENG-BOX` (×3) | Gepanzerter amphibischer Sturm-Dockträger mit zweiflügeliger Bug-Sturmschleuse (ohne offenes Ober-Flugdeck); `U0–U1` Bug-/Seiten-Abwurfbuchten, `U2–U5` Flanken, `T0–T1` diagonal. | ~9.200 |
| `ship.concept.27.luftschild` **Luftschild** | `2F·2T·4M·2U` | `K-BOW-A`, `K-BRG-CIT` (AESA-Pyramide), `K-ENG-BOX` (×4), `K-RAD` | Flächen-Luftabwehr-Zerstörer mit dominanter Feuerleit-Pyramide und langem Vorderdeck-VLS-Feld; `M0–M3` 2×2 auf Vorderdeck, `T0–T1` vor/hinter Zitadelle, `F0–F1` Bug-Flanken, `U0–U1` Mittelschiff. | ~9.800 |
| `ship.concept.28.sturmgeleit` **Sturmgeleit** | `4F·2T·2M·2U` | `K-BOW-A` (Doppel-Keil), `K-BRG-CIT` (geduckt), `K-ENG-BOX` (×4), `K-RAD` | Schwerer Angriffs-Breitkeil mit 2×2 terrassierten Bug-Batterien (`F0–F3`); `M0–M1` in Schulter-Wangen, `T0–T1` auf Heck-Flanken, `U0–U1` hinter geduckter Gefechtsbrücke. | ~10.200 |
| `ship.concept.29.minengeleit` **Minengeleit** | `2T·4U` | `K-BOW-B` (Räum-Pflug), `K-BRG-CIT`, `K-ENG-POD` (×2 außen) | Breiter Routen-Räumer mit nach vorn gepfeilten Räum-Schultern und Bug-Abweiser; `U0–U1` vorn außen, `U2–U3` am Heck-/Schulter-Rahmen, `T0–T1` mittig vorn/Brücke. | ~4.800 |
| `ship.concept.30.minenjaeger` **Minenjäger** | `1T·4U` | `K-BOW-C` (Sensor-Bug), `K-BRG-LOW`, `K-ENG-POD` (×2) | Schmaler Präzisions-Katamaran-Kopf mit tiefer Unterrumpf-Optik-Wanne; `U0–U1` im Doppelbug + Bauch-Wanne, `U2–U3` flankierende Neutralisationsbuchten, `T0` hinten auf Brücke. | ~4.600 |

## 4. Modulare Asset-Familien

### 4.1 Hybrid-Kit: Core, Familien und Signaturen

Für die 33 Schiffe ist verbindlich ein Hybrid aus gemeinsamem Core-Kit, drei Familien-Kits (**U/B/G**) und individuellen Hauptrümpfen mit ein bis zwei Signatur-Baugruppen – nicht ein einheitliches Kit für alle. Waffen verwenden den separat beschriebenen Waffen-Baukasten und werden nicht in die Schiffsfamilien U/B/G gezwungen. Gemeinsame Schnittstellen senken Produktionsaufwand und Materialwechsel; unterschiedliche Hauptrümpfe und Signaturen verhindern austauschbare Silhouetten. Im Runtime-Export werden statische Teile nach Material zusammengeführt. Separate Kinder bleiben für bewegliche Pivots, montierbare Waffen, aktive Utility-Arme und Kapseln mit aktiver Trennfunktion erhalten.

**Core-Kit (20 Kernmodule, plus Familien- und Erweiterungsmodule unten):**
- **Bug & Hülle:** `K-BOW-A` (Pfeilnase S/M/L), `K-BOW-B` (Industrie-/Rammbug M/L), `K-BOW-C` (gespaltener Zangen-/Katamaran-Bug S/M/L)
- **Kommando:** `K-CANOPY` (Kampfjet-Bubble-Canopy, opakes Glanzglas), `K-BRG-LOW` (flacher Kommandobunker), `K-BRG-CIT` (gestufte Gefechts-Zitadelle), `K-BRG-ISL` (asymmetrische Träger-Insel)
- **Antrieb & Struktur:** `K-ENG-POD` (Triebwerksgondel S/M/L), `K-ENG-BOX` (gepanzerter Rechteck-Vektorantrieb S/M/L), `K-RAD` (massive Kühlrippen-Bank), `K-WING-SW` (gepfeilte Tragfläche), `K-FIN` (niedrige Stabilisator- oder Kielflosse)
- **Nutzlast:** `K-CARGO` (ISO-Frachtcontainer im Schutzrahmen), `K-TANK` (zylindrischer Drucktank), `K-HANGAR` (Start-/Schleusen-Segment)
- **Bündige Hardpoints:** `K-HP-F` (Fixed-Waffenmulde), `K-HP-T` (eingelassener Drehkranz), `K-HP-M` (versenkte Raketenbucht), `K-HP-U` (Utility-Andockbucht), `K-HP-E` (universelle Wechselbucht für Wechselwerk)

**Familien- und Erweiterungsmodule (20 neue Module, `scripts/blender/ship_kit.py`):** Die Module sind geschlossene Volumenkörper ohne Alpha und ohne Gitterstäbe; Zuordnung pro Schiff in `scripts/blender/ship_proposals.py` und [Schiffs-Designvorschläge](docs/ship-design-proposals.md).
- **Bug & Panzerung:** `K-BOW-SPEAR` (spitzer Speerbug mit Sensornadel), `K-BOW-BLADE` (flacher Klingenbug), `K-BOW-RAM` (stumpfer Rammbug mit Hörnern), `K-BOW-FORK` (Gabelbug um dunklen Kanal), `K-BOW-BEAK` (abgesenkter Hakenbug), `K-GLACIS` (geneigte Bugpanzerplatte), `K-DORSAL-SPINE` (Rückenkamm), `K-TRENCH-RUN` (Rückengraben mit Rippen)
- **Flächen:** `K-WING-DELTA` (Deltaflügel mit Kerbe), `K-WING-SICKLE` (Sichelflügel mit Vorwärtshaken), `K-CANARD` (Vorderruder)
- **Antrieb:** `K-ENG-RING` (Ringtriebwerk mit schwebendem Kern), `K-ENG-QUAD` (Vierfachdüsenblock mit Kühlrippen)
- **Sensorik:** `K-SENS-DISH` (Schüssel auf Mast), `K-SENS-ORB` (Sensorkugel mit Äquatorband)
- **Arbeitstechnik:** `K-CRANE-ARCH` (geschlossener Portalkran), `K-CLAMP-CLAW` (Bergungsklaue), `K-VENT-STACKS` (Abgasschlote), `K-PIPE-BUNDLE` (externe Rohrbündel), `K-POD-OUTRIGGER` (Gondel an Pylon)
- **Neue Materialien:** Utility Sand, Rost, Signalgelb, Kampfstahl, Feindrot, Perlweiß, Tiefviolett und Smaragd (`components.PALETTE`) für die Stilfamilien U, B und G.

**Waffen-Baukasten (8 Kernmodule):**
- `W-BASE-F` (flache Schienen-Montageplatte), `W-BASE-T` (Drehkranz + Yoke-/Kalotten-Lager), `W-BASE-M` (Schwenk-Pylon / gepanzerte Batterie-Wiege), `W-CAP` (Kondensator-Pack), `W-RAD` (Kühlrippen-Kassette), `W-OPT` (Ziel-/Radom-/AESA-Optik), `W-REC` (mechanische Rückstoß-Wiege & Munitionskassette ohne Glow), `W-IND` (industrieller Schutzbügel / Staubschild in Hazard-Orange)

Neue Schiffe und Waffen verwenden Core-Module nur dort, wo Funktion und Schnittstelle tatsächlich gleich sind. Hauptrümpfe, Bug-/Flügelformen und ein bis zwei Signatur-Baugruppen bleiben schiffsspezifisch; Varianten derselben Klasse dürfen Basismodule teilen. **Kein Schiff besteht ausschließlich aus Core-Kit-Teilen.** Die Familien U/B/G erhalten eigene Formvarianten innerhalb desselben Schnittstellen- und Materialsystems.

**Detailhierarchie:** Geometrie dient Silhouette und Funktion. Trimsheet, Normal Map, ORM und Decals übernehmen Panels, Verschleiß und Kleinteile; Emissive bleibt funktional und sparsam. LOD0 trägt Hero-Detail, LOD1 reduziert Baugruppen und LOD2 erhält eine gezielt gestaltete Klassensilhouette statt bloßer Dezimierung.

### 4.2 Schiffsbasismodelle

- Physische Hardpoint-Aufnahmen werden vertieft und möglichst bündig in die Schiffshülle eingesetzt. Hüllenpaneele umschließen die Öffnung; eingelassene Rahmen, Führungsschienen oder Klemmbacken, Anschlüsse und Slew-Lagerkränze machen die Funktion ohne Debugfarben erkennbar. Aufgeschraubte Außenringe oder klotzartige Anbauten sind nicht die Zielform.
- Bunte Debug-Marker bleiben separate Viewer-/Gizmo-Elemente und werden nicht dauerhaft in finale Hull-Meshes eingebacken.
- Schiffsbasismodelle enthalten **keine montierten Waffen**, Muzzles oder Projektile.
- Wechselbare Konfigurationen verwenden denselben Grundrahmen und klar dokumentierte Alternativmodule.

### 4.3 Waffenmodelle

Waffen werden als eigene Hierarchien mit Mount-, Pivot- und Muzzle-Frames geliefert.

**Verbindliche Regel gegen bloße Lauf-Veränderung:** S/M/L bedeutet **weder** uniforme Skalierung **noch** bloßes Hochzählen von Rohren („1 Lauf → 2 Läufe → 4 Läufe“ auf demselben Block). Jede der neun dokumentierten Familien besitzt eine eigene funktionale Grundsilhouette, und **zwischen S, M und L wechselt jeweils die konstruktive Bauform** (Gehäuse, Lagerung, Kühlung, Energie-/Munitionszufuhr und Sensorik):

| Familie (Mount) | S (Kompakt-Bauart) | M (Mittlere Bauart) | L (Schwere Bauart) |
|---|---|---|---|
| **Fixed Pulse 1** (`F`) | **H40:** flache Einbau-Kassette ohne Überstand; **H50 (`fixed_pulse`):** gepanzerter Standard-Impulsblock mit Rücken-Kühlkörper | **Spalt-Kondensator-Emitter:** gepanzerte Seiten-Backen um offene Energieführung + Heck-Kondensatoren | **Linear-Impulsschiene:** segmentiertes 3-Brücken-Magnetjoch auf Stützbett + doppelte Kondensator-Trommeln |
| **Turret Pulse 1** (`T`) | **H70 (`turret_pulse`):** flache facettierte **Kalotten-Kanzel** mit bündigem Impuls-Schnabel | **Offener Gabel-Wiegenturm (Yoke Mount):** zwei massive Lagerarme, frei schwenkende Wiege, Heck-Gegengewicht & Ober-Optik | **Gepanzerter Kasematt-Geschützturm:** breiter Schrägpanzer-Turm mit seitlichen Radiator-Flügeln, seitlichem Feuerleit-Dom & eingelassener Zwillings-Terrassen-Stirn |
| **Defense Pulse 1** (`T, Def`) | **Pilzkopf-Verteidigungskapsel:** geschlossene 360°-Schutzhaube mit umlaufendem Sensorring | **Gepanzerter Schildturm:** V-förmiger Front-Panzerungsschild + zwei seitliche Dauer-Wärmetauscher | **Zitadellen-Abwehrturm:** schwerer achteckiger Panzer-Sockel mit abgesetzter Überkopf-Sensorbrücke |
| **Point Defense 1** (`T, Def`) | **Optik-Kugel-CIWS:** kleine Doppel-Gabel mit dominanter Tracking-Kugeloptik neben ultrakurzem Schnellfeuer-Emitter | **Radom-Turm-CIWS (Phalanx-Typ):** aufrechter zylindrischer Radar-Dom über kompakter Schwenk-Wiege | **AESA-Flächenradar-Batterie:** zwei schräg gestellte Phased-Array-Radarwangen + zentraler Kurz-Emitter mit Heck-Kühler |
| **Missile 1** (`M`, drehbar) | **Aerodynamischer Clip-Pod:** schmaler Schnellwechsel-Behälter auf niedrigem Schwenk-Pylon mit Haltekralle | **Schwenkbarer Klappen-Starter:** abgeschrägter Box-Launcher mit geteilter Schutzklappen-Front & Heck-Abgasdeflektor | **Schwere Doppel-Wiegen-Batterie:** zwei seitlich an zentralem Zielbeleuchter-Mast aufgehängte Magazin-Blöcke mit Hub-Stempeln & Blast-Schild |
| **Heavy Fixed Energy 1** (`F`) | **Keil-Prismen-Konzentrator:** massiver Keil mit offenem Fokus-Spalt & Keramik-Kühlrippen (kein Kanonenrohr) | **Zweiholm-Fokusgabel:** weit vorgestreckte Stimmgabel-Feldspulen + abgesetzter Hochspannungs-Kondensator | **Spinal-Magnetkäfig-Projektor:** langer Dreipunkt-Spulenkäfig mit V-Radiatorflossen & Reaktor-Kopplungsblock |
| **Heavy Fixed Cannon 1** (`F`) | **Maschinenkanone mit Seiten-Magazin:** dickwandiges Laufprofil auf Rücklauf-Schlitten + olivgrüner Munitionskasten (kein Cyan-Glow) | **Rückstoß-Geschütz:** massiver Verschluss, doppelte Hydraulik-Bremszylinder, Munitionstrommel & eckige Mündungsbremse | **Belagerungs-/Rail-Kanone:** langes geschlossenes Stützbett, gepanzerter Ladeverschluss, Groß-Munitionskassette & Zweikammer-Mündungsbremse |
| **Mining Beam 1-F** (`F`) | **Kompakter Arbeits-Emitter:** kurzes Industriegehäuse mit Hazard-Orange-Schutzbügel & breiter Sammellinse | **Schneidkopf mit Trümmerschild:** dreiseitiger Staub-/Splitterschutz-Kragen um gestufte Fokus-Optik + Wärmetauscher-Rohre | **Schwerer Dreifach-Kollimator:** massiver Überroll-Schutzrahmen mit drei konvergierenden Fokus-Optiken im Dreieck |
| **Mining Beam 1-T** (`T`) | **Gelenk-Schwenkkopf:** kompakter Industrie-Drehkranz mit seitlichem Schwenkarm, Schutzbügel & Arbeitsscheinwerfer | **Hydraulik-Joch-Turm:** stabile Bagger-Gabel mit dicken Hub-Zylindern & geschütztem Energie-Schleppkanal | **Schwerer Industrie-Drehkranz-Projektor:** massiver Zahnkranz mit Gegengewicht-Kühlblock, doppelter Gelenkgabel & Schutzbügel |

Feste und drehbare Varianten besitzen unterschiedliche Basen (`W-BASE-F` vs. `W-BASE-T`/`W-BASE-M`), teilen sich aber das gemeinsame Trimsheet-Material.

### 4.4 Stationen

Stationen bestehen aus einem gemeinsamen Kern und rollenspezifischen Modulen. Werft-, Handels-, Raffinerie-, Modulhersteller-, HQ-, Polizei- und Jumpgate-Funktionen werden durch Anbauten und Ausstattung lesbar, nicht durch zwanzig vollständig unabhängige Grundformen.

Passagierfunktionen werden in die jeweilige Station integriert; daraus folgt nicht automatisch ein eigenes Passagierterminal.

### 4.5 Jumpgates

Ein Jumpgate besteht aus Ring oder Rahmen, Tragestruktur, Energiesystemen, Kontrollmodul und klar markiertem Durchflugvolumen. Fraktions- und Zollfunktionen erscheinen über Lackierung, Sensoren und Kontrollaufbauten. Der Durchflug bleibt optisch frei.

### 4.6 Mining-Werkzeuge

**Verbindliche Designentscheidung:** Mining-Laser zuerst, Bohrer später als kontaktbasiertes Spezialmodul und Gas über ein eigenes Scoop-System. Die zugehörigen Spielregeln und offenen Implementierungsdetails stehen in [Handels- und Produktionskonzept](docs/trade-concept.md), Abschnitt 3.3.

- **Zuerst – Laser und Cargo-Aufnahme:** industrielle Emitter mit Linsen, Radiatoren, Energiezuführung und Fixed-/Turret-Aufnahmen sowie ein ausdrücklich modelliertes Sammler- oder Transfersystem. Der Materialfluss wird sichtbar, statt Fracht ohne Herkunft zu erzeugen.
- **Danach – Bohrer:** Schneckenkopf, Drehmomentmotor, Verankerungskrallen, Fördersystem und Verschleißflächen erst nach einem erfolgreichen Kontakt-/Anchoring-Prototyp.
- **Separat – Gas-Scoop:** eigene Einlassgeometrie, Verdichtung und Tankanbindung; weder Laser noch Bohrer.

Alle drei Werkzeugfamilien bleiben bis zu ihrer jeweiligen Integration und ihrem benannten Laufzeitnachweis Konzepte. Die Asset-Reihenfolge ändert keine vorhandenen Mining-Beam-Katalogeinträge in implementierte Mechanik.

### 4.7 Rettungskapseln

**Verbindliche Designentscheidung:** Bei Jägern und kleinen Schiffen ist das Cockpit selbst die Rettungskapsel. Größere Schiffe mit fester Brücke verwenden separate Kapseln; die Zuordnung der Mittelschiffe bleibt eine offene Entscheidung. Details und der Scout-Pilot stehen in [Rettungskapseln](docs/escape-capsules.md).

- Alle Kapseln teilen eine standardisierte Trennschnittstelle mit Führung, Verriegelung, Energie-/Datentrennung und Notsender; die äußere Form bleibt schiffs- und familienspezifisch.
- `escape_capsule` ist ein eigener katalogseitiger Anker und **kein F/T/M/U/E-Hardpoint**. Der Blender-Anker bleibt `catalog_proposal`; die separate Prototyp-Ejection der App ist davon zu unterscheiden.
- Im angedockten Zustand bildet die Kapsel einen bündigen Teil der geschlossenen Außenhülle. Nach der Trennung schließt eine gepanzerte Schottwand den Rumpf; es bleibt kein offenes Cockpitloch. Aufgeschraubte Außenringe sind unzulässig.
- Die Trennrichtung wird pro Schiff im vollen 3D-Raum gegen Bugwaffen, Turmrotation, Triebwerke und Kollision geprüft. Für den Scout ist `+Y` asset-seitig eine vorläufige Annahme und ein separates Property; der Anker selbst behält kanonisch `-Z`. Der App-Prototyp nutzt derzeit ebenfalls eine feste `+Y`-Drift, ohne daraus eine kontinuierliche Kollisions- oder Korridorfreigabe abzuleiten.
- Nur Kapseln mit aktiver Trennfunktion bleiben zur Laufzeit separate Nodes. Nicht trennbare Kapseln werden mit der statischen Hülle zusammengeführt; die separate Kapsel besitzt eigene LODs und Kollision.
- Die App implementiert bereits eine sofortige NPC-Ejection als Prototyp: Die bisherige Entität wird inert, alle ihr betreffenden Kommandos werden zentral abgelehnt und die prozedurale Kapsel driftet mit festem 60-Hz-Schritt nach `+Y`. Rumpf und Hardpoints werden ausgeblendet. Die vollständige Zustandsmaschine `attached → separating → free → recovered`, Bergung, Save/Load und der Geräte-Laufzeitnachweis bleiben offen; Details stehen in [Rettungskapseln](docs/escape-capsules.md) Abschnitt 5.

## 5. Technischer Asset-Vertrag

### 5.1 Koordinaten, Maßstab und Ursprünge

| Thema | Verbindliche Vorgabe |
|---|---|
| Koordinatensystem | **+Y oben, −Z vorn, +X rechts** |
| Skalierung | Eine Generatoreinheit entspricht einer Navpoint-World-Einheit; eine zusätzliche Meterzuordnung ist vor Produktionsstart festzulegen |
| Modellursprung | Exakt am Referenzpunkt der Simulationsposition, nicht nachträglich neu zentriert |
| Hardpoints | Lokale Position und Richtung bleiben exakt im selben Schiffskoordinatensystem wie die Simulation; physische Aufnahmen werden vertieft und möglichst bündig in die Hülle integriert |
| Rettungskapseln | Eigener `escape_capsule`-Anker mit dokumentierter Position und Richtung; kein Waffen-Hardpoint und keine stillschweigende Simulationsdefinition |
| Reichweiten | Volle 3D-Prüfung; Assets dürfen nicht auf eine 2D-Draufsicht hin optimiert werden |
| Muzzles | Kanonische Richtung **−Z**, abweichende Rohrlagen werden über eigene Frames abgebildet |
| Turrets | Getrennte Yaw-/Pitch-Pivots mit dokumentierten Achsen, Grenzen und Ruhelage |
| Docking | Port-Position, Anflugrichtung und freier Anflugraum werden mit dem `docking_radius` abgeglichen |

### 5.2 Namen und stabile IDs

- Die `asset_id` entspricht nach Möglichkeit der vorhandenen Katalog- oder Simulations-ID, beispielsweise `ship.m2.standard` oder `fixed_pulse`.
- Dateinamen sind nur technische Zuordnungen und ersetzen keine stabile ID.
- Hardpoint-Objekte tragen exakt die zugehörige `HardpointDefinition.id`.
- Muzzle-, Pivot- und Docking-Objekte erhalten dokumentierte Namen wie `MUZZLE_<weapon_id>_<index>`, `PIVOT_YAW`, `PIVOT_PITCH` und `DOCKING_PORT_<id>`.
- LOD-Stufen werden als `LOD0`, `LOD1` und `LOD2` gekennzeichnet.
- Aliase erzeugen keine zusätzlichen Asset-Identitäten.

### 5.3 Mesh- und Materialanforderungen

- Triangulierte Geometrie mit endlichen Bounds und sauberen Normalen
- Angewandte Transformationen, keine negativen oder nicht dokumentierten Skalierungen
- UVs für alle texturierten Flächen; keine fehlenden oder offensichtlich überlappenden UV-Inseln ohne Absicht
- Gemeinsame Material- und Texturatlanten nach Möglichkeit
- Power-of-two-Texturgrößen und dokumentierte BaseColor-, Normal-, Metallic/Roughness-/Occlusion- und Emissive-Zuordnung
- Vereinfachte Kollisionshüllen getrennt von sichtbarer Detailgeometrie
- Keine Spielwerte wie Schaden, Masse oder Energieverbrauch allein aus Dateinamen oder Mesh-Details ableiten

### 5.4 Animationen und starre Baugruppen

Für Schiffe und Stationen sind starre Baugruppen mit benannten Pivots bevorzugt. Skelettanimationen werden nur eingesetzt, wenn sie einen echten Mehrwert bieten.

Zu definierende Clips umfassen je nach Asset:

- Turret-Yaw und Turret-Pitch
- Recoil und anschließende Ruhelage
- Radar- oder Sensordrehung
- Docking-Arme, Klappen und Landevorrichtungen
- Radiatoren und andere zustandsabhängige Baugruppen
- Jumpgate-Aktivierung und Leerlauf

Clip-Namen, Loop-Verhalten und zulässige Zustände gehören ins Manifest. Die Simulation bleibt Eigentümer von Zielrichtung und Spielzustand.

### 5.5 Asset-Manifest

Jedes Asset erhält einen maschinenlesbaren Texteintrag mit mindestens diesen Feldern:

| Feld | Inhalt |
|---|---|
| `asset_id` | Stabile, eindeutige Asset-Identität |
| `simulation_refs` | Referenzen auf Klasse, Modul, Waffe, Hardpoint oder Station |
| `category` und `status` | Schiff, Waffe, Station, VFX, UI oder Audio sowie aktuellen Beweisstatus |
| `source` und `generator` | Quellpfad und reproduzierbarer Erzeugungsweg |
| `output` und `content_hash` | Erzeugte Runtime-Datei und Integritätshash |
| `lod` | Enthaltene LOD-Stufen und Dreiecksanzahl |
| `materials` | Texturen, Atlanten und Materialzuordnungen |
| `hardpoints` | IDs, lokale Transforms und Transformquelle |
| `muzzles` und `pivots` | Richtungen, Achsen, Limits und Ruhelage |
| `bounds` | Endliche lokale Grenzen und Kollisionszuordnung |
| `license` | Herkunft und Nutzungsrecht für Mesh, Texturen, Schrift und Audio |
| `verification` | Headless-, Viewer- und Gerätnachweise mit Datum und eindeutigem Stand |

Zulässige Statusstufen sind `concept`, `graybox`, `in_review`, `implemented` und `runtime_verified`. `implemented` erfordert eine tatsächliche Integration; `runtime_verified` zusätzlich einen benannten Laufzeitnachweis.

### 5.6 Schrift und UI-Text

Für finale UI-Assets wird eine lizenzierte Schrift mit vollständiger Abdeckung der benötigten deutschen Glyphen benötigt. Bis zu ihrer Integration bleibt die vorhandene ASCII-Anzeigekonvention bestehen. Katalog-IDs und Dokumentnamen werden dadurch nicht verändert.

## 6. Repository- und Produktionspipeline

### 6.1 Binär- und Blender-Assets

Binäre Game-Assets sind unter `assets/` ausdrücklich erlaubt. Nicht erlaubt bleiben Binärdateien außerhalb dieses Bereichs, APKs, dekompilierte Rohdateien, Keystores, generierte Build-Artefakte sowie Blender-Backups und Tempdateien.

```text
assets/
├── blender/<group>/     editierbare .blend-Quellen pro disjunkter Asset-Gruppe
├── runtime/<group>/     optimierte .glb-Exporte (LOD0–LOD2 + Collision), Texturen und Audio
├── previews/<group>/    optimierte Dokumentations- und Debug-Renderings
├── manifest.d/<group>/  Gruppen-Manifest, Asset-Fragmente und Prüfberichte
└── manifest.json        Root-Index aller freigegebenen Asset-Gruppen
```

Jede Binärdatei benötigt eine stabile ID, Quellen-/Lizenzangabe und einen Manifesteintrag nach Abschnitt 5.5 einschließlich Prüfsumme. Vor dem Commit werden Dateityp, Größe, Verwendungszweck und reproduzierbare Herkunft geprüft. Freigegebene Dateien unter `assets/runtime/` sind geprüfte Spiel-Assets und keine verbotenen Build-Artefakte; ihr Erzeugungsweg muss trotzdem dokumentiert sein.

Textgeneratoren bleiben für prozedurale und wiederholt erzeugte Baugruppen empfohlen. Editierbare Blender-Quellen und optimierte Binär-Exporte sind für handgefertigte Assets ebenso zugelassen und können mit Generatoren kombiniert werden. Git LFS und konkrete Größenlimits sind durch diese Regeländerung nicht aktiviert und bleiben eine separate Entscheidung.

### 6.2 glTF und Bevy

Falls glTF verwendet wird, sind vor der Integration die benötigten Bevy-Features, der Exportweg, Materialunterstützung und der Android-Build zu prüfen. Die vorhandene prozedurale Rust-Darstellung bleibt funktionsfähig, bis ein alternativer Pfad vollständig validiert ist.

### 6.3 Arbeitsablauf pro Asset

1. Funktions- und Silhouettenkonzept mit drei Orthogonalansichten erstellen.
2. Graybox mit korrekter Größe in World-Einheiten bauen.
3. Ursprung, Hardpoints, Muzzles, Pivots und Docking-Ports gegen die Simulation prüfen.
4. Silhouette im Viewer und in einer kleinen Fernansicht freigeben.
5. Erst danach Paneldetails und klassenspezifische Baugruppen ergänzen.
6. UVs, gemeinsame Materialien und Texturatlanten erstellen.
7. LOD1/LOD2 und Kollisionshülle ableiten.
8. Runtime-Asset reproduzierbar erzeugen und Manifest samt Hash schreiben.
9. Headless-Tests und visuelle Viewer-Prüfung ausführen.
10. Erst nach Integration und Gerätetest den passenden Implementierungsstatus setzen.

## 7. Performance- und LOD-Vorgaben

### 7.1 Mobile-First-Budgets (Arbeitshypothesen für schwache Android-Geräte)

Die folgenden Werte sind **Arbeitshypothesen für Low-End-/Einstiegs-Android-GPUs** wie **Crosscall CORE-M6 (Adreno 613, ~25 GB/s Speicherbandbreite)** und **Samsung Galaxy A15 (Mali-G57 MC2, ~29 FPS in der M2-Baseline laut [A15-Baseline](docs/performance.md))**. Sie ersetzen die früheren Desktop-nahen Schätzwerte und müssen weiterhin gegen reale Szenenmessungen geprüft werden.

| Asset-Gruppe | LOD0 (Nah) | LOD1 (~45 %) | LOD2 (~18 %) | Material / Textur |
|---|---:|---:|---:|---|
| Waffen & kleine Utility-Baugruppen (S / M / L) | 250–900 | 120–400 | 50–150 | Gemeinsames 1K-Trimsheet |
| Kleinschiffe (Scout, Jäger, Kurier) | 1.500–3.500 | 700–1.500 | 250–550 | Gemeinsames 1K-Trimsheet |
| Mittlere Schiffe (Standard, Korvette, Kanonenboot, Kontor, Multiklass, Schürfer, Minenabwehr) | 3.000–6.000 | 1.400–2.800 | 500–1.000 | Gemeinsames 1K-Trimsheet |
| Große Nutz- & Eskortschiffe (Hauler, Karawane, Bauschiffe, Fregatte, Tankschiff) | 5.000–9.000 | 2.200–4.200 | 800–1.600 | Gemeinsames 1K-Trimsheet |
| Großkampfschiffe (Träger, Zerstörer) | 7.000–12.000 | 3.000–5.500 | 1.000–2.200 | Gemeinsames 1K-Trimsheet (opt. 2K) |
| Modulare Stationsinstanz | 6.000–16.000 | 2.500–7.000 | 900–2.500 | Gemeinsames 1K–2K-Trimsheet |

- **Szenenziel Mobile:** Typischer Sektor (~20 Schiffe, ~60 Waffen, 2 Stationen) bleibt durch konsequentes LOD1/LOD2 auf Distanz unter **~80k–120k sichtbaren Dreiecken** und **< 120 Draw Calls**.
- **Übergangsdistanzen** werden pro Größenklasse anhand sichtbarer Detailverluste und Gerätetests festgelegt.
- **VFX, Transparenzen und Formationen** werden zusätzlich zum Einzelasset budgetiert.
- **LODs werden gezielt gestaltet:** LOD2 bewahrt die Klassensilhouette und wichtigen Funktionsformen; eine automatische Dezimierung allein ist keine Abnahme. Die Prozentwerte der Tabelle bleiben vorläufige Annahmen.

### 7.2 Render-Kosten

- **Priorität der Optimierung:** Materialzahl, GLB-Primitive und tatsächlich gemessene Draw Calls werden vor weiterer pauschaler Dreiecksreduktion geprüft. Primitive sind Indikatoren, keine Runtime-Messung; verbindlich ist der Bevy-0.20.1-Lauf auf dem Zielgerät.
- **Core- und Familien-Trimsheets statt eines erzwungenen Einheitsatlasses** (BaseColor + gepacktes ORM + Normal + kleine Emissive-Maske; Atlasgröße und Texeldichte bleiben zu messen). Statische Rumpfteile werden nach Material zusammengeführt; **ein Draw Call pro LOD ist nur bei tatsächlich einem Material ein Ziel, keine Zusage**. Fraktionsfarben erfolgen bevorzugt über UV-Regionen oder Vertex-Color-Masken statt zusätzlicher Texturen.
- **Keine Alpha-Transparenz** für Cockpits oder Sensorglas: opakes, getöntes Hochglanzmaterial verhindert teuren Overdraw und Transparent-Passes auf Tile-GPUs.
- **Keine hauchdünnen Draht-/Gitterstäbe:** Stattdessen geschlossene, angefaste Kastenprofile verwenden, die auf 1080p-Displays nicht flimmern und auf Distanz lesbar bleiben.
- **Instancing & Batching:** Identische Waffen, Raketenpods und Frachtcontainer bleiben Instancing-fähig; statische Baukasten-Teile eines Schiffs werden für die Runtime zusammengeführt. Nur Kapseln mit aktiver Trennfunktion bleiben separate Nodes; nicht trennbare Kapseln werden mit der Hülle zusammengeführt.
- Nicht nur das Einzelasset messen, sondern die reale Szene mit Schiffen, Stationen, Gizmos, UI und VFX auf Galaxy A15 und vergleichbaren Einstiegsgeräten (z. B. Core-M6) protokollieren; ein erfolgreicher Build allein ist kein Laufzeitnachweis.

## 8. VFX, UI und Audio

### 8.1 VFX

- Triebwerksfahnen reagieren auf Schub und bleiben funktional statt dekorativ.
- Muzzle-Flashes sind kurz, klein und klar vom Waffenmodell getrennt.
- Impacts verwenden Funken, Debris und kurze Energiekontakte; atmosphärischer Rauch ist im Vakuum nicht vorgesehen.
- Mining Beams zeigen einen klaren Emitter- und Zielkontakt.
- Missile Trails und Jumpgate-Effekte besitzen eigene, budgetierte Asset-Einträge.
- Wiederverwendbare Effektpools und feste Partikelbudgets sind vorzusehen.

### 8.2 UI

- Modul-, Waffen-, Ressourcen- und Schiffsklassen-Icons aus denselben Silhouetten ableiten.
- Fadenkreuze, Zielmarkierungen und Hardpoint-Overlays bei 75–125 % UI-Skalierung prüfen.
- Debug-Hardpointfarben bleiben von finalen Fraktions- und Warnfarben unterscheidbar.
- Schriftlizenzen und Glyphenabdeckung werden vor der Integration dokumentiert.

### 8.3 Audio

- Mechanische Triebwerks-Loops, Turret-Servos, Waffen, Impacts, Docking und UI-Rückmeldungen
- Saubere Loop-Punkte, dokumentierte Lautheit und keine abgeschnittenen One-Shots
- Eigene oder ausdrücklich lizenzierte Quellen; keine kopierten Franchise-Sounds
- Mobile Wiedergabe und gleichzeitige Effektanzahl gesondert testen

## 9. Validierung und Definition of Done

### 9.1 Automatisierte Prüfungen

- Eindeutige Asset-, Hardpoint-, Muzzle- und Pivot-IDs
- Endliche Bounds, Positionen, Rotationen und Skalierungen
- Hardpoint-Anzahl und Transforms gegen die jeweiligen Simulationsdefinitionen
- Keine Waffen-, Mount- oder Muzzle-Kinder an Schiffsbasismodellen
- Kanonische Muzzle-Richtung und dokumentierte Turret-Achsen
- Vorhandene LODs, Kollisionshüllen, Texturen und Manifesteinträge
- Dreiecks- und Texturbudgets sowie Power-of-two-Texturgrößen
- Lizenz- und Quellenangaben sowie reproduzierbarer Content-Hash

### 9.2 Visuelle Prüfungen

- Silhouette in Nah-, Mittel- und Fernansicht
- Kein Z-Fighting, keine sichtbaren UV- oder Normalfehler
- Hardpoints und Docking-Ports in Debug-Ansicht korrekt ausgerichtet
- Turret-Zielbewegung, Recoil und Ruhelage ohne Sprünge
- Materialwirkung unter neutraler und kühler Beleuchtung
- Lesbarkeit bei verschiedenen UI-Skalierungen und im vorhandenen Modellviewer

### 9.3 Geräteprüfung

Auf dem Galaxy A15 werden Installation, Start, Framezeit, Speicher, LOD-Wechsel, Touch-Bedienung und Log-Export geprüft. Erst ein benannter erfolgreicher Lauf auf diesem Stand erlaubt `runtime_verified` für den jeweils geprüften Umfang.

### 9.4 Definition of Done pro Asset

Ein Asset ist erst fertig, wenn Quelle, Manifest, Lizenz, Mesh, Materialien, LODs, technische Anker, automatisierte Tests und Viewer-Prüfung vorliegen. Die Integration in die Game-App und der Gerätetest werden separat und sichtbar abgehakt.

## 10. Produktionsplan

| Phase | Inhalt | Exit-Kriterium |
|---|---|---|
| **A0 – Grundlagen** | Pipeline-Kombination, World-Einheiten-Maßstab, Manifestschema, Farb- und Schriftentscheidung | Alle offenen Grundentscheidungen sind dokumentiert |
| **A1 – Vertical Slice** | Scout mit integrierter Cockpit-Kapsel plus dieselbe Kapsel als eigenständiges Review-/Schnittstellenasset; Hardpoint- und Kollisionsnachweise | Stil, Kapselschnittstelle, Hardpoints, Materialien, LODs und Generatorweg sind gemeinsam geprüft |
| **A2 – Stilfamilien vertiefen** | Hauler (U), Sturmpfeil (B), danach ein Großkampfschiff und reale Bevy-/A15-Messung vor dem Flottenrollout | Die drei Stilfamilien und ein Großschiff sind technisch und visuell geprüft |
| **A3 – Modulare Erweiterung** | Wiederverwendbare Kits für weitere Schiffsklassen und Stationsrollen | Neue Varianten entstehen überwiegend aus geprüften Kits |
| **A4 – Konzepte erweitern** | Übrige dokumentierte Schiffe und Waffen nach Gameplay-Freigabe | Keine Konzeptmechanik wird allein durch ein finales Mesh als implementiert markiert |
| **A5 – Geräteabnahme** | Vollständiger integrierter Stand auf dem Galaxy A15 | Benannte Laufzeit- und Performance-Nachweise liegen vor |

**Empfohlener erster Produktionsschritt:** Nach A0 genau den **Scout-/Kapsel-Piloten** erstellen und sichten. Die separate Kapsel dient dabei der geometrischen und schnittstellenbezogenen Prüfung; sie ist keine zweite extern am Scout montierte Kapsel. Erst danach Hauler, Sturmpfeil und ein Großkampfschiff folgen.

## 11. Offene Entscheidungen

1. Kombination aus Textgeneratoren und freigegebenen Blender-/Binär-Assets einschließlich Review-Prozess und optionalem Git LFS
2. Verbindliche Zuordnung zwischen Navpoint-World-Einheiten und Metern
3. Finale Fraktionsfarbvarianten und Beschriftungssysteme
4. Verbindliche LOD-Übergangsdistanzen und Szenenbudgets nach A15-Messungen
5. Lizenzierte UI-Schrift und Audioquellen
6. Produktionsreihenfolge der konzeptionellen Schiffe nach deren Gameplay-Priorität
7. Konkreter glTF-Exportweg und erforderliche Bevy-Features für den gewählten Binär- oder Generatorpfad

## 12. Ist-Zustand und Zielbild

| Bereich | Vorhandener Ist-Zustand | Zielbild dieses Dokuments |
|---|---|---|
| Modelle | Prozeduraler Rust-/Bevy-Viewer; die Sektoransicht lädt das freigegebene Graybox-Runtime-GLB `ship.m2.scout.lod0.glb` (LOD0) für alle Schiffe (Spieler und NPCs) und fällt bei fehlendem Asset auf die prozeduralen Meshes zurück; zwei über je ein Jumpgate (lila Raute) verbundene Sektoren mit atomarem Ein-Sektor-Wechsel sind Prototyp; `utility.escape_capsule.scout` ist noch nicht runtime-integriert; 33 ältere Schiffs-Asset-Sets archiviert | Reproduzierbar erzeugte, modulare und materialbasierte Final-Assets |
| Katalog | 33 Schiffseinträge und 28 Waffenmodell-Einträge; die beiden Piloten ändern keine Spielmechanik | Derselbe stabile ID-Raum mit geprüften finalen Varianten |
| Hardpoints | Sichtbare Viewer-Marker plus physische Scout-Sockets im Graybox; Runtime-Integration bisher nur für das Scout-Hüllengeometrie-GLB, nicht für Waffen-GLBs oder Hardpoint-Anker | Physische Aufnahmen plus separate Debug-Darstellung und exakte Simulations-Transforms |
| Materialien | Einfache StandardMaterial-Farben und untexturierte konstante PBR-Graybox-Materialien | Gemeinsame PBR-Materialien, Atlanten und kontrollierte Emissive-Masken |
| LOD/Animation/VFX/Audio | LOD0–LOD2 und Kollision für aktive Waffen und die beiden Graybox-Piloten; kein finales LOD-/Animationssystem im Spiel | Versionierte und budgetierte Asset-Familien |
| Nachweis | Headless-/Desktop-Tests sowie Asset-Builds und Persistent-Reopen; keine A15-Messung der neuen Piloten | Zusätzlich Integrationstests und benannte A15-Laufzeitnachweise |

Diese Gegenüberstellung ist eine Produktionsroadmap, **kein Implementierungsnachweis für das Zielbild**.

## 13. Umgesetzte Designverbesserungen (Graybox-Stand)

Der folgende Abschnitt beschreibt den **historischen Graybox-Stand vor der Archivierung der 33 Schiffs-Asset-Sets** unter `assets/assets-old/`; er ist kein Nachweis für eine aktive Runtime-Integration oder den neuen Scout-Piloten:

- **Geschlossene Schiffshüllen:** Alle Schiffe nutzen geschlossene Außenhüllen; die bisherigen offenen Rahmen-/Skelettkonzepte der Bauschiffe wurden durch gepanzerte industrielle Hüllen ersetzt.
- **Bauschiffe mit externen Werkzeugen & Utility-Hardpoints:** `ship.concept.01.werft`, `ship.concept.02.reparaturwerft` und `ship.concept.03.bergungswerft` behalten ihre Utility-Hardpoints (`U.*`) für externe Arbeitsarme, Reparatur- und Bergungswerkzeuge an einer geschlossenen Hülle.
- **Kampfjet-Cockpits (Bubble Canopy) statt Schiffsbrücken auf Kleinschiffen:** `ship.m2.scout`, `ship.concept.04.sturmpfeil`, `ship.concept.05.pfeil` und `ship.concept.06.spaehpfeil` erhielten tropfenförmige, verglaste Kampfjet-Canopies mit dünnen Rahmenbügeln und auslaufender Heckverkleidung direkt auf der Rumpfachse; die Brücke auf `ship.m2.standard` wurde kompakter und niedriger auf dem Rumpf integriert.
- **Zentrierte Türme auf kleinen Schiffen:** `standard_rotating_turret` (`STANDARD_HARDPOINTS`) und `scout_external_turret` (`SCOUT_HARDPOINTS`) wurden auf die Längsachse (`X = 0`) verlegt und in den Rücken der Hülle integriert.
- **Bündige Hardpoints:** Die festen Aufnahmen an `ship.m2.standard` wurden von außen angesetzten Rahmen in flache, bündig in Bug/Flügel integrierte Aufnahmen umgewandelt; die Turmaufnahmen an `ship.concept.02.reparaturwerft` wurden sauber in das geschlossene Deck eingebettet.
- **Redesign-Pass (Palette, Rollen, Bunkerbrücken & Lufteinlässe):**
  - Gemeinsame Materialpalette (`scripts/blender/components.py`) für besseren Weltraum-Kontrast leicht aufgehellt (`gunmetal` `#4C5660`, `olive` `#5B644C`, `warm_grey` `#C4C6BF`, `hazard` `#E07E20`) und `sensor` als glänzendes, getöntes Cockpitglas (`#1F5B78`, Roughness `0.14`) abgestimmt.
  - **Bauschiffe (`01`–`03`):** Niedrige, breite Kommandobunker statt hoher Brückentürme; geschlossene Panzersockel unter allen Turm-Decks (`HULL_SHELL__TurretPedestal`); klare Rollen-Unterscheidung über Schulter-/Bolster-/Sponson-Formen (`01` Gantry-Schultern, `02` Reparatur-Bolster, `03` schwere Heck-Bergungssponsons).
  - **Standard (`ship.m2.standard`):** Gepfeiltere Flügelwurzeln, seitliche Intake-Cowlings, freie Rückenfläche um den auf `Y = 3.75` angehobenen mittigen Turmkranz.
  - **Kleinschiffe (`Scout`, `04`, `05`, `06`):** Flache, bündige Dorsalsensoren, vergrößerte Kampfjet-Bubble-Canopies und paarige seitliche Lufteinlass-Cowlings (`BRIDGE__Intake_*`).
  - **Hauler (`ship.m2.hauler`):** Rumpf von `48.0` auf **`66.0` World-Units** (`Z -30..+36`) gestreckt; seitliche Containerracks auf **`24.0` Units** mit **8 Frachtkapseln** (4 pro Seite) erweitert; Rückenbuckel entfernt und `hauler_external_defense` bündig auf `(0, 5.05, 9)` in die Rumpfoberseite eingelassen.
- **Mobile-First-Waffen-Redesign (alle 28 kanonischen Modelle):**
  - Gemeinsamer 8-teiliger Waffen-Baukasten (`scripts/blender/weapon_kit.py`) für `reference` (`turret_pulse` S/M/L) und `weapons` (übrige 25 Modelle) eingeführt.
  - Eigenständige konstruktive S/M/L-Bauformen gemäß Abschnitt 4.3 statt bloßer Lauf-Veränderung (z. B. *Turret Pulse* Kalotte / Gabel-Wiege / Kasematt-Turm; *Point Defense* Optik-Kugel / Radom-CIWS / AESA-Batterie; *Missile* als drehbare `MissileLauncher` mit Clip-Pod / Klappen-Starter / Doppel-Wiege; *Heavy Cannon* mit Mündungsbremsen ohne Cyan-Glow; *Mining Beam* mit Industrie-Schutzbügeln/Trümmerschild/Kran-Gegengewicht).
  - Alle 28 Waffen liegen im Mobile-Budget für schwache Android-GPUs (Core-M6 / A15): `140–916` Tris bei LOD0 mit sauberer Reduktion über LOD1 und LOD2.
