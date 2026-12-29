# Fixwerte der Schiffe: Hülle, Cargo, Schild

- **Status:** Die Werte stehen für alle 23 Schiffe aus `design.md` §3.1 in der Content-Datenbank. Im Spiel wirken sie nur bei den vier fliegbaren Klassen, und dort sind es die Werte, die die Simulation schon hatte.
- **Quelle:** `SHIP_STATS` in `crates/simulation/src/ship_stats.rs`. Die Datenbanktabelle `ship_stats` wird daraus erzeugt ([Persistenz](persistence.md) §3.6); Änderungen nur im Code.
- **Schilde:** Für die 19 übrigen Schiffe ist `shield_max` nur ein Zahlenwert. Eine neue Schildmechanik gibt es nicht; `shields.rs` gilt unverändert für die vier Klassen.

## Bedeutung der Spalten

| Spalte | Bedeutung |
|---|---|
| `hull_max` | Trefferpunkte des **Rumpfs allein**, ohne Module (`ShipClassDefinition::hull_max`). Zur Laufzeit kommen die Trefferpunkte der Module dazu. |
| `cargo_hull_volume` | **Rumpf-Frachtraum** in Volumeneinheiten mit Standardausrüstung (also samt Frachtmodul). Außencontainer zählen **nicht** dazu: Sie sind eigene Einheiten (`design.md` §4.11). |
| `shield_max` | Kapazität des 360°-Schilds. |

`cargo_capacity` in `SHIP_CLASSES` ist **nicht** dieser Wert. Es ist die Klassenbasis ohne Frachtmodul und vor Abzug der Containerplätze. Die Spalte entspricht `freight::hull_capacity` auf `standard_cargo_capacity()`:

| Klasse | `cargo_capacity` | + Frachtmodul | − Container | Rumpf | Hülle mit Standardmodulen |
|---|---:|---:|---:|---:|---:|
| Lotse | 80 | 60 | 1 × 30 | **110** | 495 |
| Kompass | 160 | 140 | 2 × 100 | **100** | 730 |
| Holk | 500 | 300 | 6 × 100 | **200** | 1 260 |
| Dachs | 40 | 20 | 2 × 30 | **0** | 1 055 |

Der Massengrenzwert des Frachtraums steht nicht in der Tabelle; er bleibt Sache der Klassendefinition.

**Amboss:** Unter dem Bauch sitzen in zwei Reihen **4** Großcontainer (zusammen `400` Volumeneinheiten, `assets/container_rigs.json`). Als Außencontainer zählen sie nicht zu `cargo_hull_volume`; der Rumpfwert bleibt `160`.

## Werte

„Sim“ heißt: heutiger Simulationswert, durch einen Test abgesichert. Alles andere ist ein Startwert.

| Name | `asset_id` | Größe | Hülle | Cargo (Rumpf) | Schild | Herkunft |
|---|---|---|---:|---:|---:|---|
| Lotse | `ship.m2.scout` | S | 320 | 110 | 160 | Sim |
| Kompass | `ship.m2.standard` | S | 500 | 100 | 260 | Sim |
| Meridian | `ship.concept.14.allrounder` | M | 700 | 150 | 700 | Startwert |
| Passat | `ship.concept.19.kuestenspeer` | M | 600 | 60 | 480 | Startwert |
| Horizont | `ship.concept.15.dauerwache` | L | 1 400 | 200 | 2 200 | Startwert |
| Depesche | `ship.concept.09.kurier` | S | 280 | 60 | 180 | Startwert |
| Kogge | `ship.concept.08.kontor` | M | 680 | 250 | 650 | Startwert |
| Holk | `ship.m2.hauler` | L | 900 | 200 | 1 400 | Sim |
| Galeone | `ship.concept.07.karawane` | L | 1 100 | 400 | 1 700 | Startwert |
| Maulwurf | `ship.concept.31.kleinschuerfer` | S | 420 | 30 | 200 | Startwert |
| Dachs | `ship.concept.11.schuerfer` | M | 620 | 0 | 650 | Sim |
| Sperber | `ship.concept.05.pfeil` | S | 260 | 10 | 140 | Startwert |
| Hornisse | `ship.concept.21.glaskanne` | M | 350 | 20 | 240 | Startwert |
| Seeadler | `ship.concept.28.sturmgeleit` | XL | 2 200 | 250 | 4 000 | Startwert |
| Horst | `ship.concept.25.kronentraeger` | XXL | 3 200 | 500 | 6 000 | Startwert |
| Amboss | `ship.concept.01.werft` | M | 850 | 160 | 800 | Startwert |
| Zisterne | `ship.concept.24.tanker` | L | 1 000 | 900 | 1 600 | Startwert |
| Schwalbe | `ship.concept.32.zubringer` | S | 340 | 20 | 180 | Startwert |
| Kranich | `ship.concept.33.faehre` | M | 650 | 80 | 600 | Startwert |
| Albatros | `ship.concept.34.liner` | L | 1 100 | 150 | 1 500 | Startwert |
| Storch | `ship.concept.35.rettung` | S | 450 | 40 | 240 | Startwert |
| Biber | `ship.concept.36.schlepper` | M | 750 | 40 | 550 | Startwert |
| Habicht | `ship.concept.37.patrouille` | S | 480 | 20 | 280 | Startwert |

## Begründung der Startwerte

- **Hülle:** abgestuft an Lotse 320, Kompass 500, Dachs 620, Holk 900. Jäger, Kurier und die Glaskanone Hornisse liegen darunter, Dienstschiffe und Arbeitsschiffe darüber, XL und XXL deutlich höher.
- **Cargo:** nur was fest im Rumpf liegt. Händler haben am meisten, Jäger, Passagier- und Dienstschiffe fast nichts. Die Zisterne hat den größten Wert, weil ihre Tanks fest eingebaut sind und keine abwerfbaren Container.
- **Schild:** aus der Tabelle „Rundumschutz“ in den [Schiffskonzepten](ship-concepts.md), innerhalb der Spanne der jeweiligen Zeile (Sperber bei den Jägern, Depesche bei Scout/Kurier, Hornisse bei den Kanonenbooten, Passat bei den Korvetten, Meridian, Kogge und Amboss bei den mittleren Arbeitsschiffen, Galeone und Zisterne bei den großen Frachtern, Horizont, Seeadler und Horst bei Fregatten, Zerstörern und Trägern).
- **Ohne Vorlage:** Maulwurf sowie die Passagier- und Dienstschiffe stehen dort nicht. Ihre Schilde sind nach Größe und Aufgabe zwischen die Nachbarn gesetzt: zivile Schiffe unter Frachtern gleicher Größe, das Patrouillenboot Habicht am höchsten unter den neuen S-Schiffen.

## Offen

- Kompass: Mit den geplanten `2 × 30`-Containern (`design.md` §4.11) steigt sein Rumpfraum von 100 auf 240. Die Tabelle wird mit dieser Änderung angepasst; der Test schlägt sonst fehl.
- Kein Balancing: Die Startwerte sind weder im Spiel noch auf einem Gerät erprobt.
