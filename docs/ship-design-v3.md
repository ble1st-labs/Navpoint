# Schiffsdesign v3 – Empfehlung

> Die Ordner `assets/assets-old/` und `assets/oldv2/` sind gelöscht; Pfade dorthin in diesem Dokument sind Historie.

- **Status:** Vorschlag zur Entscheidung. `design.md` und `docs/ship-concepts.md` sind unverändert.
- **Grundlage:** `design.md`, `docs/ship-concepts.md`, Sichtung der 33 `three_quarter`-Previews unter `assets/oldv2/previews/`, Messung der LOD0-GLBs, Webrecherche zu Galaxy on Fire und Star Trek: Discovery.
- **Grenzen der Recherche:** Zu Galaxy on Fire konnten keine Bilder angesehen werden; Aussagen zur Optik sind Text und Einschätzung. Die Discovery-Quellen sind überwiegend Fanseiten. Alle Zahlenwerte hier sind eigene Startwerte, nicht aus den Vorlagen gemessen.
- **Abgrenzung:** Übernommen werden Prinzipien, keine Schiffe, Logos oder Formen (`design.md` §1.2).

## 1. Befund zum jetzigen Stand

| Beobachtung | Folge |
|---|---|
| Keine Texturen in allen 33 GLBs, keine Fensterreihen | Kein Maßstabshinweis: Ein 180-u-Schiff wirkt wie ein Boot |
| 5–11 Materialien je Schiff, Farbe nur als Flächenfarbe | Teuer in Draw Calls und trotzdem glatt |
| 2.100–13.800 Dreiecke | Detailarmut liegt nicht am Budget; die großen liegen schon am oder über dem Limit |
| Die meisten Schiffe sind derselbe flache, extrudierte Keil | Klassen verschwimmen, vor allem ab Korvette |
| `design.md` verlangt ab Korvette „vergrößerte, mehrstufige“ Brücken | Diese Regel arbeitet gegen die Größenwirkung |

## 2. Leitbild: „Industrielle Expedition“

Von **Galaxy on Fire**: eine Masse-Idee pro Rolle, sichtbare Fracht und Werkzeuge, klares Color Blocking, Details gemalt statt modelliert.
Von **Discovery**: lange, flach facettierte Rümpfe, Negativräume, abgesetzte Triebwerksgondeln, Fensterreihen, sparsame warme Lichter und ein Akzentstreifen.
Bewusst nicht von Discovery: feine Panelstruktur (auf dem Handy unsichtbar), dünne Flügel, zackige Überladung.

### Acht Regeln

1. **Silhouettentest:** Jede Rolle ist bei etwa 64 px als schwarze Fläche erkennbar, von oben und schräg.
2. **Ein Negativraum pro Schiff:** Bugspalt, Gondelabstand oder Frachtlücke, breit genug für den Handybildschirm. Keine Gitter.
3. **Konstante Maßstabsteile:** Fenster (Start: 0,8 × 0,4 u), Deckabstand (3 u), Luke und Dockport sind auf allen Schiffen gleich groß. Größere Schiffe bekommen mehr davon, nie größere.
4. **Brücke klein:** Kleinschiff-Canopy 12–15 % der Länge; mittlere Schiffe höchstens 6 %; große höchstens 4 % und nur etwa ein Deck über dem Rumpf.
5. **Drei Detailstufen:** 3–5 Hauptmassen; Fasen, Einzüge und Gondeln als Geometrie; Panelfugen, Luken und Fenster im Trimsheet.
6. **Farbe 70/20/10:** Grundton mittelhell, Sekundärton, Akzent. Ein Streifen je Schiff.
7. **Lichtcode:** Triebwerksfarbe je Fraktion, warme Fenster, Funktionslichter nur an Werkzeugen und Waffen.
8. **Gemeinsamer Teilesatz:** Gondeln, Brückenmodule, Luken, Container, Werkzeugarme mit festen Kombinationsregeln.

### Rollenformen

| Rolle | Masse-Idee |
|---|---|
| Generalist | Keil-Vorschiff, offene Modulbucht in der Mitte, zwei Gondeln |
| Kampf | Gespaltener Bug, breite Panzerschultern |
| Händler | Schmales Rückgrat mit sichtbaren Containern, Brücke vorn oder hinten |
| Schürfer | Werkzeugarme oder Kiefer vorn, Erzsilo hinten |
| Industrie | Portal oder Ausleger um einen offenen Arbeitsraum |

## 3. Technik

- Ein gemeinsames 1K-Trimsheet (BaseColor, ORM, Normal) plus Emissive-Maske; Ziel 1–2 Materialien je Schiff.
- Fraktionsfarbe über Vertex-Colors oder UV-Regionen.
- Dreiecksbudgets aus `design.md` §7.1 beibehalten.
- Texturiertes GLB zuerst in Bevy und auf dem Zielgerät prüfen (`design.md` §6.2).

## 4. Schiffsliste: 33 → 17

Spezialrollen werden zu Ausstattung. Händler und Schürfer bekommen eine durchgehende Aufstiegsleiter.

| Gruppe | v3-Schiff | Größe | Übernimmt |
|---|---|---|---|
| Generalist | Scout | S | 06 Spähpfeil |
| Generalist | Standard | S | |
| Generalist | 14 Allrounder | M | 13 Wechselwerk, 10 Vermessungsstern |
| Generalist | 19 Küstenspeer (Korvette) | M | 18, 20 |
| Generalist | 15 Dauerwache (Fregatte) | L | 16, 17, 29, 30 (nur als spätere Ausstattung) |
| Handel | 09 Kurier | S | |
| Handel | 08 Kontor | M | |
| Handel | Hauler | L | |
| Handel | 07 Karawane | XL | |
| Bergbau | **Neu:** Kleinschürfer | S | Einstiegsschiff, fehlt bisher |
| Bergbau | 11 Schürfer | M | 12 Gassammler als Variante |
| Kampf | 05 Pfeil | S | 04 Sturmpfeil |
| Kampf | 21 Glaskanne | M | 22 Salve als Variante |
| Kampf | 28 Sturmgeleit (Zerstörer) | XL | 27 |
| Kampf | 25 Kronenträger | XXL | 26 |
| Industrie | 01 Werft | L | 02, 03 |
| Industrie | 24 Tanker | L | 23 |

Fünf Generalisten, vier Händler, zwei Schürfer, vier Kampfschiffe, zwei Industrieschiffe. Ein großer Schürfer lohnt erst, wenn Bergbau im Spiel eine dritte Stufe braucht.

## 5. Reihenfolge, damit v3 die letzte Runde wird

1. **Stilprobe mit drei Schiffen:** Scout, Schürfer, Hauler (alle mit Simulationsklasse, klein bis groß). Dazu Trimsheet und Teilesatz.
2. **Abnahme** im Spiel aus der Verfolgerkamera: Silhouettentest, Größenwirkung nebeneinander, FPS auf dem A15. Erst wenn das gefällt, geht es weiter.
3. Restliche S- und M-Schiffe.
4. L bis XXL zuletzt; sie brauchen die Mechaniken am wenigsten dringend.

## 6. Nötige Änderungen bei Zustimmung

- `design.md`: Brückenregel, Palette um Akzent und Fensterlicht, Maßstabsteile, Trimsheet als Pflicht.
- `docs/ship-concepts.md`: Liste auf 17. Die Datei ist per `include_str!` in `crates/game/tests/model_catalog.rs` eingebunden.
- Code: Katalog (Test erwartet 61 Einträge), Showroom (Tests erwarten 33 Schiffe) und die generierten Tabellen.

## Quellen

- https://www.pocketgamer.com/articles/024623/sponsored-feature-behind-the-scenes-of-galaxy-on-fire-2/
- https://www.pocketgamer.com/galaxy-on-fire-2-valkyrie/sponsored-feature-the-making-of-galaxy-on-fire-2-valkyrie/
- https://galaxyonfire.wiki.gg/wiki/Ships
- https://galaxyonfire.wiki.gg/wiki/Freighter
- https://www.ex-astris-scientia.org/schematics/discovery_federation.htm
- https://www.ex-astris-scientia.org/articles/scaling-issues.htm
- https://www.ex-astris-scientia.org/rankings/ten-ship-mistakes.htm
- https://blog.trekcore.com/2018/02/review-eaglemoss-shenzhou-star-trek-discovery-model/
