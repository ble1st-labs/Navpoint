# Schiffsmodelle: die v3-Schiffe

- **Status:** Als v3-Graybox gebaut (`scripts/blender/v3/ships/`, Modelle unter `assets/runtime/fleet_v3/`) und im Modellviewer zu sehen. Waffen, Rollen und Funktionen sind Designvorschlag, **sofern sie nicht ausdrücklich als implementiert bezeichnet sind**. Zu den implementierten Ausnahmen gehören Simulationsklassen, der Polier als Erbauer und Weltinstallation sowie die Gas-Scoops; Code, Tests und `STATUS.md` sind dafür maßgeblich. Lotse, Dachs, Holk und Amboss wurden früher gebaut; hier stehen nur ihre Drohnen, U-Plätze, Werfer und das Fahrwerk des Lotsen.
- **Grundlage:** Schiffsliste `design.md` §3.1, Längen aus [Schiffskonzepte](ship-concepts.md), Bewaffnung aus [universelle Loadouts](universal-loadouts.md), Docks und Türme wie im [Stationsdesign](station-design.md).

## Regeln

- **Zeichen:** Draufsicht, Bug links (`<`). `[T]` Turm, `[F]` feste Waffe, `[M]` Raketenwerfer, `(U)` Utility (die ASCII-Skizzen zeigen weder alle U-Plätze noch die Täuschkörperwerfer; maßgeblich sind die Tabellen), `▦` Container, `◯` Tank.
- **Türme** sitzen bündig auf den `+Y`-Decks, die Unterseite bleibt frei für die Landung. Koordinaten `(x, z)` ab Schiffsmitte, `−Z` ist der Bug.
- **Jedes Schiff mit Fahrwerk** passt in jede Bucht: höchstens `32` breit, `66` lang und mit Fahrwerk `14` hoch (Klasse S zusätzlich `30 × 11 × 38`).
- **Mulden:** Container, Rettungskapseln und Drohnen sitzen in echten Aussparungen des Rumpfs. Die Modelle enthalten nur die Mulden; Container, Kapseln, Klappen, Fahrwerk und Tore zeichnet das Spiel.
- **Platz für Innereien:** Neben Buchten und Mulden bleibt Rumpfvolumen für Reaktor, Tanks und Decks.
- **Ab Klasse M** wird außen am Dockarm angedockt.
- **Luftschleusen** (`LAYOUT["airlocks"]`, Teil `common.airlock`): je Flanke eine bei Lotse, Kompass und Klasse M, zwei bei L, drei bei XL und XXL. Die übrigen S-Schiffe haben keine; sie koppeln mit dem Cockpit voran (`design.md` §4.17). Die Luke im Bug des Storch gehört nicht zur Kopplung.
- **Triebwerke** der großen Schiffe stehen in einer Reihe am Heck: sechs bei L, acht beim Seeadler.
- **Projektoren:** Jedes Schiff hat mindestens einen Traktorstrahl. Die Modelle der 19 neuen Schiffe tragen bündige Fassungen in alle sechs Richtungen (oben, unten, beide Seiten, Bug, Heck), sichtbar in LOD0 und LOD1; sie öffnen sich noch nicht. Die Positionen des Kompass stammen aus `assets/container_rigs.json`. Die Container stoßen sich beim Abwerfen mit ihren eigenen Düsen ab; Strahlen greifen nur beim Zurückholen.
- **Cockpit als Rettungskapsel:** Bei Kompass, Depesche, Sperber, Hornisse, Maulwurf, Schwalbe, Storch und Habicht ist die Kanzel die Kapsel, wie beim Lotsen: Kanzel samt Rahmen auf einer Druckwanne, die angedockt im Rumpf steckt. Der Rumpf bleibt ganz, der Bug fliegt nicht mit; wo die Kanzel saß, liegt eine dunkle Sitzfläche. `LAYOUT["cockpit"]` nennt Ursprung und Düsen; der Bau erzeugt `utility.escape_capsule.<modul>` (`--ship <modul>` baut das Schiff, `--ship capsule_<modul>` die Kapsel).

## Buchten, Drohnen und Fahrwerk

Alles hier ist Darstellung. Die Daten stehen als `LAYOUT` in den Schiffsmodulen (für die vier früheren Schiffe in `ships/retrofit.py`). `python3 scripts/blender/v3/export_ship_layouts.py` erzeugt daraus `crates/game/src/ship_layout_data.rs`; diese Datei nicht von Hand ändern.

### Buchten der Träger

Jede Bucht misst innen `36 × 16 × 70 u` und fasst jedes Schiff mit Fahrwerk, auf Schiffen wie an Stationen. Die Tore liegen nah an der Hülle und sind zu, ein gedocktes Schiff wird entladen. Der Hangar-Knopf öffnet alle Buchten eines Schiffs gemeinsam, dann kommt je ein Lotse auf seinem Fahrwerk heraus.

| Träger | Buchten | Art | Tor | Ablauf |
|---|---:|---|---|---|
| Amboss | 1 | Deck | 4 Panzerblätter | senkrecht nach oben |
| Horizont | 2 | Deck | wie oben | wie oben |
| Albatros | 2 | Deck | wie oben | wie oben |
| Galeone | 1 | Deck, in den Rumpf eingelassen | wie oben | wie oben |
| Zisterne | 1 | Deck | wie oben | wie oben |
| Seeadler | 4 | Flanke | 2 Hälften, nach unten und oben | waagerecht zur Seite, Bug voran |
| Horst | 8 | Flanke, in einer Ebene (4 je Seite) | wie oben | wie oben |

### Drohnen

Jede Drohnenklappe ist ein Hartpunkt über einem sichtbaren Schacht (seitlich `6,5 u`, im Deck `4,5 u` tief). Die Tür besteht aus zwei Flügeln, die von der Mitte auseinanderfahren; die Drohne fährt aus dem Schacht heraus und schwebt davor. Sie steht schon im geschlossenen Schacht, bevor die Klappe aufgeht. Zurück fährt sie hinein, die Klappe schließt, und erst dann verschwindet sie (dabei wird sie entladen). Der Ablauf lässt sich jederzeit umkehren. Modelle: Wächter, Greifer, Bergbau, Reparatur (`assets/runtime/drones/`, je `4 × 2 × 5 u`).

| Schiff | Wächter | Greifer | Bergbau | Reparatur |
|---|---:|---:|---:|---:|
| Dachs | 1 | – | 2 | – |
| Holk | 2 | 2 | – | – |
| Amboss | – | 2 | – | 6 |
| Polier | – | – | – | 16, dazu 2 große |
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

**Baudrohnen** sind die Reparaturdrohnen (`drone.v3.mend`), dieselben wie in der Bauanimation. Für schwere Teile an Werft und Polier gibt es zusätzlich die große Baudrohne (`drone.v3.mend_heavy`, `10 × 4,8 × 11,9`, [Stationsdesign](station-design.md) §11.6). Der Amboss hat dafür eine eigene Bucht an den vorderen Flanken (je zwei Klappen, `(±29, −6, −33)` und `(±29, −6, −22)`, mit Rahmen in Akzentfarbe), zusätzlich zu seinen Greifer- und Reparaturklappen. Er baut damit Plattformen und Satelliten; Schiffe kann er in seiner Deckbucht bauen (dort ohne Animation). Die Regeln stehen im [Stationsdesign](station-design.md) §11.7. Die vier Klappen stehen in `ships/retrofit.py`. Der Polier hat zusätzlich zwei große Klappen (Öffnung `12 × 6`, Schacht `14`) im Schott am Ende des Bauschlitzes bei `(±6,9, −2, −32)`.

### Landefahrwerk

Ausfahrbar an allen Schiffen der Klasse S (Lotse, Kompass, Depesche, Maulwurf, Sperber, Schwalbe, Storch, Habicht) und an Passat, Hornisse und Biber. Alle passen in die Buchten. Eingefahren ist das Fahrwerk nicht zu sehen. Im Sektor fährt der Lotse es von der Anfrage einer Bucht bis nach dem Ablegen selbst aus.

### Modellviewer

| Knopf | Taste | Schiffe |
|---|---|---|
| Drohnen abdocken / andocken | `X` | mit Drohnenklappen |
| Fahrwerk ausfahren / einfahren | `G` | mit Fahrwerk |
| Scout starten / andocken | – | Träger und Amboss |
| Container abdocken / andocken | – | mit Containerplätzen |
| Cockpit / Kapsel(n) auswerfen | – | alle Schiffe |
| Bauen / Bau abbrechen | `B` | alle Schiffe und Stationen |
| Täuschkörper werfen | `T` | alle Schiffe |

**Bauanimation:** Der Viewer baut das gezeigte Modell mit demselben Bauplan und denselben Drohnen wie der Sektor auf ([Stationsdesign](station-design.md) §11.8): Kiel, Spanten, innere Teile, Außenhaut vom Heck zum Bug (Stationen von der Mitte aus), Aufbauten, Triebwerke und Details. Die Modelle brauchen dafür nichts Eigenes. Fünf kleine Drohnen, bei großen Modellen drei kleine und zwei große, kommen von hinter dem Heck; das dauert `12` bis `20 s`.

## Übersicht

Die ASCII-Draufsichten weiter unten zeigen den ersten Entwurf. Längen, Container und Kapseln dieser Tabelle entsprechen den Modellen.

| Schiff | Klasse | Länge | F | T | M | U | Werfer | Container | Strahlen | Rettung | Dock |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: | --- | --- |
| Kompass | S | 32 | 0 | 1 | 0 | 1 | 2 | 2 × 30 | 1 | Cockpit | Bucht |
| Depesche | S | 28 | 0 | 1 | 0 | 1 | 2 | 1 × 30 | 1 | Cockpit | Bucht |
| Maulwurf | S | 31 | 1 | 1 | 0 | 1 | 2 | 1 × 30 | 1 | Cockpit | Bucht |
| Sperber | S | 27 | 2 | 0 | 0 | 1 | 2 | 1 × 30 | 1 | Cockpit | Bucht |
| Passat | M | 64 | 2 | 2 | 0 | 1 | 2 | 2 × 30 | 1 | 2 × mittel | Arm |
| Hornisse | M | 54 | 4 | 1 | 2 | 1 | 2 | 1 × 30 | 1 | Cockpit (8) | Arm |
| Meridian | M | 98 | 1 | 2 | 0 | 3 | 2 | 2 × 100 | 2 | 2 × mittel | Arm |
| Kogge | M | 97 | 0 | 2 | 0 | 2 | 2 | 4 × 100 | 2 | 2 × mittel | Arm |
| Horizont | L | 213 | 2 | 5 | 0 | 3 | 4 | 2 × 100 | 3 | 4 × groß | Arm |
| Galeone | L | 171 | 0 | 4 | 0 | 6 | 4 | 10 × 100 | 4 | 4 × groß | Arm |
| Zisterne | L | 204 | 0 | 4 | 0 | 4 | 4 | 4 × 30 | 2 | 4 × groß | Arm |
| Seeadler | XL | 241 | 4 | 6 | 2 | 2 | 4 | 2 × 100 | 3 | 6 × groß | Arm |
| Horst | XXL | 385 | 0 | 8 | 0 | 8 | 4 | 4 × 100 | 4 | 8 × groß | Arm |
| Pelikan | M | 111 | 0 | 2 | 0 | 1 | 2 | 2 × 30 | 1 | 2 × mittel | Arm |
| Libelle | S | 31 | 0 | 1 | 0 | 1 | 2 | 1 × 30 | 1 | Cockpit | Bucht |
| Polier | XL | 260 | 0 | 2 | 0 | 6 | 4 | 8 × 100 | 4 | 6 × groß | Arm |

Gemessene Außenmaße der schlanker gebauten Schiffe (Breite × Höhe mit Masten und Anbauten): Galeone `60 × 38`, Horizont `67 × 42`, Seeadler `81 × 43`, Albatros `77 × 40`, Holk `52 × 31`, Amboss `60 × 34`. Die Höhe geben die eingelassene Bucht und die Container darunter vor; beim Amboss verlangt die Bucht mindestens `54` Breite.

## U-Plätze und Täuschkörperwerfer

- **Jedes Schiff hat mindestens einen U-Platz.** Die Fassung ist ein **quadratischer warngelber Rahmen** mit dunklem Bett und zwei Kontaktschienen, deutlich anders als die runden Turmringe und die achteckigen Projektorfassungen. Beim Dachs sind es die drei quadratischen Werkzeugsockel. Die Zahl der Fassungen am Modell entspricht der Zahl der U-Plätze.
- **Jedes Schiff hat fest eingebaute Täuschkörperwerfer**, zusätzlich zu den U-Plätzen: grauer Kasten mit drei Rohrmündungen und orangerotem Hitzestreifen; 2 an Klasse S und M, 4 ab Klasse L und am Amboss. Täuschkörper sind heiße, glühende Kugeln und **Munition, die fabriziert werden muss** ([universelle Loadouts, Abschnitt 4a](universal-loadouts.md#4a-täuschkörper-munition)).
- **Jedes Schiff hat einen eingebauten Scanner**; dafür gibt es am Modell nichts Eigenes. U-Belegung und Werte: [Abschnitt 4b](universal-loadouts.md#4b-u-plätze-und-scanner-in-der-simulation).
- Die Werfer sind nur in LOD0 modelliert, die U-Fassung wird ab LOD1 zu einer flachen gelben Fläche.

| Früher gebautes Schiff | Klasse | U | Werfer |
|---|---|---:|---:|
| Lotse | S | 1 | 2 |
| Dachs | M | 3 | 2 |
| Holk | L | 2 | 4 |
| Amboss | L | 4 | 4 |

Die Simulation führt die U-Plätze aller Schiffe (`SHIP_FITS`). Der Modellkatalog zeigt für Lotse, Kompass und Holk weiterhin keine U-Hardpoints, weil ihre Hardpoint-Definitionen unverändert sind.

## Bauschiff Polier

`ship.concept.39.polier`, Modul `ships/polier.py`, Klasse XL, `260 u`, Akzent Baugelb `#D9A521`. Er baut Stationen, Plattformen und Satelliten. Er hat eine Simulationsklasse und Zeilen in den Layouttabellen; der Modellviewer zeigt ihn als **Modell 29** ohne zusätzlichen Katalogeintrag. Als Erbauer (`DockKind::Polier`) folgt er dem [Stationsdesign](station-design.md) §11.7. Ein fester Welt-Polier steht im **BLUE**-Sektor bei `(250, 0, -150)`. Im Viewer baut er auf Knopf oder **B** eine `DockKind::Guard`-Wachstation. Die Bauanimation dauert nach erfolgreichem Laden 20 Sekunden, zuzüglich Lade-/Settling-Phase mit eigenem 30-Sekunden-Timeout, und erzeugt weder Materialverbrauch noch Persistenz.

```text
          ╔═╗              ╔═╗
   <──────╫─╫──────────────╫─╫──┐▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦──┐
          ║ ║   Bauschlitz ║ ║  │ ═══ Träger  ▫ Brücke ╞═══
   <──────╫─╫──────────────╫─╫──┘▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦──┘
          ╚═╝ Portalkräne  ╚═╝
```

- **Form:** Gegabelter spitzer Bug aus zwei Auslegern um den offenen Bauschlitz (`26 u` breit, rund `98 u` tief), darüber zwei nach achtern geneigte Portalkräne mit Laufkatze und zwei Greifarmen. Dahinter ein langer flacher Rumpf mit Trägerstapeln an Deck, Ladeluken, kleiner Brücke achtern, zwei Heckflossen und sechs Triebwerken in einer Reihe.
- **Werte (Vorgabe):** Hülle `3000`, Schild `3000` (Regen `80`), Tempo `130`, Drehen `0,5`, Rumpfladeraum `1600`, Reaktoren `3 × 7` ([Fixwerte](ship-stats.md)).
- **Container:** 8 × 100 in den Flanken, `(±25,2, −5,2, z)` mit `z = −4, 22,5, 49, 75,5`.
- **Drohnenplätze:** Insgesamt **18**: 16 kleine `Mend`-Drohnen in vier Buchten zu je vier Klappen, innen an den Auslegern `(±13, −2, z)` mit `z = −88, −77,5, −67, −56,5` und außen über den Containern `(±29, 4,6, z)` mit `z = 30, 40,5, 51, 61,5`; dazu **2 große `Carry`-Baudrohnen** bei `(±6,9, −2, −32)`. Das Baudock verwendet für einen Stationsbau **5 davon: 3 kleine + 2 große**.
- **Punktverteidigung (2 Sockel):** `(0, 9, −11)` und `(0, 9, 106)`.
- **Luftschleusen (3 je Flanke):** `(±29, −2, z)` mit `z = −26, 94, 107`.
- **Traktorprojektoren:** 20, davon 5 in den Bauschlitz.
- **Rettung:** 6 große Kapseln an Deck, `(±22, 7,65, z)` mit `z = 72, 85, 98`.
- **U-Plätze:** 6, `(±22, 9, z)` mit `z = −6, 8, 22`. **Täuschkörperwerfer:** 4, `(±29, −1, −66)` und `(±29, −1, 100,5)`.
- **Kein Fahrwerk, keine Schiffsbucht.**
- **Maße des Modells:** Breite `61,6`, Höhe `36,5` (mit Kränen), Länge `260`; LOD0/1/2 `11118 / 5758 / 2024` Dreiecke (Budget XL).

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
- **Türme (5 × S):** `(±19, −72)`, `(0, −72)`, `(±29,8, 57)` (hinten auf Wülsten neben den Buchttoren)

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

## Gas

Gaswolken und das Sammeln sind in der Simulation implementiert: **Pelikan** und **Libelle** haben feste Scoops und liefern Gas an Terminals. Die übrige Darstellung, Bedienung und Geräteabnahme ist separat zu prüfen; ein freier U-Platz allein aktiviert keinen Scoop.

### Pelikan (`ship.concept.12.gassammler`)

Variante des Dachs: Die Arme öffnen sich nach vorn zu einem breiten Fangmaul mit flachem Trichter, hinten liegen vier Drucktanks statt der Erzsilos, Akzent Türkis.

### Libelle (`ship.concept.38.kleingassammler`)

Variante des Maulwurfs: ovaler Ansaugtrichter statt Laserkopf, zwei glatte, bündige Drucktanks an den Flanken, Akzent Türkis. Die Kanzel ist die Rettungskapsel.

## Bergbau

### Maulwurf (`ship.concept.31.kleinschuerfer`, neu)

Spiegelsymmetrisch: je ein Erzsilo an beiden Flanken, Cockpit und Laserkopf mittig, Drohnenschacht im Deck.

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

Schlanker Rumpf ohne Ausleger; vier Geschützläufe und die Raketenbehälter liegen direkt am Rumpf.

- **Rolle:** Glaskanone: viel Schaden, wenig Schutz.
- **Funktionen:** Angriff auf große Ziele.
- **Turm (1 × S):** `(0, −1,5)`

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
          [T]           [T]           [T]           [T]
      ╱─┬──────────────────────────────────────────────┬─╲
   <──   ═════════════════ Flugdeck ═══════════  Insel    ═══
      ╲─┴──────────────────────────────────────────────┴─╱
          [T]           [T]           [T]           [T]
```

- **Rolle:** Träger.
- **Funktionen:** Jäger starten und bergen, reparieren, versorgen.
- **Form:** Lang und flach (385 × 80 × 32 u ohne Aufbauten), gegabelter spitzer Bug um den Startschlitz, je vier Flankenbuchten in einer Ebene. Die Flanken bleiben über die ganze Höhe eben, damit die Torhälften fahren können; zwei gegenüberliegende Buchten (je 36 u tief) legen die Breite fest.
- **Türme (8 × S, Punktabwehr):** `(±32, −108)`, `(±32, −36)`, `(±32, 36)`, `(±32, 108)`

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

| Schiff | `asset_id` | Klasse | Länge | Besatzung + Passagiere | F | T | M | U | Werfer | Container | Strahlen | Rettung | Dock |
| --- | --- | --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | --- | ---: | --- | --- |
| Schwalbe | `ship.concept.32.zubringer` | S | 30 | 1 + 6 | 0 | 1 | 0 | 1 | 2 | – | 1 | Cockpit | Bucht |
| Kranich | `ship.concept.33.faehre` | M | 90 | 4 + 60 | 0 | 2 | 0 | 1 | 2 | 1 × 30 | 1 | 4 × groß | Arm |
| Albatros | `ship.concept.34.liner` | L | 190 | 16 + 144 | 0 | 4 | 0 | 2 | 4 | 2 × 100 | 2 | 10 × groß | Arm |
| Storch | `ship.concept.35.rettung` | S | 32 | 2 + 4 | 0 | 1 | 0 | 1 | 2 | – | 2 | Cockpit | Bucht |
| Biber | `ship.concept.36.schlepper` | M | 60 | 3 + 2 | 0 | 2 | 0 | 2 | 2 | – | 4 | 1 × mittel, bündig unter Luke | Arm |
| Habicht | `ship.concept.37.patrouille` | S | 30 | 2 + 2 | 2 | 1 | 0 | 1 | 2 | – | 1 | Cockpit | Bucht |

### Schwalbe

```text
            ╱─────────────╲
      <────┤ ▫▫▫  [T]  ▫▫▫ ├══
            ╲─────────────╱
```

- **Rolle:** Zubringer.
- **Funktionen:** Kleine Gruppen und VIPs zwischen nahen Stationen.
- **Turm (1 × S):** `(0, 3,6)`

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
