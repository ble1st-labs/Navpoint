# Navpoint – Game Asset Design

- **Dokumentstatus:** Designvorschlag und Arbeitsgrundlage für finale Game-Assets; noch keine Asset-Freigabe.
- **Umsetzungsstatus:** Die vorhandenen prozeduralen Low-poly-Modelle und der Modellviewer sind implementiert. Die in diesem Dokument beschriebenen finalen PBR-, LOD-, Animations-, VFX- und Audio-Assets sind **nicht** bereits umgesetzt.
- **Gestaltungsziel:** futuristisch, utilitarian und militaristisch – als industrielle Militärtechnik, nicht als Luxus-, Organic- oder Neon-Sci-Fi.
- **Verbindliche Formvorgabe:** Schiffe dürfen deutlich länger und gestreckter sein; militärische Schiffe erhalten eine klare Pfeilform. Hauler und Händler werden keine unbearbeiteten Rechteckklötze. Details und Ausnahmen stehen in Abschnitt 3.
- **Verbindliche Hardpoint-Integration:** Physische Aufnahmen werden vertieft und möglichst bündig in die Hülle eingesetzt, nicht als aufgeschraubte Außenringe oder Klotz-Anbauten ergänzt; Details in Abschnitten 4.2 und 5.1.
- **Verbindliche Spielentscheidung:** Mining-Laser zuerst, Bohrer später als kontaktbasiertes Spezialmodul und Gas über ein eigenes Scoop-System; Details in Abschnitt 4.6.
- **Beweisgrenze:** Dieses Dokument ändert keine Analyseaussagen und verlieht keinem Konzeptmodell den Status `implemented` oder `runtime_verified`.

## Verwandte Dokumente

- [Architektur und Simulationsgrenze](docs/architecture.md)
- [Vorhandener prozeduraler Modellkatalog](docs/procedural-model-catalog.md)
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

Die folgenden Werte sind Startpunkte für Graybox- und Materialreviews, keine bereits vermessenen Endwerte.

| Rolle | Farbwert | Verwendung |
|---|---|---|
| Gunmetal | `#3A4148` | Strukturen, Rahmen und Standardpanzerung |
| Dark Steel | `#20262B` | Tiefe Baugruppen, Triebwerksgehäuse und Fugen |
| Military Olive | `#4B5140` | Alternative Fraktions- oder Tarnlackierung |
| Utility Sand | `#8A8271` | Arbeits- und Versorgungsschiffe |
| Warm Grey | `#B8B9B2` | Hellere Panels und Beschriftungsträger |
| Hazard Orange | `#D87922` | Gefahrenbereiche, Arbeitsarme und ausgewählte Rettungsmarkierungen |
| Engine Cyan | `#55C9E8` | Triebwerke und geeignete Energieanzeigen |
| Utility Blue | `#4C78A8` | Utility- und wartungsbezogene Kennzeichnungen |
| Hostile Red | `#D94B4B` | Feindmarkierungen und kritische Warnsysteme |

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
| **Standard** | Gestreckter Rumpf mit pfeilförmig zulaufender Nase, tragender Mittelstruktur und sichtbarem Heck | Modulare Panzerpanels, zwei Triebwerksgruppen, wartbare Seitenteile | Feste und drehbare Aufnahmen dürfen sich nicht optisch überdecken |
| **Scout** | Lange, leichte Pfeilform mit großem Heckantrieb | Minimale Panzerung, große Sensoren, kleine Radiatoren | Hohe Beschleunigung und geringe Masse sollen sichtbar werden |
| **Hauler** | Gestreckter, strömungsgeglätteter Frachtkörper statt Rechteckklotz mit konzentriertem vorderem Arbeitsbereich | Containerracks, Ladeklappen, geschützte Triebwerke | Frachtfunktion dominiert; Verteidigung bleibt sekundär |
| **Bauschiff** | Gestreckter offener industrieller Rahmen statt geschlossener Schiffshülle | Kräne, Arbeitsarme, Ersatzteilmodule und Modulanschlüsse | Utility-Hardpoints und Arbeitsbereiche sind deutlich sichtbar |
| **Jäger** | Ausgeprägte gepanzerte Pfeilform mit zulaufender Nase und starkem Heck | Kleine Tragflächen, große Triebwerke, wenige wartbare Panels | Vorderwaffen und Triebwerksachse bilden eine klare Linie |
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

## 4. Modulare Asset-Familien

### 4.1 Gemeinsamer Bauteilkatalog

Vor vielen Einzelmodellen wird ein gemeinsamer Katalog aus wiederverwendbaren Bauteilen erstellt:

- Rahmensegmente und standardisierte Verbinder
- Panzerplatten in wenigen festen Größen und Formen
- Triebwerke, Düsen und Radiatoren nach Größenklasse
- Sensormaste, Antennen und Navigationslichter
- Frachtcontainer, Tanks und Utility-Module
- Turmdrehkränze, feste Waffenaufnahmen und Missile-Racks
- Docking-Kragen, Wartungsarme und Lande- oder Haltevorrichtungen

Neue Schiffe sollen überwiegend aus neuen Anordnungen und wenigen klassenspezifischen Hauptbaugruppen entstehen. Das reduziert Produktionsaufwand, Materialwechsel und Draw Calls.

### 4.2 Schiffsbasismodelle

- Physische Hardpoint-Aufnahmen werden vertieft und möglichst bündig in die Schiffshülle eingesetzt. Hüllenpaneele umschließen die Öffnung; eingelassene Rahmen, Führungsschienen oder Klemmbacken, Anschlüsse und Slew-Lagerkränze machen die Funktion ohne Debugfarben erkennbar. Aufgeschraubte Außenringe oder klotzartige Anbauten sind nicht die Zielform.
- Bunte Debug-Marker bleiben separate Viewer-/Gizmo-Elemente und werden nicht dauerhaft in finale Hull-Meshes eingebacken.
- Schiffsbasismodelle enthalten **keine montierten Waffen**, Muzzles oder Projektile.
- Wechselbare Konfigurationen verwenden denselben Grundrahmen und klar dokumentierte Alternativmodule.

### 4.3 Waffenmodelle

Waffen werden als eigene Hierarchien mit Mount- und Muzzle-Frames geliefert. Die neun dokumentierten Familien erhalten unterscheidbare Funktionsformen:

- Fixed Pulse und Turret Pulse
- Defense Pulse und Point Defense
- Missile
- Heavy Fixed Energy und Heavy Fixed Cannon
- Mining Beam Fixed und Mining Beam Turret

S/M/L bedeutet nicht automatisch nur eine uniforme Skalierung. Gehäuse, Energieanschlüsse, Rückstoßstruktur und Muzzle-Position müssen zur jeweiligen Größe passen. Feste und drehbare Varianten besitzen unterschiedliche Basen; die Waffe selbst kann bei kompatiblen Familien gemeinsam genutzt werden.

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

## 5. Technischer Asset-Vertrag

### 5.1 Koordinaten, Maßstab und Ursprünge

| Thema | Verbindliche Vorgabe |
|---|---|
| Koordinatensystem | **+Y oben, −Z vorn, +X rechts** |
| Skalierung | Eine Generatoreinheit entspricht einer Navpoint-World-Einheit; eine zusätzliche Meterzuordnung ist vor Produktionsstart festzulegen |
| Modellursprung | Exakt am Referenzpunkt der Simulationsposition, nicht nachträglich neu zentriert |
| Hardpoints | Lokale Position und Richtung bleiben exakt im selben Schiffskoordinatensystem wie die Simulation; physische Aufnahmen werden vertieft und möglichst bündig in die Hülle integriert |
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
├── blender/       editierbare .blend-Quellen
├── runtime/       optimierte .glb/.gltf-, Textur- und Audio-Exporte
├── previews/      optional optimierte Dokumentationsbilder
└── manifest.json  bei den ersten Assets anzulegen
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

### 7.1 Startbudgets als Arbeitshypothesen

Die folgenden Werte sind **keine Zusagen und noch keine Abnahmegrenzen**. Sie dienen als Ausgangspunkt für Graybox-Reviews und müssen gegen die vorhandene [A15-Baseline](docs/performance.md) sowie das tatsächliche Szenenbudget geprüft werden.

| Asset-Gruppe | LOD0-Dreiecke pro Instanz | Texturgröße als Startpunkt |
|---|---:|---:|
| Waffen und kleine Utility-Baugruppen | 300–2.000 | 512–1K |
| Scout und Jäger | 3.000–8.000 | 1K |
| Standard und vergleichbare mittlere Schiffe | 8.000–20.000 | 1K |
| Fregatte, Korvette und Kanonenboot | 15.000–35.000 | 1K–2K |
| Tankschiff, Träger und Zerstörer | 30.000–60.000 | 2K |
| Modulare Stationsinstanz | 10.000–40.000 | 1K–2K |

- **LOD1:** zunächst etwa 40–60 % der LOD0-Dreiecksanzahl.
- **LOD2:** zunächst etwa 10–25 % der LOD0-Dreiecksanzahl.
- Übergangsdistanzen werden pro Klasse anhand sichtbarer Detailverluste und Gerätetests festgelegt.
- VFX, Transparenzen und gleichzeitig sichtbare Formationen werden zusätzlich zum Einzelasset budgetiert.

### 7.2 Render-Kosten

- Gemeinsame Materialien und Atlanten verwenden, um Material- und Draw-Call-Wechsel zu reduzieren.
- Wiederholte Baugruppen für Instancing geeignet halten.
- Transparente Flächen, große Emissive-Flächen und Overdraw auf mobilen Geräten besonders kontrollieren.
- Nicht nur das Einzelasset messen, sondern die reale Szene mit Schiffen, Stationen, Gizmos, UI und VFX.
- Framezeit, Speicher und sichtbare LOD-Wechsel auf dem Galaxy A15 protokollieren; ein erfolgreicher Build allein ist kein Laufzeitnachweis.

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
| **A1 – Vertical Slice** | Standard, eine modulare Station, Fixed Pulse und Turret Pulse; dazu erste Engine-/Muzzle-VFX und UI-Icons | Stil, Hardpoints, Materialien, LODs und Generatorweg sind gemeinsam geprüft |
| **A2 – Aktueller M2-Umfang** | Scout, Hauler, vorhandene Stationsdarstellung und aktuelle M2-Waffen | Alle aktuellen Spiel-Assets verwenden denselben validierten Vertrag |
| **A3 – Modulare Erweiterung** | Wiederverwendbare Kits für weitere Schiffsklassen und Stationsrollen | Neue Varianten entstehen überwiegend aus geprüften Kits |
| **A4 – Konzepte erweitern** | Übrige dokumentierte Schiffe und Waffen nach Gameplay-Freigabe | Keine Konzeptmechanik wird allein durch ein finales Mesh als implementiert markiert |
| **A5 – Geräteabnahme** | Vollständiger integrierter Stand auf dem Galaxy A15 | Benannte Laufzeit- und Performance-Nachweise liegen vor |

**Empfohlener erster Produktionsschritt:** Nach A0 genau einen Vertical Slice aus **Standard + einer Station + Fixed Pulse + Turret Pulse** erstellen. Erst danach die modulare Produktion auf die übrigen Assets ausrollen.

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
| Modelle | Prozedurale Rust-/Bevy-Low-poly-Meshes | Reproduzierbar erzeugte, modulare und materialbasierte Final-Assets |
| Katalog | 33 Schiffseinträge und 28 Waffenmodell-Einträge | Derselbe stabile ID-Raum mit geprüften finalen Varianten |
| Hardpoints | Sichtbare Viewer-Marker, Basisschiffe ohne Waffen | Physische Aufnahmen plus separate Debug-Darstellung und exakte Simulations-Transforms |
| Materialien | Einfache StandardMaterial-Farben | Gemeinsame PBR-Materialien, Atlanten und kontrollierte Emissive-Masken |
| LOD/Animation/VFX/Audio | Nicht als finales Asset-System umgesetzt | Versionierte und budgetierte Asset-Familien |
| Nachweis | Headless-Tests und Desktop-Viewer-Prüfung | Zusätzlich Integrationstests und benannte A15-Laufzeitnachweise |

Diese Gegenüberstellung ist eine Produktionsroadmap, **kein Implementierungsnachweis für das Zielbild**.
