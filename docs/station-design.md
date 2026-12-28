# Stationsdesign

- **Status:** Gebaut sind die Bergungsstation (`design.md` §4.15, zwei Buchten, ohne Türme) und die Standorte C, D und F bis L als Modelle mit andockbaren Buchten und Armen. Werft (B) und Förderstationen (E) sind Entwurf. Türme sind nur Fassungen; Containerplätze und Projektoren an den Stationen sind noch ohne Funktion.
- **Rollen:** [Stationskatalog](station-catalog.md). **Waren:** [Handels- und Produktionskonzept](trade-concept.md).

## 1. Regeln für Buchten und Docks

```text
  offen            schließt           geschlossen
 ┌────────┐       ┌────────┐         ┌────────┐
 │   ◁▷   │  ──▶  │▓▓ ◁▷ ▓▓│  ──▶    │▓▓▓▓▓▓▓▓│  Schiffsmodell entladen
 └────────┘       └────────┘         └────────┘
```

- **Andocken:** Das Schiff fliegt ein, die Tore schließen, dann wird sein Modell entladen.
- **Ablegen:** Erst wird das Modell geladen, dann öffnen die Tore.
- **Dockarm:** Schiffe außen am Arm bleiben sichtbar. Schiffe der Klassen M und L docken immer außen.
- **Buchten** (Klasse S): Öffnung `30 × 9`, Tiefe `34`, je zwei nebeneinander, Deckabstand `16`, waagerechter Einflug.
- **Stand heute:** Die neun neuen Standorte haben `30 × 9`, Amboss und Bergungsstation noch `31 × 11`. In jeder Bucht wird das Schiff bei geschlossenen Toren nicht mehr gezeichnet.

## 2. Turmhardpoints

| Größe | Zweck | Wo erlaubt |
|---|---|---|
| S | Nahabwehr | alle Stationen |
| M | gegen mittlere Schiffe | große Handels- und Industrieanlagen, Militär |
| L | schwere Gebietsverteidigung | nur Militär |

Vor Buchten und Liegeplätzen steht kein Turm, und kein Turm schießt durch eine Anflugschneise. Zuerst kommen nur die Fassungen ans Modell; Zielen und Feuern ist eine eigene Spielregel.

## 3. Stationsliste

| Station | Rollen | Buchten | Arme | S | M | L |
|---|---|---:|---:|---:|---:|---:|
| A Bergung | 10 | 4 | 1 | 4 | 0 | 0 |
| B Werft (Anbau an A) | 2 | 4 | 2 | 4 | 0 | 0 |
| C Handelszentrum | 1, 6 | 8 | 4 | 6 | 2 | 0 |
| D Raffinerie | 3, 4 | 4 | 3 | 4 | 2 | 0 |
| E Förderstation | 8, 9 | 2 | 1 | 2 | 0 | 0 |
| F Industriewerk | 5, 11 | 4 | 2 | 6 | 2 | 0 |
| G Depot | 7 | 2 | 4 | 4 | 0 | 0 |
| H Habitat | 13, 14 | 8 | 2 | 4 | 0 | 0 |
| I Wache | 16, 17, 18 | 8 | 3 | 8 | 6 | 4 |
| J Hauptquartier | 19, 20 | 6 | 2 | 8 | 4 | 2 |
| K Farm | 21 | 4 | 2 | 4 | 0 | 0 |
| L Ausstatter | 22 | 4 | 2 | 4 | 2 | 0 |

Die Rollen 12 (Forschung) und 15 (Relais) sind Module an J oder E.

Zeichen in den Modellen: `[▓1▓]` Bucht mit Tor, `S` `M` `L` Turm, `═▣` Dockarm, `×2` vorn und hinten. Koordinaten sind `(x, y, z)` ab Stationsmitte, `−Z` ist die Buchtenseite. Die Zeichnungen sind schematisch und nicht maßstäblich.

### A. Bergungsstation

```text
                        ╿
                       [S]              Kern
                     ┌──┴──┐
              [S]────┤ ▪▪▪ ├────[S]
          ┌──────────┴─────┴──────────┐
          │   [▓3▓]   (Kaps)  [▓4▓]   │
          │   [▓1▓]           [▓2▓]   ├═════════════▣  1 Arm
          └─────────────┬─────────────┘
                       [S]
```

- **Funktionen:** Wracks zerlegen, Material gewinnen, Kapseln einziehen, geborgene Module verkaufen.
- **Türme (4 S):** `(±46,7,−30)`, `(0,46,14)`, `(0,−42,0)`

### B. Werft

```text
      [S]═════╦═════════╦═════════╦═════[S]     Portalkräne
       ║      ║         ║         ║      ║
       ║          ◁████ Schiff ████▷     ║      Helling offen
       ║      ║         ║         ║      ║
      [S]═════╩═════╤═══╩═════════╩═════[S]
          ▣═════╡ [▓1▓][▓2▓] ╞═════▣          2 Arme
                │ [▓3▓][▓4▓] │
                └────────────┘
```

- **Funktionen:** Schiffbau, Reparatur, Umrüstung und Waffen für Schiffe der Klasse L, Modulmontage.
- **Helling:** `220 × 90 × 50`.
- **Türme (4 S):** `(±45,30,±110)`

### C. Handelszentrum

```text
                         [S]
                        ┌─┴─┐
                      [M]───[M]
               ╭────────┤   ├────────╮
         ▣═════╪═[S]    │ K │    [S]═╪═════▣      2 Arme oben
        ▦▦▦▦   │     [▓7▓] [▓8▓]     │   ▦▦▦▦
        ▦▦▦▦   │     [▓5▓] [▓6▓]     │   ▦▦▦▦     Containerspeichen
         ▣═════╪═[S] [▓3▓] [▓4▓] [S]═╪═════▣      2 Arme unten
               ╰─────[▓1▓] [▓2▓]─────╯
                        └─┬─┘
                         [S]
```

- **Funktionen:** Warenmarkt, Lager, Kontrakte, Frachtumschlag, Geleitaufträge.
- **Türme (6 S, 2 M):** S `(±50,±50,0)` und `(0,±60,0)`, M `(±16,38,0)`

### D. Raffinerie

```text
       █    █                              ◯   ◯
       █    █  Schmelztürme              ◯   ◯    Gastanks
     [S]█──█[S]                        [S]───[S]
      ┌──────┐          [M]     [M]     ┌──────┐
      │[▓1▓] ├═══════════╧═══════╧══════┤ [▓3▓]│
      │[▓2▓] │         Rohrbrücke       │ [▓4▓]│
      └──┬───┘                          └───┬──┘
      ▣══╧══▣  2 Erzarme                    ╧══▣  1 Gasarm
```

- **Funktionen:** Erz zu Legierung, Eis zu Wasser, Silikat zu Silizium, Gas zu Treibstoff und Kühlmittel.
- **Türme (4 S, 2 M):** S `(±90,30,0)` und `(±50,30,0)`, M `(±20,8,0)`

### E. Förderstationen

```text
     Bergwerk                        Gassammler
        [S]                        ╲    [S]    ╱
      ┌──┴──┐                       ╲  ┌─┴─┐  ╱   Trichter
      │[▓1▓]├═════▣                  ╲ │[▓1▓]├═════▣
      │[▓2▓]│                          │[▓2▓]│
      └──┬──┘                          └─┬─┬─┘
     ╱  [S]  ╲    Ankerbeine            (◯[S]◯)    Tanks
   ▓▓▓▓▓▓▓▓▓▓▓▓▓  Asteroid
```

- **Funktionen:** Das Bergwerk fördert Erz, Eis und Silikat, der Sammler verdichtet Gas. Keine Verarbeitung.
- **Türme (je 2 S):** `(0,30,0)` und `(0,−24,0)`

### F. Industriewerk

```text
       [S]      [S]      [S]      [S]
      ┌─┴──┐   ┌─┴──┐   ┌─┴──┐   ┌─┴──┐            [S]   [S]
      │▤▤▤▤│   │▤▤▤▤│   │▤▤▤▤│   │▤▤▤▤│           ┌─┴─────┴─┐
      └────┴───┴──┬─┴───┴─┬──┴───┴────┘       [M]─┤ MUNITION ├─[M]
         ▣════════┤[▓1▓][▓2▓]├════════▣───────────┴─────────┘
                  │[▓3▓][▓4▓]│                   abgesetzter Bunker
                  └───────┘
```

- **Funktionen:** Bauteile, Module und **Waffen** herstellen, dazu Munition, Reparatursätze und Nachladen.
- **Bunker:** hinter den Hallen bei `(0,0,170)`, damit die Arme zu beiden Seiten frei bleiben.
- **Türme (6 S, 2 M):** S `(±20,20,0)` `(±60,20,0)` `(±10,25,170)`, M `(±24,0,170)`

### G. Versorgungsdepot

```text
            ◯       ◯       ◯
            │       │       │
   [S]══════╪═══════╪═══════╪══════[S]    ×2
            │     [▓1▓]     │
   ▣════════╡     [▓2▓]     ╞════════▣
   ▣════════╡       │       ╞════════▣    4 Zapfarme
            ◯       ◯       ◯
```

- **Funktionen:** Treibstoff, Wasser, Kühlmittel und Energiezellen lagern, Schiffe betanken.
- **Türme (4 S):** `(±80,0,±20)`

### H. Habitat

```text
              ╭──────────────╮
              │ ░░░  ░░░  ░░░│        Kuppeln
              ╰──────┬───────╯
                [S]──┼──[S]   ×2
       (═════════════┤ K ├═════════════)   drehender Ring, ohne Türme
          ▣═════[▓1▓][▓2▓][▓3▓][▓4▓]═════▣   2 Arme
                [▓5▓][▓6▓][▓+▓][▓+▓]         + = Medizin, Notfälle
                     └───┬───┘
```

- **Funktionen:** Wohnraum, Arbeitskräfte, lokale Kontrakte, Verbrauch von Nahrung und Wasser, medizinische Versorgung, gerettete Besatzung aufnehmen.
- **Türme (4 S):** `(±20,20,±20)`

### I. Wache

```text
      [L]                                      [L]    ×2
        ╲══════[M]        [S]  [S]      [M]═══╱
          ╲           ┌────┴────┴────┐       ╱
      [S]──╲──────────┤[▓7▓]    [▓8▓]├──────╱──[S]    ×2
            ╲         │[▓5▓]    [▓6▓]│     ╱
             [M]──────┤[▓3▓]    [▓4▓]├──[M]
                      │[▓1▓]    [▓2▓]│
                      └─┬───[M]────┬─┘
              ▣═════════╛    ║     ╘═════════▣         3 Arme
                             ▣
```

- **Funktionen:** Gebietsverteidigung und Blockade, Patrouillen, Kontrollen, Verfolgung, Flotten und Eskorten.
- **Türme (8 S, 6 M, 4 L):** L `(±110,48,±60)`, M `(±70,20,0)` `(±40,−24,0)` `(0,−40,±30)`, S `(±20,44,±20)` `(±48,0,±30)`

### J. Hauptquartier

```text
                        ╿
                      [S]─[S]       ×2
                     ┌─┴───┴─┐
                 [M]─┤ ▪▪▪▪▪ ├─[M]  ×2
                [S]──┤ ▪▪▪▪▪ ├──[S] ×2
               ┌─────┴───────┴─────┐
               │  [▓5▓]     [▓6▓]  │
         ▣═════┤  [▓3▓]     [▓4▓]  ├═════▣    2 Ehrenliegeplätze
               │  [▓1▓]     [▓2▓]  │
         [L]───┴───────────────────┴───[L]
```

- **Funktionen:** Fraktionsverwaltung, Diplomatie, Zoll, Maut, Jumpgate-Berechtigungen.
- **Türme (8 S, 4 M, 2 L):** S `(±10,150,±10)` `(±34,60,±20)`, M `(±26,100,±18)`, L `(±70,−30,0)`

### K. Farm

```text
          ╭────╮    ╭────╮    ╭────╮
          │░░░░│    │░░░░│    │░░░░│      Gewächskuppeln
     [S]──┴─┬──┴────┴─┬──┴────┴─┬──┴──[S]   ×2
            └─────────┤ K ├─────┘
      ▣═══════════[▓1▓] [▓2▓]═══════════▣   2 Frachtarme
                  [▓3▓] [▓4▓]
                  (◯)     (◯)             Wassertanks
```

- **Funktionen:** Nahrung aus Wasser und Energie erzeugen, Nahrung verkaufen.
- **Aussehen:** lange Reihe leuchtender Kuppeln, Akzent Hellgrün.
- **Türme (4 S):** `(±70,10,±20)`

### L. Ausstatter

```text
             [M]           [M]
            ┌─┴─────────────┴─┐
       [S]──┤  WAFFEN+MODULE  ├──[S]    ×2
            │  [▓1▓]   [▓2▓]  │
            │  [▓3▓]   [▓4▓]  │
            └──┬───────────┬──┘
       ▣═══╤═══╛           ╘═══╤═══▣    2 Montagearme (Klasse M)
           ⌐                   ¬         Greifer setzen Waffen
```

- **Funktionen:** Waffen und Module **verkaufen, ankaufen und einbauen**, Munition nachladen. Für Schiffe der Klassen S und M.
- **Aussehen:** Werkstatthalle mit Greifarmen über den Montageplätzen, Akzent Rot.
- **Türme (4 S, 2 M):** S `(±40,0,±20)`, M `(±20,24,0)`

## 4. Waffen: Herstellung und Einbau

| Schritt | Station |
|---|---|
| Rohstoffe fördern | E |
| Raffinieren | D |
| Baugruppen und Waffen herstellen | F |
| Verkaufen und einbauen, Klassen S und M | L |
| Einbauen, Klasse L (auch Holk) | B |

Die Waffenwerte stehen im [universellen Waffenkatalog](universal-loadouts.md). Herstellbar sind hier die Größen **S und M**; die Rezepte sind vorläufig und nicht ausbalanciert. Größe L bleibt späteren Schiffen L und dem Militär vorbehalten.

| Familie | S: Struktur / Elektronik / Energiezelle | M: Struktur / Elektronik / Energiezelle | Munition |
|---|---|---|---|
| Fixed Pulse 1 | 1 / 1 / 0 | 2 / 2 / 0 | ja |
| Turret Pulse 1 | 2 / 1 / 0 | 3 / 2 / 0 | ja |
| Defense Pulse 1 | 1 / 2 / 1 | 2 / 3 / 2 | ja |
| Point Defense 1 | 1 / 2 / 0 | 2 / 3 / 0 | ja |
| Missile 1 | 2 / 2 / 0 | 3 / 3 / 0 | ja |
| Heavy Fixed Energy 1 | 2 / 2 / 2 | 4 / 3 / 3 | ja |
| Heavy Fixed Cannon 1 | 3 / 1 / 0 | 5 / 2 / 0 | ja |
| Mining Beam 1-F | 1 / 1 / 1 | 2 / 2 / 2 | nein |
| Mining Beam 1-T | 2 / 1 / 1 | 3 / 2 / 2 | nein |

## 5. Passagiere

- **Dienst:** Jede bemannte Station bietet Ein- und Aussteigen an (`station-catalog.md`); ein eigenes Terminal gibt es nicht. Ein- und Aussteigen nur angedockt.
- **Schwerpunkte:** Habitat (H) als Wohnort, Handelszentrum (C) als Umsteigepunkt, Farm (K) und Förderstationen (E) mit Arbeitern, Hauptquartier (J) mit hochrangigen Gästen. Gerettete Personen nehmen Habitat und Bergungsstation (A) an.
- **Docks:** Schwalbe, Storch und Habicht nutzen die Buchten, Kranich und Albatros die Arme. Der Albatros ist `190` lang; C und H brauchen dafür je einen Linerarm von mindestens `200`.
- **Schiffe:** [Schiffsmodelle](ship-models.md).

## 6. Gebaute Modelle

- Je Station ein Modul unter `scripts/blender/v3/stations/`; `common.py` liefert Buchten, Arme, Turmfassungen, Containerplätze und prüft, dass nichts eine Einflugschneise oder einen Liegeplatz versperrt.
- `scripts/blender/export_station_layouts.py` erzeugt daraus die Andockdaten `crates/simulation/src/station_data.rs`.
- Wo die Maße oder Turmpositionen oben nicht in das Modell passten (Überschneidung mit Körper, Bucht oder Liegeplatz), gilt das `LAYOUT` im Modul.
- Die Wache hat ihren dritten Arm nach `−X` unter dem Block statt nach hinten.
- Im Spiel stehen die neun Stationen auf einem Ring mit Radius `1400` um den Start; der Sektor ist dafür auf `±2000` vergrößert.

## 7. Offene technische Punkte

- Containerlieferung an Stationen (Einziehen, Lagerbestand, Gutschrift) ist noch nicht umgesetzt.
- Der Ring des Habitats dreht sich noch nicht.
- Kollisionsboxen bilden Ausleger und andere dünne Anbauten nicht ab.
- Ohne NPC-Verkehr stehen die meisten Buchten leer.
