# Navpoint – Game Asset Design

- **Dokumentstatus:** Designvorschlag und Arbeitsgrundlage für finale Game-Assets; noch keine Asset-Freigabe.
- **Umsetzungsstatus:** Stand v3. Als Graybox mit gemeinsamem Trimsheet gebaut sind **Scout, Schürfer und Hauler** (`scripts/blender/v3/build_ships.py`). Die übrigen 14 Schiffe, PBR-Zusatzkarten, VFX und Audio sind **nicht** umgesetzt; Spiel- und Gerätetest stehen aus.
- **Gestaltungsziel („Industrielle Expedition“):** eine klare Masse-Idee pro Rolle, sichtbare Fracht und Werkzeuge, kräftiges Color Blocking (Prinzipien aus *Galaxy on Fire*) und lange facettierte Rümpfe, Negativräume, abgesetzte Triebwerksgondeln, Fensterreihen (Prinzipien aus *Star Trek: Discovery*). Es werden keine Schiffe, Logos oder Formen übernommen.
- **Verbindliche Formvorgabe:** Geschlossene Hüllen ohne Gitter und Drahtskelette. Jedes Schiff hat **mindestens einen Negativraum** (Bugspalt, Gondelabstand, Frachtlücke), der auf dem Handybildschirm lesbar bleibt. Silhouettentest: Die Rolle ist bei etwa `64 px` als schwarze Fläche erkennbar.
- **Verbindliche Brücken-/Cockpit-Proportion:** Die Brücke ist klein. Kleinschiff-Canopy `12–15 %` der Länge; mittlere Schiffe höchstens `6 %`; große höchstens `4 %` und nur etwa ein Deck über dem Rumpf.
- **Verbindliche Maßstabsteile:** Fenster (`0,8 × 0,4 u`), Fensterraster (`1,7 u`), Deckabstand (`3 u`) und Luken sind auf allen Schiffen gleich groß. Große Schiffe bekommen mehr davon, nie größere.
- **Verbindliche Maßstabskurve:** S `22–34 u`, M `51–130 u`, L `151–185 u`, XL `210–230 u`, XXL `245–264 u`.
- **Verbindliche Rettungskapsel- & Max-Crew-Regel:** Bei Kleinschiffen (`1.0×`, Max-Crew `1–2`) ist das Cockpit selbst die individuelle Rettungskapsel. Alle größeren Schiffe verwenden **standardisierte, separate konisch-oktogonale Rettungskapseln im Star-Wars-Escape-Pod-Stil** (`utility.escape_capsule.medium` mit `8` Plätzen und `utility.escape_capsule.large` mit `16` Plätze in Gruppe `escape_capsules`), bündig im Rumpf abseits der festen Brücke integriert. Jedes Schiff trägt immer mindestens so viele Kapseln, dass `Kapselanzahl × Plätze >= Max-Crew` erfüllt ist (`1×` bis `6×` pro Schiff). Angedockt und nach der Trennung bleibt jeweils eine geschlossene Hülle bestehen; Details stehen in Abschnitt 4.7 und [Rettungskapseln](docs/escape-capsules.md).
- **Verbindliche Detail-Entscheidung:** Drei Stufen: 3–5 Hauptmassen; Fasen, Gondeln, Container und Einzüge als Geometrie; Panelfugen und Luken im gemeinsamen Trimsheet. Ziel sind höchstens drei Materialien je Schiff (Hülle, Fensterlicht, Triebwerk); Farbe kommt aus Vertex-Colors.
- **Verbindliche Container- & Tank-Regel:** Externe Cargo-Container sind **eigene Assets** und **abwerfbar**. An Containern und Tanks sitzen **nie** Türme oder andere Hardpoints. Details in Abschnitt 4.8.
- **Verbindliche Turret- & Unterseiten-Regel:** Türme sitzen ausschließlich auf der Oberseite (`+Y`, bei kleinen Schiffen mittig auf `X = 0`, ohne Turrethügel/Podeste). Da Schiffe später landen können, bleibt die Unterseite (`−Y`) frei von vorstehenden Hardpoints, Türmen oder tiefen Kiel-/Bauchaufbauten (einzige Ausnahme: abwerfbare Container im Mittelstreifen, §4.11); Brücken und Aufbauten sind fließend in die Hülle integriert statt als aufgesetzte Kästen.
- **Verbindliche Werftschiff-Regel:** Bau, Reparatur und Bergung sind Ausstattungen **eines** Werftschiffs (`ship.concept.01.werft`) mit externen Werkzeugen an Utility-Hardpoints.
- **Verbindliche Hardpoint-Integration:** Physische Aufnahmen werden vertieft und möglichst bündig in die Hülle eingesetzt, nicht als aufgeschraubte Außenringe oder Klotz-Anbauten ergänzt; Details in Abschnitten 4.2 und 5.1.
- **Verbindliche Spielentscheidung:** Mining-Laser zuerst, Bohrer später als kontaktbasiertes Spezialmodul und Gas über ein eigenes Scoop-System; Details in Abschnitt 4.6.
- **Beweisgrenze:** Dieses Dokument ändert keine Analyseaussagen und verlieht keinem Konzeptmodell den Status `implemented` oder `runtime_verified`.

## Verwandte Dokumente

- [Architektur und Simulationsgrenze](docs/architecture.md)
- [Vorhandener Modellkatalog](docs/procedural-model-catalog.md)
- [Schiffs-Designvorschläge und Stilfamilien](docs/ship-design-proposals.md)
- [Hardpoint-Empfehlung für Ober- und Unterseite](docs/ship-hardpoint-surface-recommendation.md)
- [Rettungskapseln und Cockpit-Trennmodule](docs/escape-capsules.md)
- [Schiffskonzepte](docs/ship-concepts.md)
- [Universelle Module, Waffen und Loadouts](docs/universal-loadouts.md)
- [Stationskatalog](docs/station-catalog.md)
- [Stationsdesign](docs/station-design.md)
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
| **Lang, flach, aus einem Guss** | Ab Klasse L und bei Stationen: durchgehender Rumpf mit spitzem Bug, Anbauten bündig, Triebwerke in einer Reihe am Heck. Maßstab ist der Kronenträger. Bis Klasse M bleiben die Schiffe, wie sie sind |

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

**v3-Farbregel 70/20/10:** Grundton mittelhell (`#C3C7C4`), Sekundärton (`#68737F`), dazu **ein** Akzent je Rolle: Generalist `#2E86AB`, Händler `#B4492F`, Bergbau `#E5831F` mit Erzbraun `#8A6247`, Passagier `#D4A93A` (Dienstschiffe nach §3). Fensterlicht warm (`#FFD9A0`), Triebwerke Cyan (`#63D8FF`). Die Tabelle oben bleibt für Stationen, Waffen und spätere Fraktionen gültig.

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

## 3. Rollen und Schiffsliste (v3)

Wenige Spezialisten, mehr Generalisten: Spezialrollen sind Ausstattung oder Variante eines Rumpfs, keine eigenen Schiffe.

| Rolle | Masse-Idee | Akzent |
|---|---|---|
| Generalist | Keil-Vorschiff, offene Modulbucht, abgesetzte Gondeln | Blau |
| Händler | Schmales Rückgrat mit sichtbaren Containern hinter offenen Spalten | Rotbraun |
| Bergbau | Offene Arbeitsarme vorn, Erzsilos hinten | Orange |
| Kampf | Gespaltener Bug, breite Panzerschultern | je Fraktion |
| Industrie | Portal oder Ausleger um einen offenen Arbeitsraum | Orange |
| Passagier | Geschlossener, langer Rumpf mit dichten Fensterreihen, viele Kapselluken | Gold `#D4A93A` |
| Dienst | Werkzeug der Aufgabe sichtbar: Kreuz und Strahlen (Rettung), offenes Schleppgerüst (Schlepper), schlanker Pfeil (Patrouille) | Rettung Weiß mit Rot, Schlepper Grün `#3F9E6B`, Patrouille Dunkelblau `#3A5A8C` |

### 3.1 Die 25 Schiffe und das Bauschiff

Die neuen Namen sind **Vorschläge** und noch nicht im Code. `asset_id`s bleiben stabil; nur der Anzeigename würde sich ändern.

| Rolle | Neuer Name (bisher) | `asset_id` | Größe | Übernimmt | Stand |
|---|---|---|---|---|---|
| Generalist | **Lotse** (Scout) | `ship.m2.scout` | S | 06 Spähpfeil | v3-Graybox |
| Generalist | **Kompass** (Standard) | `ship.m2.standard` | S | | v3-Graybox |
| Generalist | **Meridian** (Allrounder) | `ship.concept.14.allrounder` | M | 10, 13 | v3-Graybox |
| Generalist | **Passat** (Küstenspeer) | `ship.concept.19.kuestenspeer` | M | 18, 20 | v3-Graybox |
| Generalist | **Horizont** (Dauerwache) | `ship.concept.15.dauerwache` | L | 16, 17, 29, 30 | v3-Graybox |
| Händler | **Depesche** (Kurier) | `ship.concept.09.kurier` | S | | v3-Graybox |
| Händler | **Kogge** (Kontor) | `ship.concept.08.kontor` | M | | v3-Graybox |
| Händler | **Holk** (Hauler) | `ship.m2.hauler` | L | | v3-Graybox |
| Händler | **Galeone** (Karawane) | `ship.concept.07.karawane` | L | | v3-Graybox |
| Bergbau | **Maulwurf** (neu: Kleinschürfer) | `ship.concept.31.kleinschuerfer` | S | | v3-Graybox |
| Bergbau | **Dachs** (Schürfer) | `ship.concept.11.schuerfer` | M | | v3-Graybox |
| Kampf | **Sperber** (Pfeil) | `ship.concept.05.pfeil` | S | 04 | v3-Graybox |
| Kampf | **Hornisse** (Glaskanne) | `ship.concept.21.glaskanne` | M | 22 als Variante | v3-Graybox |
| Kampf | **Seeadler** (Sturmgeleit) | `ship.concept.28.sturmgeleit` | XL | 27 | v3-Graybox |
| Kampf | **Horst** (Kronenträger) | `ship.concept.25.kronentraeger` | XXL | 26 | v3-Graybox |
| Industrie | **Amboss** (Werft) | `ship.concept.01.werft` | M | 02, 03 | v3-Graybox |
| Industrie | **Zisterne** (Tanker) | `ship.concept.24.tanker` | L | 23 | v3-Graybox |
| Passagier | **Schwalbe** (neu: Zubringer) | `ship.concept.32.zubringer` | S | | v3-Graybox |
| Passagier | **Kranich** (neu: Fähre) | `ship.concept.33.faehre` | M | | v3-Graybox |
| Passagier | **Albatros** (neu: Liner) | `ship.concept.34.liner` | L | | v3-Graybox |
| Dienst | **Storch** (neu: Rettungsschiff) | `ship.concept.35.rettung` | S | | v3-Graybox |
| Dienst | **Biber** (neu: Schlepper) | `ship.concept.36.schlepper` | M | | v3-Graybox |
| Dienst | **Habicht** (neu: Patrouillenboot) | `ship.concept.37.patrouille` | S | | v3-Graybox |
| Gas | **Pelikan** (Gassammler) | `ship.concept.12.gassammler` | M | Variante des Dachs | v3-Graybox |
| Gas | **Libelle** (neu: Kleingassammler) | `ship.concept.38.kleingassammler` | S | Variante des Maulwurfs | v3-Graybox |

Dazu kommt als 26. Schiff das Bauschiff **Polier** (`ship.concept.39.polier`, Industrie, XL, `260 u`, v3-Graybox). Es ist länger, als die Maßstabskurve für XL vorsieht (Vorgabe zum Bauschiff), und baut Stationen, Plattformen und Satelliten; Einzelheiten in [Schiffsmodelle](docs/ship-models.md#bauschiff-polier).

Alle 25 Schiffe sind als v3-Graybox gebaut. Offen ist die Abnahme aus der Verfolgerkamera auf dem Zielgerät. Katalog, Showroom und [Schiffskonzepte](docs/ship-concepts.md) führen noch die alten 33 Einträge; die neuen Schiffe (31–38) zeigt der Modellviewer ohne Katalogeintrag. Gas, Gaswolken und das Sammeln gibt es im Spiel noch nicht; die beiden Gassammler haben Klassen, aber kein Sammelwerkzeug.

Modelle, Turmpositionen, Container, Docks, Buchten, Drohnen und Fahrwerk: [Schiffsmodelle](docs/ship-models.md).

### 3.2 Rundumschutz: 360°-Schilde, gestaffelte Turm-Kurve und No-Fire-Selbstschutz

- **Landefähigkeit bleibt verbindlich:** Alle Schiffe behalten eine flache, hardpointfreie `-Y`-Unterseite. Zusätzliche Türme größerer Klassen sitzen ausschließlich bündig versenkt auf `+Y`-Decks (Bug, Heck und seitliche Schulter-/Flankensponsons deutlich über der Landeebene, ohne Turmhügel).
- **360°-Drehkränze ohne Clipping oder Selbstbeschuss:** Alle rotierenden Türme drehen horizontal voll um `360°` (`yaw_half_angle = PI`), nutzen aber eine deckfreie Mindestelevation (`min_pitch >= 0.05 rad` auf Oberdecks) sowie eine deterministische Strahl-vs.-Eigenschiff-Prüfung (`FireBlockReason::SelfOccluded`) gegen lokale Kollisionsboxen von Rumpf, Brücke, Insel, Kran, Kapseln und Flügeln. Ein Turm klippt niemals durch eigene Bauteile und feuert nicht durch eigene Flügel oder Aufbauten hindurch; auf mehrtürmigen Schiffen übernimmt der jeweils freie Nachbarturm.
- **360°-Kugelschilde nach Größe und Rolle:** Jedes Schiff erhält einen 360°-Energieschild, der auch die unbewaffnete Lande-Unterseite bei Anflug und Manövern schützt. Schildkapazität, Regenerationsrate und Regenerations-Delay skalieren nach Größe und Rolle (implementiert für die vier M2-Klassen `Scout 160`, `Standard 260`, `Miner 650`, `Hauler 1.400`; Konzept-Zielwerte für alle 30 Katalogschiffe in `docs/ship-concepts.md`). Schildregeneration ist an `EnergyState` (`EnergyPriority::WeaponsDefense`) gekoppelt und unterliegt einem Treffer-Delay sowie einem längeren Reboot-Delay nach Schildbruch.

## 4. Modulare Asset-Familien

### 4.1 Detailhierarchie und Exportstruktur

Im Runtime-Export werden statische Teile nach Material zusammengeführt. Separate Kinder bleiben für bewegliche Pivots, montierbare Waffen, aktive Utility-Arme und Kapseln mit aktiver Trennfunktion erhalten.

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
| **Autocannon fest** (`F`) | **Kompaktverschluss:** kurzes Gehäuse mit seitlicher Magazintrommel | **Zwillingslauf-Sattel:** zwei Läufe unter quer aufgesetztem Kastenmagazin mit Gurtschächten | **Gepanzerte Revolverkanone:** Laufbündel zwischen zwei großen Trommeln, Motorblock obenauf |
| **Autocannon Turm** (`T`) | **Offene Pivotlafette:** Säule mit geteiltem Schutzschild und Kastenmagazin | **Facettiertes Geschützhaus:** geschlossener Turm mit Seitentrommeln und Doppellauf | **Barbette:** achteckiger Sockel, Munitions-Heckausleger und Revolverlauf in Panzerblende |
| **Schwarmraketen** (`M`, drehbar; nur S, M) | **Waben-Kassette:** Kasten mit sechs Mündungen in einer Gabel | **Breite Trommel:** acht Mündungen im Kranz zwischen zwei Wangen | – |
| **Torpedo** (`M`, drehbar; nur L) | – | – | **Schwere Rohrwiege:** zwei lange Rohre mit Rückgrat in hohen Wangen |
| **Minenwerfer** (`M`, drehbar) | **Kurze Schienenrutsche:** Zuführung vorn, zwei sichtbare Minen | **Revolvertrommel:** liegende Trommel über einer Heckrutsche | **Doppelrutsche:** Vorratsbunker über zwei Rutschen |

Feste und drehbare Varianten besitzen unterschiedliche Basen, teilen sich aber das gemeinsame Trimsheet-Material.

**Varianten:** Jede Familie hat eine Grundform und drei Varianten (universelle Loadouts §4.3). Der Körper einer Größe bleibt, die Variante tauscht den Aufsatz an Mündung, Rohr oder Dach und färbt ihn: Grundform hellgrau, danach Orange, Blau und Warngelb in der Reihenfolge des Waffenkatalogs. Der Aufsatz unterscheidet sich auch als Silhouette, nicht nur in der Farbe.

**Aufbau der Dateien** (`scripts/blender/v3/build_weapons.py`):

- `asset_id` ist die Waffen-ID der Simulation, `weapon.<gruppe>.<variante>.<s|m|l>`.
- Türme und Werfer stehen mit dem Ursprung auf dem Deck: `Mount` → `PIVOT_YAW` (Achse `+Y`, voll drehbar) → `PIVOT_PITCH` (Achse `+X`, `0` bis `1 rad`). Kein bewegliches Teil taucht bei voller Erhöhung unter das Deck.
- Feste Waffen sind auf ihren Hardpoint zentriert und haben nur `Mount` mit einer flachen Grundplatte.
- `MUZZLE_<asset_id>_<n>` markiert jedes Rohr, Richtung `−Z`; beim Minenwerfer zeigt die Mündung am Heck nach `+Z`.
- Geschosse, Minen und Täuschkörper heißen `projectile.<Munitions-ID>` (Handelskonzept §3.2), Ursprung in der Mitte, Spitze nach `−Z`. Die Lockmine gleicht dem kleinen Frachtcontainer; nur ein rotes Auge am Heck verrät sie.

### 4.4 Stationen

Stationen bestehen aus einem gemeinsamen Kern und rollenspezifischen Modulen. Werft-, Handels-, Raffinerie-, Modulhersteller-, HQ-, Polizei- und Jumpgate-Funktionen werden durch Anbauten und Ausstattung lesbar, nicht durch zwanzig vollständig unabhängige Grundformen. Die Standorte, ihre Modelle, Docks und Turmhardpoints beschreibt das [Stationsdesign](docs/station-design.md). Beschlossen für den Umbau (Stationsdesign §11): Buchten liegen hinter einem gemeinsamen Schlund im Stationskern, große Schiffe docken an Flügelkais, die aus dem Rumpf wachsen; Deckstapel und Rohrarme werden abgelöst.

**Werft (Station):** Hinter dem Kopfbau mit den Toren liegen drei offene Baudocks aus gelben Portalen mit Traktorprojektoren: ein großes (`110 × 90 × 440`, für jedes Schiff bis zum Horst) und zwei kleine darunter (`80 × 55 × 200`, bis zum Amboss). Jedes Dock hat seine Drohnenklappen in der Rückwand des Kopfbaus; fertige Schiffe kommen an eigene Auslieferungsplätze neben den Docks. Maße und Koordinaten: [Stationsdesign §11.6](docs/station-design.md).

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
- **Verbindlich für alle abgetrennten Teile:** Kapseln und Container haben sichtbare Schubdüsen mit kurzen Gasstößen, treiben `10 s` und stehen dann fest; ab `7 s` bremsen Gegendüsen mit sichtbarem Gegenschub. Beim Scout ist das Cockpit die Kapsel; bei größeren Schiffen liegen die Kapseln nahe der Brücke (Holk: je eine links und rechts). Ein zerstörtes Schiff, auch das des Spielers, lässt sein Wrack zurück.
- Die App implementiert bereits eine sofortige NPC-Ejection als Prototyp: Die bisherige Entität wird inert, alle ihr betreffenden Kommandos werden zentral abgelehnt und die Kapsel driftet mit festem 60-Hz-Schritt nach `+Y`. Rumpf und Hardpoints werden ausgeblendet. Die vollständige Zustandsmaschine `attached → separating → free → recovered`, Bergung, Save/Load und der Geräte-Laufzeitnachweis bleiben offen; Details stehen in [Rettungskapseln](docs/escape-capsules.md) Abschnitt 5.

### 4.8 Externe Container und Tanks

- Jeder externe Container ist ein eigenes Asset (`cargo.container.*`) mit Ursprung in seiner Mittelachse. Die Halterungen (Klammern) bleiben am Rumpf.
- Container und Tanks sitzen in Nischen des Rumpfs (§4.11).
- Abgeworfene Container haben Schubdüsen mit sichtbaren Gasstößen, treiben `10 s` (Gegenschub ab `7 s`) und stehen dann fest.
- Keine Türme und keine anderen Hardpoints an abwerfbaren Teilen. Der Rumpf muss auch ohne sie vollständig und geschlossen aussehen.
- **Stand:** an den vier v3-Schiffen umgesetzt, Regeln in §4.11.

### 4.9 Verschlossene Docks

- **Amboss ist keine Großwerft**, sondern ein schlankes, strömförmiges Dockschiff (`168 u`, spitzer Bug) mit **einer** nach oben offenen Bucht (`36 × 16 × 70 u`) mit zwei Liegeplätzen hintereinander. Die Bucht fasst jedes Schiff mit Fahrwerk; dasselbe Maß gilt für alle Buchten auf Schiffen und an Stationen.
- **Panzertore:** vier gleiche Deckplatten (`part.v3.blast_door`), je zwei pro Seite, die teleskopartig seitlich auf die Schultern fahren. Die Tore öffnen in `3 s`; erst dann steigt das Schiff waagerecht und senkrecht heraus. Flug wie beim Abstoßen: `10 s`, Gegenschub ab `7 s`.
- Der Ablauf ist rückwärts abspielbar (Andocken) und so angelegt, dass Stationen ihn später übernehmen können.
- **Schub beim An- und Abdocken (allgemeine Regel, auch für spätere Stationen):** Jedes Schiff, das ein Dock verlässt oder anfliegt, zeigt seine Düsen: beim Start schieben die unteren, beim Andocken die oberen hinein, gebremst wird mit den jeweils anderen.
- **Aufgaben des Werksschiffs (Zielbild, noch keine Spielregeln):** kleine Schiffe bauen; sie im geschlossenen Dock reparieren; Module und Waffen umrüsten; Energie und Munition nachladen; Rettungskapseln und kleine Wracks bergen; beim Stationsbau Bauteile mit den Montagearmen setzen.
- **Baudrohnen-Bucht:** je zwei Klappen an den vorderen Flanken, eigens für den Bau von Plattformen und Satelliten; die kleine Baudrohne ist die Reparaturdrohne (`drone.v3.mend`). Die große Baudrohne (`drone.v3.mend_heavy`, etwa `10 × 5 × 12 u`, zwei Trägergreifer und zwei seitliche Triebwerke) arbeitet an der Werft und am Polier. Schiffe entstehen in der Deckbucht (ohne Animation). Große Stationen baut auch der Polier ([Schiffsmodelle](docs/ship-models.md#bauschiff-polier)).
- **Stand:** Darstellung im Modellviewer. Die Simulation kennt weder Docken an Schiffen noch Bauen.

### 4.10 Manöverdüsen

- **Jedes Schiff** hat sichtbare Düsen in alle sechs Richtungen: vier Blöcke an den Flanken (vorn und hinten, je Seite) plus die Hauptantriebe.
- **Funktion:** Die Simulation verschiebt das Schiff damit vor/zurück, seitlich und auf/ab, ohne es zu drehen; ohne Kommando bremst Gegenschub ab. Grenzen: `35 %` der Höchstgeschwindigkeit, `60 %` der Hauptbeschleunigung; der Energiebedarf zählt zum Antrieb.
- **Wenden:** Gieren und Nicken feuern Bug- und Heckdüsen gegenläufig, beim Loslassen folgt ein kurzer Gegenstoß. Die Drehrate selbst bleibt unverändert.
- **Haupttriebwerk abschaltbar** (HUD-Knopf oder `V`): Gas/Bremse steuert dann nur die Düsen (vor/zurück), Restfahrt des Haupttriebwerks wird abgebremst.
- **Rückwärts:** Die Bremse hält am Stillstand nicht an, sondern fährt langsam rückwärts (höchstens `10 %` der Höchstgeschwindigkeit, auch mit `Shift` + `S`).
- **Speichern:** Düsenzustand, Triebwerksschalter und Kapselflug bleiben im Spielstand erhalten.
- **Steuerung:** `Shift` + `W/S`, `A/D`, `R/F`. Seitlich und auf/ab fehlt auf Touch noch.
- **Lage:** Das Spielerschiff dreht frei um alle drei eigenen Achsen: Gieren, Nicken ohne Grenze (Looping) und Rollen. Die Kamera sitzt fest am Schiff und dreht mit; es gibt kein selbsttätiges Aufrichten. NPCs rollen nicht.

### 4.11 Frachtregel der Außencontainer

- **Zwei Größen:** Großcontainer `100`, Kleincontainer `30` Volumeneinheiten. Die Massegrenze teilt sich im selben Verhältnis wie das Volumen.
- **Jeder Container ist ein eigenes Ding:** Alles, was abwerfbar ist, hat einen eigenen Eintrag mit eigener Ladung, in der Welt wie im Spielstand. Kein Container gehört einem Schiff. Nur der Rumpfraum ist Frachtraum des Schiffs.
- **Plätze:** Wie viele Container ein Schiff tragen kann, hängt von seiner Größe ab. Jedes Schiff kann jeden Container holen. Ein Großcontainer belegt beim Dachs beide Plätze; der Lotse kann einen mittig unter sich tragen.
- **Ausstattung** (Kapazität mit Standard-Frachtmodul und den Containern der Klasse):

| Klasse | gesamt | Rumpf | Container | Lage | gleichzeitig im Strahl |
|---|---|---|---|---|---|
| Scout | 140 | 110 | 1 × 30 | unten mittig | 1 |
| Schürfer | 60 | 0 | 2 × 30 | unten hintereinander | 1 |
| Holk (Hauler) | 800 | 200 | 6 × 100 | seitlich im Spantenrahmen | 3 |
| Standard (Kompass) | 300 | 240 | 2 × 30 | unten nebeneinander | 1 |
| Amboss (nur Modell) | – | – | 4 groß | unten in zwei Reihen | 2 |

(Ein Griff besteht aus vier Strahlen; die Zahl der Emitter am Modell ist davon unabhängig.)

- **Füllfolge:** Beladen füllt zuerst den Rumpf, dann ein Container nach dem anderen; Entladen leert zuerst die Container. Umgebucht wird nichts: Jeder Container behält, was in ihm liegt.
- **Startladung** im Spiel: `110` Nahrung und `5` Erz, damit der Container belegt ist. Daneben treiben ein Kleincontainer mit Nahrung und ein Großcontainer mit Erz.
- **Abdocken** (HUD-Knopf oder `C`, nicht an einer Station angedockt): Alle Container gehen gemeinsam ab, behalten ihre Ladung, treiben `30 u` vom Rumpf weg und stehen nach `10 s`. Kapazität und Masse des Schiffs sinken.
- **Zurückholen** (derselbe Knopf, nochmals für Abbruch): Ohne Container holt das Schiff die nächsten freien, eigene oder fremde, soweit Platz ist. Nur über Traktorstrahlen, Reichweite `100 u`. Gleichzeitig werden so viele geholt, wie die Tabelle nennt. Was schon gehalten wird, darf auf seinem Weg um den Rumpf `20 u` weiter weg sein. Wer schon am Wartepunkt nahe beim Schiff steht (`6 u`), braucht keinen Strahl.
- **Dazuholen** (Knopf „CONTAINER DAZUHOLEN“ oder `K`): Trägt das Schiff schon welche und hat noch freie Plätze, holt es weitere.
- **NPCs:** Auch ihre Container sind eigene Einträge und reisen mit ihnen durch die Sektoren. Wird ein Schiff zerstört, treiben sie frei.
- **Andocken:** Die letzten Meter fliegt der Container mit eigenen Schubdüsen, aber nur an ein stehendes Schiff (unter `0,5 u/s`). In Fahrt halten die Traktorstrahlen ihn nahe am Schiff und nehmen ihn mit. Er fliegt um den Rumpf herum, nie hindurch.
- **Sektorwechsel:** Angedockte Container reisen mit. Freie und noch im Strahl hängende bleiben in ihrem Sektor.
- **Frachtterminal:** Stationen mit Terminal ziehen freie Container in ihre Zellen und geben sie auf Wunsch wieder aus; die Ladung bleibt im Container (`docs/station-design.md` §12.4).
- **Speichern:** Je Container eine Zeile mit Größe, Sektor, Ort, Phase und dem Schiff, das ihn gerade hält, dazu seine Ladung.
- **Anzeige:** Container sind außen sichtbar; der Füllstand steht im HUD (je ein Feld für Rumpf, jeden Container mit seiner Ladung und jeden freien Platz, nach Warenart gefärbt). Der Modellviewer zeigt Abdocken, Traktorstrahl und Andocken mit demselben Ablauf.
- **Modell und Container sind getrennt:** Das Schiffsmodell enthält nur die leere Mulde; der Container ist ein eigenes Modell. Im Modellviewer sind die Container reine Darstellung ohne Ladung; in der Simulation sind sie bei jedem Schiff eigene Einträge.
- **Nischen statt Anbau:** Jeder Liegeplatz ist eine Mulde, in der der Container zu etwa zwei Dritteln verschwindet, mit Rahmen in Akzentfarbe und vier Klammern. Leer zeigt er einen dunklen Boden. Lotse und Dachs haben ausgeschnittene Bodennischen, der Holk einen aufgebauten Spantenrahmen, der Amboss zwei Containerreihen unter dem Rumpf.
- **Vierpunktgriff:** Jeder Halt fasst das Objekt an vier Punkten einer Seitenfläche, möglichst von verschiedenen Emittern. Jeder Emitter zeigt zu seinem Punkt und sieht ihn frei; kein Strahl führt durch die eigene Hülle, angedockte Container, Stationen oder andere Schiffe. Ohne Griff wird nichts bewegt, und der Flugweg wird so gewählt, dass der Griff erhalten bleibt. Die Anzeige sind vier Strahlen und der Rahmen zwischen den Punkten. Dasselbe gilt für die Kapselbergung und den Kapselstrahl der Bergungsstation.
- **Projektoren:** bündige achteckige Fassung im Rumpf, darin drei Klappen und eine Linse, die beim Halten öffnen bzw. ausfahren und pulsiert. Sie sitzen rundum (oben, unten, beide Seiten, Bug und Heck), nie auf Containern: Lotse `12`, Dachs `15`, Holk `21`, Amboss `17`; Radius `0,35 u` bis `2,2 u`.
- **Eine Quelle:** Liegeplätze und Projektoren stehen in `assets/container_rigs.json`; Blender liest die Datei, `scripts/blender/export_container_rigs.py` erzeugt daraus die Rust-Tabelle.
- **Platz fürs Landefahrwerk:** Unten sitzen Container nur im Mittelstreifen. Bug, Heck und die äußeren Flanken der Unterseite bleiben frei; die Beine müssen länger sein als der überstehende Teil. Beim Amboss können die Schürzen selbst als Kufen dienen.
- **Offen:** Die übrigen 13 Schiffe bekommen Nischen und Projektoren beim Neubau.

### 4.12 Schiffskollision

- Das Spielerschiff kann nicht durch andere Schiffe fliegen. Jede Klasse ist eine Kette von Kugeln entlang der Längsachse; nur der Spieler weicht, die NPC-Routen bleiben unverändert.
- Stationen, Container und NPCs untereinander haben noch keine Kollision.

### 4.13 Kapselbergung

- **Ziel:** Nur fremde Rettungskapseln. Eigene Kapseln kann ein Schiff nie andocken. Zum Spielstart treibt eine mittlere Kapsel (§4.9) neben dem Lotsen.
- **Ablauf:** `B` oder „KAPSEL BERGEN“; der Traktorprojektor holt die Kapsel wie einen Container (Reichweite `100 u`, Andocken nur im Stand). Ein zweiter Druck bricht ab bzw. löst die Kapsel, die dann `10 s` lang `30 u` abtreibt.
- **Platz:** Ist die Containernische leer, sitzt die Kapsel darin, sonst direkt unter dem Container.
- **Sperre:** Solange die Kapsel geholt oder festgehalten wird, lassen sich keine Container abdocken oder holen; während Container geholt werden, beginnt keine Bergung.
- **Anflug:** Wie ein Container: erst im Strahl heran, die letzten Meter mit eigenen Schubdüsen (sichtbare Gasstöße).
- **Größe:** Die mittlere Kapsel misst `4,4 × 3,0 × 7,2 u`, ist also ein Deck hoch, mit Einstiegsluke (`1,1 × 1,8 u`) und Fenstern in Standardgröße auf beiden Flanken; `8` Plätze.
- **Stand:** nur für den Lotsen. Die geborgene Kapsel hat noch keine Masse und keinen Inhalt.

### 4.14 Andocken am Werftschiff

- **Im Sektor:** Ein Amboss steht zum Spielstart an Steuerbord des Lotsen. Er bewegt sich nicht.
- **Anfragen:** `E` innerhalb von `300 u` um einen Anflugpunkt weist den nächsten passenden Platz zu, dessen Tore öffnen. Solange der Pilot noch selbst fliegt, wandert die Zuweisung auf einen Platz mit, der mehr als `10 u` näher ist, auch zum anderen Dock. Direkt an einer Sektorstation gilt `E` weiter der Station. In dieser Reichweite gilt `E` dem Amboss, nicht einer Station.
- **Leitführung:** Ab `120 u` vor dem Anflugpunkt übernimmt der Autopilot: um den Rumpf herum zum Punkt, waagerecht in Buchtrichtung ausrichten, senkrecht absenken. Die Düsen zeigen Schub und Gegenschub.
- **Angedockt:** Die Tore schließen, die Steuerung ist ohne Wirkung. `E` legt ab: Tore auf, senkrecht hinaus, am Anflugpunkt übernimmt wieder der Pilot.
- **Abbrechen:** `E` bricht ab, solange das Schiff noch über dem Deck ist.
- **Sperren:** Nur der Lotse; nicht während Container oder Kapsel geholt werden. In der Bucht wird nichts ab- oder angekoppelt. Eine mitgebrachte Kapsel geht beim Andocken an den Amboss über.
- **HUD:** Unten in der Mitte stehen Reichweite, Leitstrahl mit Entfernung, „LEITFUEHRUNG AKTIV“ mit Schritt und „ANGEDOCKT“.
- **Noch offen:** Reparieren, Umrüsten und Nachladen im Dock; Kampfsperre; größere Schiffe und Stationen.

### 4.15 Bergungsstation

Koordinaten relativ zur Stationsmitte (`+X` rechts, `+Y` oben, `−Z` Buchtenseite). Asset `station.salvage`, Akzent Grün `#3F9E6B`, Warnfarbe `#E0B23A`. Im Sektor bei `(−480, 0, 140)`. An Stationen haben waagerechte Buchten Vorrang.

| Bauteil | Lage und Maße |
|---|---|
| Kern | Achteckturm, Radius `16`, `y −40…+45`, Umlaufstege, Leitstand-Glasring, Schüsseln und Mast |
| Hangarblock | `x −52…+52`, `z −70…−16`, `y −25…+5`; auf dem Dach Luken, Lüfter, Fracht und zwei Kräne |
| Buchten 1 / 2 | Öffnung `31 × 11` in der Front, Mitte `x ±26` (Bucht 1 aus Anflugsicht links), Einflug waagerecht |
| Kapselbucht | Öffnung `16 × 10` mittig darüber, vier Halterungen |
| Dockarm | geschlossene Röhre `x +16…+180`, Durchmesser `11`, `z +10`, Fensterband, Kontrollkopf an der Spitze |
| Klammern / Schleuse | `x 46` und `164` / `x 156`, fahren von `z 15` bis zum Rumpf aus |
| Lagerhalle / Radiatoren | `x −44…−16` mit Rolltor / drei Platten bis `x −84` |
| Traktorprojektoren | Ring mit acht Köpfen bei `y 24`, je einer oben, unten und über der Kapselbucht |

| Liegeplatz | Schiffe | Anflugpunkt | Endlage | Bug |
|---|---|---|---|---|
| Bucht 1 / 2 | Lotse | `(±26, −18,7, −130)` | `(±26, −18,7, −49)` | `+Z` |
| Dockarm | Holk | `(112, 0, 110)` | `(112, 0, 46)` | `+X`, Backbord zum Arm |

Ablauf wie in §4.14, mit zwei Unterschieden: Die Leitführung übernimmt an der Station nur, wenn die gerade Linie zum Anflugpunkt frei ist. Am Dockarm fahren nach dem Ankommen Klammern und Schleuse in `2 s` aus und vor dem Ablegen ein.

- **Mannschaftstüren:** In den Buchten sitzen Türen für das Personal. Sie sind nur Grafik und Maßstab.
- **Torplatten:** Geschlossen liegen sie bündig im Rumpf, die inneren heben sich erst beim Öffnen.
- **Kapselstrahl:** Eine treibende Kapsel näher als `300 u` wird mit `14 u/s` um den Rumpf herum in die Kapselbucht gezogen, die Tore öffnen und schließen dabei. Das gilt für ausgestoßene Schiffe (nach der Abstoßphase) und für eine losgelassene Bergungskapsel.
- **Testhilfe:** `Tab` wechselt zwischen Lotse und Holk.

### 4.16 U-Platz und Täuschkörperwerfer

- **Jedes Schiff hat mindestens einen U-Platz**, sichtbar als quadratische warngelbe Fassung (rund bleibt Türmen, achteckig Projektoren vorbehalten).
- **Jedes Schiff hat fest eingebaute Täuschkörperwerfer** (2 an S und M, 4 ab L), zusätzlich zum U-Platz und außerhalb von Buchten, Containerwegen, Drohnenschächten, Düsen und Kanzeln.
- **Täuschkörper sind heiße, glühende Kugeln. Sie sind Munition und müssen fabriziert werden.** Magazine, Salven und Fertigung führt die Simulation ([universelle Loadouts, Abschnitt 4a](docs/universal-loadouts.md#4a-täuschkörper-munition)).
- **Jedes Schiff hat einen eingebauten Scanner** ohne eigenes Bauteil am Modell; U-Belegung und Werte stehen in Abschnitt 4b.
- `LAYOUT` der Schiffsmodule führt `utility` und `decoys`; der Modellviewer wirft Täuschkörper mit dem Knopf oder `T` (`crates/game/src/decoys.rs`).

### 4.17 Luftschleusen und Kopplung

- **Schleusen** sitzen an beiden Flanken (`LAYOUT["airlocks"]`): Lotse, Kompass und Klasse M je eine, L zwei, XL und XXL drei. Die übrigen sieben S-Schiffe (Depesche, Sperber, Habicht, Storch, Schwalbe, Maulwurf, Libelle) haben keine und brauchen keine. Die vorderste Schleuse ist die, an der der Schlauch eines Kais ankommt.
- **Zwei Schiffe koppeln** (`crates/simulation/src/coupling.rs`): `E` fragt das nächste Schiff in `90 u` an, das eigene fliegt selbst heran, der Partner hält still; `E` trennt wieder. Bei Dock oder Station gehört `E` zuerst diesen. Auch `SimulationCommand::Couple` und `Uncouple`; Kopplungen in jeder Phase und wartende Befehle werden gespeichert.
- **Ab Klasse M** liegen beide Schiffe Bord an Bord, Flankenschleuse an Flankenschleuse.
- **Ein S-Schiff** legt mit dem Cockpit (Bug) voran im rechten Winkel an die Flankenschleuse seines Partners. Ist der Partner das S-Schiff und das anfragende Schiff größer, legt sich das große mit der Flanke vor den Bug. Lotse und Kompass gehen selbst mit dem Cockpit voran und nehmen als Partner ein anderes S-Schiff an ihrer Flanke auf. Zwei S-Schiffe ohne Flankenschleuse können nicht koppeln.
- **Schleusenbrücke:** Ein Faltbalg wie eine Harmonika fährt in `1,5 s` aus der Flankenschleuse (Querschnitt `3 × 3`). Vor einem S-Schiff passt sich die Mündung der Cockpitgröße an und schließt sich um die Mitte des Cockpits. Erst wenn die Brücke angekommen ist, gilt das Paar als gekoppelt.

| Schiff | Mündung (Breite × Höhe) |
|---|---|
| Lotse | `2,6 × 2,4` |
| Kompass | `4,2 × 3,4` |
| Depesche | `2,6 × 3,3` |
| Sperber | `2,1 × 3,6` |
| Habicht | `3,0 × 3,6` |
| Storch | `4,2 × 3,9` |
| Schwalbe | `3,4 × 3,3` |
| Maulwurf, Libelle | `4,4 × 4,4` |

- **Anflug ohne Hüllberührung:** Ein Paar mit S-Schiff führt den Weg um den Partner herum und dreht erst außerhalb der Reichweite, in der sich die Hüllen treffen könnten. Zuletzt geht es gerade an die Schleuse.
- **Ablegen:** Erst fährt die Brücke ein. Ein Paar mit S-Schiff setzt danach gerade auseinander, bis Platz zum Drehen ist, dann steuert der Pilot wieder; dasselbe beim Abbrechen während des Heranfahrens. Flanke an Flanke ist das Schiff sofort frei.
- **Beide Schiffe liegen still**, solange sie gekoppelt sind; Schleppen und Umladen gibt es nicht. NPC-Schiffe können Partner sein, aber nicht selbst anfliegen.
- **Alte Spielstände** mit einem S-Schiff Bord an Bord bleiben so liegen, bis die Kopplung gelöst wird.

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

Falls glTF verwendet wird, sind vor der Integration die benötigten Bevy-Features, der Exportweg, Materialunterstützung und der Android-Build zu prüfen. Schiffe zeigen nur freigegebene GLBs; aus Code erzeugt werden noch Stationen der M1-Simulation, Jumpgates, Asteroiden, Waffen und Türme ohne Modell, Projektoren und Dockklammern.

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
- **Instancing & Batching:** Identische Waffen, Raketenpods und Frachtcontainer bleiben Instancing-fähig; statische Rumpfteile eines Schiffs werden für die Runtime zusammengeführt. Nur Kapseln mit aktiver Trennfunktion bleiben separate Nodes; nicht trennbare Kapseln werden mit der Hülle zusammengeführt.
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
| **A3 – Erweiterung weiterer Klassen** | Weitere Schiffsklassen und Stationsrollen schrittweise ergänzen | Neue Varianten sind visuell und technisch geprüft |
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
| Modelle | Viewer und Sektor zeigen die freigegebenen v3-GLBs; keine aus Code erzeugten Schiffs-Platzhalter mehr; zwei über je ein Jumpgate (lila Raute) verbundene Sektoren mit atomarem Ein-Sektor-Wechsel sind Prototyp | Reproduzierbar erzeugte, modulare und materialbasierte Final-Assets |
| Katalog | 33 Schiffseinträge und 28 Waffenmodell-Einträge; die beiden Piloten ändern keine Spielmechanik | Derselbe stabile ID-Raum mit geprüften finalen Varianten |
| Hardpoints | Transform-Frames im Katalog, Türme an den v3-Sockeln | Physische Aufnahmen plus separate Debug-Darstellung und exakte Simulations-Transforms |
| Materialien | Einfache StandardMaterial-Farben und untexturierte konstante PBR-Graybox-Materialien | Gemeinsame PBR-Materialien, Atlanten und kontrollierte Emissive-Masken |
| LOD/Animation/VFX/Audio | LOD0–LOD2 und Kollision für aktive Waffen und die beiden Graybox-Piloten; kein finales LOD-/Animationssystem im Spiel | Versionierte und budgetierte Asset-Familien |
| Nachweis | Headless-/Desktop-Tests sowie Asset-Builds und Persistent-Reopen; keine A15-Messung der neuen Piloten | Zusätzlich Integrationstests und benannte A15-Laufzeitnachweise |

Diese Gegenüberstellung ist eine Produktionsroadmap, **kein Implementierungsnachweis für das Zielbild**.

## 13. Historie: Designverbesserungen vor v3 (Graybox, Assets gelöscht)

Der folgende Abschnitt beschreibt den **historischen Graybox-Stand vor der Archivierung der 33 Schiffs-Asset-Sets**, deren Dateien inzwischen gelöscht sind; er ist kein Nachweis für eine aktive Runtime-Integration oder den neuen Scout-Piloten:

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
  - Individuelle Überarbeitung von `reference` (`turret_pulse` S/M/L) und `weapons` (übrige 25 Modelle) mit eigenen konstruktiven S/M/L-Bauformen.
  - Eigenständige konstruktive S/M/L-Bauformen gemäß Abschnitt 4.3 statt bloßer Lauf-Veränderung (z. B. *Turret Pulse* Kalotte / Gabel-Wiege / Kasematt-Turm; *Point Defense* Optik-Kugel / Radom-CIWS / AESA-Batterie; *Missile* als drehbare `MissileLauncher` mit Clip-Pod / Klappen-Starter / Doppel-Wiege; *Heavy Cannon* mit Mündungsbremsen ohne Cyan-Glow; *Mining Beam* mit Industrie-Schutzbügeln/Trümmerschild/Kran-Gegengewicht).
  - Alle 28 Waffen liegen im Mobile-Budget für schwache Android-GPUs (Core-M6 / A15): `140–916` Tris bei LOD0 mit sauberer Reduktion über LOD1 und LOD2.
