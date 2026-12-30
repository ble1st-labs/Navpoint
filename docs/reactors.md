# Reaktoren und Hüllenwerte

- **Status:** Im Spiel wirksam für die vier fliegbaren Schiffe und alle Stationen. Für die 21 übrigen Schiffe stehen Stufe und Anzahl als Tabelle bereit; die Simulationsklassen fehlen noch.
- **Quelle:** `crates/simulation/src/reactor.rs`. Die Datenbanktabellen werden daraus erzeugt ([Persistenz](persistence.md) §3.9).
- **Balance:** Alle Werte sind Startwerte und nicht erprobt.

## 1. Kurve

Zehn Stufen. Die Zeile *Standard* gilt für die Variante Standard; die anderen rechnen mit festen Faktoren.

| Stufe | Modulgröße | Energie/s | Masse | Modulhülle |
|---:|:---:|---:|---:|---:|
| 1 | S | 30 | 40 | 20 |
| 2 | S | 45 | 55 | 25 |
| 3 | S | 60 | 70 | 30 |
| 4 | M | 70 | 85 | 40 |
| 5 | M | 80 | 100 | 50 |
| 6 | M | 90 | 110 | 60 |
| 7 | M | 100 | 125 | 70 |
| 8 | L | 120 | 150 | 80 |
| 9 | L | 140 | 175 | 90 |
| 10 | L | 160 | 200 | 100 |

| Variante | ID | Energie | Masse | Hülle |
|---|---|---:|---:|---:|
| Standard | `standard` | 100 % | 100 % | 100 % |
| Hochleistung | `high_output` | 140 % | 150 % | 100 % |
| Leicht | `light` | 75 % | 60 % | 100 % |

Die Modul-ID ist `module.reactor.<variante>.<stufe>`.

**Deckel je Schiffsgröße:** S bis Stufe 3, M bis Stufe 7, L, XL und XXL bis Stufe 10. Der Deckel ergibt sich aus den Größen, die der Generatorplatz annimmt.

**Energie des Schiffs** = Grundwert der Klasse + Reaktoren. Die Grundwerte sind unverändert: Lotse 50, Kompass 60, Holk 80, Dachs 60 pro Sekunde.

## 2. Die vier bisherigen Generatormodule

Sie sind Standardreaktoren und behalten ihre IDs, damit Spielstände und Ausrüstungen sie weiter kennen.

| Modul-ID | Stufe | Energie/s (bisher) | Masse (bisher) | Modulhülle (bisher) |
|---|---:|---:|---:|---:|
| `scout_generator` | 3 | 60 (50) | 70 (60) | 30 (30) |
| `standard_generator` | 3 | 60 (60) | 70 (80) | 30 (40) |
| `hauler_generator` | 5 | 80 (80) | 100 (120) | 50 (80) |
| `miner_generator` | 6 | 90 (90) | 110 (110) | 60 (70) |

Die Trockenmasse der Klassen gleicht den Unterschied aus (Lotse 690, Kompass 1010, Holk 1820, Dachs 1200): Die Gesamtmasse in Standardausrüstung und damit die Flugwerte sind unverändert. Der Lotse erzeugt jetzt `110` statt `100` Energie pro Sekunde.

## 3. Schiffe

| Schiff | Größe | Reaktoren × Stufe | Schiff | Größe | Reaktoren × Stufe |
|---|:---:|:---:|---|:---:|:---:|
| Lotse | S | 1 × 3 | Sperber | S | 1 × 3 |
| Kompass | S | 1 × 3 | Hornisse | M | 1 × 6 |
| Meridian | M | 1 × 5 | Seeadler | XL | 3 × 7 |
| Passat | M | 1 × 6 | Horst | XXL | 4 × 7 |
| Horizont | L | 2 × 6 | Amboss | M | 1 × 6 |
| Depesche | S | 1 × 3 | Zisterne | L | 1 × 6 |
| Kogge | M | 1 × 4 | Schwalbe | S | 1 × 2 |
| Holk | L | 1 × 5 | Kranich | M | 1 × 4 |
| Galeone | L | 1 × 8 | Albatros | L | 1 × 7 |
| Maulwurf | S | 1 × 3 | Storch | S | 1 × 3 |
| Dachs | M | 1 × 6 | Biber | M | 1 × 5 |
| Habicht | S | 1 × 3 | Pelikan | M | 1 × 3 |
| Libelle | S | 1 × 2 | | | |

## 4. Wechseln

Nur angedockt, im Panel `BEWAFFNUNG` ([M2](m2.md)): Nach den Waffenfassungen folgen mit `FASSUNG` (`1`) die Reaktoren. `VARIANTE` (`3`) wechselt die Variante bei gleicher Stufe, `GR./STUFE` (`4`) die Stufe bis zum Deckel, `MONTIEREN` (`5`) baut ein. Ausbauen ohne Ersatz gibt es nicht. Der alte Reaktor geht ins Lager und kommt mit seinem Zustand zurück, wenn er wieder gewählt wird.

Kommando: `SimulationCommand::SwapReactor`; ein wartendes wird gespeichert.

## 5. Stationen

Stationsreaktoren sind fest eingebaut, immer Standard. Die Türme ziehen ihre Ladung aus ihnen; gespeichert wird nichts, was in einem Schritt nicht gebraucht wird, verfällt. Die Stufen sind so gewählt, dass alle Türme gleichzeitig voll laden können. Ein Test hält das fest.

| Station | Reaktoren × Stufe | Energie/s | Bedarf aller Türme/s | Hülle (bisher) |
|---|:---:|---:|---:|---:|
| Satelliten | 1 × 1 | 30 | 0 | 420 (300) |
| Plattform leicht | 1 × 1 | 30 | 22 | 840 (600) |
| Plattform mittel | 1 × 3 | 60 | 57 | 1 680 (1 200) |
| Plattform schwer | 2 × 6 | 180 | 166 | 3 360 (2 400) |
| Schrott, Depot, Habitat, Farm, Forschung, Elektronik, Manufaktur | 1 × 2 | 45 | 44 | 4 200 (3 000) |
| Raffinerie, Ausrüster, Börse, Chemie, Werft | 1 × 5 | 80 | 79 | 4 200 (3 000) |
| Handel, Industrie, Sektor-HQ, Arsenal | 1 × 8 | 120 | 101 | 4 200 (3 000) |
| Hauptquartier | 2 × 8 | 240 | 210 | 8 400 (6 000) |
| Wache | 2 × 10 | 320 | 285 | 8 400 (6 000) |

Die drei Stationen des Prototyps (`Station`) haben 1400 statt 1000 Trefferpunkte und als Grundwert einen Reaktor der Stufe 1 (30 statt 20 Energie/s); Stationsmodule kommen wie bisher dazu.

## 6. Hüllenwerte

Die Rumpfwerte aller Schiffe sind um rund das 1,4-Fache angehoben (Horst 4500), siehe [ship-stats.md](ship-stats.md).

## 7. Alte Spielstände

Ein Stand trägt jetzt eine Balance-Revision (`save_rules`). Ohne sie gilt er als alt und wird beim Laden übernommen:

- Die abgeleiteten Werte werden gegen die alten Zahlen geprüft und dann auf die neuen gesetzt.
- Ein beschädigter Rumpf behält seinen Anteil, ein heiler bleibt heil; das gilt auch für Stationen und inaktive Sektoren.
- Schwere Waffen auf den drei Außenfassungen des Holk wandern ins Lager, für die erste Fassung, die sie nimmt. Dort montiert, kommen sie mit ihrem Magazin zurück.
- Nach dem nächsten Speichern ist der Stand ein gewöhnlicher der Revision 2.
