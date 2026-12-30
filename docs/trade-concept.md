# Handels- und Produktionskonzept für Navpoint

- **Status:** Designvorlage, nicht implementiert, nicht gebaut und nicht gerätetestet.
- **Umfang:** Güterkatalog, Rezepte, Stationen, Preise, Handel, Containerlieferung und Umsetzungsschritte.
- **Verbindliche Werkzeugentscheidung:** Mining-Laser zuerst, Bohrer später als kontaktbasiertes Spezialmodul und Gas über ein eigenes Scoop-System (Abschnitt 3.3).
- **Ergänzende Dokumente:** [Stationskatalog mit 22 Rollen](station-catalog.md), [Stationsdesign](station-design.md), [Jumpgates](jumpgates.md), [Schiffskonzepte](ship-concepts.md), [universelle Loadouts](universal-loadouts.md), [Schiffsmodelle](ship-models.md).
- **Zahlen:** Mengen, Preise, Zeiten und Nachfrage sind Balance-Hypothesen. Rechnerisch geprüft sind Quelle und Senke je Gut, Herstellbarkeit aus Rohstoffen, Margen und Arbitragefreiheit; im Spiel erprobt ist nichts.

Der Entwurf beschreibt einen möglichen Wirtschaftsraum. Er ist keine Beschreibung des aktuellen Spiels und übernimmt keine Interstellar-Pilot-Mechaniken.

## 1. Ziel und Grundprinzipien

Der Spieler kann schürfen, Gas sammeln, handeln und tanken, produzierende Stationen beliefern, Verträge erfüllen und Passagiere befördern.

1. **Jedes Gut hat Quelle und Verbrauch.** Lagerung ist keine Senke.
2. **Nichts entsteht aus dem Nichts.** Produktion verbraucht Inputs, Zeit, Energie und Linienkapazität.
3. **Keine Abkürzung:** Vom Rohstoff zum Endprodukt führt mindestens ein Zwischenschritt.
4. **Stapelbare Güter und Instanzen bleiben getrennt.** Module und Schiffe sind einzelne Instanzen mit Zustand.
5. **Eine Station kauft, was sie verbraucht, und verkauft, was sie herstellt.** Beides mit demselben Gut tun nur Marktstationen (6.2).
6. **Die Produktion ist verteilt.** Keine Station stellt mehr als ein Fünftel der Güter her.
7. **Physische Bündel ändern keine Buchhaltung.** Rollen an einem Standort führen getrennte Rezepte und Bestände.
8. **Simulation vor Darstellung.** Regeln zuerst mit Headless-Tests in `crates/simulation`.

### 1.1 Änderungen gegenüber früheren Entscheidungen

| Nr. | Bisher | Neu (Vorschlag, Zustimmung offen) |
|---|---|---|
| **Ä1** | Waffen, Munition, Reparatursätze im Industriewerk (5 + 11) | eigene Station **Arsenal** (Rolle 11) |
| **Ä2** | `electronics` im Modulwerk aus `1 silicon + 1 alloy` | **Elektronikwerk**, über `wafer`: `2 wafer + 1 alloy + 1 polymer` |
| **Ä3** | alle Module im Industriewerk | verteilt auf Industriewerk, Elektronikwerk und Werft. Der Ausstatter verkauft und montiert S/M, die Werft montiert L (unverändert) |
| **Ä4** | Farm: `1 water -> 2 food` | `water + nutrients -> crops -> food`; die Farm liefert auch `fiber` und `herbs` |
| **Ä5** | Raffinerie und Gasraffinerie als ein Standort (3 + 4) | bleibt; dazu das **Chemiewerk** als zweite Station der Rolle 4 (`polymer` schon jetzt statt später) |
| **Ä6** | 22 Rollen, Nummer 9 frei | neue Rolle **23 Manufaktur** (Luxusgüter); 9 bleibt frei, es sind weiter 22 Rollen |
| **Ä7** | `ask = base*(0,85+0,50 s)`, `bid = base*(0,65+0,45 s)` | ein Mittelpreis mit symmetrischer Spanne, Abrechnung Einheit für Einheit (6.1) |

## 2. Vorhandene Grundlage

Im Code gibt es die Güter `ore` (2 Volumen / 4 Masse), `food` (1 / 1) und `alloy` (1,5 / 3), das Rezept `2 ore + 2 s + 16 E/s -> 1 alloy` mit Reservierung und Pending-Output, atomare Frachttransfers beim Andocken und NPC-Schürfer, die `ore` mit Mining-Strahlen abbauen und abliefern. Es gibt **keine** Credits, Preise, Käufe oder weiteren Güter. Container lassen sich an den Frachtterminals abgeben, lagern, abholen, füllen und leeren; die Projektoren der Stationen ziehen sie ein ([Stationsdesign](station-design.md) §12.4).

## 3. Güterkatalog

### 3.1 Wertstufen und Lagerarten

| Stufe | Anzahl | Inhalt |
|---|---:|---|
| Rohstoffe | 6 | gefördert oder aus Wracks |
| Raffinate | 7 | erste Verarbeitung |
| Zwischenprodukte | 11 | Agrar, Halbzeuge, Vorprodukte |
| Bauteile | 5 | Zutaten für Module und Schiffe |
| Endprodukte | 3 | Grundbedarf und Verbrauchsmaterial |
| Munition | 24 | Geschosse, Raketen, Minen, Täuschkörper |
| Luxusgüter | 6 | eigene Ketten, hohe Marge, kleine Märkte |
| Module und Waffen | 21 Familien | Instanzen in S und M (4.4) |

| Lager | Bedeutung | Darstellung außen |
|---|---|---|
| `bulk` | Schüttgut | offener Container, Farbe je Gut |
| `tank` | flüssig oder Gas | Tankcontainer |
| `cool` | gekühlt | weißer Container |
| `general` | Stückgut | Standardcontainer |
| `secure` | wertvoll oder empfindlich | gepanzerter Container |

Ein Außencontainer (30 oder 100 Volumen, `design.md` §4.11) trägt genau ein Gut. Rechtsklassen: `free` und `restricted` (nur mit Lizenz, 6.5).

### 3.2 Güter

Preis = Basispreis in Credits je Einheit. „Module“ meint die Modulrezepte aus 4.4.

**Rohstoffe**

| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `ore` | Erz | 2 / 4 | 10 | bulk | Förderschiffe → Legierung |
| `ice` | Eis | 2 / 3 | 8 | bulk | Förderschiffe → Wasser |
| `silicate` | Silikat | 2 / 4 | 9 | bulk | Förderschiffe → Silizium |
| `gas` | Rohgas | 2 / 1 | 8 | tank | Gassammler → Treibstoff, Kühlmittel, Polymer, Nährlösung |
| `crystal_raw` | Rohkristall | 1 / 2 | 30 | bulk | Förderschiffe → Optik, Schliffstein |
| `salvage` | Schrott | 2 / 4 | 7 | bulk | Wracks, Bergungsstation → Legierung |

**Raffinate**

| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `alloy` | Legierung | 1,5 / 3 | 38 | general | Raffinerie → Struktur, Zelle, Elektronik, Panzerplatte, Munition, Schmuck |
| `water` | Wasser | 1 / 2 | 30 | tank | Raffinerie → Farm, Chemie, Wafer, Kühlmittel, Manufaktur, Medikamente, Unterhalt, Habitat |
| `silicon` | Silizium | 1 / 2 | 38 | general | Raffinerie → Wafer, Optik |
| `fuel` | Treibstoff | 1 / 1,5 | 35 | tank | Raffinerie → Energiezelle, Treibladung |
| `coolant` | Kühlmittel | 1 / 1,5 | 66 | tank | Raffinerie → Module (Generator, Capacitor), Unterhalt |
| `polymer` | Polymer | 1 / 1 | 82 | general | Chemiewerk → Elektronik, Panzerplatte, Treibladung, Reparatursatz, Manufaktur, Medikamente |
| `nutrients` | Nährlösung | 1 / 1 | 33 | tank | Chemiewerk → Farm |

**Zwischenprodukte**

| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `crops` | Feldfrucht | 1 / 1 | 37 | cool | Farm → Nahrung, Maische, Delikatessen |
| `fiber` | Faser | 1 / 0,5 | 56 | general | Farm → Gewebe |
| `herbs` | Kräuter | 0,5 / 0,5 | 59 | cool | Farm → Bio-Extrakt, Delikatessen, Mode |
| `hull_plate` | Panzerplatte | 2 / 5 | 270 | general | Raffinerie → Rumpfsektion |
| `wafer` | Wafer | 0,5 / 0,5 | 63 | secure | Elektronikwerk → Elektronik |
| `optics` | Optik | 0,5 / 0,5 | 130 | secure | Elektronikwerk → Sensoreinheit, Holo-Kunst, Mining 1, Forschung |
| `propellant` | Treibladung | 1 / 1 | 99 | tank | Chemiewerk → Munition, Rakete |
| `bio_extract` | Bio-Extrakt | 0,5 / 0,5 | 345 | cool | Chemiewerk → Medikamente, Parfüm |
| `textile` | Gewebe | 1 / 1 | 210 | general | Manufaktur → Mode |
| `mash` | Maische | 1 / 1 | 120 | tank | Manufaktur → Edelbrand |
| `gemstone` | Schliffstein | 0,2 / 0,2 | 120 | secure | Manufaktur → Schmuck, Forschung |

**Bauteile**

| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `structure` | Strukturteil | 3 / 6 | 125 | general | Industriewerk → Module, Rumpfsektion, Rakete, Reparatursatz |
| `electronics` | Elektronik | 1 / 1 | 385 | secure | Elektronikwerk → Module, Sensoreinheit, Reparatursatz, Holo-Kunst, Forschung |
| `sensor_unit` | Sensoreinheit | 1 / 1 | 795 | secure | Elektronikwerk → Rakete, Module (Survey, Repair), Forschung |
| `power_cell` | Energiezelle | 1 / 2 | 120 | general | Industriewerk → Module, Unterhalt, Plattformen |
| `hull_section` | Rumpfsektion | 12 / 24 | 1250 | general | Werft → Schiffbau, Hangar-Modul |

**Endprodukte**

| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `food` | Nahrung | 1 / 1 | 54 | cool | Farm → Habitat, Unterhalt, Passagiere |
| `medicine` | Medikamente | 0,2 / 0,2 | 180 | cool | Habitat (Medizin) → Habitat, Wache |
| `repair_kit` | Reparatursatz | 1 / 2 | 455 | general | Arsenal → Stationsunterhalt, Schiffsreparatur |

**Munition**

Eine Einheit ist ein Paket mit der genannten Menge. Energiewaffen (Pulslaser, Schwerer Laser, Defense Pulse, Punktverteidigung Laser, Bergbaustrahl) brauchen keine Munition. Waffen und Varianten: [universelle Loadouts](universal-loadouts.md) §4.

| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `cannon_ammo` | Kanonenmunition (20 Schuss · Autokanone (Grundform, Sturm, Präzision)) | 0,1 / 0,2 | 22 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `ap_ammo` | Panzerbrecher (10 Schuss · Autokanone Panzerbrecher) | 0,1 / 0,3 | 47 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `rail_slug` | Railgeschoss (4 Schuss · Railkanone (Grundform, Schnelllader)) | 0,5 / 1 | 79 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `rail_heavy` | Wuchtgeschoss (4 Schuss · Railkanone Wuchtgeschoss) | 0,5 / 1,5 | 125 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `rail_penetrator` | Durchschlagsgeschoss (4 Schuss · Railkanone Durchschlag) | 0,5 / 1 | 175 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `swarm_pack` | Schwarmpaket (1 Salve · Schwarmraketen) | 1 / 2 | 275 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `swarm_hunter` | Jägerschwarm (1 Salve · Variante Jäger) | 1 / 2 | 430 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `swarm_area` | Flächenschwarm (1 Salve · Variante Fläche) | 1 / 2 | 315 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `swarm_dense` | Dichtschwarm (1 Salve · Variante Dichtschwarm) | 1,5 / 3 | 420 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `missile` | Lenkrakete (1 Stück · Lenkraketen) | 1 / 2 | 430 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `missile_chaser` | Verfolgerrakete (1 Stück · Variante Verfolger) | 1 / 2 | 470 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `missile_breaker` | Schildknacker (1 Stück · Variante Schildknacker) | 1 / 2 | 480 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `missile_hardened` | Störfeste Rakete (1 Stück · Variante Störfest) | 1 / 2 | 770 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `torpedo` | Torpedo (1 Stück · Torpedo) | 4 / 8 | 1120 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `torpedo_siege` | Belagerungstorpedo (1 Stück · Variante Belagerung) | 4 / 10 | 1300 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `torpedo_emp` | EMP-Torpedo (1 Stück · Variante EMP) | 4 / 8 | 1320 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `torpedo_light` | Leichttorpedo (1 Stück · Variante Leichttorpedo) | 2,5 / 5 | 745 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `mine_contact` | Kontaktmine (1 Stück · Minenwerfer) | 1 / 2 | 84 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `mine_proximity` | Näherungsmine (1 Stück · Variante Näherung) | 1 / 2 | 185 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `mine_lure` | Lockmine (1 Stück · Variante Lockmine) | 1 / 2 | 305 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `mine_sticky` | Haftmine (1 Stück · Variante Haftmine) | 1 / 2 | 155 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `pd_ammo` | Abwehrmunition (40 Schuss · Punktverteidigung (Gatling, Nahwächter)) | 0,1 / 0,2 | 22 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `flak_ammo` | Flakmunition (20 Schuss · Punktverteidigung Flak) | 0,2 / 0,4 | 47 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |
| `decoy` | Täuschkörper (10 Stück · Täuschkörperwerfer) | 0,2 / 0,4 | 82 | secure · `restricted` | Arsenal → Schiffe, Stationen, Plattformen |

**Luxusgüter**

| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `spirits` | Edelbrand | 1 / 1 | 680 | general | Manufaktur → Habitat, Hauptquartiere, Passagiere |
| `delicacies` | Delikatessen | 0,5 / 0,5 | 235 | cool | Manufaktur → Habitat, Hauptquartiere, Passagiere |
| `perfume` | Parfüm | 0,2 / 0,2 | 470 | general | Manufaktur → Habitat, Hauptquartiere |
| `fashion` | Mode | 1 / 0,5 | 990 | general | Manufaktur → Habitat, Hauptquartiere |
| `jewelry` | Schmuck | 0,2 / 0,3 | 390 | secure | Manufaktur → Habitat, Hauptquartiere |
| `holo_art` | Holo-Kunst | 1 / 1 | 1090 | secure | Manufaktur → Habitat, Hauptquartiere |

`survey_data` und Passagier- oder Frachtverträge sind Daten, keine Güter.

### 3.3 Mining-Werkzeuge und Extraktionsfolge

**Verbindliche Designentscheidung:** Der erste Extraktionsslice verwendet einen Mining-Laser. Ein Bohrer folgt erst später als kontaktbasiertes Spezialmodul für dichte metallische Asteroiden. Gas wird unabhängig davon durch ein eigenes Scoop-/Sammelsystem erschlossen.

| Werkzeug | Rolle | Anforderung |
|---|---|---|
| **Mining-Laser** | Standardwerkzeug: `ore`, `ice`, `silicate`, `crystal_raw` | endliche Asteroidenprofile, 3D-Zielprüfung, Energieverbrauch, deterministischer Ertrag, Depletion, explizite Cargo-Aufnahme |
| **Bohrer** | später, dichte metallische Asteroiden | Kontakt, Relativgeschwindigkeit, Anchoring, Verschleiß; eigener Prototyp |
| **Gas-Scoop** | `gas` aus Gaswolken | eigene Sammlung, Verdichtung und Gasfracht |

- Keine Zufallserträge ohne kontrollierbares RNG-Konzept; keine Gratis-Fracht.
- Asteroiden und Wolken sind endlich; Neubelegung ist ein eigenes deterministisches Ereignis.
- `Mining 1` (Utility) und `Mining Beam 1-F/T` (Waffe) bleiben getrennte Varianten; die primäre ist noch zu wählen.
- `crystal_raw` liegt in wenigen Kristalladern und ist der knappe Rohstoff hinter Optik und Schmuck.
- Vor der Umsetzung festzulegen: Beam-Dauer, Energiebedarf und Cargo-Aufnahme (Sammler-/Traktor-Modul oder direkte Strecke). Eine Wärme-/Coolant-Mechanik ist damit nicht freigegeben.

## 4. Rezepte

### 4.1 Regeln

- Ein Lauf reserviert alle Inputs atomar, dauert `s` Sekunden und braucht `E/s`. Linien: **S 16 / M 24 / L 32 E/s**.
- Eine Linie läuft nur, solange der Ausgangsbestand unter dem Zielbestand liegt.
- Verarbeitungskosten: `0,1` Credit je Energieeinheit.
- Basispreis: `(Inputwert + Energiekosten) / Ausbeute × Faktor`, aufgerundet (ab 100 auf 5er, ab 1000 auf 10er). Faktor Raffinat/Zwischenprodukt `1,6`, Bauteil/Endprodukt/Modul `1,5`, Luxus `2,0`.
- Jedes Rezept bleibt im schlechtesten Fall im Plus: Inputs zum höchsten Ankaufspreis, Ausgang zum niedrigsten Verkaufspreis.
- Mengen sind abstrakte Spieleinheiten ohne Massenerhaltung.

### 4.2 Wichtigste Ketten

```text
ore ─► alloy ─► structure ─┐
silicate ─► silicon ─► wafer ─► electronics ─┼─► Module, Waffen
gas ─► fuel ─► power_cell ─┘
alloy + polymer ─► hull_plate ─► hull_section ─► Schiff
ice ─► water ┐
gas ─────────┴─► nutrients ─► crops ─► food
fuel + polymer ─► propellant ─► Munition (24 Sorten)

Luxus:
crops ─► mash ─► spirits
fiber ─► textile + herbs ─► fashion
herbs ─► bio_extract ─► perfume            (bio_extract ─► medicine)
crystal_raw ─► gemstone ─► jewelry
crystal_raw + silicon ─► optics + electronics ─► holo_art
```

Die längsten Wege haben fünf Verarbeitungsschritte, etwa `spirits` (Eis → Wasser → Nährlösung → Feldfrucht → Maische → Edelbrand).

### 4.3 Rezepte je Station

| Raffinerie | Eingänge | s | E/s |
|---|---|---:|---:|
| 1 `alloy` | 2 `ore` | 2 | 16 |
| 1 `alloy` | 3 `salvage` | 3 | 16 |
| 1 `water` | 2 `ice` | 2 | 12 |
| 1 `silicon` | 2 `silicate` | 3 | 18 |
| 1 `fuel` | 2 `gas` | 3 | 18 |
| 1 `coolant` | 1 `water`, 1 `gas` | 2 | 14 |
| 1 `hull_plate` | 2 `alloy`, 1 `polymer` | 4 | 20 |

| Chemiewerk | Eingänge | s | E/s |
|---|---|---:|---:|
| 1 `polymer` | 2 `gas`, 1 `water` | 3 | 16 |
| 2 `nutrients` | 1 `gas`, 1 `water` | 2 | 12 |
| 2 `propellant` | 1 `fuel`, 1 `polymer` | 3 | 20 |
| 1 `bio_extract` | 3 `herbs`, 1 `water` | 4 | 16 |

| Farm | Eingänge | s | E/s |
|---|---|---:|---:|
| 3 `crops` | 1 `water`, 1 `nutrients` | 6 | 10 |
| 2 `fiber` | 1 `water`, 1 `nutrients` | 6 | 10 |
| 2 `herbs` | 1 `water`, 1 `nutrients` | 8 | 12 |
| 3 `food` | 2 `crops`, 1 `water` | 4 | 10 |

| Elektronikwerk | Eingänge | s | E/s |
|---|---|---:|---:|
| 2 `wafer` | 1 `silicon`, 1 `water` | 4 | 24 |
| 1 `optics` | 1 `crystal_raw`, 1 `silicon` | 5 | 24 |
| 1 `electronics` | 2 `wafer`, 1 `alloy`, 1 `polymer` | 4 | 24 |
| 1 `sensor_unit` | 1 `electronics`, 1 `optics` | 5 | 24 |

| Industriewerk und Werft | Eingänge | s | E/s |
|---|---|---:|---:|
| 1 `structure` | 2 `alloy` | 3 | 16 |
| 1 `power_cell` | 1 `fuel`, 1 `alloy` | 3 | 20 |
| 1 `hull_section` | 2 `structure`, 2 `hull_plate` | 12 | 32 |

| Arsenal | Eingänge | s | E/s |
|---|---|---:|---:|
| 10 `cannon_ammo` | 1 `alloy`, 1 `propellant` | 4 | 20 |
| 6 `ap_ammo` | 2 `alloy`, 1 `propellant` | 5 | 20 |
| 4 `rail_slug` | 2 `alloy`, 1 `power_cell` | 6 | 24 |
| 3 `rail_heavy` | 3 `alloy`, 1 `power_cell` | 6 | 24 |
| 3 `rail_penetrator` | 2 `alloy`, 1 `structure`, 1 `power_cell` | 8 | 24 |
| 4 `swarm_pack` | 1 `structure`, 1 `electronics`, 2 `propellant` | 8 | 24 |
| 4 `swarm_hunter` | 1 `structure`, 1 `sensor_unit`, 2 `propellant` | 10 | 24 |
| 4 `swarm_area` | 1 `structure`, 1 `electronics`, 3 `propellant` | 10 | 24 |
| 3 `swarm_dense` | 1 `structure`, 1 `electronics`, 3 `propellant` | 10 | 24 |
| 4 `missile` | 1 `structure`, 1 `sensor_unit`, 2 `propellant` | 10 | 24 |
| 4 `missile_chaser` | 1 `structure`, 1 `sensor_unit`, 3 `propellant` | 12 | 24 |
| 4 `missile_breaker` | 1 `structure`, 1 `sensor_unit`, 2 `propellant`, 1 `power_cell` | 12 | 24 |
| 3 `missile_hardened` | 1 `structure`, 1 `sensor_unit`, 1 `electronics`, 2 `propellant` | 12 | 24 |
| 2 `torpedo` | 2 `structure`, 1 `sensor_unit`, 4 `propellant` | 16 | 32 |
| 2 `torpedo_siege` | 3 `structure`, 1 `sensor_unit`, 5 `propellant` | 18 | 32 |
| 2 `torpedo_emp` | 2 `structure`, 1 `sensor_unit`, 3 `power_cell`, 3 `propellant` | 18 | 32 |
| 3 `torpedo_light` | 2 `structure`, 1 `sensor_unit`, 4 `propellant` | 14 | 32 |
| 6 `mine_contact` | 1 `structure`, 2 `propellant` | 6 | 20 |
| 6 `mine_proximity` | 1 `structure`, 1 `electronics`, 2 `propellant` | 8 | 20 |
| 4 `mine_lure` | 1 `structure`, 1 `electronics`, 1 `polymer`, 2 `propellant` | 8 | 20 |
| 5 `mine_sticky` | 1 `structure`, 2 `polymer`, 2 `propellant` | 8 | 20 |
| 10 `pd_ammo` | 1 `alloy`, 1 `propellant` | 4 | 20 |
| 8 `flak_ammo` | 1 `alloy`, 2 `propellant` | 5 | 20 |
| 1 `decoy` | 1 `alloy`, 1 `ore` | 4 | 16 |
| 2 `repair_kit` | 1 `structure`, 1 `electronics`, 1 `polymer` | 6 | 24 |

| Manufaktur | Eingänge | s | E/s |
|---|---|---:|---:|
| 2 `mash` | 3 `crops`, 1 `water` | 10 | 8 |
| 1 `spirits` | 2 `mash`, 1 `polymer` | 20 | 8 |
| 2 `delicacies` | 2 `crops`, 2 `herbs`, 1 `water` | 8 | 12 |
| 2 `textile` | 3 `fiber`, 1 `polymer` | 6 | 16 |
| 1 `fashion` | 2 `textile`, 1 `herbs` | 10 | 16 |
| 2 `perfume` | 1 `bio_extract`, 1 `polymer`, 1 `water` | 8 | 12 |
| 1 `gemstone` | 2 `crystal_raw` | 8 | 16 |
| 1 `jewelry` | 1 `gemstone`, 1 `alloy` | 15 | 24 |
| 1 `holo_art` | 1 `optics`, 1 `electronics` | 12 | 24 |

| Habitat (Medizin) | Eingänge | s | E/s |
|---|---|---:|---:|
| 4 `medicine` | 1 `bio_extract`, 1 `polymer`, 1 `water` | 8 | 16 |

### 4.4 Module und Waffen

Zutaten gelten für **S**; Zeit und Energie ebenfalls. Familien und Massen stammen aus den [universellen Loadouts](universal-loadouts.md).

| Familie | Zutaten S | Preis S / M | Masse S / M | s | E/s |
|---|---|---|---|---:|---:|
| **Arsenal** (Waffen) | | | | | |
| `fixed_pulse` | 1 `structure`, 1 `electronics` | 795 / 1580 | 40 / 90 | 8 | 24 |
| `turret_pulse` | 2 `structure`, 1 `electronics` | 985 / 1770 | 70 / 120 | 8 | 24 |
| `defense_pulse` | 1 `structure`, 2 `electronics`, 1 `power_cell` | 1560 / 2520 | 70 / 110 | 8 | 24 |
| `point_defense` | 1 `structure`, 2 `electronics` | 1380 / 2160 | 40 / 80 | 8 | 24 |
| `missile_launcher` | 2 `structure`, 2 `electronics` | 1560 / 2340 | 45 / 90 | 8 | 24 |
| `heavy_energy` | 2 `structure`, 2 `electronics`, 2 `power_cell` | 1920 / 3070 | 70 / 140 | 8 | 24 |
| `heavy_cannon` | 3 `structure`, 1 `electronics` | 1170 / 2140 | 100 / 180 | 8 | 24 |
| **Industriewerk** | | | | | |
| `engine` | 3 `structure`, 2 `electronics`, 2 `power_cell` | 2150 / 4270 | 90 / 120 | 15 | 32 |
| `generator` | 2 `structure`, 2 `electronics`, 2 `power_cell`, 2 `coolant` | 2160 / 4290 | 60 / 80 | 15 | 32 |
| `cargo` | 2 `structure` | 400 / 785 | 20 / 40 | 6 | 24 |
| `mining` | 1 `structure`, 1 `electronics`, 1 `optics` | 1000 / 1980 | 30 / 60 | 10 | 24 |
| `mining_beam_f` | 1 `structure`, 1 `electronics`, 1 `power_cell` | 975 / 1940 | 35 / 70 | 8 | 24 |
| `mining_beam_t` | 2 `structure`, 1 `electronics`, 1 `power_cell` | 1170 / 2130 | 55 / 90 | 8 | 24 |
| **Elektronikwerk** | | | | | |
| `capacitor` | 1 `structure`, 2 `electronics`, 2 `coolant` | 1580 / 3140 | 40 / 60 | 10 | 24 |
| `survey` | 1 `structure`, 1 `electronics`, 1 `sensor_unit` | 2000 / 3970 | 25 / 50 | 10 | 24 |
| `transfer` | 2 `structure`, 1 `electronics`, 1 `power_cell` | 1170 / 2320 | 30 / 60 | 10 | 24 |
| `utility` | 1 `structure`, 2 `electronics` | 1380 / 2730 | 20 / 40 | 8 | 24 |
| **Werft** | | | | | |
| `repair` | 2 `structure`, 1 `electronics`, 1 `sensor_unit` | 2200 / 4370 | 45 / 90 | 10 | 32 |
| `construction` | 4 `structure`, 2 `electronics`, 2 `power_cell` | 2370 / 4680 | 70 / 140 | 20 | 32 |
| `hangar` | 2 `hull_section`, 1 `electronics`, 1 `power_cell` | 4660 / 9240 | 80 / 160 | 30 | 32 |
| `production` | 4 `structure`, 2 `electronics`, 1 `power_cell` | 2160 / 4280 | 80 / 120 | 15 | 32 |

- **Waffen S und M** entsprechen [Stationsdesign](station-design.md), Abschnitt 4 (keine Abweichung in den Zutaten). `mining_beam` wandert als Werkzeug ins Industriewerk.
- **M** bei Modulen: doppelte S-Zutaten, 1,5-fache Zeit. Bei Waffen gilt für M die Tabelle in §4.
- **L** montiert die Werft; die Rezepte sind offen.
- **Als Fracht:** Masse = Modulmasse, Volumen = Masse / 4, Lager `secure`. Kampfwaffen sind `restricted`.
- **Munition:** Ein neues Magazin ist nie gratis. Der Ausstatter berechnet die Erstfüllung in der Sorte der Waffe (3.2). Angedockt fabriziert das Schiff Munition auch selbst aus Fracht.

## 5. Stationen

### 5.1 Wer stellt was her

Gezählt sind Güterarten (S und M zusammen eine). Der Produktionswert gilt für den Referenzsektor aus 5.3.

| Station | Rolle | Güter | Anteil Güter | Wert je Stunde | Anteil Wert |
|---|---|---:|---:|---:|---:|
| **Arsenal** (neu) | 11 | 10 | 18 % | 12 940 | 10 % |
| **Manufaktur** (neu) | 23 | 9 | 16 % | 23 900 | 18 % |
| **Elektronikwerk** (neu) | 5 | 8 | 15 % | 21 677 | 16 % |
| Industriewerk | 5 | 8 | **15 %** | 9 742 | **7 %** |
| Raffinerie | 3, 4 | 6 | 11 % | 22 935 | 17 % |
| Werft (geplant) | 2 | 5 | 9 % | 8 035 | 6 % |
| **Chemiewerk** (neu) | 4 | 4 | 7 % | 12 069 | 9 % |
| Farm | 21 | 4 | 7 % | 21 011 | 15 % |
| Habitat | 13, 14 | 1 | 2 % | 3 600 | 3 % |
| **Summe** | | **55** | | **135 909** | |

Dazu 6 Rohstoffe aus Förderschiffen und Wracks: zusammen 61 Güterarten. Börse, Handelszentrum, Depot, Ausstatter, Forschung, Wache und Hauptquartiere stellen nichts her.

### 5.2 Neue Stationen

| | **Chemiewerk** | **Elektronikwerk** | **Arsenal** | **Manufaktur** |
|---|---|---|---|---|
| ID | `station.chemistry` | `station.electronics` | `station.arsenal` | `station.manufactory` |
| Kurzrolle | Polymer- und Biochemie | Chips, Optik, Sensorik | Waffen, Munition, Reparatursätze | Luxusgüter |
| Rolle | 4 (vorhanden) | 5 (vorhanden) | 11 (vorhanden) | **23 (neu)** |
| Eingänge | `gas`, `water`, `fuel`, `herbs` | `silicon`, `water`, `crystal_raw`, `alloy`, `polymer`, `coolant`, `structure`, `power_cell` | `alloy`, `propellant`, `structure`, `electronics`, `sensor_unit`, `polymer`, `power_cell` | `crops`, `fiber`, `herbs`, `water`, `polymer`, `crystal_raw`, `bio_extract`, `alloy`, `optics`, `electronics` |
| Ausgänge | `polymer`, `nutrients`, `propellant`, `bio_extract` | `wafer`, `optics`, `electronics`, `sensor_unit`, 4 Module | 7 Waffen, 24 Munitionssorten, `repair_kit` | 9 Güter |
| Größe (Richtwert) | mittel, ≈ 220 | mittel, ≈ 180 | mittel, ≈ 200, abseits | klein, ≈ 160 |
| Buchten (S) | 2 | 4 | 2 | 6 |
| Außenliegeplätze | 3 (2 Tanker M/L, 1 Fracht) | 2 (M) | 3 (M/L) | 2 (1 Liner ≥ 200, 1 M) |
| Containerplätze / Projektoren | 8 / 4 | 8 / 2 | 8 / 2 | 6 / 2 |

- Die **Werft** (bereits geplant) braucht zusätzlich etwa 8 Containerplätze und 2 Projektoren.
- **Gebaute Modelle:** Die Raffinerie behält Gastanks und Gasarm. Der Munitionsbunker des Industriewerks wird durch Ä1 zum Lager für Energiezellen oder entfällt.

### 5.3 Wer verbraucht was

**Produktion:** Eingänge wie in 4.3 und 4.4.

| Station | verbraucht |
|---|---|
| Raffinerie | `ore`, `ice`, `silicate`, `gas`, `salvage`, `water`, `alloy`, `polymer` |
| Chemiewerk | `gas`, `water`, `fuel`, `polymer`, `herbs` |
| Farm | `water`, `nutrients`, `crops` |
| Elektronikwerk | `silicon`, `water`, `crystal_raw`, `alloy`, `polymer`, `wafer`, `electronics`, `optics`, `coolant`, `structure`, `power_cell`, `sensor_unit` |
| Industriewerk | `alloy`, `fuel`, `structure`, `electronics`, `power_cell`, `coolant`, `optics` |
| Arsenal | `alloy`, `propellant`, `structure`, `electronics`, `sensor_unit`, `polymer`, `power_cell` |
| Werft | `structure`, `hull_plate`, `electronics`, `sensor_unit`, `power_cell`, `hull_section` |
| Manufaktur | `crops`, `water`, `mash`, `polymer`, `herbs`, `fiber`, `textile`, `bio_extract`, `crystal_raw`, `gemstone`, `alloy`, `optics`, `electronics` |
| Habitat | `bio_extract`, `polymer`, `water` |

**Endverbrauch im Referenzsektor** (18 bemannte Standorte; Menge je Stunde):

| Verbraucher | Menge je Stunde | Wert je Stunde |
|---|---|---:|
| Unterhalt, **je** Standort | 1 `power_cell`, 1 `coolant`, 2 `water`, 2 `food`, 0,25 `repair_kit` | 468 (× 18 = 8 420) |
| Habitat, Bevölkerung | 150 `food`, 40 `water`, 16 `medicine`, 8 `spirits`, 10 `delicacies`, 3 `fashion`, 3 `perfume`, 1 `jewelry`, 1 `holo_art` | 25 830 |
| Beide Hauptquartiere | 2 `delicacies`, 2 `spirits`, 0,5 `jewelry`, 0,5 `holo_art`, 1 `perfume`, 0,5 `fashion` | 3 535 |
| Passagiere (Proviant) | 20 `food`, 3 `delicacies`, 2 `spirits` | 3 145 |
| Wache, Plattformen, Satelliten | 50 `cannon_ammo`, 20 `pd_ammo`, 8 `missile`, 2 `torpedo`, 4 `mine_proximity`, 10 `decoy`, 4 `medicine`, 4 `repair_kit`, 4 `power_cell` | 8 660 |
| Forschung | 3 `sensor_unit`, 3 `electronics`, 2 `optics`, 1 `gemstone` | 3 920 |
| Schiffbau und Ersatz | 2 `hull_section`, je Modulfamilie 0,2 S und 0,1 M | 16 020 |

- **Forschung** setzt Güter und Vermessungsdaten in Freischaltungen um.
- **Module** verlassen den Markt durch Einbau und gehen mit zerstörten Schiffen verloren.
- **Wracks:** Ein zerstörtes Objekt liefert höchstens 30 % seines Basiswerts als `salvage` oder eine geborgene Modulinstanz, nie beides. Die Rückgewinnung bleibt so unter 55 % des verlorenen Werts.
- **Nachschub:** Bedarf je Stunde 259 `ore`, 842 `ice`, 72 `silicate`, 263 `gas`, 15 `crystal_raw`, etwa 2 900 Volumen. Das sind rund 48 Fahrten eines Schürfers (60 Volumen), also 4–5 Förderschiffe bei 5 Minuten je Fahrt. Keine Station braucht dafür mehr als 0,4 Produktionslinien; der Engpass ist der Transport.

## 6. Handel

### 6.1 Preisbildung

```text
scarce = 1 - clamp(available / target_stock, 0, 1)
mid    = base_price * (0.75 + 0.50 * scarce)
ask    = mid * (1 + spread)      # Station verkauft
bid    = mid * (1 - spread)      # Station kauft
spread = 0.06                    # Handelszentrum: 0.10
```

- Eine Bestellung wird Einheit für Einheit abgerechnet, jede zum Bestand in der Mitte ihres Schritts. Gerundet wird nur die Summe (`ask` auf, `bid` ab), gerechnet in Tausendstel Credits.
- Daraus folgt: Kaufen und sofort Zurückverkaufen an derselben Station kostet immer die Spanne; Aufteilen einer Bestellung bringt keinen Vorteil.
- Zielbestand: Produzenten 2 Stunden Referenzbedarf, Verbraucher 4, Handelszentrum 4, Börse 8; mindestens 5.
- Der Preis wird beim Angebot für die ganze Menge festgelegt, Ausführung und Buchung sind atomar.
- Gewinn entsteht zwischen Orten: voller Erzeuger (`ask = 0,80 base`) gegen leeren Verbraucher (`bid = 1,18 base`).

Beispielrouten vom vollen Erzeuger zum leeren Abnehmer, gehandelt bis zur letzten lohnenden Einheit (hinter dem Gut: Route, Zielbestand Quelle → Ziel):

| Gut | Einheiten | Volumen | Einkauf | Erlös | Gewinn |
|---|---:|---:|---:|---:|---:|
| `ore` Börse → Raffinerie, 2074 → 519 | 327 | 654 | 2 737 | 3 358 | 621 |
| `alloy` Raffinerie → Industriewerk, 259 → 162 | 77 | 116 | 2 557 | 3 111 | 554 |
| `food` Farm → Habitat, 412 → 600 | 184 | 184 | 9 076 | 10 958 | 1 882 |
| `electronics` Elektronikwerk → Arsenal, 52 → 16 | 10 | 10 | 3 257 | 3 958 | 701 |
| `spirits` Manufaktur → Habitat, 24 → 32 | 10 | 10 | 6 157 | 7 490 | 1 333 |

Massengut lastet große Frachter aus, hohe Stufen bringen je Frachtraum ein Vielfaches. Kleine Zielbestände und die langsame Produktion begrenzen, wie oft sich eine Route wiederholen lässt. Jede Verarbeitungsstufe ist eine neue Route; wer die Kette entlang liefert, verdient mehrfach.

### 6.2 Marktrollen

| Station | kauft | verkauft | Besonderheit |
|---|---|---|---|
| **Rohstoffbörse** | Rohstoffe von Förderschiffen | Rohstoffe | fördert und verarbeitet nichts; großer Zielbestand, stabile Preise, Puffer für alle Rohstoffabnehmer |
| Produzenten | ihre Eingänge und Unterhalt | ihre Ausgänge | verkaufen nie Eingänge |
| Verbraucher (Habitat, Wache, Forschung, HQ) | ihren Bedarf | nichts | zahlen mehr als das Handelszentrum |
| **Handelszentrum** | alle verarbeiteten Güter | dieselben | allgemeiner Markt mit breiterer Spanne: Direktlieferung lohnt mehr |
| Depot | `fuel`, `water`, `coolant`, `power_cell` | dieselben | Puffer, später Betankung |
| Ausstatter | Module, Munition, `repair_kit` | dieselben | Einbau S/M |
| Bergungsstation | Wracks | `salvage`, geborgene Module | |

Das Frachtterminal (Rolle 6) lagert und schlägt um, bildet aber keine Preise.

#### Warum die Rohstoffbörse am Feld liegt

Die Börse ist die befestigte Sammelstelle zwischen Förderern und Raffinerie:

```text
Feld ──kurz, sicher──▶ Rohstoffbörse ══lang, gefährlich, mit Geleit══▶ Raffinerie
```

- **Förderer:** Schürfer haben kleine Laderäume (Dachs `60` Volumen), dünne Hüllen und kein Geld für Geleitschutz. An der Börse verkaufen sie sofort, bekommen etwas weniger und bleiben dafür heil und nah an der Ader.
- **Transport:** Die Börse sammelt, bis sich eine große Fuhre lohnt. Dann fährt ein Frachter (Holk, `600` in Containern) im Geleit zur Raffinerie.
- **Standort der Raffinerie:** Öfen und Gastanks gehören nicht zwischen Trümmer. Sie steht näher an den Abnehmern und bedient mehrere Felder.
- **Lohnrechnung:** Der Schürfer verdient an der Börse weniger je Fahrt als an einer leeren Raffinerie (Richtwert für `30` Erz: `282` statt `348` Credits), spart aber den langen und gefährlichen Weg.

Dafür fehlt im Spiel noch:

1. **Lage:** Börse am Asteroidenfeld, Raffinerie weit entfernt, am besten hinter einem Jumpgate. Heute stehen beide rund `1370 u` vom Asteroiden.
2. **Gefahr:** Auf dem langen Weg gibt es noch keine Angreifer.
3. **NPCs:** Schürfer verkaufen heute im Nachbarsektor. Sie sollen an die Börse liefern, und NPC-Frachter übernehmen die lange Strecke.

### 6.3 Geld

- Jede Station hat endliche Credits. Reichen sie nicht, wird die ganze Bestellung abgelehnt.
- Verbraucher erhalten je Stunde ein gedeckeltes Budget in Höhe ihres Referenzbedarfs zum Basispreis. Schiffbau wird aus Schiffsverkäufen bezahlt, Passagierproviant aus Passagierverträgen.
- Überschüsse über einem Kassendeckel fließen an die Fraktionskasse (Rolle 19); Sektormaut fließt an das Sektor-HQ. Aus beiden kommen die Budgets. So wächst die Geldmenge nicht unbegrenzt.
- NPC-Händler nutzen dieselben Angebote und Kredite; unendliche Kaufaufträge gibt es nicht.

### 6.4 Lieferung per Container und Traktorstrahl

**Container sind Dinge, keine Güter.** Jeder hat einen eigenen Eintrag mit seiner Ladung und gehört keinem Schiff (`design.md` §4.11). Gebaut werden sie am **Handelszentrum** und an der **Werft**; Rohstoffbörse und Depot halten sie auf Lager. Vorschlag: Der Bau kostet Legierung (klein `2`, groß `6`), ein neuer Container wird leer verkauft. Bau und Verkauf sind noch nicht umgesetzt: Am Start treiben zwei Container im Spiel.

1. Der Frachter wirft Außencontainer in der Lieferzone ab (höchstens `120` Einheiten vom Projektor).
2. Die Station nimmt nur Güter an, die sie kauft, für die Lager und Credits reichen. Sie nennt den Preis und reserviert Platz und Geld.
3. Die Projektoren ziehen ein, gleichzeitig so viele Container wie Projektoren.
4. **Mit dem Einlagern** wechseln Ware und Credits in einem Schritt den Besitzer. Der leere Container fliegt zum Schiff zurück oder bleibt als leerer Container bei der Station.
5. Abbruch (Schiff oder Container zerstört, Zeit abgelaufen) löst die Reservierungen; die Ware bleibt beim Besitzer.

- **Stand im Spiel:** Abwerfen, Einziehen, Einlagern und Ausgeben laufen ([Stationsdesign](station-design.md) §12.4). Preise, Reservierung und Zahlung (Schritte 2, 4 und 5) fehlen.
- Rumpffracht wird nur angedockt umgeschlagen; Kaufen ebenfalls, zunächst.
- **Lagerbestand außen:** `min(Plätze, ceil(Lagervolumen / 100))` Container, Aussehen nach Lagerart. Die Anzeige ist reine Darstellung und erzeugt keine Fracht.

### 6.5 Passagiere, Zoll, Sektorgrenzen

- **Passagiere:** Jede bemannte Station bietet Ein- und Aussteigen an ([Stationskatalog](station-catalog.md)). Verträge sind keine Fracht; beim Einsteigen verbraucht die Station Proviant (`food`, für Vornehme `delicacies` oder `spirits`).
- **Zoll:** Das Ziel-HQ prüft bei der Einreise ([Jumpgates](jumpgates.md)). `restricted` ohne Lizenz wird in den Zollhof des Sektor-HQ beschlagnahmt. Gebühren und Schmuggelmechanik gibt es zunächst nicht.
- **Maut und Sektorhandel:** genau eine Transitmaut je Sprung; Preisunterschiede zwischen Sektoren sind erwünscht.

## 7. Invarianten

- Reservierte Inputs zählen weiter gegen die Lagerkapazität; ein voller Ausgangspuffer blockiert, löscht aber nichts.
- Abbruch, Rückbuchung, Restenergie und Fortschrittsreste werden je 60-Hz-Tick ausdrücklich definiert.
- Unterversorgung folgt `Propulsion → WeaponsDefense → RepairProduction → Other` und erzeugt nie doppelte Ausgaben.
- Module behalten als Instanz Rumpf, Munition, Ladung und Abklingzeit und sind nie masselos.
- Unterhalt, der nicht gedeckt ist, drosselt die Produktion; er zerstört keine Station.
- `fuel`, `power_cell`, `coolant` erzeugen nicht von selbst einen Verbrauch des Schiffsantriebs.
- Inaktive Sektoren rechnen mit denselben Erhaltungsregeln wie der aktive.

## 8. Umsetzungsschritte

Jeder Schritt beginnt in `crates/simulation` mit Headless-Tests; Persistenz und Offscreen-Variante gehören jeweils dazu.

| Nr. | Inhalt | Nachweis durch Tests |
|---|---|---|
| 1 | Credits, Bestände, Preisfunktion; zwei Stationen mit `ore`/`food`/`alloy` | Hin-und-Rück, geteilte Bestellung, leere Kasse, Atomarität |
| 2 | Güter und Rezepte als Datentabelle | Quelle/Senke, keine Zyklen, Margen |
| 3 | Mehrfach-Inputs, Zielbestand: `ore → alloy → structure` | Reservierung, Abbruch, Pending Output |
| 4 | Rohstoffbörse, `ice`/`silicate`/`crystal_raw`, danach Gas-Scoop | Depletion, Cargo-Grenzen, Determinismus |
| 5 | Raffinate, Chemie, Farm, Habitat-Verbrauch, Unterhalt (zunächst `water`, `food`, `coolant`), Budgets | Stundenlauf ohne Verhungern und ohne Geldwachstum |
| 6 | Elektronikwerk, Industriewerk, Arsenal, Modulinstanzen, Ausstatter, voller Unterhalt | Instanzerhalt, Erstmunition |
| 7 | Containerlieferung per Traktorstrahl | Reservierung, Abbruch, Zahlung genau einmal |
| 8 | Manufaktur, Luxus, Passagierproviant | Nachfrage und Sättigung |
| 9 | Werft, Rumpfsektionen, Bergung | Wrack-Obergrenze |
| 10 | Lizenzen und Zoll, sektorübergreifende NPC-Händler | Beschlagnahme, Offscreen-Erhaltung |

Bis Schritt 9 haben `hull_section` und die vier Werft-Module keine Quelle und bleiben gesperrt.

## 9. Offene Entscheidungen und Beweisgrenze

1. Änderungen Ä1–Ä7 annehmen? Alternativ zu Ä6: Manufaktur auf die freie Nummer 9.
2. Zeitmaßstab: Sind die Verbrauchswerte je echter Spielstunde richtig?
3. Leerer Container: zurück zum Schiff (Vorschlag) oder Pfand?
4. Schmuggel und Schwarzmarkt später, oder bleibt es bei der Beschlagnahme?
5. Sollen Schiffe später `fuel` oder `power_cell` verbrauchen (Betankung am Depot)?
6. Primärer Mining-Laser (`Mining 1` oder `Mining Beam`), Energiepriorität und Cargo-Aufnahme.
7. L-Rezepte, Schiffs-Stücklisten, Wirkung eines `repair_kit` (Vorschlag: 100 Hull).
8. Ob Grundbedarf eines Stationsmoduls und Rezeptenergie additiv sind.
9. Mit 24 Munitionssorten stellt das Arsenal mehr als ein Fünftel aller Güterarten her (Prinzip 6). Vorschlag: Munition zählt dort als eine Gruppe; sonst braucht es ein eigenes Munitionswerk. Die Tabellen in 5.1 und 5.3 sind noch ohne die neuen Sorten durchgerechnet, und Autokanone, Schwarmwerfer, Torpedorohr und Minenwerfer haben noch kein Waffenrezept.

Die lokale Interstellar-Pilot-Dokumentation beschreibt statisch generische Cargo Factories und Stationstypen. Sie belegt keine der hier vorgeschlagenen Güter, Rezepte oder Preise. Dieses Papier ändert weder die Analyse-Coverage noch einen Runlog oder einen `runtime_verified`-Status.
