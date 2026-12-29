# Schiffsmodelle: die 19 neuen v3-Schiffe

- **Status:** Als v3-Graybox gebaut (`scripts/blender/v3/ships/`, Modelle unter `assets/runtime/fleet_v3/`) und im Modellviewer zu sehen. Waffen, Rollen und Funktionen bleiben Designvorschlag ohne Regeln in der Simulation. Lotse, Dachs, Holk und Amboss wurden früher gebaut; hier stehen nur ihre Drohnen und das Fahrwerk des Lotsen.
- **Grundlage:** Schiffsliste `design.md` §3.1, Längen aus [Schiffskonzepte](ship-concepts.md), Bewaffnung aus [universelle Loadouts](universal-loadouts.md), Docks und Türme wie im [Stationsdesign](station-design.md).

## Regeln

- **Zeichen:** Draufsicht, Bug links (`<`). `[T]` Turm, `[F]` feste Waffe, `[M]` Raketenwerfer, `(U)` Utility, `▦` Container, `◯` Tank.
- **Türme** sitzen bündig auf den `+Y`-Decks, die Unterseite bleibt frei für die Landung. Koordinaten `(x, z)` ab Schiffsmitte, `−Z` ist der Bug.
- **Klasse S** passt in eine Bucht: höchstens `26` breit, `33` lang und mit Container `8` hoch.
- **Ab Klasse M** wird außen am Dockarm angedockt.
- **Projektoren:** Jedes Schiff hat mindestens einen Traktorstrahl. Die Modelle der neuen Schiffe tragen die bündigen Fassungen; sie öffnen sich noch nicht.

## Buchten, Drohnen und Fahrwerk

Alles hier ist Darstellung. Die Daten stehen als `LAYOUT` in den Schiffsmodulen (für die vier früheren Schiffe in `ships/retrofit.py`). `python3 scripts/blender/v3/export_ship_layouts.py` erzeugt daraus `crates/game/src/ship_layout_data.rs`; diese Datei nicht von Hand ändern.

### Buchten der Träger

Jede Bucht fasst ein Schiff der Klasse S. Die Tore liegen nah an der Hülle und sind zu, ein gedocktes Schiff wird entladen. Der Hangar-Knopf öffnet alle Buchten eines Schiffs gemeinsam (wie beim Amboss), dann kommt je ein Lotse auf seinem Fahrwerk heraus.

| Träger | Buchten | Art | Tor | Ablauf |
|---|---:|---|---|---|
| Horizont | 2 | Deck (`31 × 10 × 38 u`) | 4 Panzerblätter je Bucht | senkrecht nach oben |
| Albatros | 2 | Deck | wie oben | wie oben |
| Galeone | 1 | Deck | wie oben | wie oben |
| Zisterne | 1 | Deck | wie oben | wie oben |
| Seeadler | 4 | Flanke (`38` tief, `11` hoch, `31` breit) | 2 Hälften, nach unten und oben | waagerecht zur Seite, Bug voran |
| Horst | 8 | Flanke | wie oben | wie oben |

### Drohnen

Jede Drohnenklappe ist ein Hartpunkt. Die Klappe schiebt an der Hülle auf (wo nichts sie trägt, rollt sie zur Oberkante), die Drohne fährt aus dem Rumpf heraus und schwebt davor. Zurück fährt sie hinein, wird dort entladen, und die Klappe schließt. Der Ablauf lässt sich jederzeit umkehren. Modelle: Wächter, Greifer, Bergbau, Reparatur (`assets/runtime/drones/`, je `4 × 2 × 5 u`).

| Schiff | Wächter | Greifer | Bergbau | Reparatur |
|---|---:|---:|---:|---:|
| Dachs | 1 | – | 2 | – |
| Holk | 2 | 2 | – | – |
| Amboss | – | 2 | – | 2 |
| Maulwurf | – | – | 1 | – |
| Storch | – | 1 | – | – |
| Passat | 2 | – | – | – |
| Meridian | 2 | – | – | – |
| Kogge | – | 2 | – | – |
| Biber | – | 4 | – | – |
| Kranich | – | 1 | – | – |
| Horizont | 4 | – | – | – |
| Galeone | 2 | 2 | – | – |
| Zisterne | – | 2 | – | – |
| Albatros | 2 | – | – | 2 |
| Seeadler | 6 | – | – | – |
| Horst | 8 | – | – | 4 |

Kompass, Depesche, Sperber, Hornisse, Schwalbe, Habicht und Lotse haben keine Drohnen.

### Landefahrwerk

Ausfahrbar an allen Schiffen der Klasse S (Lotse, Kompass, Depesche, Maulwurf, Sperber, Schwalbe, Storch, Habicht) und an Passat, Hornisse und Biber. Die drei mittleren passen mit `55`–`64 u` Länge nicht in die heutigen Buchten. Eingefahren ist das Fahrwerk nicht zu sehen. Im Sektor fährt der Lotse es von der Anfrage einer Bucht bis nach dem Ablegen selbst aus.

### Modellviewer

| Knopf | Taste | Schiffe |
|---|---|---|
| Drohnen abdocken / andocken | `X` | mit Drohnenklappen |
| Fahrwerk ausfahren / einfahren | `G` | mit Fahrwerk |
| Scout starten / andocken | – | Träger und Amboss |

## Übersicht

| Schiff | Klasse | Länge | F | T | M | U | Container | Strahlen | Rettung | Dock |
|---|---|---:|---:|---:|---:|---:|---|---:|---|---|
| Kompass | S | 33 | 0 | 1 | 0 | 0 | 2 × 30 | 1 | Cockpit | Bucht |
| Depesche | S | 27 | 0 | 1 | 0 | 1 | 1 × 30 | 1 | Cockpit | Bucht |
| Maulwurf | S | 30 | 1 | 1 | 0 | 1 | 1 × 30 | 1 | Cockpit | Bucht |
| Sperber | S | 24 | 2 | 0 | 0 | 0 | – | 1 | Cockpit | Bucht |
| Passat | M | 64 | 2 | 2 | 0 | 1 | 1 × 30 | 1 | 1 × mittel | Arm |
| Hornisse | M | 55 | 4 | 1 | 2 | 0 | – | 1 | 1 × mittel | Arm |
| Meridian | M | 97 | 1 | 2 | 0 | 3 | 2 × 100 | 2 | 2 × mittel | Arm |
| Kogge | M | 97 | 0 | 2 | 0 | 2 | 4 × 100 | 2 | 2 × mittel | Arm |
| Horizont | L | 165 | 2 | 5 | 0 | 3 | 2 × 100 | 3 | 2 × groß | Arm |
| Galeone | L | 162 | 0 | 4 | 0 | 6 | 10 × 100 | 4 | 2 × groß | Arm |
| Zisterne | L | 160 | 0 | 4 | 0 | 4 | – (Tanks) | 2 | 2 × groß | Arm |
| Seeadler | XL | 225 | 4 | 6 | 2 | 2 | 2 × 100 | 3 | 4 × groß | Arm |
| Horst | XXL | 260 | 0 | 8 | 0 | 8 | 4 × 100 | 4 | 6 × groß | Arm |

**Kompass:** Er bekommt `2 × 30` statt `2 × 100`, damit er in eine Bucht passt (`design.md` §4.11, geplant; das Spiel rechnet noch mit `2 × 100`).

## Generalisten

### Kompass (`ship.m2.standard`)

```text
              ┌──────────┐
      <───────┤   [T]    ├══
              └──────────┘
```

- **Rolle:** Allzweckschiff für den Einstieg.
- **Funktionen:** Kurierfahrten, leichte Fracht, Selbstschutz.
- **Turm (1 × S):** `(0, 6)`

### Meridian (`ship.concept.14.allrounder`)

```text
                       [T]
      <[F]──┬────┬─────────────┬────┐
            │    │ (U) (U) (U) │    ╞═══
            └────┴─────────────┴────┘
                       [T]
```

- **Rolle:** Umrüstbarer Allrounder.
- **Funktionen:** Ausrüstungspakete angedockt tauschen: Fracht, Energie, Vermessung.
- **Türme (2 × S):** `(±12, 0)`

### Passat (`ship.concept.19.kuestenspeer`)

```text
      <[F]──────┬──────────────┐
           [T]  │     (U)      ╞═══
      <[F]──────┴────────[T]───┘
```

- **Rolle:** Patrouillenschiff.
- **Funktionen:** Patrouille, Abfangen, Geleit.
- **Türme (2 × S):** `(−6, −8)`, `(6, 16)`

### Horizont (`ship.concept.15.dauerwache`)

```text
               [T]                [T]
      <[F]──┬───────────────────────────┐
            │     [T]    (U) (U) (U)    ╞═══
      <[F]──┴───────────────────────────┘
               [T]                [T]
```

- **Rolle:** Fregatte für lange Einsätze.
- **Funktionen:** Eskorte, Konvoischutz, Dauerpatrouille.
- **Türme (5 × S):** `(±14, −50)`, `(0, −68)`, `(±25,5, 40)` (hinten auf Auslegern neben den Buchttoren)

## Händler

### Depesche (`ship.concept.09.kurier`)

```text
            ╱──────────┐
      <────╡  [T]  (U) ╞═══
            ╲──────────┘
```

- **Rolle:** Schneller Kurier.
- **Funktionen:** Eilfracht, Datenübermittlung, ein Passagier.
- **Turm (1 × S):** `(0, −2)`

### Kogge (`ship.concept.08.kontor`)

```text
                  ▦▦▦▦     ▦▦▦▦
      <──[T]──╦═════(U)══════(U)═════╦──[T]──╞═══
                  ▦▦▦▦     ▦▦▦▦
```

- **Rolle:** Mittlerer Händler.
- **Funktionen:** Warenhandel zwischen Stationen, Passagierkontrakte.
- **Türme (2 × S):** `(0, −36)`, `(0, 36)`

### Galeone (`ship.concept.07.karawane`)

```text
        [T]                                     [T]
      ┌─────┐ ▦▦▦  ▦▦▦  ▦▦▦  ▦▦▦  ▦▦▦ ┌──────┐
   <──┤     ╞═(U)══(U)══(U)══(U)══(U)══(U)═╡      ╞═══
      └─────┘ ▦▦▦  ▦▦▦  ▦▦▦  ▦▦▦  ▦▦▦ └──────┘
        [T]                                     [T]
```

- **Rolle:** Großfrachter.
- **Funktionen:** Massengut über lange Strecken.
- **Türme (4 × S):** `(±9, −68)`, `(±9, 69)`

## Bergbau

### Maulwurf (`ship.concept.31.kleinschuerfer`, neu)

```text
      [F]════╗  ┌─────────┐
        (U)  ╟──┤   [T]   ╞══
             ╝  └─────────┘
```

- **Rolle:** Einstiegs-Schürfer.
- **Funktionen:** Mining-Laser am Arm, Erz einsammeln.
- **Turm (1 × S):** `(0, 4)`

## Kampf

### Sperber (`ship.concept.05.pfeil`)

```text
           [F]─────╲
      <─────────────╞══
           [F]─────╱
```

- **Rolle:** Jäger.
- **Funktionen:** Abfangen, Angriff, Stationsverteidigung.
- **Waffen:** 2 feste, keine Türme.

### Hornisse (`ship.concept.21.glaskanne`)

```text
      [F]══════╗        [M]
      [F]══════╩════┬────────┐
                    │  [T]   ╞══
      [F]══════╦════┴────────┘
      [F]══════╝        [M]
```

- **Rolle:** Glaskanone: viel Schaden, wenig Schutz.
- **Funktionen:** Angriff auf große Ziele.
- **Turm (1 × S):** `(0, 10)`

### Seeadler (`ship.concept.28.sturmgeleit`)

```text
                  [T]          [T]          [T]
   <[F][F]──┬───────────────────────────────────┐
            │      [M]     (U)   (U)     [M]    ╞════
   <[F][F]──┴───────────────────────────────────┘
                  [T]          [T]          [T]
```

- **Rolle:** Zerstörer.
- **Funktionen:** Flächenverteidigung, schweres Geleit.
- **Türme (6 × M):** `(±22, −60)`, `(±22, 0)`, `(±22, 60)`

### Horst (`ship.concept.25.kronentraeger`)

```text
         [T]        [T]        [T]        [T]
       ┌──────────────────────────────────────┬────┐
    <──┤  ═════════════ Flugdeck ═════════    │▓▓▓▓├═══  Insel
       │  (U) (U) (U) (U)    (U) (U) (U) (U)  │    │
       └──────────────────────────────────────┴────┘
         [T]        [T]        [T]        [T]
```

- **Rolle:** Träger.
- **Funktionen:** Jäger starten und bergen, reparieren, versorgen.
- **Türme (8 × S, Punktabwehr):** `(±40, −90)`, `(±40, −35)`, `(±40, 25)`, `(±40, 85)`

## Industrie

### Zisterne (`ship.concept.24.tanker`)

```text
         [T]                              [T]
       ┌─────┐  ◯◯◯    ◯◯◯    ◯◯◯    ┌──────┐
    <──┤     ╞══(U)════(U)════(U)════(U)══╡      ╞═══
       └─────┘  ◯◯◯    ◯◯◯    ◯◯◯    └──────┘
         [T]                              [T]
```

- **Rolle:** Tanker.
- **Funktionen:** Treibstoff und Kühlmittel liefern, andere Schiffe betanken.
- **Türme (4 × S):** `(±14, −64)`, `(±14, 64)`

## Passagiere und Dienste (sechs zusätzliche Schiffe)

**Passagierregeln (Vorschlag):** Ein- und Aussteigen nur angedockt. Jedes Schiff hat mindestens so viele Kapselplätze wie Besatzung und Passagiere zusammen (mittlere Kapsel `8`, große `16`). Gold `#D4A93A` ist der Akzent der Passagierschiffe.

| Schiff | `asset_id` | Klasse | Länge | Besatzung + Passagiere | F | T | M | U | Container | Strahlen | Rettung | Dock |
|---|---|---|---:|---|---:|---:|---:|---:|---|---:|---|---|
| Schwalbe | `ship.concept.32.zubringer` | S | 30 | 1 + 6 | 0 | 1 | 0 | 0 | – | 1 | 1 × mittel | Bucht |
| Kranich | `ship.concept.33.faehre` | M | 90 | 4 + 60 | 0 | 2 | 0 | 1 | 1 × 30 | 1 | 4 × groß | Arm |
| Albatros | `ship.concept.34.liner` | L | 190 | 16 + 144 | 0 | 4 | 0 | 2 | 2 × 100 | 2 | 10 × groß | Arm |
| Storch | `ship.concept.35.rettung` | S | 32 | 2 + 4 | 0 | 1 | 0 | 1 | – | 2 | 1 × mittel | Bucht |
| Biber | `ship.concept.36.schlepper` | M | 60 | 3 + 2 | 0 | 2 | 0 | 2 | – | 4 | 1 × mittel | Arm |
| Habicht | `ship.concept.37.patrouille` | S | 30 | 2 + 2 | 2 | 1 | 0 | 0 | – | 1 | 1 × mittel | Bucht |

### Schwalbe

```text
            ╱─────────────╲
      <────┤ ▫▫▫  [T]  ▫▫▫ ├══
            ╲─────────────╱
```

- **Rolle:** Zubringer.
- **Funktionen:** Kleine Gruppen und VIPs zwischen nahen Stationen.
- **Turm (1 × S):** `(0, 4)`

### Kranich

```text
                  [T]
          ┌──────────────────┐
    <─────┤ ▫▫▫▫▫▫▫▫▫▫▫▫▫▫▫▫ ╞═══
          │ ▫▫▫▫▫▫ (U) ▫▫▫▫▫ │
          └──────────────────┘
                  [T]
```

- **Rolle:** Linienfähre.
- **Funktionen:** Passagierkontrakte im Linienverkehr, Arbeiter zu Habitat und Farm.
- **Türme (2 × S):** `(±9, 0)`

### Albatros

```text
              [T]                        [T]
         ┌───────────╮  ╭─────────────────────┐
   <─────┤ ▫▫▫▫▫▫▫▫▫ │▦▦│ ▫▫▫▫▫▫▫▫▫▫▫▫▫▫▫▫▫ ╞════
         │ ▫▫▫ (U) ▫ │▦▦│ ▫▫▫▫▫▫▫ (U) ▫▫▫▫▫ │
         └───────────╯  ╰─────────────────────┘
              [T]                        [T]
```

- **Rolle:** Fernliner.
- **Funktionen:** Viele Passagiere über Jumpgates, hoher Ertrag, lohnendes Ziel für Piraten.
- **Türme (4 × S):** `(±14, −55)`, `(±14, 55)`

### Storch

```text
            ┌────────────┐
      <─────┤ [+] [T] (U)╞══
            └──◎──────◎──┘      ◎ Traktorstrahl
```

- **Rolle:** Rettungsschiff, Weiß mit rotem Streifen.
- **Funktionen:** Rettungskapseln holen und zum Habitat oder zur Bergungsstation bringen, Verwundete versorgen.
- **Turm (1 × S):** `(0, 2)`

### Biber

```text
           ◎   [T]           ◎
      ╔════╧═══════════╗─────╧─┐
    <═╣  (U)      (U)  ╟───────╞═══
      ╚════╤═══════════╝─────╤─┘
           ◎   [T]           ◎
```

- **Rolle:** Bergungsschlepper, Akzent Grün wie die Bergungsstation.
- **Funktionen:** Wracks, Container und steuerlose Schiffe abschleppen.
- **Türme (2 × S):** `(±8, −10)`

### Habicht

```text
           [F]───╲
      <───────[T]─╞═══
           [F]───╱
```

- **Rolle:** Patrouillenboot, Akzent Dunkelblau wie die Wache.
- **Funktionen:** Kontrollen, Verfolgung, Geleit für Liner.
- **Turm (1 × S):** `(0, 3)`
