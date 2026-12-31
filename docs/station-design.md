# Stationsdesign

- **Status:** Alle Stationen, Plattformen und Satelliten sind gebaut und im Spiel aufgestellt (Stand 2026-12-29), einschließlich Elektronikwerk, Arsenal, Manufaktur und Werft. Die Förderstationen (E) sind durch die Rohstoffbörse ersetzt. Auf den Turmfassungen sitzen Türme, die zielen und feuern (§2.1); die Modelle selbst tragen nur die Fassungen. **Beschlossener, noch nicht gebauter Umbau:** Schlund und Flügelkai (§11). **Vorschlag:** Frachtterminals (§12).
- **Rollen:** [Stationskatalog](station-catalog.md). **Waren:** [Handels- und Produktionskonzept](trade-concept.md).

## 1. Regeln für Buchten und Docks

Diese Regeln beschreiben die gebauten Modelle. Für den Umbau gilt §11.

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

Vor Buchten und Liegeplätzen steht kein Turm, und kein Turm schießt durch eine Anflugschneise. Die Modelle tragen die Fassungen; Zielen und Feuern ist eine eigene Spielregel (§2.1).

### 2.1 Turmlogik

Code: `crates/simulation/src/station_turrets.rs`, Darstellung: `crates/game/src/station_turrets.rs`.

| Größe | Waffe | Reichweite | Drehung | Ladung / Cooldown | Schaden | Munition |
|---|---|---:|---:|---|---:|---:|
| S | Turret Pulse 1-S | 500 | 1,5 rad/s | 1,10 / 0,55 s | 18 | 80 |
| M | Turret Pulse 1-M | 650 | 1,0 rad/s | 1,25 / 0,60 s | 32 | 70 |

Die L-Fassungen tragen große Waffen, je Station in Fassungsreihenfolge im Wechsel (Werte wie in [universal-loadouts.md](universal-loadouts.md) §4; die Drehung von `0,7` rad/s ist die der Fassung):

| Reihe | Waffe (L) | Verhalten |
|---:|---|---|
| 1 | Schwerer Laser | trifft sofort |
| 2 | Torpedo | zielsuchendes Geschoss |
| 3 | Railkanone | gerades Geschoss |
| 4 | Lenkraketen | zielsuchendes Geschoss |

- **Bestückung:** jede Fassung aller Stationen und Plattformen. Satelliten und Amboss haben keine. L-Fassungen haben nur die Wachstation (4: je eine Waffe, Railkanone und Lenkraketen an den unteren) sowie Hauptquartier und schwere Plattform (je 2: Schwerer Laser und Torpedo).
- **Geschosse** fliegen wie die von Schiffen: Sie treffen, lassen sich von Täuschkörpern ablenken und von der Punktverteidigung abschießen, enden an jeder Hülle, auch an der eigenen Station (ohne Schaden), und bleiben beim Sektorwechsel und im Spielstand erhalten.
- **Bereich:** rundum um die Achse der Fassung (oben oder unten), Höhe von `0,35` rad unter ihrer Ebene bis senkrecht.
- **Ziele:** nur Schiffe, die die Station getroffen haben (`60` s Gedächtnis, jeder Treffer erneuert), oder mit der Markierung `Hostile` (setzt im Spiel noch nichts, wird nicht gespeichert). Je Turm das nächste in Reichweite, Bereich und Sicht. Schiffe in einer Bucht und Rettungskapseln werden nicht beschossen. Jede Station führt ihr Gedächtnis für sich.
- **Sicht:** Kein Schuss durch eine Hülle, auch nicht durch die eigene; das gilt auch für Schiffsgeschütze, die ihre eigene Zielstation auf der Hülle treffen.
- **Energie und Munition:** Die Türme laden aus den fest eingebauten Reaktoren ihrer Station ([reactors.md](reactors.md) §5). Diese sind so ausgelegt, dass alle Türme zugleich voll laden. Ist niemand mehr Feind, sind die Magazine wieder voll.
- **Schaden:** Stationen haben Trefferpunkte (Satellit 420, Plattform 840/1680/3360, Station 4200, Wache und Hauptquartier 8400) und keinen Schild. Bei `0` schweigen die Türme, die Station bleibt stehen und wird nicht repariert. Einzelne Türme sind nicht gesondert zerstörbar.
- **Nicht geladene Sektoren:** Dort wird nicht gefeuert; nur Cooldown und Gedächtnis laufen weiter. NPCs, die den Sektor verlassen, sind vergessen.
- **Anzeige:** Turmmodelle auf den Fassungen, Strahlen wie bei Schiffstürmen, Warnzeile `WARNING: … IS HOSTILE`. `TARGET` erfasst auch Stationen, deren Hülle höchstens `900` entfernt ist.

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

Rolle 12 ist eine eigene Forschungsstation (§7), Rolle 15 der Relaissatellit (§9).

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

Überholt: Die Werft steht heute als eigene Station mit drei offenen Baudocks, siehe §11.6.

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
       ▣═══╤═══╛           ╘═══╤═══▣    2 Kais (Klasse M)
           ◉ ◉               ◉ ◉         Traktorstrahler setzen Waffen
```

- **Funktionen:** Waffen und Module **verkaufen, ankaufen und einbauen**, Munition nachladen. Für Schiffe der Klassen S und M.
- **Aussehen:** Werkstatthalle mit Waffenregalen und je zwei Traktorstrahlern über den Montageplätzen, Akzent Rot.
- **Türme (4 S, 2 M):** S `(±40,0,±20)`, M `(±20,24,0)`

## 4. Waffen: Herstellung und Einbau

| Schritt | Station |
|---|---|
| Rohstoffe fördern | Förderschiffe, Verkauf an die Rohstoffbörse |
| Raffinieren | D |
| Strukturteile und Energiezellen | F |
| Elektronik | Elektronikwerk (neu) |
| Waffen und Munition | Arsenal (neu); Mining Beam als Werkzeug in F |
| Verkaufen und einbauen, Klassen S und M | L |
| Einbauen, Klasse L (auch Holk) | B |

Die Arbeitsteilung folgt dem [Handels- und Produktionskonzept](trade-concept.md) (Vorschlag, Änderungen Ä1–Ä4). Damit sind zwei Funktionszeilen in §3 überholt: F stellt weder Waffen noch Munition oder Reparatursätze her, und K braucht für Nahrung zusätzlich Nährlösung.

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
- **Docks:** Schwalbe, Storch und Habicht nutzen die Buchten, Kranich und Albatros die Arme. Der Albatros ist `190` lang; C und H brauchen dafür je einen Linerarm von mindestens `200`. Mit dem Umbau nimmt jeder Flügelkai den Albatros auf (§11).
- **Schiffe:** [Schiffsmodelle](ship-models.md).

## 6. Gebaute Modelle

- Je Station ein Modul unter `scripts/blender/v3/stations/`; `common.py` liefert Buchten, Arme, Turmfassungen, Containerplätze und prüft, dass nichts eine Einflugschneise oder einen Liegeplatz versperrt.
- `scripts/blender/export_station_layouts.py` erzeugt daraus die Andockdaten `crates/simulation/src/station_data.rs`.
- Wo die Maße oder Turmpositionen oben nicht in das Modell passten (Überschneidung mit Körper, Bucht oder Liegeplatz), gilt das `LAYOUT` im Modul.
- Die Wache hat ihren dritten Arm nach `−X` unter dem Block statt nach hinten.
- Im Spiel stehen elf Stationen auf einem Ring mit Radius `1400` um den Start; der Sektor ist dafür auf `±2000` vergrößert. Das Sektor-HQ liegt hinter den Jumpgates, die Plattformen an den Flanken, je eine Gate-Bake über jedem Gate.

## 7. Rohstoffbörse, Sektor-HQ, Forschungsstation

| Modul | Standort | Buchten | Arme | S | M | L | Containerplätze | Projektoren | Akzent |
|---|---|---:|---:|---:|---:|---:|---|---|---|
| `exchange` | Rohstoffbörse (Rolle 8, mit 9) | 4 | 4 | 4 | 2 | 0 | mindestens 16 | mindestens 4 | Erzbraun `#8A6247` mit Orange |
| `sector_hq` | Sektorhauptquartier (Rolle 20) | 4 | 2 | 6 | 2 | 0 | mindestens 6 | mindestens 2 | Weiß mit Gelb `#E0B23A` |
| `research` | Forschungsstation (Rolle 12) | 2 | 1 | 4 | 0 | 0 | 4 | 2 | Violettblau `#6C7BD9` |

- **Rohstoffbörse:** Schiffe fördern, die Station handelt nur: ankaufen, lagern, weiterverkaufen. Zwei Arme auf der Erzseite (`−X`) mit offenen Erzsilos, zwei auf der Gasseite (`+X`) mit Gastanks, in der Mitte Kontor und Waage.
- **Sektor-HQ:** flache, breite Zollstation für den Platz am Jumpgate: Gate-Radar (großer Ring), Kontrollschleuse, Scannerbögen, Zollhof für beschlagnahmte Container. Das Fraktionshauptquartier (Rolle 19) ist das bisherige Modell J.
- **Forschungsstation:** eine große Parabolschüssel (Durchmesser etwa 90), Laborringe, Sensorausleger und Sondenstartrampe.

## 8. Waffenplattformen (unbemannt, Rolle 16)

Plattformen landen nicht und tragen Türme auch unten. Grundton wie oben, Akzent Dunkelblau `#3A5A8C` mit Warnstreifen. Jede hat Traktorstrahlen.

| Modul | Name | Maße | S | M | L | Containerplätze | Projektoren | Buchten |
|---|---|---|---:|---:|---:|---:|---:|---:|
| `platform_light` | Wachboje | etwa 30 breit | 2 | 0 | 0 | 1 | 1 | 0 |
| `platform_medium` | Bastion | etwa 90 × 30 × 50 | 2 | 2 | 0 | 2 | 1 | 0 |
| `platform_heavy` | Zitadelle | etwa 200 × 80 × 200 | 4 | 4 | 2 | 4 | 2 | 2 |

- **Wachboje:** kleiner Kern mit Sensorauge, zwei Solarflügel, je ein S-Turm oben und unten. Auch zivil erlaubt.
- **Bastion:** gepanzerter Kern, zwei Ausleger mit M-Türmen, S-Türme oben und unten. Jumpgates und Handelsrouten.
- **Zitadelle:** Festung mit vier diagonalen Auslegern für die M-Türme, L-Türme oben und unten, Wartungsdeck. Nur Militär.

## 9. Satelliten

Klein, unbewaffnet, nicht andockbar. Ein Traktorstrahl soll sie später aussetzen und bergen können.

| Modul | Name | Maße | Aussehen und Aufgabe |
|---|---|---|---|
| `satellite_relay` | Relaissatellit | 24 × 20 | Schüssel, Stabantenne, zwei Solarflügel; **ist das Relais (Rolle 15)**: Funk, Navigation, Notrufe |
| `satellite_survey` | Vermessungssatellit | 18 × 14 | große Linse, Sensorarme; liefert Messdaten |
| `satellite_beacon` | Gate-Bake | 8 × 16 | Leuchtkörper oben und unten; markiert die Anflugschneise am Jumpgate |

## 10. Offene technische Punkte

- Containerlieferung an Stationen: Das Frachtterminal zieht ein, lagert und gibt aus (§12.4). Verkauf und Gutschrift fehlen noch.
- Einzelne Stationstürme lassen sich nicht zerstören, und eine Station bei `0` Trefferpunkten wird nicht repariert (§2.1).
- Der Ring des Habitats dreht sich noch nicht.
- Kollisionsboxen bilden Ausleger und andere dünne Anbauten nicht ab.
- Ohne NPC-Verkehr stehen die meisten Buchten leer.

## 11. Umbau: Schlund und Flügelkai

**Beschlossen:** Kleine Schiffe docken durch einen **Schlund** in den Stationskern, große an **Flügelkais**.

**Stand 2026-12-29:** Gebaut und im Spiel sind Schlund, Flügelkai, Trefferboxen und Sichtlinie an allen andockbaren Stationen; Chemiewerk, Elektronikwerk, Arsenal, Manufaktur und Werft stehen auf dem zweiten Ring. Traktorstrahlen greifen an vier Punkten, mit mehreren Emittern an Stationen und Schiffen, und gehen nicht durch Hüllen (`design.md` §4.11). Die Maße und Turmplätze stehen in `scripts/blender/v3/stations/`; ältere Angaben weiter oben gelten dort nicht mehr. Die Werft ist als Modell mit drei offenen Baudocks umgebaut (§11.6); Simulation und App kennen den Umbau noch nicht. Die Stationstürme (§2.1) sind gebaut. Die LOD-Umschaltung nach Kameraabstand ist eingebaut (LOD1 ab 4, LOD2 ab 8 Hüllradien, mindestens 25 u; zurück erst 10 % darunter). Container und Rettungskapseln schalten ebenso um: kleine Container und Kapseln bei `180` und `360` u, große Container bei `360` und `720` u, damit die eigene Fracht in der Standardansicht in LOD0 bleibt. Auf einem Gerät ist die Umschaltung noch nicht geprüft.

### 11.1 Bauregeln

```text
                 Schlund (vorn)                        Flügelkai (von oben)
          ╱‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾‾╲                  Rumpf▐███▆▆▆▅▅▅▄▄▄▃▃▃▂▂▂▁▁▁   ≈ 250
         │   ⟨▓▓▓▓▓▓▓▓▓▓▓▓▓▓⟩   │   74 × 18           ▐        ┃           ┃        Klammern
         │   ⟨▓▓▓▓▓▓▓▓▓▓▓▓▓▓⟩   │   2 Bahnen          ▐   ◁████████ Schiff ███████▷
          ╲___________________╱
```

- **Schlund:** ein Tor `74 × 18`, `76` tief, mit zwei Bahnen nebeneinander bei `±18,5`; jede Bahn nimmt jedes Schiff mit Fahrwerk auf (`32 × 14 × 66`). Einflug waagerecht. Je zwei Buchten haben einen eigenen Schlund. Keine Fensterreihen um die Tore.
- **Ein Tor je Bucht:** Ein Pfosten (`3` breit) teilt die Öffnung, jede Bahn hat eigene Torflügel und eine eigene Nummer darüber, sodass die Zahl der Buchten von vorn abzählbar ist. Die Flügel schieben sich je Bahn nach außen hinter die Frontfläche in die Schultern des Torblocks (`102` breit).
- **Mehrere Schlunde:** Eine Station zeigt so viele Bahnen, wie sie Buchten nennt: `Buchten / 2` Schlunde, übereinander im Abstand `25`, Bahn `1` oben links (von vorn gesehen). Handelszentrum, Habitat und Wache haben vier, Hauptquartier und Manufaktur drei, Raffinerie, Industriewerk, Farm, Ausstatter, Rohstoffbörse, Sektor-HQ, Elektronikwerk, Werft und Bergung zwei. Die Tore sind nach Buchten gezählt (Tor `0` bis `7`; Tor `4` der Bergungsstation ist die Kapselbucht). Die Module beschreiben den Körper um einen Schlund; `common.spread` schiebt ihn in der Höhe auseinander (`gate_room`, sonst `10` Entwurfseinheiten je weiterem Schlund), sodass er den Torblock umschließt.
- **Liegeplatznummern (Spielstand):** Die beiden ersten Bahnen behalten `0` und `1`, dann folgen die Kais, dann die weiteren Bahnen (`DockKind::fixed_index`, `quay_index`).
- **Entwurfsmaß und Aufblähen:** Die Stationsmodule beschreiben Stationen mit Schlund im Entwurfsmaß (Schlund `74 × 14,4`, `40` tief). `common.fatten` lässt die Breite, wie sie ist, streckt den Körper auf das `1,25`-Fache in der Höhe (vor der Verschlankung `1,3` und `1,6`) und verlängert den Torabschnitt um `36` nach vorn. Die Kais behalten ihre Länge (`QUAY_STRETCH` `1,3`); Gabel, Zellen, Türme und Emitter behalten ihre Größe und sitzen an den gestreckten Stellen.
- **Flügelkai:** flacher, spitz zulaufender Flügel aus dem Rumpf statt Rohrarm, Hinterkante gerade, Klammern und Schleuse fahren aus der Kante aus. Die Vorderkante ist gepfeilt (`QUAY_SWEEP`: die Wurzel reicht `34` weiter nach vorn als die Sehne `chord`).
- **Stromlinienform** (`common.streamline`, nicht für Plattformen und Satelliten): Über und unter dem Torblock neigen sich die Aufbauten nach hinten (`rake` `0,4` je Höheneinheit), hinter dem letzten Kai läuft das Heck außerhalb der Zellenwand zu (`taper` `0,5`). Tore, Kais, Gabel und Liegeplätze bleiben. Trefferboxen sind die Hülle der verschobenen Ecken; wo ein Emitter darin steckt, wird die Box in der Stationsdatei geteilt. Große ungeteilte Flächen können darauf liegende Dekoration verschlucken, weil nur Eckpunkte wandern: in der Ansicht prüfen. Runde Aufbauten weit über dem Torblock würden verformt: Das Habitat hat deshalb `rake` und `taper` `0`. Der gepfeilte Flügel kann Emittern die Sicht nehmen (Flanken-Emitter der Bergung deshalb über dem Kai); `--check` merkt das nicht, `tests/pod_beam.rs` für die Kapselstrahlen schon.
- **Liegeposition nach Schiffsgröße:** längs = Rumpfflanke + `6` + halbe Länge, seitlich = Kaikante + `4` + halbe Breite. Kleine Schiffe liegen nah am Kern, große weiter außen; das Heck darf über die Spitze ragen.
- **Großmaß je Kai:** `270 × 110 × 50` (Länge, Breite, Höhe).
- **Höhenabstand:** Übereinander liegende Kais brauchen mindestens `60`. Heute zu eng: Depot (`48`), Rohstoffbörse (`40`), Raffinerie (`40`).

| Größtes Schiff | Klasse | Länge × Breite | Stand |
|---|---|---|---|
| Amboss | M | `169 × 66` | gebaut, gemessen |
| Holk | L | `173 × 60` | gebaut, gemessen; am heutigen Arm nur `0,5` Luft |
| Albatros | L | `225 × 126` | Modell, gemessen |
| Seeadler | XL | `244 × 124` | Modell, gemessen |
| Horst | XXL | `268 × 91` | Modell, gemessen |

Albatros und Seeadler sind breiter als die früher angenommenen `110 u`. Liegeplätze an Kais oder Armen für diese beiden sind noch nicht geprüft.

### 11.2 Vorschlag je Station

Buchten und Kais behalten die Anzahl; die Bergung hat vier Buchten.

| Station | Buchten | Kais | Rumpf und Besonderheit |
|---|---:|---:|---|
| Handelszentrum | 8 | 4 | lange achteckige Spindel, Containerzellen bündig in den Flanken |
| Rohstoffbörse | 4 | 4 | Keilrumpf, Erz links und Gas rechts, Silos und Tanks halb in den Kaiwurzeln, zwei Schlunde übereinander |
| Raffinerie | 4 | 3 | ein Kern statt zweier Blöcke, Öfen als Rückengrat, Gastanks am Kiel |
| Industriewerk | 4 | 2 | gerippter Rumpf mit zwei Dachhallen, Bunker wird Zellenlager |
| Depot | 2 | 4 | lange schlanke Spindel, sechs Tankkugeln hintereinander |
| Habitat | 8 | 2 | Drehring bleibt, Schlund in der Nabe, Fensterwand entfällt |
| Wache | 8 | 3 | Keilfestung, schwerer Torrahmen |
| Fraktionshauptquartier | 6 | 2 | Turm wächst als Spitze aus dem Kern, Goldrahmen am Tor |
| Sektorhauptquartier | 4 | 2 | Radarring umfasst den Rumpf, Kais mit Scannerlinien |
| Forschung | 2 | 1 | Schüssel als Schale in den Rumpf eingelassen |
| Farm | 4 | 2 | Kuppeln halb im Rückenrumpf versenkt, Tor im Bug |
| Ausstatter | 4 | 2 | Traktorstrahler auf den Waffenregalen, keine Greifarme |
| Bergung | 4 | 1 | Fangmaul: Schlund zwischen zwei Traktorprojektoren |
| Zitadelle | 2 | 0 | Schlund im Festungskern |
| Werft | 4 | 2 | drei offene Baudocks hinter dem Kopfbau (§11.6), zwei Schlunde übereinander |
| Bastion, Wachboje, Satelliten | 0 | 0 | keine Docks, unverändert |

### 11.3 Neue Stationen aus dem Handelskonzept

Waren und Liegeplätze: [Handelskonzept](trade-concept.md) §5.2 (dort noch als Vorschlag). Turmzahlen und Akzente sind neu vorgeschlagen.

| Station | Buchten | Kais | S | M | Akzent |
|---|---:|---:|---:|---:|---|
| Chemiewerk | 2 | 3 | 4 | 2 | Giftgrün `#A8B83A` |
| Elektronikwerk | 4 | 2 | 4 | 0 | Cyan `#2FA9C4` |
| Arsenal | 2 | 3 | 6 | 2 | Oliv `#6B7340` mit Warnstreifen |
| Manufaktur | 6 | 2 | 4 | 0 | Weinrot `#9E3D6E` |

```text
  Chemiewerk                  [S]  [M]  [S]
                             ╭─┴───┴───┴─╮
        ◀━━━━━━ Kai ━━━━━━━━━┤  ◯  ◯  ◯  │
                             │ ⟨Schlund⟩ ├━━━━━━━━ Kai ━━━━━━▶
        ◀━━━━━━ Kai ━━━━━━━━━┤  ◯  ◯  ◯  │              ◯ Reaktorkugeln
                             ╰─┬───┬───┬─╯
                              [S]  [M]  [S]

  Elektronikwerk                [S]     [S]
                             ┌───┴───────┴───┐
        ◀━━━━━━ Kai ━━━━━━━━━┤▦▦ ⟨Schlund⟩ ▦▦├━━━━━━ Kai ━━━━━━▶   ▦ Reinraumplatten
                             └┬┬┬┬┬┬┬┬┬┬┬┬┬┬┬┘                     ┬ Kühlrippen
                                [S]     [S]

  Arsenal                    [S]  [S][M]  [S]
                               ╭──┴───┴───┴──╮
        ◀━━━━━━ Kai ━━━━━━━━━━━┫  ⟨Schlund⟩  ┣━━━━━━━━ Kai ━━━━━━▶
        ◀━━━━━━ Kai ━━━━━━━━━━━┫   ▣  ▣  ▣   │            ▣ gepanzerte Magazine
                               ╰──┬───┬───┬──╯
                             [S]  [S][M]  [S]

  Manufaktur                     [S]  [S]
                             ╱‾‾◠◠◠◠◠◠◠◠◠‾‾╲                       ◠ Glasgalerie
        ◀━━━━━━ Kai ━━━━━━━━┥   ⟨Schlund⟩   ┝━━━━━ Linerkai ━━━━━▶
                             ╲_____________╱
                                 [S]  [S]
```

### 11.4 Türme: rundum mit gleicher Anzahl

Regel: die Hälfte nach unten, große Kaliber an die Pole (Mitte oben und unten), S auf Rücken, Kiel und Kaispitzen, keine in Schneisen. Messung mit `scripts/blender/turret_coverage.py` an den heutigen Modellen, Ziele auf `600` Abstand, hier mit den großen Kais als Sperrzone:

| Station | S / M / L | heutige Plätze | neu verteilt |
|---|---|---:|---:|
| Handelszentrum | 6 / 2 / 0 | 97 % | 98 % |
| Rohstoffbörse | 4 / 2 / 0 | 90 % | 98 % |
| Raffinerie | 4 / 2 / 0 | 54 % | 99 % |
| Industriewerk | 6 / 2 / 0 | 52 % | 100 % |
| Depot | 4 / 0 / 0 | 37 % | 98 % |
| Habitat | 4 / 0 / 0 | 52 % | 100 % |
| Wache | 8 / 6 / 4 | 98 % | 99 % |
| Fraktionshauptquartier | 8 / 4 / 2 | 100 % | 100 % |
| Sektorhauptquartier | 6 / 2 / 0 | 95 % | 98 % |
| Forschung | 4 / 0 / 0 | 95 % | 99 % |
| Farm | 4 / 0 / 0 | 55 % | 99 % |
| Ausstatter | 4 / 2 / 0 | 99 % | 100 % |
| Bergung | 4 / 0 / 0 | 55 % | 100 % |
| Wachboje, Bastion, Zitadelle | unverändert | 97–100 % | 100 % |

Die neuen Rümpfe verdecken anders; nach dem Umbau wird neu gemessen. Die Satelliten bleiben unbewaffnet.

### 11.5 Was dafür geändert werden muss

- **Modelle:** `common.py` erhält Schlund und Flügelkai; jeder Stationsrumpf wird neu gebaut. Dabei die LOD-Budgets aus `design.md` §7.1 einhalten.
- **Daten:** ein Tor je zwei Buchten; der Kai als Kante statt als feste Liegeposition.
- **Spiel:** ein Tor je Bucht, Liegeposition und Klammern aus den Schiffsmaßen (heute fest für den Holk), größere Sperrzonen.
- **Sektor:** Stationen werden bis etwa `660` breit. Auf dem heutigen Ring (elf Stationen, Abstand rund `790`) passt das; mit vier weiteren nicht mehr, dann braucht es einen zweiten Ring oder die Verteilung auf zwei Sektoren.

### 11.6 Werft: Baudocks

Modell: `scripts/blender/v3/stations/shipyard.py`, Spielregeln in §11.7. Die Station ist in Endmaßen geschrieben (`"final": True`, kein Aufblähen, keine Stromlinienform). Im Modell liegt kein Schiff; den Rohbau, die Drohnen und die Klappenflügel zeichnet das Spiel (§11.8).

```text
 von vorn (-Z)                               von der Seite (+X)
        ┌─ Kanzel ─ Büro ─┐                  Kopfbau        Großdock (5 Portale) 440
   [A]  │    Großdock     │  [B]             ▛▀▀▀▜┬────┬────┬────┬────┬────┐
  ◀━━━━━┥   110 × 90      ┝━━━━━▶ Kai        ▌Tor▐┼────┴────┴────┴────┴────┘
      ╔═╧═════════════════╧═╗                ▙▄▄▄▟┬────┬────┐ Kleindocks 200
   [D]║  80 × 55 ┃ 80 × 55  ║[C]              ▝▀▀▘ Gabel  ──▷
      ╚═════════╧══════════╝
              Magazin, Gabel
```

Koordinaten `(x, y, z)` stationslokal, `+X` rechts (Steuerbord), `−Z` Torseite.

| Teil | Maß / Lage |
|---|---|
| Gesamt | `x ±316`, `y −135 … 81`, `z −138 … 392` |
| Kopfbau | Tore bei `(0, 0, −136)`, Rückwand mit den Klappen bei `z = −50` |
| Kais | `x0 = ±66`, `x1 = ±315`, `y = 0`, `z = −20` |
| Frachtgabel | Feld groß an `(0, −126, 10)`, 8 Zellen bei `x = −52,5 … 52,5` |
| Türme | M `(0, 61,3, −92)` und `(0, −134,3, −34)`; S an den Kaispitzen `(±305, ±1,88, −29,3)` |

**Baudocks** (`LAYOUT["docks"]`, Reihenfolge = Docknummer):

| Nr. | Dock | freier Arbeitsquader | Ausfahrpunkt | Portale (z) |
|---|---|---|---|---|
| 0 | Großdock | `x −55 … 55`, `y −30 … 60`, `z −49 … 391` (`110 × 90 × 440`) | `(0, 15, 600)` | 12, 102, 196, 290, 384 |
| 1 | Kleindock Steuerbord | `x 6 … 86`, `y −97 … −42`, `z −49 … 151` (`80 × 55 × 200`) | `(46, −69,5, 245)` | 12, 78, 144 |
| 2 | Kleindock Backbord | `x −86 … −6`, sonst wie 1 | `(−46, −69,5, 245)` | wie 1 |

Der Horst (gemessen `83 × 60 × 384`) passt ins Großdock, der Amboss (`60 × 34 × 169`) in jedes Kleindock. Schiffe liegen mit dem Bug zum Kopfbau und werden gerade nach achtern (`+Z`) herausgezogen.

**Drohnenklappen** in der Rückwand des Kopfbaus, `z = −50`, Richtung `+Z`:

| Dock | klein (Öffnung `5 × 3`, Schacht `6,5`) | groß (Öffnung `12 × 6`, Schacht `14`) |
|---|---|---|
| 0 | `(−36, 44)`, `(0, 44)`, `(36, 44)` | `(−18, 44)`, `(18, 44)` |
| 1 | `x = 22, 34, 46, 58, 70`, `y = −56` | – |
| 2 | `x = −22 … −70` wie 1 | – |

Kleine Baudrohne ist `drone.v3.mend` (`4 × 2 × 5`), große `drone.v3.mend_heavy` (`10 × 5 × 12`). Jede Klappe hat zwei Flügel, die von der Mitte auseinanderfahren (wie an Schiffen, `part.v3.drone_hatch`; für die großen Klappen mit Faktor `2,4 × 2`).

**Projektoren in den Docks** (Position, Strahlrichtung nach innen):

| Dock | Projektoren |
|---|---|
| 0 | je Portal `z = 12, 196, 384`: `(±55,8, 15)`, `(0, 60,8)`, `(0, −30,8)` |
| 1 | je Portal `z = 12, 144`: `(86,8, −69,5)`, `(4,8, −69,5)`, `(46, −97,8)` |
| 2 | wie 1, gespiegelt in `x` |

**Auslieferungsplätze** für fertige Schiffe (`LAYOUT["delivery"]`, getrennt von Buchten und Kais). Das Schiff liegt wie im Dock (Bug nach `−Z`), die Mitte seines Modellquaders auf dem Platz:

| Platz | Klasse | Mitte | freier Raum | Halteprojektoren |
|---|---|---|---|---|
| A, B | jedes Schiff bis Horst | `(±115, 62, 178)` | `86 × 64 × 400` | `(±71, 62, 102)`, `(±71, 62, 290)` |
| C, D | bis Amboss | `(±138, −70, 66)` | `62 × 36 × 172` | `(±104,4, −70, 12)`, `(±104,4, −70, 144)` |

Weg dorthin: aus dem Dock zum Ausfahrpunkt, quer zum Platz, dann in `z` hinein (C/D: bei `z = 245` quer auf `y = −70`; A/B: bei `z = 600` quer auf `(±115, 62)`). Docks, Plätze und diese Wege stehen in `LAYOUT["reserve"]`; der Bau bricht ab, wenn Modell oder Trefferboxen hineinragen. Wann ein Schiff dorthin kommt, steht in §11.7.

`export_station_layouts.py` schreibt Docks, Klappen (`heavy` = große Drohne), Projektoren und Auslieferungsplätze nach `station_data.rs` (`StationSpec::docks`, `::delivery`).

### 11.7 Bauen im Spiel

Regeln in `crates/simulation/src/construction.rs` (Aufträge, Bau) und `yard.rs` (fertige Schiffe); Materialbedarf und Bauzeit in [Schiffswerte](ship-stats.md), „Baukosten“. Drohnen und Bauanimation im Sektor stehen in §11.8, Bedienung und Abholen in §11.9.

| Erbauer | baut | Docks |
|---|---|---|
| Werft (Station) | Schiffe | Großdock ab Klasse L, die zwei Kleindocks S und M |
| Amboss | Schiffe der Klasse S, Plattformen, Satelliten | 1: Deckbucht, 5 Reparaturklappen (`(±29, −6, −33)`, `(±29, −6, −22)`, `(−29, −6, 12)`) |
| Polier | Stationen, Plattformen, Satelliten | 1: Werftschlitz, 3 kleine Klappen (`(±13, −2, −88)`, `(−13, −2, −77,5)`) und 2 große im Schott (`(±6,9, −2, −32)`) |

Amboss und Polier sind `DockKind`s ohne Stationsmodul; ihre Docks stehen von Hand in `docking.rs`, ein Test hält die Klappen am Modell. Der Polier steht beim Spielstart fest im blauen Sektor.

**Befehle** (`SimulationCommand`; Reichweite jeweils `300 u` zur Hülle des nächsten Erbauers dieser Art):

- `OrderBuild`: belegt ein freies passendes Dock. Eine Station bekommt sofort ihren festen Bauplatz: mit `60 u` Abstand vor dem Bug des Erbauers, sonst an Steuerbord, Backbord oder achtern, danach dieselben vier Richtungen mit `310 u` und `560 u`. Der Platz ist frei von Stationen, anderen Bauplätzen, Asteroiden, Toren und den drei Prototyp-Stationen. Weder steht die neue Station in dem Raum, den eine andere für Liegeplätze, Terminal, Baudocks, Auslieferungsplätze und die Wege dorthin frei hält, noch umgekehrt. Eine zweite Station mit Terminal derselben Art im Sektor wird abgelehnt (Bestand und Zellen werden je Sektor und Art geführt); Satelliten gehen mehrfach.
- `DeliverBuildMaterial`: bringt aus der Schiffsfracht oder aus dem Terminalbestand des Erbauers, was fehlt und da ist, in beliebig vielen Teilen. Ist alles da, beginnt der Bau.
- `CancelBuild`: nur vor Baubeginn; Geliefertes kommt vollständig in die Schiffsfracht zurück, ohne Platz bleibt der Auftrag stehen.

Eine Ablehnung ändert nichts. Der Bau läuft in allen Sektoren weiter (Schritt 6). Eine fertige Station steht als Installation an ihrem Platz und hat ein Dock in allen Schiffen. Während der Amboss ein Schiff baut oder hält, nimmt seine Bucht niemanden auf, und solange ein Schiff sie benutzt, nimmt er keinen Schiffsauftrag an. Bauplätze und wartende Befehle stehen im Spielstand.

**Fertige Schiffe** (Schritt 8, nach den Terminals; in allen Sektoren):

- **Halten:** Ein Schiff der Werft halten vier Strahlen der Dockprojektoren vom Baubeginn an, erst den Rohbau, dann das fertige Schiff (im Amboss liegt es ohne Strahlen in der Bucht).
- **Überführen:** Zieht die Werft gerade kein anderes Schiff und ist ein Auslieferungsplatz frei, geht es in vier Abschnitten dorthin: aus dem Dock, nach achtern, quer, hinein (`16 u/s`, vor jeder Ecke gebremst). Es dreht dabei nie. Klasse S und M nehmen zuerst C und D, dann A und B; L und größer nur A und B. Ohne freien Platz bleibt es im Dock.
- **Dock frei:** Sobald das Schiff das Dock verlassen hat (Ende des ersten Abschnitts), nimmt das Dock den nächsten Auftrag an.
- **Warten:** Ohne Vierpunktgriff oder solange ein fliegendes Schiff unmittelbar im Weg ist, steht das gezogene Schiff. In nicht geladenen Sektoren wird ohne diese Prüfung gezogen.
- **Kais und Plätze:** Ein Platz, unter dem ein Spielerschiff an einem Kai liegt oder ihm zugewiesen ist, wird nicht gewählt; umgekehrt bietet `E` keinen Kai an, über dem ein fertiges Schiff liegt oder zu dem eines unterwegs ist. Verglichen werden die Modellquader; betroffen sind derzeit nur ein Horst am Kai und die hohen Schiffe auf A und B.
- **Hindernis, unverwundbar:** Der Rumpf hält Schiffe, treibende Dinge, Schüsse, Sichtlinien, Leitführung und fremde Strahlen auf und nimmt keinen Schaden. Er ist keine Entität; sein Ort ist `BuildSite::position` (Mitte des Modellquaders). Dasselbe gilt vom Baubeginn an für den Rohbau, mit dem Rumpf, den das Produkt haben wird – für Schiffe der Werft ebenso wie für Stationen, Plattformen und Satelliten in Bau.

Die App stellt jedes fertige Schiff des geladenen Sektors als Rumpfmodell mit Kapseln, Klappen und Fahrwerk (eingefahren) dar, ohne Container und Waffen (`yard_view.rs`).

### 11.8 Bauanimation

Jeder Auftrag im Bau (`BuildPhase::Building`) zeigt im geladenen Sektor einen Rohbau mit Drohnen; nur Schiffe im Amboss entstehen unsichtbar in der Bucht. Alles folgt aus dem Fortschritt der Simulation (`ticks`), stimmt also auch nach Laden und Sektorwechsel, und mehrere Baustellen laufen nebeneinander. Es ist reine Darstellung; der Modellviewer („Bauen“, `B`) benutzt denselben Kern mit frei schwebenden Klappen und 12 bis 20 Sekunden Bauzeit.

| Datei (`crates/game/src/`) | Inhalt |
|---|---|
| `build_plan.rs` | reiner Bauplan aus den Netzen des fertigen Modells |
| `build_crew.rs` | Drohnen als reine Zeitachse (Wege, Arbeitsstellen, Klappen) |
| `build_view.rs` | Netze lesen, Stücke und Drohnen anlegen, Zustand zu einem Zeitpunkt zeigen |
| `construction_view.rs` / `build_anim.rs` | Sektor / Modellviewer |

**Bauplan.** Das verborgene fertige Modell (Rumpf mit Kapseln, Klappen und Fahrwerk, ohne Container und Waffen; bei Stationen mit geschlossenen Toren) wird einmal gelesen und in Stücke zerlegt:

| Stufe | Anteil | Inhalt |
|---|---:|---|
| Kiel | 8 | Balken von Scheibe zu Scheibe |
| Spanten | 13 | Umriss jeder Scheibe mit Speichen zum Kiel |
| innere Teile | 7 | Körper tief innen, die am Gerüst anliegen |
| Außenhaut | 42 | die großen Körper, in Scheiben quer zur Längsachse geschnitten |
| Aufbauten | 20 | übrige Körper, jeder berührt schon Gebautes |
| Triebwerke, Details | 10 | Triebwerke, Fenster, Kleinteile |

Schiffe wachsen vom Heck zum Bug, Stationen von der Mitte nach außen (entlang x, wenn sie deutlich breiter als tief sind). Kiel und Spanten sind Gerüst und verschwinden erst, wenn Haut und Aufbauten stehen, damit auch nur über Aufbauten verbundene Teile (etwa Flügel einer Station) nicht schweben. Am Ende stehen genau die Dreiecke des fertigen Modells. Neue Haut glüht kurz.

**Drohnen.** Zahl und Größe wie die Klappen des Erbauers (§11.6, §11.7): Werft Großdock 3 kleine und 2 große, Kleindocks 5 kleine, Amboss 5 kleine, Polier 3 kleine und 2 große. Die Klappen öffnen, die Drohnen kommen aus dem Schacht, fliegen um Erbauer und Rohbau herum auf eine Spur außerhalb und von dort senkrecht zur Arbeitsstelle; ein Weg durch Rumpf oder Gerüst entsteht so nicht. Jede kleine Drohne hat eine Seite des Produkts quer zur Längsachse und schweißt am jeweils neuen Stück, soweit es von ihrer Seite zu sehen ist. Große Drohnen bringen abwechselnd Sektionen für Haut und Aufbauten; das Stück erscheint, wenn sie ankommen. Ein Flug dauert höchstens 6 % der Bauzeit. Alle Drohnen sind vor Bauende zurück und die Klappen geschlossen; die letzten Sekunden hält das fertige Produkt nur noch.

**Prüfungen.** `build_tests.rs` baut mit den echten Modellen jedes Schiff in der Werft und jedes Produkt von Amboss und Polier und prüft Reihenfolge, Zusammenhang, Endzustand, Drohnenzahl, Heimkehr, Wege (nicht durch Gebautes oder den Erbauer, im Dock bleibend) und dass dort geschweißt wird, wo Neues entsteht; `construction_view.rs` Sektorwechsel und Phasen, `yard.rs` Strahlen und Hindernis.

**Grenzen.** Einzelne Körper, die im Modell mit nichts verbunden sind (höchstens wenige Kleinteile), erscheinen als letzte ihrer Stufe. Tief im Gerüst einer großen Station schweißen Drohnen gelegentlich mit langem Strahl von außen. Ein Rohbau ist zum Treffen und Anfliegen schon so groß wie das fertige Produkt. Das Zerlegen kostet beim ersten Zeigen einer Baustelle einmalig einen Ruck (Desktop bis etwa 0,2 s, auf Android nicht gemessen).

### 11.9 Bedienung, Abholen und Umsteigen

**Bedienfeld** (`build_panel.rs`, Tasten in [m2.md](m2.md)): sichtbar in `300 u` um einen Bauenden. Es zeigt das gewählte Produkt mit Bauzeit, je Baugut Bedarf, Vorrat an Bord und im Terminallager, jedes Dock mit Auftrag, geliefertem Material, Fortschritt oder Restzeit und die belegten Auslieferungsplätze. Ergebnisse und Ablehnungen der Befehle stehen als Satz in der Zustandsanzeige.

**Startbestand:** Werftlager 120 / 150 / 90 / 60 (Rumpf, Struktur, Elektronik, Zellen), Spielerschiff 8 / 10 / 8 / 4.

**Übernehmen** (`TakeOverShip`, `moorings.rs`): vom Spielerschiff aus, das weder angedockt noch gekoppelt noch in einem Manöver ist, in Reichweite des Erbauers. Gesteuert wird danach das fertige Schiff, mit voller Werksausstattung und leerer Fracht; ein Lotse hat seine Bergungskapsel dabei. Es erscheint, wo es liegt: im Baudock (rückwärts ausfliegen), im Auslieferungsplatz oder beim Amboss über dem Deck. Während des Überführens wird nicht übernommen. Die bekannten Docks, der Turmmodus und der Ärger mit Stationen gehen mit dem Piloten.

**Das alte Schiff** bleibt, wo es war, mit Modulen, Fracht und Containern und gehört weiter dem Spieler. Es liegt still: keine Eingaben, Türme aus; Energie und Schild laufen im geladenen Sektor wie bei jedem Schiff weiter. Verlässt der Spieler den Sektor, ist es bis zur Rückkehr aus der Welt genommen (`Disabled`), seine Container behalten den Sektor.

**Umsteigen** (`BoardShip`): In Reichweite `E` koppelt an das eigene Schiff, auch nahe an Docks; gekoppelt macht die Eingabetaste es zum gesteuerten Schiff. Die Kopplung bleibt bestehen, `E` löst sie wie gewohnt. Zwei Schiffe ohne Schleuse (Depesche, Sperber, Habicht, Storch, Schwalbe, Maulwurf, Libelle) können nicht aneinander koppeln.

**Grenzen:** Ein verlassenes Schiff kann im Weg eines gezogenen liegen; die Werft wartet dann. Niemand nimmt es gezielt aufs Korn: Stationen und Verteidigungstürme merken sich den Piloten, nicht den leeren Rumpf.

Geprüft in `crates/simulation/tests/moorings.rs`, `crates/persistence/tests/construction.rs`, `crates/game/src/build_panel_tests.rs` und `save_load.rs`.

## 12. Frachtterminals

**Stand 2026-12-29:** Gabel und Zellen sind an den umgebauten Stationen modelliert; die Grundmechanik läuft (§12.4). Preise und Handel fehlen noch, ebenso die eigenen Abläufe von Kipphof, Zapfleiste, Kühlkammer und Panzerschleuse. Die Racks an den Flanken alter Modelle sind Dekoration. Ein Terminal ist ein Ort, an dem man Container abgibt und abholt. Jeder Container bleibt dabei ein eigenes Ding mit eigener Ladung (`design.md` §4.11).

### 12.1 Gemeinsamer Aufbau: die Frachtgabel

Von oben, das Schiff fährt rückwärtig in die Gabel ein:

```text
                        Stationsrumpf
          ┌──────────────────────────────────┐
          │     ▦  ▦  ▦  ▦  ▦  ▦  ▦  ▦      │   Zellenwand am Heck
          └──◉────────────────────────────◉──┘   Projektor an der Wurzel
             ║              ▲             ║
             ║            ▌███▐           ║      ▌▐ Container am Schiff
             ║   ◇        ▌███▐        ◇  ║      ◇  Ausgabepunkt
             ║            ▌███▐           ║      Zinken mit Leitlichtern
             ◉                            ◉      Projektor und Ampel
```

- **Lage:** Heck (`+Z`), gegenüber dem Schlund, ein Deck unter den Flügelkais. So kreuzt das Terminal weder Einflug noch Liegeplätze.
- **Abgeben:** ins Feld fahren, anhalten, `C`. Die Station zieht ein, so viele Container gleichzeitig, wie sie Projektoren hat. Ware und Geld wechseln erst beim Einlagern (Handelskonzept §6.4).
- **Abholen:** Die Station schiebt den gekauften Container an den Ausgabepunkt, das Schiff holt ihn mit `C` oder `K`.
- **Leere Container:** gehen zurück oder bleiben in einer Zelle.
- **Kein Besitz:** Was noch im Feld liegt, kann jeder nehmen. Erst der Strahl der Station bindet ihn.
- **Zellen:** `14 × 14 × 26`, für einen Großcontainer (`12,4 × 12,7 × 24`) oder einen Einsatz mit vier Kleincontainern.

| Feld | Zinken | Lichte Weite | Für |
|---|---:|---:|---|
| groß | `100` | `150` | Holk (wirft seitlich ab, dann gut `105` breit) und alle kleineren |
| klein | `40` | `60` | Lotse, Dachs, Standard |

### 12.2 Fünf Bauarten

| Bauart | Lagerart | Aussehen | Ablauf |
|---|---|---|---|
| **Wabe** | `general` | Raster offener Zellen mit Klammern | Container wird eingeschoben |
| **Kipphof** | `bulk` | Trichter mit Kippgabel, Erzsilos | Container wird gekippt, Schüttgut fällt in den Trichter, leer zurück |
| **Zapfleiste** | `tank` | Schiene mit Schlauchkupplungen, Kugeltanks | Tankcontainer wird angekuppelt und leergepumpt |
| **Kühlkammer** | `cool` | weiße Klappen, Radiatorfächer | wie Wabe, Klappe schließt |
| **Panzerschleuse** | `secure` | schweres Schiebetor, ein Container zur Zeit | Scan, dann ins Innere; von außen kein Lager sichtbar |

### 12.3 Je Station

Zellen und Projektoren; die Ansichten zeigen das Heck von hinten. `▦` Zelle, `▼` Trichter, `⊕` Zapfkupplung, `❄` Kühlzelle, `▣` Panzertor, `◉` Projektor.

#### Handelszentrum: Doppelgabel

`28` Zellen, `4` Projektoren, zwei große Felder. Alle verarbeiteten Güter, dazu Verkauf leerer Container.

```text
       ◉   ▦ ▦ ▦ ▦ ▦ ▦ ▦   ◉      Ausgabe (oberes Deck)
           ▦ ▦ ▦ ▦ ▦ ▦ ▦
          ═══════ K ═══════        Kontor mit Sichtfenster
           ▦ ▦ ▦ ▦ ▦ ▦ ▦
       ◉   ▦ ▦ ▦ ▦ ▦ ▦ ▦   ◉      Annahme (unteres Deck)
```

Zwei Decks trennen Kommen und Gehen; zwei Holks laden gleichzeitig.

#### Rohstoffbörse: Kipphof und Zapfleiste

`16` Zellen und `4` Zapfplätze, `4` Projektoren, groß. Annahme Rohstoffe, Ausgabe volle Großfuhren.

```text
     ◉   ▼▼▼▼   ▕ WAAGE ▏   ⊕ ⊕   ◉
         ▼▼▼▼   ▕▁▁▁▁▁▁▁▏   ⊕ ⊕
        ▦ ▦ ▦ ▦             ▦ ▦ ▦ ▦
        ▦ ▦ ▦ ▦            ▦ ▦ ▦ ▦
         Erz, Eis, Silikat     Gas
```

Links Schüttgut, rechts Gas, dazwischen die Waage. Die unteren Zellen sammeln die Fuhre für den Geleitfrachter.

#### Raffinerie: Kippmaul und Walzstraße

`12` Zellen, `4` Projektoren, groß. Annahme Erz, Eis, Silikat, Gas, Schrott; Ausgabe Legierung, Wasser, Silizium, Treibstoff, Kühlmittel, Panzerplatten.

```text
     ◉      ▼▼▼▼▼▼            ⊕ ⊕     ◉
              ▼▼▼▼   Ofenglut   ⊕ ⊕
     Ausgabe ▦ ▦ ▦ ▦ ▦ ▦   ▦ ▦ ▦ ▦ ▦ ▦
```

Rohstoff oben hinein, fertige Ware unten heraus. Die Ofenöffnung glüht über dem Trichter.

#### Chemiewerk: Zapfgalerie

`8` Zellen, `4` Projektoren, groß. Annahme Gas, Wasser, Treibstoff, Kräuter; Ausgabe Polymer, Nährlösung, Treibladung, Bio-Extrakt.

```text
     ◉   ⊕ ⊕ ⊕ ⊕   ◯ ◯ ◯   ⊕ ⊕ ⊕ ⊕   ◉
              ▦ ▦ ▦ ▦      ❄ ❄ ❄ ❄
```

#### Farm: Erntelader

`8` Kühlzellen, `2` Projektoren, groß. Annahme Wasser und Nährlösung; Ausgabe Nahrung, Feldfrüchte, Fasern, Kräuter.

```text
         ╭─Kuppel─╮   ╭─Kuppel─╮
     ◉   ⊕ ⊕   ═════ Förderband ═════
              ❄ ❄ ❄ ❄ ❄ ❄ ❄ ❄         ◉
```

Ein sichtbares Förderband bringt die Ernte aus den Kuppeln in die Kühlzellen.

#### Elektronikwerk: Reinschleuse

`8` Zellen, `2` Projektoren, klein. Annahme Silizium, Wasser, Rohkristall, Legierung, Polymer; Ausgabe Wafer, Optik, Elektronik, Sensoreinheiten, Module.

```text
         ◉   ┌──▣──┐   ◉
      ▦ ▦ ▦ ▦│ ▪▪▪ │▦ ▦ ▦ ▦      Schleuse mit Scanlicht
             └─────┘
```

#### Industriewerk: Portallager

`16` Zellen, `4` Projektoren, groß. Der alte Munitionsbunker wird zum Terminal (Ä1). Annahme Legierung, Treibstoff, Elektronik, Kühlmittel, Optik; Ausgabe Strukturteile, Energiezellen, Module.

```text
        ╤════════ Portalkran ═══════╤
     ◉  │  ▦ ▦ ▦ ▦ ▦ ▦ ▦ ▦        │  ◉
        │  ▦ ▦ ▦ ▦ ▦ ▦ ▦ ▦        │
```

#### Arsenal: Magazinschleuse

`8` Zellen, `2` Projektoren, klein, weit abgesetzt am Ende eines Stegs. Ausgabe Waffen, Munition, Raketen (`restricted`) und Reparatursätze.

```text
            Rumpf
              ║  Steg (60 lang)
     ◉   ┌────╨────┐   ◉
         │ ▣     ▣ │        zwei Panzertore, nie beide offen
         └─────────┘
```

#### Depot: Tankrechen

`16` Zapfplätze, `4` Projektoren, groß. Treibstoff, Wasser, Kühlmittel, Energiezellen; Puffer und später Betankung.

```text
     ◉  ◯ ◯ ◯ ◯ ◯ ◯ ◯ ◯  ◉
        ⊕ ⊕ ⊕ ⊕ ⊕ ⊕ ⊕ ⊕
        ⊕ ⊕ ⊕ ⊕ ⊕ ⊕ ⊕ ⊕
```

#### Habitat: Versorgungsrüssel

`8` Zellen (Kühl und Wabe), `2` Projektoren, groß, unter der Nabe und damit frei vom Drehring.

```text
        ═════ Drehring ═════
                 ║
     ◉   ❄ ❄ ❄ ❄ ║ ▦ ▦ ▦ ▦   ◉    steht still, der Ring dreht darüber
```

#### Manufaktur: Boutiquekai

`6` Zellen, `2` Projektoren, klein. Kleincontainer überwiegen: wenig Menge, hoher Wert.

```text
     ◉   ❄ ❄   ▣   ▦ ▦   ◉        warme Lichtleiste in Weinrot
```

#### Ausstatter: Werkbankrutsche

`6` Zellen, `2` Projektoren, klein. Module und Munition; ein Greifarm hebt das Modul vom Container direkt auf den Montageplatz.

```text
     ◉   ▦ ▦ ▦ ══⌐ Greifarm        ◉
         ▦ ▦ ▦
```

#### Wache: Nachschubtor

`8` Zellen, `2` Projektoren, klein, gepanzert im Heck zwischen den Triebwerksblöcken. Annahme Munition, Raketen, Medikamente, Reparatursätze, Energiezellen.

```text
      ▟▙ ◉  ▣  ▦ ▦ ▦ ▦ ▦ ▦ ▦ ▦  ▣  ◉ ▟▙
```

#### Fraktionshauptquartier: Ehrenfracht

`12` Zellen, `2` Projektoren, klein, am Turmfuß. Luxusgüter; goldgerahmtes Tor wie am Schlund.

```text
     ◉   ▦ ▦ ▦ ▦ ▦ ▦  ▣  ▦ ▦ ▦ ▦ ▦ ▦   ◉
```

#### Sektorhauptquartier: Zollgasse

`6` Zellen und `6` Plätze im Zollhof, `4` Projektoren, groß. Container fliegen einzeln durch den Scannerbogen.

```text
     ◉     ╭──── Scannerbogen ────╮     ◉
           │       Abwurffeld     │
     Zollhof ▣▣▣▣▣▣          ▦▦▦▦▦▦ frei
```

Beschlagnahmte Container wandern sichtbar in den Zollhof hinter Gitter.

#### Forschungsstation: Probenschleuse

`4` Zellen, `2` Projektoren, klein, unter der Schüssel. Sensoreinheiten, Elektronik, Optik, Schliffsteine.

#### Bergungsstation: Fundhof

`8` offene Zellen, `3` Projektoren, groß. Nimmt Wracks, Schrott und **herrenlose Container** an; Fundsachen werden zum Verkauf ausgestellt.

```text
     ◉   ▦ ▦ ⌐¬ ▦ ▦   ◉
         ▦ ▦ Presse ▦ ▦        ◉
```

#### Werft: Materialgabel und Containerbau

`8` Zellen, `2` Projektoren, groß. Annahme Strukturteile, Panzerplatten, Elektronik; die Gabel sitzt unter dem Kopfbau am Magazin. Hier entstehen neue Container, sichtbar auf einer Fertigungsbahn auf dem Steuerbord-Sims neben dem Großdock.

#### Plattformen

- **Zitadelle:** Nachschubschacht an der Unterseite, `4` Zellen, `2` Projektoren.
- **Bastion:** `2` Halter unter dem Kern, `1` Projektor.
- **Wachboje:** `1` Halter, `1` Projektor; Versorgung durch Abwerfen in der Nähe.
- **Satelliten:** kein Terminal.

### 12.4 Stand der Spielmechanik

- **Annehmen:** Jeder freie, ruhende Container im Fangfeld (Feld plus `30 u`, weil abgeworfene so weit treiben) wandert in eine freie Zelle, Kleincontainer zu viert. Angenommen wird nur, wenn eine Probefahrt bis in die Zelle durchgehend einen Vierpunktgriff hat. Außerhalb der Ausleger greifen die Strahlen nicht; dort bleibt der Container frei.
- **Ausgeben:** `N` schiebt einen Container vor seine Zelle. Wer im Feld mit `C` oder `K` holt und nichts Freies findet, bekommt ihn direkt an den Strahl; `C` bricht ab.
- **Füllen und Leeren** (`I`, `O`): nur angedockt, zwischen Schiffsfracht und dem ersten passenden Container. Plattformen ohne Liegeplatz lagern nur.
- **Stationsbestand:** je Station ein Warenlager, mit dem Container gefüllt und geleert werden können (`fill_from_stock`, `empty_into_stock`), noch ohne Bedienung.
- **Aufträge des Spielers** (`F1`, [orders.md](orders.md) §7): Das Brett zeigt Bestand und Ziel je Gut und die Aufträge der Station. Für einen angenommenen Auftrag füllt der Absender einen Großcontainer und gibt ihn an das Schiff im Fangfeld; hat er keinen leeren, stellt er einen in eine freie Zelle, solange mehr als vier frei sind. Gebucht wird, wenn der Container beim Empfänger eingelagert ist.
- **Speichern:** Zellen, laufende Züge, Bestand und wartende Befehle stehen im Spielstand.

### 12.5 Was noch fehlt

1. **Handel:** Preise, Kauf und Verkauf über den Stationsbestand (Handelskonzept §6.4).
2. **Bauarten:** Kippen, Zapfen, Kühlklappe und Panzertor als eigene Abläufe.
3. **Trennwände:** Die Zwischenwände der Zellen haben noch keine Trefferboxen.
