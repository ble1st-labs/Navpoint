# Fixwerte der Schiffe: Hülle, Cargo, Schild, Flug, Baukosten

- **Status:** Alle 26 Schiffe (die 25 aus `design.md` §3.1 und der Polier) haben eine Simulationsklasse und stehen in der Content-Datenbank. Ein neues Menü oder eine neue Taste gibt es dafür nicht: Im Spiel steuert man weiter Start- und Wechselschiff, die übrigen Klassen lassen sich nur per Code setzen. Die Hüllenwerte sind gegenüber dem ersten Stand um rund das 1,4-Fache angehoben ([Reaktoren](reactors.md) §6, §7).
- **Quelle:** `SHIP_STATS` in `crates/simulation/src/ship_stats.rs`. Die Datenbanktabelle `ship_stats` wird daraus erzeugt ([Persistenz](persistence.md) §3.6); Änderungen nur im Code.
- **Klassen:** Lotse, Kompass, Holk und Dachs stehen in `definitions.rs`; die übrigen 22 entstehen in `crates/simulation/src/fleet.rs` aus diesen Tabellen und aus den Modellmaßen in `ship_model_data.rs` (Fassungen, Kollision, Verdeckung, Container, Projektoren, Luftschleusen; erzeugt mit `python3 scripts/blender/v3/export_ship_sim_data.py`).
- **Schilde:** `shields.rs` gilt unverändert für alle Klassen.

## Bedeutung der Spalten

| Spalte | Bedeutung |
|---|---|
| `hull_max` | Trefferpunkte des **Rumpfs allein**, ohne Module (`ShipClassDefinition::hull_max`). Zur Laufzeit kommen die Trefferpunkte der Module dazu. |
| `cargo_hull_volume` | **Rumpf-Frachtraum** in Volumeneinheiten mit Standardausrüstung (also samt Frachtmodul). Außencontainer zählen **nicht** dazu: Sie sind eigene Einheiten (`design.md` §4.11). |
| `shield_max` | Kapazität des 360°-Schilds. |

`cargo_capacity` in `SHIP_CLASSES` ist **nicht** dieser Wert. Es ist die Klassenbasis ohne Frachtmodul und vor Abzug der Containerplätze. Die Spalte entspricht `freight::hull_capacity` auf `standard_cargo_capacity()`:

| Klasse | `cargo_capacity` | + Frachtmodul | − Container | Rumpf | Hülle mit Standardmodulen |
|---|---:|---:|---:|---:|---:|
| Lotse | 80 | 60 | 1 × 30 | **110** | 625 |
| Kompass | 160 | 140 | 2 × 30 | **240** | 920 |
| Holk | 500 | 300 | 6 × 100 | **200** | 1 590 |
| Dachs | 40 | 20 | 2 × 30 | **0** | 1 295 |

Der Massengrenzwert des Frachtraums steht nicht in der Tabelle; er bleibt Sache der Klassendefinition.

Bei den 22 weiteren Klassen ergibt Standardausrüstung genau den Rumpfwert der Tabelle unten.

**Amboss:** Unter dem Bauch sitzen in zwei Reihen **4** Großcontainer (zusammen `400` Volumeneinheiten, `assets/container_rigs.json`). Als Außencontainer zählen sie nicht zu `cargo_hull_volume`; der Rumpfwert bleibt `160`.

## Werte

„Sim“ heißt: heutiger Simulationswert, durch einen Test abgesichert. Alles andere ist ein Startwert.

| Name | `asset_id` | Größe | Hülle | Cargo (Rumpf) | Schild | Herkunft |
|---|---|---|---:|---:|---:|---|
| Lotse | `ship.m2.scout` | S | 450 | 110 | 160 | Sim |
| Kompass | `ship.m2.standard` | S | 700 | 240 | 260 | Sim |
| Meridian | `ship.concept.14.allrounder` | M | 980 | 150 | 700 | Startwert |
| Passat | `ship.concept.19.kuestenspeer` | M | 840 | 60 | 480 | Startwert |
| Horizont | `ship.concept.15.dauerwache` | L | 1 960 | 200 | 2 200 | Startwert |
| Depesche | `ship.concept.09.kurier` | S | 390 | 60 | 180 | Startwert |
| Kogge | `ship.concept.08.kontor` | M | 950 | 250 | 650 | Startwert |
| Holk | `ship.m2.hauler` | L | 1 260 | 200 | 1 400 | Sim |
| Galeone | `ship.concept.07.karawane` | L | 1 540 | 400 | 1 700 | Startwert |
| Maulwurf | `ship.concept.31.kleinschuerfer` | S | 590 | 30 | 200 | Startwert |
| Dachs | `ship.concept.11.schuerfer` | M | 870 | 0 | 650 | Sim |
| Sperber | `ship.concept.05.pfeil` | S | 360 | 10 | 140 | Startwert |
| Hornisse | `ship.concept.21.glaskanne` | M | 490 | 20 | 240 | Startwert |
| Seeadler | `ship.concept.28.sturmgeleit` | XL | 3 080 | 250 | 4 000 | Startwert |
| Horst | `ship.concept.25.kronentraeger` | XXL | 4 500 | 500 | 6 000 | Startwert |
| Amboss | `ship.concept.01.werft` | M | 1 190 | 160 | 800 | Startwert |
| Zisterne | `ship.concept.24.tanker` | L | 1 400 | 900 | 1 600 | Startwert |
| Schwalbe | `ship.concept.32.zubringer` | S | 480 | 20 | 180 | Startwert |
| Kranich | `ship.concept.33.faehre` | M | 910 | 80 | 600 | Startwert |
| Albatros | `ship.concept.34.liner` | L | 1 540 | 150 | 1 500 | Startwert |
| Storch | `ship.concept.35.rettung` | S | 630 | 40 | 240 | Startwert |
| Biber | `ship.concept.36.schlepper` | M | 1 050 | 40 | 550 | Startwert |
| Habicht | `ship.concept.37.patrouille` | S | 670 | 20 | 280 | Startwert |
| Pelikan | `ship.concept.12.gassammler` | M | 870 | 0 | 600 | Startwert |
| Libelle | `ship.concept.38.kleingassammler` | S | 560 | 30 | 180 | Startwert |
| Polier | `ship.concept.39.polier` | XL | 3 000 | 1 600 | 3 000 | Vorgabe |

## Flug, Fassungen und Frachtplätze

„F·T·M“ = feste Fassungen, Türme, Werfer; „L“ = Türme, die auch große Waffen nehmen. Tempo in u/s, Drehen in rad/s, Regen in Schild je Sekunde, Pause in Sekunden nach einem Treffer. „Strahlen“ = Container, die die Traktorstrahlen gleichzeitig holen.

| Name | Tempo | Drehen | Schild-Regen | Pause | F·T·M | L | Container | Strahlen |
|---|---:|---:|---:|---:|---|---:|---|---:|
| Lotse | 380 | 3,1 | 16 | 3,0 | 1·1·0 | 0 | 1×30 | 1 |
| Kompass | 320 | 2,5 | 22 | 3,5 | 2·1·0 | 0 | 2×30 | 1 |
| Meridian | 250 | 1,7 | 35 | 5,5 | 1·2·0 | 0 | 2×100 | 2 |
| Passat | 310 | 2,1 | 30 | 4,5 | 2·2·0 | 0 | 2×30 | 1 |
| Horizont | 230 | 1,2 | 60 | 6,0 | 2·5·0 | 3 | 2×100 | 3 |
| Depesche | 420 | 3,0 | 18 | 3,0 | 0·1·0 | 0 | 1×30 | 1 |
| Kogge | 230 | 1,5 | 32 | 5,5 | 0·2·0 | 0 | 4×100 | 2 |
| Holk | 240 | 1,7 | 45 | 6,5 | 2·4·0 | 3 | 6×100 | 3 |
| Galeone | 200 | 1,1 | 50 | 6,5 | 0·4·0 | 2 | 10×100 | 4 |
| Maulwurf | 270 | 2,5 | 18 | 3,0 | 1·1·0 | 0 | 1×30 | 1 |
| Dachs | 260 | 1,9 | 30 | 5,5 | 3·2·0 | 0 | 2×30 | 1 |
| Sperber | 420 | 3,4 | 16 | 3,0 | 2·0·0 | 0 | 1×30 | 1 |
| Hornisse | 330 | 2,4 | 22 | 4,0 | 4·1·2 | 0 | 1×30 | 1 |
| Seeadler | 180 | 0,8 | 90 | 7,5 | 4·6·2 | 4 | 2×100 | 3 |
| Horst | 120 | 0,4 | 120 | 8,5 | 0·8·0 | 6 | 4×100 | 4 |
| Amboss | 200 | 1,3 | 35 | 5,5 | 0·2·0 | 0 | 4×100 | 2 |
| Zisterne | 180 | 1,0 | 45 | 6,5 | 0·4·0 | 2 | 4×30 | 2 |
| Schwalbe | 350 | 2,8 | 16 | 3,0 | 0·1·0 | 0 | 1×30 | 1 |
| Kranich | 270 | 1,7 | 30 | 5,5 | 0·2·0 | 0 | 2×30 | 1 |
| Albatros | 210 | 1,2 | 50 | 6,5 | 0·4·0 | 2 | 2×100 | 2 |
| Storch | 360 | 2,9 | 22 | 3,0 | 0·1·0 | 0 | 1×30 | 2 |
| Biber | 230 | 2,0 | 30 | 5,5 | 0·2·0 | 0 | 2×30 | 4 |
| Habicht | 370 | 3,1 | 24 | 3,0 | 2·1·0 | 0 | 1×30 | 1 |
| Pelikan | 240 | 1,6 | 30 | 5,5 | 0·2·0 | 0 | 2×30 | 1 |
| Libelle | 290 | 2,6 | 16 | 3,0 | 0·1·0 | 0 | 1×30 | 1 |
| Polier | 130 | 0,5 | 80 | 6,5 | 0·2·0 | 0 | 8×100 | 4 |

Weitere Regeln der 22 neuen Klassen:

- **Flug:** Beschleunigung `1,45 ×` Tempo, Bremsen `0,5 ×` und Gegenschub `1,5 ×` Tempo, Nicken `0,7 ×` Drehen.
- **Grundenergie** (ohne Reaktoren, [Reaktoren](reactors.md)): S und M `60`, L, XL und XXL `80` je Sekunde; Speicher `80 / 120 / 240`.
- **Waffen:** S-Schiffe nehmen nur S, M-Schiffe S und M, ab L nur M und auf den L-Türmen auch L. Der Polier trägt ausschließlich Punktverteidigung der Größe M. Die Werferrohre der Hornisse zeigen fest nach vorn.
- **Docking:** S-Schiffe nehmen die Buchten, in die der Lotse passt, größere die Kais. Gekoppelt wird nach `design.md` §4.17: S-Schiffe legen mit dem Cockpit voran an die Flankenschleuse des Partners, auch die ohne eigene Schleuse (Depesche, Maulwurf, Sperber, Schwalbe, Storch, Habicht, Libelle); untereinander können diese sieben nicht koppeln.
- **Container:** Schiffe für kleine Container tragen Großcontainer unter dem Bauch (ab vier Plätzen zwei). Auf den neuen Klassen holt ein Strahl den Container auf den freien Platz neben ihm; die Reichweite der Strahlen wächst bei langen Schiffen über `100 u` hinaus, bis zum äußersten Platz samt Abtrieb.

## Baukosten

Material und Bauzeit für den Rumpf, ohne Module und Waffen. Die Güter stammen aus dem [Handelskonzept](trade-concept.md). Quelle: `SHIP_BUILD_COSTS` in `crates/simulation/src/build_costs.rs`; die SQLite-Content-Datenbank spiegelt sie in `ship_build_costs` (`asset_id`, `good_id`, `quantity`) und `ship_build_times` (`asset_id`, `seconds`). Wie gebaut wird, steht im [Stationsdesign](station-design.md) §11.7.

### Stationen, Plattformen, Satelliten

Quelle: `station_build_cost` in derselben Datei; gespiegelt in `station_build_costs` (`station`, `good_id`, `quantity`) und `station_build_times` (`station`, `seconds`), `station` ist der Modulschlüssel.

| Bauwerk | `hull_section` | `structure` | `electronics` | `power_cell` | Bauzeit (s) |
|---|---:|---:|---:|---:|---:|
| Satellit (Relais, Vermessung, Bake) | 3 | 4 | 4 | 2 | 30 |
| Wachboje | 8 | 10 | 4 | 4 | 45 |
| Bastion | 16 | 20 | 8 | 6 | 90 |
| Zitadelle | 32 | 40 | 16 | 12 | 180 |
| übrige Stationen | 60 | 75 | 32 | 24 | 300 |
| Wache, Hauptquartier | 100 | 125 | 56 | 40 | 420 |

### Schiffe

| Name | `hull_section` | `structure` | `electronics` | `power_cell` | Bauzeit (s) |
|---|---:|---:|---:|---:|---:|
| Sperber | 7 | 9 | 6 | 4 | 30 |
| Depesche | 8 | 10 | 6 | 4 | 30 |
| Lotse | 9 | 11 | 6 | 4 | 30 |
| Schwalbe | 10 | 12 | 6 | 4 | 30 |
| Libelle | 11 | 14 | 6 | 4 | 30 |
| Maulwurf | 12 | 15 | 6 | 4 | 30 |
| Storch | 13 | 16 | 6 | 4 | 30 |
| Habicht | 13 | 17 | 6 | 4 | 30 |
| Kompass | 14 | 18 | 6 | 4 | 30 |
| Hornisse | 10 | 12 | 12 | 8 | 60 |
| Passat | 17 | 21 | 12 | 8 | 60 |
| Dachs | 17 | 22 | 12 | 8 | 60 |
| Pelikan | 17 | 22 | 12 | 8 | 60 |
| Kranich | 18 | 23 | 12 | 8 | 60 |
| Kogge | 19 | 24 | 12 | 8 | 60 |
| Meridian | 20 | 25 | 12 | 8 | 60 |
| Biber | 21 | 26 | 12 | 8 | 60 |
| Amboss | 24 | 30 | 12 | 8 | 60 |
| Holk | 25 | 32 | 24 | 16 | 120 |
| Zisterne | 28 | 35 | 24 | 16 | 120 |
| Galeone | 31 | 39 | 24 | 16 | 120 |
| Albatros | 31 | 39 | 24 | 16 | 120 |
| Horizont | 39 | 49 | 24 | 16 | 120 |
| Polier | 60 | 75 | 48 | 32 | 240 |
| Seeadler | 62 | 77 | 48 | 32 | 240 |
| Horst | 90 | 113 | 72 | 48 | 240 |

## Begründung der Startwerte

- **Hülle:** abgestuft an Lotse 450, Kompass 700, Dachs 870, Holk 1260. Jäger, Kurier und die Glaskanone Hornisse liegen darunter, Dienstschiffe und Arbeitsschiffe darüber, XL und XXL deutlich höher.
- **Cargo:** nur was fest im Rumpf liegt. Händler haben am meisten, Jäger, Passagier- und Dienstschiffe fast nichts. Die Zisterne hat den größten Wert, weil ihre Tanks fest eingebaut sind und keine abwerfbaren Container.
- **Schild:** aus der Tabelle „Rundumschutz“ in den [Schiffskonzepten](ship-concepts.md), innerhalb der Spanne der jeweiligen Zeile (Sperber bei den Jägern, Depesche bei Scout/Kurier, Hornisse bei den Kanonenbooten, Passat bei den Korvetten, Meridian, Kogge und Amboss bei den mittleren Arbeitsschiffen, Galeone und Zisterne bei den großen Frachtern, Horizont, Seeadler und Horst bei Fregatten, Zerstörern und Trägern).
- **Ohne Vorlage:** Maulwurf sowie die Passagier- und Dienstschiffe stehen dort nicht. Ihre Schilde sind nach Größe und Aufgabe zwischen die Nachbarn gesetzt: zivile Schiffe unter Frachtern gleicher Größe, das Patrouillenboot Habicht am höchsten unter den neuen S-Schiffen.

## Offen

- Kein Balancing: Die Startwerte sind weder im Spiel noch auf einem Gerät erprobt.
