# Handels- und Produktionskonzept für Navpoint

- **Status:** Designvorlage mit teilweise umgesetztem Umfang. **Umgesetzt:** Güter und Stationsrezepte als Daten (8.1), Lager, Produktion, Rohstoffzufluss, Verbrauch und Handelszentrum als Endknoten (8.2, Schritte 2 und 3) sowie Auftragsbrett, sichtbare Frachter, Spieleranzeige und eigene Frachtaufträge (Schritte 4 bis 6). Credits, Preise sowie Kaufen und Verkaufen sind **später**. `ice`, `silicate` und `crystal_raw` haben derzeit noch einen festen quelllosen Zufluss; `ore` und `gas` fließen nur unter ihrer Nachbestellgrenze zu.
- **Umfang:** Güterkatalog, Rezepte, Stationen, Versorgung, Aufträge und Frachter, Preise, Handel, Containerlieferung und Umsetzungsschritte.
- **Rechnung:** [`scripts/trade_balance.py`](../scripts/trade_balance.py) enthält alle Werte als Daten, führt die Prüfungen aus und erzeugt die Tabellen zwischen den `gen`-Markierungen. Werte dort ändern, dann `python3 scripts/trade_balance.py --write-doc`; `--check-doc` meldet Abweichungen.
- **Verbindliche Werkzeugentscheidung:** Mining-Laser zuerst, Bohrer später als kontaktbasiertes Spezialmodul und Gas über ein eigenes Scoop-System (Abschnitt 3.3).
- **Ergänzende Dokumente:** [Stationskatalog mit 22 Rollen](station-catalog.md), [Stationsdesign](station-design.md), [Jumpgates](jumpgates.md), [Schiffskonzepte](ship-concepts.md), [universelle Loadouts](universal-loadouts.md), [Fixwerte der Schiffe](ship-stats.md), [Reaktoren](reactors.md).
- **Zahlen:** Mengen, Preise, Zeiten und Nachfrage sind Balance-Hypothesen. Rechnerisch geprüft sind Quelle und Senke je Gut, Herstellbarkeit aus Rohstoffen, Margen, Arbitragefreiheit, Linienauslastung, Versorgungsverhältnisse und die Übereinstimmung mit Munitionswerten und Schiffsbaukosten im Code; im Spiel erprobt ist nichts.

Der Entwurf beschreibt einen möglichen Wirtschaftsraum. Soweit Abschnitte nicht ausdrücklich als umgesetzt markiert sind, ist er Zielbild und keine Beschreibung des aktuellen Spiels; er übernimmt keine Interstellar-Pilot-Mechaniken.

## 1. Ziel und Grundprinzipien

Der Spieler kann schürfen, Gas sammeln, handeln und tanken, produzierende Stationen beliefern, Verträge erfüllen und Passagiere befördern.

1. **Jedes Gut hat Quelle und Verbrauch.** Lagerung ist keine Senke.
2. **Nichts entsteht aus dem Nichts.** Produktion verbraucht Inputs, Zeit, Energie und Linienkapazität.
3. **Keine Abkürzung:** Vom Rohstoff zum Endprodukt führt mindestens ein Zwischenschritt.
4. **Stapelbare Güter und Instanzen bleiben getrennt.** Module und Schiffe sind einzelne Instanzen mit Zustand.
5. **Eine Station kauft, was sie verbraucht, und verkauft, was sie herstellt.** Beides mit demselben Gut tun nur Marktstationen (6.2).
6. **Die Produktion ist verteilt.** Keine Station stellt mehr als ein Fünftel der Güterarten her. Gezählt wird: alle Munitionssorten zusammen als **eine** Art, eine Waffen- oder Modulfamilie (alle Größen, Montagearten und Varianten) als eine Art.
7. **Ein Erzeuger versorgt mehrere Abnehmer** (5.4). Eine Raffinerie liefert bei Volllast Wasser für gut drei Farmen.
8. **Physische Bündel ändern keine Buchhaltung.** Rollen an einem Standort führen getrennte Rezepte und Bestände.
9. **Geld wächst nicht unbegrenzt** (6.3).
10. **Simulation vor Darstellung.** Regeln zuerst mit Headless-Tests in `crates/simulation`.

### 1.1 Änderungen gegenüber früheren Entscheidungen

Alle Zeilen sind **angenommen, änderbar**.

| Nr. | Bisher | Neu |
|---|---|---|
| **Ä1** | Waffen, Munition, Reparatursätze im Industriewerk (5 + 11) | eigene Station **Arsenal** (Rolle 11) für Waffen und Munition |
| **Ä2** | `electronics` im Modulwerk aus `1 silicon + 1 alloy` | **Elektronikwerk**, über `wafer`: `2 wafer + 1 alloy + 1 polymer` |
| **Ä3** | alle Module im Industriewerk | verteilt auf Industriewerk, Elektronikwerk und Werft. Der Ausstatter verkauft und montiert S/M, die Werft montiert L (unverändert) |
| **Ä4** | Farm: `1 water -> 2 food` | `water + nutrients -> crops -> food`; die Farm liefert auch `fiber` und `herbs` |
| **Ä5** | Raffinerie und Gasraffinerie als ein Standort (3 + 4) | bleibt; dazu das **Chemiewerk** als zweite Station der Rolle 4 (`polymer` schon jetzt statt später) |
| **Ä6** | 22 Rollen, Nummer 9 frei | neue Rolle **23 Manufaktur** (Luxusgüter); 9 bleibt frei, es sind weiter 22 Rollen |
| **Ä7** | `ask = base*(0,85+0,50 s)`, `bid = base*(0,65+0,45 s)` | ein Mittelpreis mit symmetrischer Spanne, Abrechnung Einheit für Einheit (6.1) |
| **Ä8** | Reparatursätze aus dem Arsenal | aus dem **Industriewerk**, damit das Arsenal bei höchstens einem Fünftel der Güterarten bleibt |
| **Ä9** | Schiffe fertigen Munition angedockt selbst aus `alloy` und `ore` | Nachladen verbraucht **fertige Pakete** aus dem Arsenal (3.4) |
| **Ä10** | Rezeptzeiten im Sekundenbereich, `0,1` Credit je Energieeinheit | alle Zeiten `× 10`, `0,01` Credit je Energieeinheit; die Preise bleiben gleich |
| **Ä11** | `2 ice -> 1 water` | `4 ice -> 2 water` je Lauf, `24` statt `12` E/s: doppelter Durchsatz je Linie zum gleichen Stückpreis |
| **Ä12** | Kassendeckel und Budgets ohne Obergrenze der Geldmenge | feste Obergrenze der Geldmenge (6.3) |

## 2. Vorhandene Grundlage

Die ursprüngliche M2-Grundlage umfasste `ore`, `food` und `alloy`, das Legierungsrezept mit Reservierung und Pending-Output, atomare Frachttransfers beim Andocken und NPC-Schürfer. Inzwischen stehen 62 Güter und die Stationsrezepte als Daten in Simulation und Content-Datenbank (8.1); Stationen produzieren und verbrauchen nach 5.8 und 5.10 (8.2). Schürfer liefern `ore`, Gassammler `gas`; `ice`, `silicate` und `crystal_raw` behalten vorerst ihren festen quelllosen Zufluss. Die 24 Munitionssorten stehen als `AmmoDefinition` in Simulation und Content-Datenbank, Schiffe fertigen angedockt Munition aus `alloy` und `ore`. Schiffe und Stationen können über Bauaufträge mit Material und Bauzeit entstehen. Auftragsbrett und sichtbare Frachter transportieren Container zwischen Frachtterminals, auch eigene Spieleraufträge vom Annehmen bis zur Lieferung. Es gibt weiter **keine** Credits und keine Preise für Käufe. Container lassen sich an den Terminals abgeben, lagern, abholen, füllen und leeren; die Projektoren ziehen sie ein ([Stationsdesign](station-design.md) §12.4).

## 3. Güterkatalog

### 3.1 Wertstufen und Lagerarten

| Stufe | Anzahl | Inhalt |
|---|---:|---|
| Rohstoffe | 6 | gefördert oder aus Wracks |
| Raffinate | 7 | erste Verarbeitung |
| Zwischenprodukte | 11 | Agrar, Halbzeuge, Vorprodukte |
| Bauteile | 5 | Zutaten für Module, Schiffe und Stationen |
| Endprodukte | 3 | Grundbedarf und Verbrauchsmaterial |
| Munition | 24 | Geschosse, Raketen, Minen, Täuschkörper |
| Luxusgüter | 6 | eigene Ketten, hohe Marge, kleine Märkte |
| Module und Waffen | 26 Familien | Instanzen in S, M und L (4.4) |

| Lager | Bedeutung | Darstellung außen |
|---|---|---|
| `bulk` | Schüttgut | offener Container, Farbe je Gut |
| `tank` | flüssig oder Gas | Tankcontainer |
| `cool` | gekühlt | weißer Container |
| `general` | Stückgut | Standardcontainer |
| `secure` | wertvoll oder empfindlich | gepanzerter Container |

Ein Außencontainer (30 oder 100 Volumen, `design.md` §4.11) trägt genau ein Gut. Rechtsklassen: `free` und `restricted` (nur mit Lizenz, 6.5).

### 3.2 Güter

Preis = Basispreis in Credits je Einheit. „Module“ meint die Modulrezepte aus 4.4, „Munition“ die Rezepte unten.

**Rohstoffe**

<!-- gen:goods-raw -->
| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `ore` | Erz | 2 / 4 | 10 | bulk | Förderschiffe → Legierung, Munition |
| `ice` | Eis | 2 / 3 | 8 | bulk | Förderschiffe → Wasser |
| `silicate` | Silikat | 2 / 4 | 9 | bulk | Förderschiffe → Silizium |
| `gas` | Rohgas | 2 / 1 | 8 | tank | Förderschiffe → Treibstoff, Kühlmittel, Polymer, Nährlösung |
| `crystal_raw` | Rohkristall | 1 / 2 | 30 | bulk | Förderschiffe → Optik, Schliffstein |
| `salvage` | Schrott | 2 / 4 | 7 | bulk | Wracks, Bergung → Legierung |
<!-- /gen -->

**Raffinate**

<!-- gen:goods-refined -->
| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `alloy` | Legierung | 1,5 / 3 | 38 | general | Raffinerie → Panzerplatte, Elektronik, Strukturteil, Energiezelle, Schmuck, Munition |
| `water` | Wasser | 1 / 2 | 30 | tank | Raffinerie → Kühlmittel, Polymer, Nährlösung, Bio-Extrakt, Feldfrucht, Faser, Kräuter, Nahrung, Wafer, Maische, Delikatessen, Parfüm, Medikamente, Unterhalt, Habitat |
| `silicon` | Silizium | 1 / 2 | 38 | general | Raffinerie → Wafer, Optik |
| `fuel` | Treibstoff | 1 / 1,5 | 35 | tank | Raffinerie → Treibladung, Energiezelle |
| `coolant` | Kühlmittel | 1 / 1,5 | 66 | tank | Raffinerie → Module, Unterhalt |
| `polymer` | Polymer | 1 / 1 | 82 | general | Chemiewerk → Panzerplatte, Treibladung, Elektronik, Reparatursatz, Edelbrand, Gewebe, Parfüm, Medikamente, Munition |
| `nutrients` | Nährlösung | 1 / 1 | 33 | tank | Chemiewerk → Feldfrucht, Faser, Kräuter |
<!-- /gen -->

**Zwischenprodukte**

<!-- gen:goods-intermediate -->
| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `crops` | Feldfrucht | 1 / 1 | 37 | cool | Farm → Nahrung, Maische, Delikatessen |
| `fiber` | Faser | 1 / 0,5 | 56 | general | Farm → Gewebe |
| `herbs` | Kräuter | 0,5 / 0,5 | 59 | cool | Farm → Bio-Extrakt, Mode, Delikatessen |
| `hull_plate` | Panzerplatte | 2 / 5 | 270 | general | Raffinerie → Rumpfsektion |
| `wafer` | Wafer | 0,5 / 0,5 | 63 | secure | Elektronikwerk → Elektronik |
| `optics` | Optik | 0,5 / 0,5 | 130 | secure | Elektronikwerk → Sensoreinheit, Holo-Kunst, Module, Forschung |
| `propellant` | Treibladung | 1 / 1 | 99 | tank | Chemiewerk → Munition |
| `bio_extract` | Bio-Extrakt | 0,5 / 0,5 | 345 | cool | Chemiewerk → Parfüm, Medikamente |
| `textile` | Gewebe | 1 / 1 | 210 | general | Manufaktur → Mode |
| `mash` | Maische | 1 / 1 | 120 | tank | Manufaktur → Edelbrand |
| `gemstone` | Schliffstein | 0,2 / 0,2 | 120 | secure | Manufaktur → Schmuck, Forschung |
<!-- /gen -->

**Bauteile**

<!-- gen:goods-component -->
| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `structure` | Strukturteil | 3 / 6 | 125 | general | Industriewerk → Reparatursatz, Rumpfsektion, Munition, Module, Schiffbau |
| `electronics` | Elektronik | 1 / 1 | 385 | secure | Elektronikwerk → Sensoreinheit, Reparatursatz, Holo-Kunst, Munition, Module, Forschung, Schiffbau |
| `sensor_unit` | Sensoreinheit | 1 / 1 | 795 | secure | Elektronikwerk → Munition, Module, Forschung |
| `power_cell` | Energiezelle | 1 / 2 | 120 | general | Industriewerk → Munition, Module, Unterhalt, Wache, Schiffbau |
| `hull_section` | Rumpfsektion | 12 / 24 | 1250 | general | Werft → Module, Schiffbau |
<!-- /gen -->

**Endprodukte**

<!-- gen:goods-end -->
| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `food` | Nahrung | 1 / 1 | 54 | cool | Farm → Unterhalt, Habitat, Passagiere |
| `medicine` | Medikamente | 0,2 / 0,2 | 180 | cool | Habitat → Habitat, Wache |
| `repair_kit` | Reparatursatz | 1 / 2 | 455 | general | Industriewerk → Unterhalt, Wache |
<!-- /gen -->

**Munition**

Eine Einheit ist ein Paket mit der genannten Menge. Alle Sorten liegen in `secure`, sind `restricted`, kommen aus dem Arsenal und gehen an Schiffe, Stationen und Plattformen. Energiewaffen (Pulslaser, Schwerer Laser, Defense Pulse, Punktverteidigung Laser, Bergbaustrahl) brauchen keine Munition. Waffen und Varianten: [universelle Loadouts](universal-loadouts.md) §4. „Bedarf/h“ sind Pakete im Referenzsektor (5.6).

<!-- gen:ammo -->
| ID | Paket (Inhalt · Waffe) | Volumen / Masse | Rezept: Pakete ← Eingänge | s | E/s | Preis | Bedarf/h |
|---|---|---|---|---:|---:|---:|---:|
| `cannon_ammo` | Kanonenmunition (20 · Autokanone (Grundform, Sturm, Präzision)) | 0,1 / 0,2 | 10 ← 1 `alloy`, 1 `propellant` | 40 | 20 | 22 | 120 |
| `ap_ammo` | Panzerbrecher (10 · Autokanone Panzerbrecher) | 0,1 / 0,3 | 6 ← 2 `alloy`, 1 `propellant` | 50 | 20 | 47 | 45 |
| `rail_slug` | Railgeschoss (4 · Railkanone (Grundform, Schnelllader)) | 0,5 / 1 | 4 ← 2 `alloy`, 1 `power_cell` | 60 | 24 | 79 | 12 |
| `rail_heavy` | Wuchtgeschoss (4 · Railkanone Wuchtgeschoss) | 0,5 / 1,5 | 3 ← 3 `alloy`, 1 `power_cell` | 60 | 24 | 125 | 6 |
| `rail_penetrator` | Durchschlagsgeschoss (4 · Railkanone Durchschlag) | 0,5 / 1 | 3 ← 2 `alloy`, 1 `structure`, 1 `power_cell` | 80 | 24 | 175 | 6 |
| `swarm_pack` | Schwarmpaket (1 · Schwarmraketen) | 1 / 2 | 4 ← 1 `structure`, 1 `electronics`, 2 `propellant` | 80 | 24 | 275 | 8 |
| `swarm_hunter` | Jägerschwarm (1 · Variante Jäger) | 1 / 2 | 4 ← 1 `structure`, 1 `sensor_unit`, 2 `propellant` | 100 | 24 | 430 | 4 |
| `swarm_area` | Flächenschwarm (1 · Variante Fläche) | 1 / 2 | 4 ← 1 `structure`, 1 `electronics`, 3 `propellant` | 100 | 24 | 315 | 4 |
| `swarm_dense` | Dichtschwarm (1 · Variante Dichtschwarm) | 1,5 / 3 | 3 ← 1 `structure`, 1 `electronics`, 3 `propellant` | 100 | 24 | 420 | 3 |
| `missile` | Lenkrakete (1 · Lenkraketen) | 1 / 2 | 4 ← 1 `structure`, 1 `sensor_unit`, 2 `propellant` | 100 | 24 | 430 | 8 |
| `missile_chaser` | Verfolgerrakete (1 · Variante Verfolger) | 1 / 2 | 4 ← 1 `structure`, 1 `sensor_unit`, 3 `propellant` | 120 | 24 | 470 | 4 |
| `missile_breaker` | Schildknacker (1 · Variante Schildknacker) | 1 / 2 | 4 ← 1 `structure`, 1 `sensor_unit`, 2 `propellant`, 1 `power_cell` | 120 | 24 | 480 | 4 |
| `missile_hardened` | Störfeste Rakete (1 · Variante Störfest) | 1 / 2 | 3 ← 1 `structure`, 1 `sensor_unit`, 1 `electronics`, 2 `propellant` | 120 | 24 | 770 | 3 |
| `torpedo` | Torpedo (1 · Torpedo) | 4 / 8 | 2 ← 2 `structure`, 1 `sensor_unit`, 4 `propellant` | 160 | 32 | 1120 | 3 |
| `torpedo_siege` | Belagerungstorpedo (1 · Variante Belagerung) | 4 / 10 | 2 ← 3 `structure`, 1 `sensor_unit`, 5 `propellant` | 180 | 32 | 1300 | 1,5 |
| `torpedo_emp` | EMP-Torpedo (1 · Variante EMP) | 4 / 8 | 2 ← 2 `structure`, 1 `sensor_unit`, 3 `power_cell`, 3 `propellant` | 180 | 32 | 1320 | 1,5 |
| `torpedo_light` | Leichttorpedo (1 · Variante Leichttorpedo) | 2,5 / 5 | 3 ← 2 `structure`, 1 `sensor_unit`, 4 `propellant` | 140 | 32 | 745 | 2,5 |
| `mine_contact` | Kontaktmine (1 · Minenwerfer) | 1 / 2 | 6 ← 1 `structure`, 2 `propellant` | 60 | 20 | 84 | 4 |
| `mine_proximity` | Näherungsmine (1 · Variante Näherung) | 1 / 2 | 6 ← 1 `structure`, 1 `electronics`, 2 `propellant` | 80 | 20 | 185 | 4 |
| `mine_lure` | Lockmine (1 · Variante Lockmine) | 1 / 2 | 4 ← 1 `structure`, 1 `electronics`, 1 `polymer`, 2 `propellant` | 80 | 20 | 305 | 2 |
| `mine_sticky` | Haftmine (1 · Variante Haftmine) | 1 / 2 | 5 ← 1 `structure`, 2 `polymer`, 2 `propellant` | 80 | 20 | 155 | 4 |
| `pd_ammo` | Abwehrmunition (40 · Punktverteidigung (Gatling, Nahwächter)) | 0,1 / 0,2 | 10 ← 1 `alloy`, 1 `propellant` | 40 | 20 | 22 | 12 |
| `flak_ammo` | Flakmunition (20 · Punktverteidigung Flak) | 0,2 / 0,4 | 8 ← 1 `alloy`, 2 `propellant` | 50 | 20 | 47 | 12 |
| `decoy` | Täuschkörper (10 · Täuschkörperwerfer) | 0,2 / 0,4 | 1 ← 1 `alloy`, 1 `ore` | 40 | 16 | 82 | 12,8 |
<!-- /gen -->

**Luxusgüter**

<!-- gen:goods-luxury -->
| ID | Gut | Volumen / Masse | Preis | Lager | Quelle → Verbrauch |
|---|---|---|---|---|---|
| `spirits` | Edelbrand | 1 / 1 | 680 | general | Manufaktur → Habitat, HQ, Passagiere |
| `delicacies` | Delikatessen | 0,5 / 0,5 | 235 | cool | Manufaktur → Habitat, HQ, Passagiere |
| `perfume` | Parfüm | 0,2 / 0,2 | 470 | general | Manufaktur → Habitat, HQ |
| `fashion` | Mode | 1 / 0,5 | 990 | general | Manufaktur → Habitat, HQ |
| `jewelry` | Schmuck | 0,2 / 0,3 | 390 | secure | Manufaktur → Habitat, HQ |
| `holo_art` | Holo-Kunst | 1 / 1 | 1090 | secure | Manufaktur → Habitat, HQ |
<!-- /gen -->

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
- `Mining 1` (Utility) und `Mining Beam 1-F/T` (Waffe) bleiben getrennte Varianten. Primär ist der Mining Beam bzw. die Werkzeugfassung des Dachs, wie heute im Code (**angenommen, änderbar**).
- `crystal_raw` liegt in wenigen Kristalladern und ist der knappe Rohstoff hinter Optik und Schmuck.
- Pulsdauer, Energiebedarf, Ertrag und Cargo-Grenzen sind implementiert. Offen ist nur ihre Balance und Feinabstimmung, einschließlich Beam-Dauer und Cargo-Aufnahme. Eine Wärme-/Coolant-Mechanik ist damit nicht freigegeben.

### 3.4 Nachladen (später)

Ein neues Magazin ist nie gratis. Sobald es Bestände gibt, zieht das Nachladen **ganze Pakete** der Sorte der Waffe, zuerst aus dem Stationslager gegen Bezahlung, dann aus dem eigenen Frachtraum. Angebrochene Pakete bleiben im Magazin. Die heutige Eigenfertigung aus `alloy` und `ore` entfällt dann (**angenommen, änderbar**): Sie kostet nur rund `0,59` des Basispreises, also weniger als der billigste Paketkauf (`0,80`), und nähme dem Arsenal jeden Kunden. Die Ladeströme (Schuss je Sekunde) aus [universelle Loadouts](universal-loadouts.md) §4.5 bleiben. Der Ausstatter berechnet die Erstfüllung einer neu gekauften Waffe. Stationstürme und Stationsverteidigung bleiben unbegrenzt versorgt und verbrauchen keine Güter.

## 4. Rezepte

### 4.1 Regeln

- Ein Lauf reserviert alle Inputs atomar, dauert `s` Sekunden und braucht `E/s`. Linien: **S 16 / M 24 / L 32 E/s**. Eine Linie nimmt jedes Rezept ihrer Station und Liniengruppe (5.4), dessen `E/s` in ihre Klasse passt.
- Eine Linie läuft nur, solange der Ausgangsbestand unter dem Zielbestand liegt. So entsteht trotz freier Kapazität keine Schwemme.
- Verarbeitungskosten: `0,01` Credit je Energieeinheit.
- Basispreis: `(Inputwert + Energiekosten) / Ausbeute × Faktor`, aufgerundet (ab 100 auf 5er, ab 1000 auf 10er). Faktor Raffinat/Zwischenprodukt `1,6`, Bauteil/Endprodukt/Munition/Modul `1,5`, Luxus `2,0`.
- Jedes Rezept bleibt im schlechtesten Fall im Plus: Inputs zum höchsten Ankaufspreis (`1,175 × base`), Ausgang zum niedrigsten Verkaufspreis (`0,795 × base`).
- Mengen sind abstrakte Spieleinheiten ohne Massenerhaltung.

### 4.2 Wichtigste Ketten

```text
ore ─► alloy ─► structure ─┐
silicate ─► silicon ─► wafer ─► electronics ─┼─► Module, Waffen
gas ─► fuel ─► power_cell ─┘
alloy + polymer ─► hull_plate ┐
structure ────────────────────┴─► hull_section ─► Schiff, Station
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

Die 24 Munitionsrezepte des Arsenals stehen mit Zeit, Energie und Preis in der Munitionstabelle in 3.2.

<!-- gen:recipes-refinery -->
| Raffinerie | Eingänge | s | E/s |
|---|---|---:|---:|
| 1 `alloy` | 2 `ore` | 20 | 16 |
| 1 `alloy` | 3 `salvage` | 30 | 16 |
| 2 `water` | 4 `ice` | 20 | 24 |
| 1 `silicon` | 2 `silicate` | 30 | 18 |
| 1 `fuel` | 2 `gas` | 30 | 18 |
| 1 `coolant` | 1 `water`, 1 `gas` | 20 | 14 |
| 1 `hull_plate` | 2 `alloy`, 1 `polymer` | 40 | 20 |
<!-- /gen -->

<!-- gen:recipes-chemistry -->
| Chemiewerk | Eingänge | s | E/s |
|---|---|---:|---:|
| 1 `polymer` | 2 `gas`, 1 `water` | 30 | 16 |
| 2 `nutrients` | 1 `gas`, 1 `water` | 20 | 12 |
| 2 `propellant` | 1 `fuel`, 1 `polymer` | 30 | 20 |
| 1 `bio_extract` | 3 `herbs`, 1 `water` | 40 | 16 |
<!-- /gen -->

<!-- gen:recipes-farm -->
| Farm | Eingänge | s | E/s |
|---|---|---:|---:|
| 3 `crops` | 1 `water`, 1 `nutrients` | 60 | 10 |
| 2 `fiber` | 1 `water`, 1 `nutrients` | 60 | 10 |
| 2 `herbs` | 1 `water`, 1 `nutrients` | 80 | 12 |
| 3 `food` | 2 `crops`, 1 `water` | 40 | 10 |
<!-- /gen -->

<!-- gen:recipes-electronics -->
| Elektronikwerk | Eingänge | s | E/s |
|---|---|---:|---:|
| 2 `wafer` | 1 `silicon`, 1 `water` | 40 | 24 |
| 1 `optics` | 1 `crystal_raw`, 1 `silicon` | 50 | 24 |
| 1 `electronics` | 2 `wafer`, 1 `alloy`, 1 `polymer` | 40 | 24 |
| 1 `sensor_unit` | 1 `electronics`, 1 `optics` | 50 | 24 |
<!-- /gen -->

<!-- gen:recipes-industry -->
| Industriewerk | Eingänge | s | E/s |
|---|---|---:|---:|
| 1 `structure` | 2 `alloy` | 30 | 16 |
| 1 `power_cell` | 1 `fuel`, 1 `alloy` | 30 | 20 |
| 2 `repair_kit` | 1 `structure`, 1 `electronics`, 1 `polymer` | 60 | 24 |
<!-- /gen -->

<!-- gen:recipes-shipyard -->
| Werft | Eingänge | s | E/s |
|---|---|---:|---:|
| 1 `hull_section` | 2 `structure`, 2 `hull_plate` | 120 | 32 |
<!-- /gen -->

<!-- gen:recipes-manufactory -->
| Manufaktur | Eingänge | s | E/s |
|---|---|---:|---:|
| 2 `mash` | 3 `crops`, 1 `water` | 100 | 8 |
| 1 `spirits` | 2 `mash`, 1 `polymer` | 200 | 8 |
| 2 `textile` | 3 `fiber`, 1 `polymer` | 60 | 16 |
| 1 `fashion` | 2 `textile`, 1 `herbs` | 100 | 16 |
| 2 `delicacies` | 2 `crops`, 2 `herbs`, 1 `water` | 80 | 12 |
| 2 `perfume` | 1 `bio_extract`, 1 `polymer`, 1 `water` | 80 | 12 |
| 1 `gemstone` | 2 `crystal_raw` | 80 | 16 |
| 1 `jewelry` | 1 `gemstone`, 1 `alloy` | 150 | 24 |
| 1 `holo_art` | 1 `optics`, 1 `electronics` | 120 | 24 |
<!-- /gen -->

<!-- gen:recipes-habitat -->
| Habitat | Eingänge | s | E/s |
|---|---|---:|---:|
| 4 `medicine` | 1 `bio_extract`, 1 `polymer`, 1 `water` | 80 | 16 |
<!-- /gen -->

### 4.4 Module und Waffen

**Zutaten:** `St` = `structure`, `El` = `electronics`, `Ez` = `power_cell`, `Se` = `sensor_unit`, `Op` = `optics`, `Km` = `coolant`, `Rs` = `hull_section`. Der Familienname ist der Gruppenname der Modul-ID im Code (`module.<familie>.<variante>.<s|m|l>`); `pulse_turret` ist „Turret Pulse 1“, `mining_beam_turret` ist „Mining Beam 1-T“.

- **Waffen S und M** entsprechen [Stationsdesign](station-design.md), Abschnitt 4. Autokanone, Schwarmwerfer, Torpedorohr und Minenwerfer sind neu.
- **L:** Waffen doppelte M-Zutaten, Module vierfache S-Zutaten; jeweils dreifache S-Zeit. M dauert 1,5-mal so lang wie S. Schwarmwerfer gibt es nur in S und M, das Torpedorohr nur in L.
- **Varianten** einer Waffe kosten wie die Grundform (**angenommen, änderbar**). Sie unterscheiden sich über ihre Munition.
- **Bau L** an der Werft bedeutet Montage; hergestellt werden L-Teile an derselben Station wie S und M.
- **Als Fracht:** Masse = Modulmasse, Volumen = Masse / 4, Lager `secure`. Kampfwaffen sind `restricted`. Ein verkauftes Modul ist leer: Magazininhalt wird nicht erstattet.
- **Ohne Definition im Code:** `mining`, `survey`, `transfer`, `construction`, `hangar`, `utility` sind heute U-Ausrüstung (`Utility`) oder Konzept; ihre Rezepte hängen vorerst nur an der Familie.

**Arsenal**

<!-- gen:modules-arsenal -->
| Familie | Name | Zutaten kleinste Größe | Preis S / M / L | Masse S / M / L | s | E/s |
|---|---|---|---:|---:|---:|---:|
| `pulse_laser` | Pulslaser fest | S: 1 St·1 El | 795 / 1580 / 3150 | 40 / 90 / 160 | 80 | 24 |
| `pulse_turret` | Pulslaser Turm | S: 2 St·1 El | 985 / 1770 / 3530 | 70 / 120 / 200 | 80 | 24 |
| `defense_pulse` | Defense Pulse | S: 1 St·2 El·1 Ez | 1560 / 2520 / 5030 | 70 / 110 / 180 | 80 | 24 |
| `point_defense` | Punktverteidigung | S: 1 St·2 El | 1380 / 2160 / 4310 | 40 / 80 / 150 | 80 | 24 |
| `missile` | Lenkraketenwerfer | S: 2 St·2 El | 1560 / 2340 / 4680 | 45 / 90 / 160 | 80 | 24 |
| `heavy_laser` | Schwerer Laser | S: 2 St·2 El·2 Ez | 1920 / 3070 / 6140 | 70 / 140 / 240 | 80 | 24 |
| `railgun` | Railkanone | S: 3 St·1 El | 1170 / 2140 / 4280 | 100 / 180 / 320 | 80 | 24 |
| `autocannon` | Autokanone fest | S: 2 St·1 El | 985 / 1950 / 3900 | 50 / 100 / 170 | 80 | 24 |
| `autocannon_turret` | Autokanone Turm | S: 3 St·1 El | 1170 / 2140 / 4280 | 80 / 130 / 220 | 80 | 24 |
| `swarm` | Schwarmwerfer | S: 2 St·2 El | 1560 / 2340 / – | 45 / 90 / – | 80 | 24 |
| `torpedo` | Torpedorohr | L: 10 St·4 El·2 Ez | – / – / 4640 | – / – / 200 | 240 | 24 |
| `mine` | Minenwerfer | S: 3 St·1 El | 1170 / 2140 / 4280 | 60 / 110 / 180 | 80 | 24 |
<!-- /gen -->

**Industriewerk**

<!-- gen:modules-industry -->
| Familie | Name | Zutaten kleinste Größe | Preis S / M / L | Masse S / M / L | s | E/s |
|---|---|---|---:|---:|---:|---:|
| `mining_beam` | Bergbaustrahl fest | S: 1 St·1 El·1 Ez | 975 / 1940 / 3870 | 35 / 70 / 140 | 80 | 24 |
| `mining_beam_turret` | Bergbaustrahl Turm | S: 2 St·1 El·1 Ez | 1170 / 2130 / 4250 | 55 / 90 / 160 | 80 | 24 |
| `engine` | Triebwerk | S: 3 St·2 El·2 Ez | 2150 / 4270 / 8530 | 90 / 120 / 180 | 150 | 32 |
| `cargo` | Frachtraum | S: 2 St | 400 / 785 / 1570 | 20 / 40 / 120 | 60 | 24 |
| `mining` | Bergbaumodul (U) | S: 1 St·1 El·1 Op | 1000 / 1980 / 3950 | 30 / 60 / 120 | 100 | 24 |
<!-- /gen -->

**Elektronikwerk**

<!-- gen:modules-electronics -->
| Familie | Name | Zutaten kleinste Größe | Preis S / M / L | Masse S / M / L | s | E/s |
|---|---|---|---:|---:|---:|---:|
| `capacitor` | Kondensator | S: 1 St·2 El·2 Km | 1580 / 3140 / 6270 | 40 / 60 / 100 | 100 | 24 |
| `survey` | Vermessung | S: 1 St·1 El·1 Se | 2000 / 3970 / 7940 | 25 / 50 / 100 | 100 | 24 |
| `transfer` | Transfer | S: 2 St·1 El·1 Ez | 1170 / 2320 / 4640 | 30 / 60 / 120 | 100 | 24 |
| `utility` | Spezialmodul | S: 1 St·2 El | 1380 / 2730 / 5460 | 20 / 40 / 80 | 80 | 24 |
<!-- /gen -->

**Werft**

<!-- gen:modules-shipyard -->
| Familie | Name | Zutaten kleinste Größe | Preis S / M / L | Masse S / M / L | s | E/s |
|---|---|---|---:|---:|---:|---:|
| `production` | Produktion | S: 4 St·2 El·1 Ez | 2160 / 4280 / 8560 | 80 / 120 / 160 | 150 | 32 |
| `repair` | Reparatur | S: 2 St·1 El·1 Se | 2200 / 4370 / 8730 | 45 / 90 / 180 | 100 | 32 |
| `construction` | Konstruktion | S: 4 St·2 El·2 Ez | 2370 / 4680 / 9350 | 70 / 140 / 280 | 200 | 32 |
| `hangar` | Hangar | S: 1 El·1 Ez·2 Rs | 4660 / 9240 / 18470 | 80 / 160 / 320 | 300 | 32 |
<!-- /gen -->

**Reaktoren** (Industriewerk) ersetzen den früheren Generator. Ein Reaktor braucht von `structure`, `electronics`, `power_cell` und `coolant` je dieselbe Anzahl: `max(1, round(Masse / 35))`, mit der Masse aus [Reaktoren](reactors.md) samt Variantenfaktor. `E/s` ist `32`. Die Modul-ID ist `module.reactor.<variante>.<stufe>`. Zelle: Anzahl · Preis.

<!-- gen:reactors -->
| Stufe | Größe | s | Standard: Anzahl · Preis | Hochleistung | Leicht |
|---:|---|---:|---:|---:|---:|
| 1 | S | 150 | 1 · 1120 | 2 · 2160 | 1 · 1120 |
| 2 | S | 150 | 2 · 2160 | 2 · 2160 | 1 · 1120 |
| 3 | S | 150 | 2 · 2160 | 3 · 3210 | 1 · 1120 |
| 4 | M | 225 | 2 · 2200 | 4 · 4290 | 1 · 1160 |
| 5 | M | 225 | 3 · 3240 | 4 · 4290 | 2 · 2200 |
| 6 | M | 225 | 3 · 3240 | 5 · 5330 | 2 · 2200 |
| 7 | M | 225 | 4 · 4290 | 5 · 5330 | 2 · 2200 |
| 8 | L | 450 | 4 · 4400 | 6 · 6480 | 3 · 3350 |
| 9 | L | 450 | 5 · 5440 | 8 · 8570 | 3 · 3350 |
| 10 | L | 450 | 6 · 6480 | 9 · 9620 | 3 · 3350 |
<!-- /gen -->

## 5. Stationen

### 5.1 Wer stellt was her

Güterarten wie in Prinzip 6 gezählt. Der Wert gilt für den Referenzsektor aus 5.3.

<!-- gen:stations -->
| Station | Güterarten | Anteil Güter | Wert je Stunde | Anteil Wert |
|---|---:|---:|---:|---:|
| Arsenal | 11 | 20 % | 40 426 | 17 % |
| Manufaktur | 9 | 16 % | 23 900 | 10 % |
| Elektronikwerk | 8 | 14 % | 39 057 | 16 % |
| Industriewerk | 8 | 14 % | 22 593 | 9 % |
| Raffinerie | 6 | 11 % | 46 008 | 19 % |
| Werft | 5 | 9 % | 23 516 | 10 % |
| Chemiewerk | 4 | 7 % | 23 695 | 10 % |
| Farm | 4 | 7 % | 21 011 | 9 % |
| Habitat | 1 | 2 % | 3 600 | 1 % |
| **Summe** | **56** |  | **243 807** |  |
<!-- /gen -->

Dazu 6 Rohstoffe aus Förderschiffen und Wracks. Börse, Handelszentrum, Depot, Ausstatter, Forschung, Wache und Hauptquartiere stellen nichts her.

<!-- gen:inputs -->
| Station | Eingänge | Ausgänge |
|---|---|---|
| Raffinerie | `ore`, `salvage`, `ice`, `silicate`, `gas`, `water`, `alloy`, `polymer` | `alloy`, `water`, `silicon`, `fuel`, `coolant`, `hull_plate` |
| Chemiewerk | `gas`, `water`, `fuel`, `polymer`, `herbs` | `polymer`, `nutrients`, `propellant`, `bio_extract` |
| Farm | `water`, `nutrients`, `crops` | `crops`, `fiber`, `herbs`, `food` |
| Elektronikwerk | `silicon`, `water`, `crystal_raw`, `wafer`, `alloy`, `polymer`, `electronics`, `optics`, `structure`, `coolant`, `sensor_unit`, `power_cell` | `wafer`, `optics`, `electronics`, `sensor_unit`, Module `capacitor`, Module `survey`, Module `transfer`, Module `utility` |
| Industriewerk | `alloy`, `fuel`, `structure`, `electronics`, `polymer`, `power_cell`, `optics`, `coolant` | `structure`, `power_cell`, `repair_kit`, Module `mining_beam`, Module `mining_beam_turret`, Module `engine`, Module `cargo`, Module `mining`, Module `reactor` |
| Werft | `structure`, `hull_plate`, `electronics`, `power_cell`, `sensor_unit`, `hull_section` | `hull_section`, Module `production`, Module `repair`, Module `construction`, Module `hangar` |
| Arsenal | `alloy`, `propellant`, `power_cell`, `structure`, `electronics`, `sensor_unit`, `polymer`, `ore` | 24 Munitionssorten, Module `pulse_laser`, Module `pulse_turret`, Module `defense_pulse`, Module `point_defense`, Module `missile`, Module `heavy_laser`, Module `railgun`, Module `autocannon`, Module `autocannon_turret`, Module `swarm`, Module `torpedo`, Module `mine` |
| Manufaktur | `crops`, `water`, `mash`, `polymer`, `fiber`, `textile`, `herbs`, `bio_extract`, `crystal_raw`, `gemstone`, `alloy`, `optics`, `electronics` | `mash`, `spirits`, `textile`, `fashion`, `delicacies`, `perfume`, `gemstone`, `jewelry`, `holo_art` |
| Habitat | `bio_extract`, `polymer`, `water` | `medicine` |
<!-- /gen -->

### 5.2 Neue Stationen

Die vier Stationen sind als Modelle gebaut und aufgestellt ([Stationsdesign](station-design.md) §11); Maße, Buchten und Kais gelten dort.

| | **Chemiewerk** | **Elektronikwerk** | **Arsenal** | **Manufaktur** |
|---|---|---|---|---|
| ID | `station.chemistry` | `station.electronics` | `station.arsenal` | `station.manufactory` |
| Kurzrolle | Polymer- und Biochemie | Chips, Optik, Sensorik | Waffen und Munition | Luxusgüter |
| Rolle | 4 (vorhanden) | 5 (vorhanden) | 11 (vorhanden) | **23 (neu)** |
| Buchten / Kais | 2 / 3 | 4 / 2 | 2 / 3 | 6 / 2 |
| Containerplätze / Projektoren | 8 / 4 | 8 / 2 | 8 / 2 | 6 / 2 |

- Die **Werft** hat 8 Containerplätze und 2 Projektoren.
- **Gebaute Modelle:** Die Raffinerie behält Gastanks und Gasarm. Der Munitionsbunker des Industriewerks wird durch Ä1 zum Lager.

### 5.3 Referenzsektor: Wer verbraucht was

18 bemannte Standorte, je eine Station jeder Art; Mengen je Stunde Spielzeit (**angenommen, änderbar**: echte Stunden).

<!-- gen:demand -->
| Verbraucher | Menge je Stunde | Wert je Stunde |
|---|---|---:|
| Unterhalt | je Standort 1 `power_cell`, 1 `coolant`, 2 `water`, 2 `food`, 0,25 `repair_kit`; × 18 | 8 420 |
| Habitat, Bevölkerung | 150 `food`, 40 `water`, 16 `medicine`, 8 `spirits`, 10 `delicacies`, 3 `fashion`, 3 `perfume`, 1 `jewelry`, 1 `holo_art` | 25 830 |
| Beide Hauptquartiere | 2 `delicacies`, 2 `spirits`, 0,5 `jewelry`, 0,5 `holo_art`, 1 `perfume`, 0,5 `fashion` | 3 535 |
| Passagiere (Proviant) | 20 `food`, 3 `delicacies`, 2 `spirits` | 3 145 |
| Wache, Plattformen, Satelliten | 4 `medicine`, 4 `repair_kit`, 4 `power_cell` | 3 020 |
| Gefechte (Munition) | 2 Referenzgefechte, 286 Pakete aller 24 Sorten (Tabelle in 3.2) | 36 829 |
| Forschung | 3 `sensor_unit`, 2 `optics`, 3 `electronics`, 1 `gemstone` | 3 920 |
| Schiffbau und Ersatz | Schiffe 0,5 S, 0,25 M, 0,1 L, 0,02 XL; 0,1 Satelliten, 0,02 Stationen (zusammen 16 `hull_section`, 20 `structure`, 10 `electronics`, 7 `power_cell`); je Modulfamilie und Größe 0,1 S, 0,05 M, 0,02 L | 37 456 |
| **Summe** |  | **122 154** |
<!-- /gen -->

- **Schiffbau und Ersatz** braucht das Material aus [Fixwerte der Schiffe](ship-stats.md) (`build_costs.rs`), dazu Stationen nach 5.7 und Ersatzmodule.
- **Gefechte:** Ein Referenzgefecht verschießt rund 4 Autokanonenmagazine der Größe M, 1,5 Magazine Panzerbrecher, 2 Railkanonen-, gut 1 Lenkraketen- und gut 1 Schwarmmagazin, dazu Torpedos, Minen, Punktverteidigung und Täuschkörper, verteilt auf alle 24 Sorten.
- **Forschung** setzt Güter und Vermessungsdaten in Freischaltungen um.
- **Module** verlassen den Markt durch Einbau und gehen mit zerstörten Schiffen verloren.
- **Wracks:** Ein zerstörtes Objekt liefert höchstens 30 % seines Basiswerts als `salvage` oder eine geborgene Modulinstanz, nie beides. Die daraus gewonnene Legierung ist weniger als 55 % des verlorenen Werts wert.

### 5.4 Linien und Versorgungsverhältnisse

Jede Station hat feste **Liniengruppen**. Die Anzahl ist so gewählt, dass im Referenzsektor keine Gruppe über `80 %` läuft und jeder Erzeuger seine Abnehmer mit Reserve deckt. Volllast = alle Linien beschäftigt, im Rezeptmix des Referenzsektors.

<!-- gen:lines -->
| Station | Liniengruppe | Linien | Volllast je Stunde | Auslastung Referenz |
|---|---|---|---|---:|
| Raffinerie | Erz/Schrott → Legierung | 6 × S | 1 080 `alloy` | 37 % |
| Raffinerie | Eis → Wasser | 4 × M | 1 440 `water` | 36 % |
| Raffinerie | Silizium, Treibstoff | 3 × M | 165 `silicon` + 195 `fuel` | 39 % |
| Raffinerie | Kühlmittel | 1 × S | 180 `coolant` | 11 % |
| Raffinerie | Panzerplatte | 3 × M | 270 `hull_plate` | 12 % |
| Chemiewerk | Polymer | 3 × S | 360 `polymer` | 40 % |
| Chemiewerk | Nährlösung | 2 × S | 720 `nutrients` | 12 % |
| Chemiewerk | Treibladung | 2 × M | 480 `propellant` | 14 % |
| Chemiewerk | Bio-Extrakt | 1 × S | 90 `bio_extract` | 8 % |
| Farm | Feldfrucht | 4 × S | 720 `crops` | 26 % |
| Farm | Faser, Kräuter | 2 × S | 40 `fiber` + 150 `herbs` | 26 % |
| Farm | Küche | 1 × S | 270 `food` | 76 % |
| Elektronikwerk | Wafer | 2 × M | 360 `wafer` | 27 % |
| Elektronikwerk | Optik, Sensoreinheit | 1 × M | 40 `optics` + 32 `sensor_unit` | 42 % |
| Elektronikwerk | Elektronik | 2 × M | 180 `electronics` | 27 % |
| Elektronikwerk | Module | 1 × M | 27 Module | 2 % |
| Industriewerk | Strukturteil | 3 × S | 360 `structure` | 26 % |
| Industriewerk | Energiezelle | 1 × M | 120 `power_cell` | 36 % |
| Industriewerk | Reparatursatz | 1 × M | 120 `repair_kit` | 7 % |
| Industriewerk | Module | 1 × L | 25 Module | 4 % |
| Werft | Rumpfsektion | 3 × L | 90 `hull_section` | 18 % |
| Werft | Module | 1 × L | 14 Module | 5 % |
| Arsenal | Munition | 4 × L | 1 087 Pakete | 26 % |
| Arsenal | Waffen | 1 × M | 33 Module | 6 % |
| Manufaktur | Maische, Edelbrand | 2 × S | 48 `mash` + 24 `spirits` | 50 % |
| Manufaktur | Gewebe, Mode | 1 × S | 45 `textile` + 22 `fashion` | 16 % |
| Manufaktur | Küche | 1 × S | 71 `delicacies` + 19 `perfume` | 21 % |
| Manufaktur | Schliffstein, Schmuck, Holo-Kunst | 1 × M | 15 `gemstone` + 9 `jewelry` + 9 `holo_art` | 17 % |
| Habitat | Medikamente | 1 × S | 180 `medicine` | 11 % |
<!-- /gen -->

**Eine Station X versorgt N Stationen Y.** „Bei Volllast beider“ ist der strenge Fall: Jede Linie von X und jede Linie von Y läuft. „Im Referenzbetrieb“ rechnet mit dem, was Y im Referenzsektor tatsächlich verbraucht. Die Spalten gelten je Gut einzeln; eine Raffinerie versorgt Farm, Chemiewerk, Elektronikwerk, Habitat und Unterhalt zugleich aus demselben Wasser.

<!-- gen:supply -->
| Eine Station | liefert | an | Volllast/h | Bedarf Abnehmer im Referenzbetrieb/h | N bei Volllast beider | N im Referenzbetrieb |
|---|---|---|---:|---:|---:|---:|
| 1 Raffinerie | Wasser | Farm | 1 440 | 156 | 3,4 | 9,2 |
| 1 Raffinerie | Wasser | Chemiewerk | 1 440 | 194 | 1,8 | 7,4 |
| 1 Raffinerie | Wasser | Elektronikwerk | 1 440 | 48 | 8,0 | 30,1 |
| 1 Raffinerie | Legierung | Industriewerk | 1 080 | 228 | 1,3 | 4,7 |
| 1 Raffinerie | Legierung | Elektronikwerk | 1 080 | 48 | 6,0 | 22,6 |
| 1 Raffinerie | Legierung | Arsenal | 1 080 | 58 | 4,9 | 18,5 |
| 1 Raffinerie | Panzerplatte | Werft | 270 | 33 | 1,5 | 8,3 |
| 1 Chemiewerk | Nährlösung | Farm | 720 | 88 | 2,1 | 8,2 |
| 1 Chemiewerk | Polymer | Raffinerie | 360 | 33 | 1,3 | 11,1 |
| 1 Chemiewerk | Polymer | Elektronikwerk | 360 | 48 | 2,0 | 7,5 |
| 1 Chemiewerk | Treibladung | Arsenal | 480 | 67 | 1,9 | 7,1 |
| 1 Farm | Feldfrucht | Manufaktur | 720 | 51 | 5,0 | 14,1 |
| 1 Farm | Nahrung | Habitat, Bevölkerung | 270 | 150 | – | 1,8 |
| 1 Elektronikwerk | Elektronik | Arsenal | 180 | 10 | 1,9 | 17,7 |
| 1 Elektronikwerk | Elektronik | Industriewerk | 180 | 6 | 1,7 | 29,6 |
| 1 Industriewerk | Strukturteil | Werft | 360 | 35 | 1,5 | 10,2 |
| 1 Industriewerk | Energiezelle | Unterhalt | 120 | 18 | – | 6,7 |
| 1 Werft | Rumpfsektion | Schiffbau und Ersatz | 90 | 16 | – | 5,7 |
| 1 Habitat | Medikamente | Habitat, Bevölkerung | 180 | 16 | – | 11,2 |
<!-- /gen -->

**Fabrikenergie:** Die Stationsreaktoren sind nur für die Türme ausgelegt ([Reaktoren](reactors.md) §5). Produktionslinien bekommen einen eigenen Fabrikreaktor; `E/s` des Rezepts enthält den Bedarf der Linie, es kommt nichts hinzu (**angenommen, änderbar**).

<!-- gen:energy -->
| Station | Linien | Fabrikenergie bei Volllast (E/s) |
|---|---:|---:|
| Raffinerie | 17 | 320 |
| Chemiewerk | 8 | 128 |
| Farm | 7 | 74 |
| Elektronikwerk | 6 | 144 |
| Industriewerk | 6 | 124 |
| Werft | 4 | 128 |
| Arsenal | 5 | 152 |
| Manufaktur | 5 | 68 |
| Habitat | 1 | 16 |
<!-- /gen -->

### 5.5 Rohstoffnachschub

Ein Dachs oder Pelikan trägt `60` Volumen (zwei kleine Container), eine Fahrt zur Börse am Feld dauert `5` Minuten. Ein Dachs deckt damit genau eine Erzlinie der Raffinerie (`360` Erz je Stunde).

<!-- gen:raw -->
| Rohstoff | Bedarf/h | Volumen/h | Fahrten/h | Schiff |
|---|---:|---:|---:|---|
| Erz | 814 | 1 628 | 27,1 | Dachs |
| Eis | 1 039 | 2 079 | 34,6 | Dachs |
| Silikat | 130 | 260 | 4,3 | Dachs |
| Rohkristall | 22 | 22 | 0,4 | Dachs |
| Rohgas | 502 | 1 004 | 16,7 | Pelikan |
| **Flotte Dachs** |  |  | **66,5** | **6 Schiffe** |
| **Flotte Pelikan** |  |  | **16,7** | **2 Schiffe** |
<!-- /gen -->

Den Transport von der Börse zur Raffinerie übernehmen große Frachter (Holk, `800` Volumen mit Containern und Rumpf).

### 5.6 Munition im Gefecht

Das Arsenal hält zwei Stunden Referenzbedarf vor. Nach einem Gefecht fertigen die vier Munitionslinien den Verbrauch nach.

<!-- gen:ammo-supply -->
| Frage | Ergebnis |
|---|---:|
| Ein Referenzgefecht nachfertigen | 7,9 min auf 4 Linien |
| Zielbestand des Arsenals (2 h Referenz) | 4 Gefechte sofort lieferbar |
| Gefechte je Stunde bei Volllast | 8 |
| Munitionswert je Gefecht | 18 415 |
| Eine Linie füllt: Autokanone M (300 Schuss) | 60 Magazine je Stunde |
| Eine Linie füllt: Lenkraketen M (8) | 18 Magazine je Stunde |
| Eine Linie füllt: Schwarm M (8) | 22 Magazine je Stunde |
| Eine Linie füllt: Railkanone M (24) | 40 Magazine je Stunde |
| Eine Linie füllt: Torpedorohr L (3) | 15 Magazine je Stunde |
| Eine Linie füllt: Punktverteidigung M (120) | 300 Magazine je Stunde |
<!-- /gen -->

Dauerfeuer über das Referenzgefecht hinaus leert das Lager; dann wird Munition knapp und teuer. Das ist gewollt.

### 5.7 Baumaterial: Menge und Zeit

„Material ab leerem Lager“ ist die Zeit der langsamsten Liniengruppe der ganzen Kette vom Rohstoff an, wenn alle Gruppen gleichzeitig arbeiten. Transport und Vorlauf kommen dazu. „Schürffahrten“ zu je `60` Volumen: Die acht Förderschiffe schaffen `96` Fahrten je Stunde, für eine Station also rund 45 Minuten. Mit den Zielbeständen (2 Stunden Referenzbedarf) liegt das Material für S- und M-Schiffe normalerweise am Lager.

**Schiffe**

<!-- gen:build-ships -->
| Objekt | Rs / St / El / Ez | Warenwert | Rohstoffvolumen | Schürffahrten | Material ab leerem Lager (min) | Engpass | Bauzeit s |
|---|---|---:|---:|---:|---:|---|---:|
| Sperber | 7 / 9 / 6 / 4 | 12 665 | 560 | 10 | 5 | Werft: Rumpfsektion | 30 |
| Depesche | 8 / 10 / 6 / 4 | 14 040 | 616 | 11 | 5 | Werft: Rumpfsektion | 30 |
| Lotse | 9 / 11 / 6 / 4 | 15 415 | 672 | 12 | 6 | Werft: Rumpfsektion | 30 |
| Schwalbe | 10 / 12 / 6 / 4 | 16 790 | 728 | 13 | 7 | Werft: Rumpfsektion | 30 |
| Libelle | 11 / 14 / 6 / 4 | 18 290 | 792 | 14 | 7 | Werft: Rumpfsektion | 30 |
| Maulwurf | 12 / 15 / 6 / 4 | 19 665 | 848 | 15 | 8 | Werft: Rumpfsektion | 30 |
| Storch | 13 / 16 / 6 / 4 | 21 040 | 904 | 16 | 9 | Werft: Rumpfsektion | 30 |
| Habicht | 13 / 17 / 6 / 4 | 21 165 | 912 | 16 | 9 | Werft: Rumpfsektion | 30 |
| Kompass | 14 / 18 / 6 / 4 | 22 540 | 968 | 17 | 9 | Werft: Rumpfsektion | 30 |
| Hornisse | 10 / 12 / 12 / 8 | 19 580 | 880 | 15 | 7 | Raffinerie: Erz/Schrott → Legierung | 60 |
| Passat | 17 / 21 / 12 / 8 | 29 455 | 1 288 | 22 | 11 | Werft: Rumpfsektion | 60 |
| Dachs | 17 / 22 / 12 / 8 | 29 580 | 1 296 | 22 | 11 | Werft: Rumpfsektion | 60 |
| Pelikan | 17 / 22 / 12 / 8 | 29 580 | 1 296 | 22 | 11 | Werft: Rumpfsektion | 60 |
| Kranich | 18 / 23 / 12 / 8 | 30 955 | 1 352 | 23 | 12 | Werft: Rumpfsektion | 60 |
| Kogge | 19 / 24 / 12 / 8 | 32 330 | 1 408 | 24 | 13 | Werft: Rumpfsektion | 60 |
| Meridian | 20 / 25 / 12 / 8 | 33 705 | 1 464 | 25 | 13 | Werft: Rumpfsektion | 60 |
| Biber | 21 / 26 / 12 / 8 | 35 080 | 1 520 | 26 | 14 | Werft: Rumpfsektion | 60 |
| Amboss | 24 / 30 / 12 / 8 | 39 330 | 1 696 | 29 | 16 | Werft: Rumpfsektion | 60 |
| Holk | 25 / 32 / 24 / 16 | 46 410 | 2 064 | 35 | 17 | Raffinerie: Erz/Schrott → Legierung | 120 |
| Zisterne | 28 / 35 / 24 / 16 | 50 535 | 2 232 | 38 | 19 | Werft: Rumpfsektion | 120 |
| Galeone | 31 / 39 / 24 / 16 | 54 785 | 2 408 | 41 | 21 | Werft: Rumpfsektion | 120 |
| Albatros | 31 / 39 / 24 / 16 | 54 785 | 2 408 | 41 | 21 | Werft: Rumpfsektion | 120 |
| Horizont | 39 / 49 / 24 / 16 | 66 035 | 2 872 | 48 | 26 | Werft: Rumpfsektion | 120 |
| Polier | 60 / 75 / 48 / 32 | 106 695 | 4 696 | 79 | 40 | Werft: Rumpfsektion | 240 |
| Seeadler | 62 / 77 / 48 / 32 | 109 445 | 4 808 | 81 | 41 | Werft: Rumpfsektion | 240 |
| Horst | 90 / 113 / 72 / 48 | 160 105 | 7 048 | 118 | 60 | Werft: Rumpfsektion | 240 |
<!-- /gen -->

**Stationen, Plattformen, Satelliten**

<!-- gen:build-structures -->
| Objekt | Rs / St / El / Ez | Warenwert | Rohstoffvolumen | Schürffahrten | Material ab leerem Lager (min) | Engpass | Bauzeit s |
|---|---|---:|---:|---:|---:|---|---:|
| Satellit | 3 / 4 / 4 / 2 | 6 030 | 272 | 5 | 2 | Raffinerie: Erz/Schrott → Legierung | 30 |
| Wachboje | 8 / 10 / 4 / 4 | 13 270 | 576 | 10 | 5 | Werft: Rumpfsektion | 45 |
| Bastion | 16 / 20 / 8 / 6 | 26 300 | 1 136 | 19 | 11 | Werft: Rumpfsektion | 90 |
| Zitadelle | 32 / 40 / 16 / 12 | 52 600 | 2 272 | 38 | 21 | Werft: Rumpfsektion | 180 |
| Station | 60 / 75 / 32 / 24 | 99 575 | 4 312 | 72 | 40 | Werft: Rumpfsektion | 300 |
| Wache/HQ | 100 / 125 / 56 / 40 | 166 985 | 7 240 | 121 | 67 | Werft: Rumpfsektion | 420 |
<!-- /gen -->

Eine Station braucht rund `1 000` Volumen Material, ein Horst rund `1 540`: zwei Holk-Fuhren.

### 5.8 Lager, Verbrauch und Auftragsbrett

**Freigegeben.** Keine Credits und keine Preise. Die Regeln und Zahlen dieses Abschnitts sind **angenommen, änderbar**.

**Lager.** Jede Station mit Terminal hat je Gut einen Bestand (heute `TerminalStocks`). Produziert werden nur Güter samt Munition. **Module und Reaktoren werden noch nicht gebaut**: Sie sind Instanzen und kommen mit dem Modulhandel. Fabrikenergie gilt als vorhanden (5.4).

| Bestand | Ziel | Bestellt wird |
|---|---|---|
| Eingang eines Rezepts, Bedarf eines Verbrauchers | `4 h` Verbrauch | unter `1 h` |
| Unterhalt | `12 h` | unter `1 h` |
| Fertiggüter im Handelszentrum | `4 h` (wie 6.1) | unter `1 h` |
| Ausgang eines Erzeugers | höher von `2 h` Verbrauch und einer Auftragsmenge, mindestens `5` | nie; die Linie steht am Ziel |
| Baulager der Werft | `32` `hull_section`, `40` `structure`, `20` `electronics`, `14` `power_cell` | wenn weniger da ist |

„Verbrauch“ ist der Verbrauch im Spiel (5.10). Güter, die im Spiel niemand laufend braucht (Panzerplatten, Rumpfsektionen), werden bis zum Ziel gefertigt und bleiben liegen, bis jemand baut. Der **Startbestand** jedes Postens liegt fest gestreut zwischen `1 h` und dem Ziel; so steht am Anfang keine Station, und die Aufträge entstehen nach und nach.

**Rohstoffe.** Schürfer liefern Erz, die vorhandenen Gas-Scoops von Pelikan und Libelle liefern Gas. Erz und Gas erhalten zusätzlich nur unter ihrer Nachbestellgrenze von `1 h` einen **festen Zufluss**. `ice`, `silicate` und `crystal_raw` kommen vorerst ohne eigene Quelle bis zum Ziel des Abnehmers herein; dafür fehlen noch Förderschiffe und Börse (5.5). Diese festen Zuflüsse widersprechen bewusst Prinzip 2, ersetzen aber nicht das bereits implementierte Gas-Sammeln. Menge im Spiel:

<!-- gen:inflow -->
| ID | Rohstoff | an | je Stunde |
|---|---|---|---:|
| `ore` | Erz | Raffinerie | 417 |
| `ore` | Erz | Arsenal | 13 |
| `ice` | Eis | Raffinerie | 1 144 |
| `silicate` | Silikat | Raffinerie | 116 |
| `gas` | Rohgas | Raffinerie | 150 |
| `gas` | Rohgas | Chemiewerk | 319 |
| `crystal_raw` | Rohkristall | Elektronikwerk | 18 |
| `crystal_raw` | Rohkristall | Manufaktur | 9 |
<!-- /gen -->

**Umgesetzt (Schritte 2 und 3)** in `crates/simulation/src/economy.rs` (Linien, Bedarf, Ziele) und `industry.rs` (Sekundentakt):

- Die Ziele eines Postens mit mehreren Zwecken addieren sich (Nahrung im Handelszentrum: Planet `4 h` und Unterhalt `12 h`).
- Ein Ausgang ist mindestens so groß wie die größte Auftragsmenge, die ein Abnehmer bestellen kann.
- Ein Rezepteingang, den niemand laufend braucht (Panzerplatten der Werft), hat als Ziel einen Container und als Grenze ein Viertel davon.
- Eine freie Linie nimmt das Rezept ihrer Gruppe mit dem kleinsten Anteil am Ziel, dessen Eingänge da sind; laufende Aufträge zählen mit. Das Schrott-Rezept der Raffinerie ruht, solange niemand `salvage` bringt.
- Die Werft fertigt Rumpfsektionen aus demselben Bestand, aus dem der Spieler baut.
- Der erste Takt legt von jedem Eingang und Ausgang, wo noch nichts liegt, den fest gestreuten Startbestand zwischen `1 h` und dem Ziel an (5.10). Nachträglich gebaute Stationen bekommen nichts.
- Zwei Schürfer im `HOME`-Sektor liefern an die Raffinerie und bauen nur ab, solange ihr Erz fehlt.

**Auftrag.** Ein Auftrag befördert **ein Gut, höchstens einen Großcontainer**, von einer Station zu einer anderen. Er steht an beiden: beim Absender als **Abholauftrag**, beim Empfänger als **Lieferauftrag**. Er hat Nummer, Gut, Menge, Von, Nach, Stand, Träger und Alter.

| Stand | Bedeutung | weiter, wenn |
|---|---|---|
| **wartet** | Der Absender hat die Ware noch nicht. | genug Bestand da ist |
| **bereit** | Die Menge ist reserviert. | ein Frachter oder der Spieler annimmt |
| **vergeben** | Ein Träger ist unterwegs zum Absender. | er geladen hat |
| **unterwegs** | Die Ware ist beim Träger. | der Empfänger sie einlagert |
| **geliefert** | Ware gebucht, Auftrag gelöscht. | – |

- **Auslöser:** Bestand plus alles, was in Aufträgen dorthin steht, unterschreitet die Bestellgrenze. Die Menge füllt bis zum Ziel auf, je Auftrag höchstens ein Container; was darüber liegt, wird ein weiterer Auftrag.
- **Dringlichkeit:** **dringend**, wenn Bestand und Unterwegsmenge weniger als eine halbe Stunde reichen, sonst **normal**. Reihenfolge: Dringlichkeit, dann kürzeste Reichweite, dann Alter, dann Nummer.
- **Reservierung:** Reservierte Ware zählt nicht mehr zum freien Bestand; weder eine Linie noch ein zweiter Auftrag nimmt sie. Reicht der Bestand nur teilweise, wird ein dringender Auftrag mit der vorhandenen Menge (mindestens ein Viertel) bereit, der Rest später neu bestellt.
- **Ein Posten, ein Ort:** Die Ware steht entweder im Bestand, in der Reservierung oder in einem Container. Nie doppelt.

| Abbruch | Folge |
|---|---|
| Träger fällt vor dem Laden aus, Spieler gibt zurück | Auftrag wird wieder **bereit** |
| Spieler lädt nicht innerhalb von `10 min` | ebenso |
| Träger zerstört oder Container weggenommen | Auftrag verfällt; die Ware bleibt im Container und ist Beute; der Empfänger bestellt neu |
| Absender zerstört | Auftrag verfällt mit der Reservierung |
| Empfänger zerstört | ungeladen: Reservierung zurück; geladen: der Träger bringt die Ware zurück |
| Umschlag nach `3 min` nicht gelungen (Zellen voll, Strahlen belegt) | ungeladen: wieder **bereit**; geladen: später neuer Versuch |

**Umgesetzt (Schritt 4)** in `orders.rs`, nach der Produktion derselben Sekunde:

- Bestellt wird nur, wenn der Erzeuger im selben Sektor steht. Ist ein Posten zu knapp für einen Auftrag, nehmen ihn die nachrangigen desselben Guts und Absenders nicht.
- Ohne Frachter im Sektor geht ein bereiter Auftrag von selbst **unterwegs** und kommt nach Strecke (`180 u/s`) plus `180 s` an.
- Einen nicht dringenden Auftrag lassen die Frachter `300 s` lang am Brett, damit der Spieler ihn annehmen kann ([orders.md](orders.md) §7).

**Spieler** (umgesetzt, Schritt 6). Angedockt oder im Fangfeld zeigt jede Station ihr Brett. Der Spieler nimmt einen **bereiten** Auftrag an, bekommt am Absender den gefüllten Container, bringt ihn zum Empfänger und wirft ihn dort ab. Gebucht wird beim Einlagern. Es gibt noch keinen Lohn.

### 5.9 Frachter

**Schiffe:** **alle Frachterklassen** können an **jedem** Frachtterminal tauschen. Kein Frachter belegt einen Liegeplatz: Er hält vor dem Terminal, und die Strahlen der Station tauschen die Container. Damit es passt, manövriert er (drehen, seitlich oder rückwärts setzen), ohne dass sich Hüllen berühren; reicht auch das nicht, liegt der Halteplatz weiter außen und die Strahlwege werden länger. Ausgeschlossen wird keine Klasse. Halteplatz und Zellenwege je Klasse und Station berechnet `haul_plan.rs`; ein Test prüft jede Kombination. NPC-Frachter tragen keine Kampfwaffen, nur Punktverteidigung.

Im Heimatsektor fahren zu Spielbeginn zwei **Koggen**, ein **Holk** und eine **Galeone** (`HOME_FREIGHTERS`). Die Rechnung darunter nimmt die Kogge als Maß.

**Anzahl** im Heimatsektor, dem einzigen mit Stationen:

<!-- gen:freight -->
| Frage | Ergebnis |
|---|---:|
| Lieferbeziehungen (Gut, von, nach) | 165 |
| Stationspaare | 69 |
| Frachtvolumen je Stunde | 1 970 |
| Aufträge (Container) je Stunde | 45 |
| Fahrten je Stunde | 25 |
| Mittlere Strecke einer Fahrt | 2 336 u |
| Dauer eines Umlaufs | 206 s |
| Fahrten je Frachter und Stunde | 17,5 |
| Frachter rechnerisch, ausgelastet zu 50 % | 3 |
| **Frachter (Kogge) im Heimatsektor**, mit Reserve | **4** |
<!-- /gen -->

Die Mengen sind klein: Alle Ketten zusammen bewegen rund `2 000` Volumen je Stunde. Die Zahl der Frachter bestimmen die vielen kleinen Aufträge, nicht das Volumen. Mehr Frachter machen den Verkehr sichtbarer, stehen dann aber häufiger.

**Umlauf** (eine Fahrt bedient ein Paar Absender–Empfänger, mit so vielen Aufträgen dieses Paars, wie der Frachter Plätze hat):

1. Auftrag nach der Reihenfolge aus 5.8 wählen und weitere desselben Paars dazunehmen.
2. Zum Absender fliegen (`180 u/s`, um die Stationen herum). Je Terminal tauscht ein Frachter zur Zeit; der nächste wartet davor.
3. Vor dem Frachttor drehen und langsam (`40 u/s`) an den Halteplatz setzen.
4. **Containertausch** (Wechselbrücke): Leercontainer wandern in die Zellen, gefüllte aus den Zellen an die Plätze des Frachters. Am Empfänger umgekehrt: voll abgeben, leer mitnehmen. Gebucht wird beim Einlagern.
5. Zurück vor das Tor und weiter. Ohne Auftrag beim Handelszentrum warten.

- Ein Frachter hat so viele Container wie Plätze. Jede Station hält bis zu zwei Leercontainer bereit, aber nur solange vier Zellen frei bleiben.
- Steht ein anderes Schiff im Weg, hält der Frachter an. Geht `180 s` lang nichts voran, gibt er den Umschlag auf.
- Der Flug läuft in allen Sektoren gleich. Nur der Containertausch ist im fremden Sektor eine Sache der Zeit (`90 s`), ohne Strahlen. Ein Sektorwechsel mitten im Tausch schließt ihn ab.
- Ein zerstörter Frachter: Seine geladenen Container treiben als Beute, die nicht geladenen Aufträge gehen ans Brett zurück, das Wrack bleibt in seinem Sektor. Nach `10 min` kommt ein Ersatz.

**NPC-Händler** (`NpcTrader`) sind noch keine Frachter: Sie steuern weiter die Prototyp-Stationen an, die kein Frachtterminal haben. Dafür braucht es eine Station mit Terminal und Bedarf in einem zweiten Sektor, Aufträge über Sektorgrenzen und die Fahrt durch die Jumpgates.

### 5.10 Handelszentrum als Endknoten am Planeten

**Freigegeben:** Ein Handelszentrum gibt es nur in Sektoren mit Planet (heute `HOME` und `AMBER`); anderswo lässt es sich nicht bauen. Es ist der **Endknoten** der Ketten: Es nimmt nur Lieferaufträge an, der Planet verbraucht seinen Bestand, und von dort geht nichts an andere Stationen.

Der Verbrauch ersetzt die Passagiere und, solange weder Schiffe noch Stationen Munition aus dem Lager verschießen, die Gefechte aus 5.3; dazu kommen Luxusgüter, Medikamente und Reparatursätze:

<!-- gen:planet -->
| ID | Gut | kommt aus | Verbrauch/h | Auftragsmenge | Wert/h |
|---|---|---|---:|---:|---:|
| `food` | Nahrung | Farm | 20 | 60 | 1 080 |
| `medicine` | Medikamente | Habitat | 30 | 90 | 5 400 |
| `repair_kit` | Reparatursatz | Industriewerk | 20 | 60 | 9 100 |
| `spirits` | Edelbrand | Manufaktur | 6 | 18 | 4 080 |
| `delicacies` | Delikatessen | Manufaktur | 10 | 30 | 2 350 |
| `perfume` | Parfüm | Manufaktur | 4 | 12 | 1 880 |
| `fashion` | Mode | Manufaktur | 4 | 12 | 3 960 |
| `jewelry` | Schmuck | Manufaktur | 2 | 6 | 780 |
| `holo_art` | Holo-Kunst | Manufaktur | 2 | 6 | 2 180 |
| 24 Sorten | Munition (Mengen wie „Bedarf/h“ in 3.2) | Arsenal | 286 | je Sorte | 36 829 |
| **Summe** |  |  |  |  | **67 639** |
<!-- /gen -->

**Warum nichts überläuft:** Jede Linie steht, sobald ihr Ausgang am Ziel ist, und bestellt wird nur, was unter der Grenze liegt. Der Planet bestimmt also, wie viel läuft, nicht wie viel sich staut. Ist sein Bestand leer, passiert nichts weiter. Mit diesem Verbrauch und dem der übrigen Stationen bleibt jede Liniengruppe unter `80 %`:

<!-- gen:game-lines -->
| Station | Auslastung je Liniengruppe im Spiel |
|---|---|
| Raffinerie | Erz/Schrott → Legierung 19 % · Eis → Wasser 40 % · Silizium, Treibstoff 34 % · Kühlmittel 10 % · Panzerplatte 0 % |
| Chemiewerk | Polymer 36 % · Nährlösung 17 % · Treibladung 14 % · Bio-Extrakt 18 % |
| Farm | Feldfrucht 29 % · Faser, Kräuter 53 % · Küche 76 % |
| Elektronikwerk | Wafer 22 % · Optik, Sensoreinheit 43 % · Elektronik 22 % |
| Industriewerk | Strukturteil 10 % · Energiezelle 27 % · Reparatursatz 24 % |
| Werft | Rumpfsektion 0 % |
| Arsenal | Munition 26 % |
| Manufaktur | Maische, Edelbrand 67 % · Gewebe, Mode 33 % · Küche 33 % · Schliffstein, Schmuck, Holo-Kunst 36 % |
| Habitat | Medikamente 28 % |
<!-- /gen -->

## 6. Handel (später)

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

<!-- gen:routes -->
| Gut | Einheiten | Volumen | Einkauf | Erlös | Gewinn |
|---|---:|---:|---:|---:|---:|
| `ore` Börse → Raffinerie, 6513 → 1628 | 1027 | 2 054 | 8 594 | 10 544 | 1 950 |
| `alloy` Raffinerie → Industriewerk, 801 → 911 | 323 | 484 | 11 070 | 13 399 | 2 329 |
| `food` Farm → Habitat, 412 → 600 | 184 | 184 | 9 076 | 10 958 | 1 882 |
| `electronics` Elektronikwerk → Arsenal, 96 → 41 | 22 | 22 | 7 249 | 8 884 | 1 635 |
| `spirits` Manufaktur → Habitat, 24 → 32 | 10 | 10 | 6 157 | 7 490 | 1 333 |
<!-- /gen -->

Massengut lastet große Frachter aus, hohe Stufen bringen je Frachtraum ein Vielfaches. Kleine Zielbestände und die begrenzte Nachfrage beschränken, wie oft sich eine Route wiederholen lässt. Jede Verarbeitungsstufe ist eine neue Route; wer die Kette entlang liefert, verdient mehrfach.

### 6.2 Marktrollen

| Station | kauft | verkauft | Besonderheit |
|---|---|---|---|
| **Rohstoffbörse** | Rohstoffe von Förderschiffen | Rohstoffe | fördert und verarbeitet nichts; großer Zielbestand, stabile Preise, Puffer für alle Rohstoffabnehmer |
| Produzenten | ihre Eingänge und Unterhalt | ihre Ausgänge | verkaufen nie Eingänge |
| Verbraucher (Habitat, Wache, Forschung, HQ) | ihren Bedarf | nichts | zahlen mehr als das Handelszentrum |
| **Handelszentrum** | Fertiggüter für den Planeten (5.10) | nichts an Stationen | nur in Planetsektoren, Endknoten; breitere Spanne, Direktlieferung lohnt mehr |
| Depot | `fuel`, `water`, `coolant`, `power_cell` | dieselben | Puffer, später Betankung |
| Ausstatter | Module, Munition, `repair_kit` | dieselben | Einbau S/M |
| Bergungsstation | Wracks | `salvage`, geborgene Module | |

Das Frachtterminal (Rolle 6) lagert und schlägt um, bildet aber keine Preise.

#### Warum die Rohstoffbörse am Feld liegt

```text
Feld ──kurz, sicher──▶ Rohstoffbörse ══lang, gefährlich, mit Geleit══▶ Raffinerie
```

- **Förderer:** Schürfer haben kleine Laderäume (Dachs `60` Volumen), dünne Hüllen und kein Geld für Geleitschutz. An der Börse verkaufen sie sofort, bekommen etwas weniger und bleiben dafür heil und nah an der Ader.
- **Transport:** Die Börse sammelt, bis sich eine große Fuhre lohnt. Dann fährt ein Frachter (Holk) im Geleit zur Raffinerie.
- **Standort der Raffinerie:** Öfen und Gastanks gehören nicht zwischen Trümmer. Sie steht näher an den Abnehmern und bedient mehrere Felder.
- **Lohnrechnung:** Der Schürfer verdient an der Börse weniger je Fahrt als an einer leeren Raffinerie (Richtwert für `30` Erz: `282` statt `348` Credits), spart aber den langen und gefährlichen Weg.

Dafür fehlt im Spiel noch:

1. **Lage:** Börse am Asteroidenfeld, Raffinerie weit entfernt, am besten hinter einem Jumpgate. Heute stehen beide rund `1370 u` vom Asteroiden.
2. **Gefahr:** Auf dem langen Weg gibt es noch keine Angreifer.
3. **NPCs:** Schürfer verkaufen heute im Nachbarsektor. Sie sollen an die Börse liefern, und NPC-Frachter übernehmen die lange Strecke.

### 6.3 Geld

- Jede Station hat endliche Credits. Reichen sie nicht, wird die ganze Bestellung abgelehnt.
- **Kreislauf:** Verbraucher erhalten je Stunde ein gedeckeltes Budget in Höhe ihres Referenzbedarfs zum Basispreis aus der Fraktionskasse (Rolle 19); Sektormaut fließt an das Sektor-HQ. Passagierproviant wird aus Passagierverträgen bezahlt, Schiffe und Stationen aus ihren Käufern.
- **Rückfluss:** Überschüsse von Stationen und NPC-Schiffen über ihrem Kassendeckel fließen in die Fraktionskasse.
- **Obergrenze:** Die Startmenge `M0` ist fest. Credits entstehen sonst nirgends. Fällt die umlaufende Menge ohne das Guthaben des Spielers unter `0,8 M0`, gibt die Fraktionskasse neue Credits aus, **bis insgesamt höchstens `2 M0` im Spiel sind**. Danach werden die Budgets anteilig gekürzt. Hortet der Spieler, bremst das die Wirtschaft, bis er wieder kauft (Schiffe, Module, Munition, Reparatur).
- NPC-Händler nutzen dieselben Angebote und Kredite; unendliche Kaufaufträge gibt es nicht.

Überschuss je Erzeuger im Referenzsektor zum Basispreis; jeder deckt seinen Unterhalt:

<!-- gen:money -->
| Station | Erlös/h | Einkauf/h | Unterhalt/h | Überschuss/h |
|---|---:|---:|---:|---:|
| Raffinerie | 46 008 | 24 588 | 468 | 20 952 |
| Chemiewerk | 23 695 | 13 629 | 468 | 9 599 |
| Farm | 21 011 | 12 671 | 468 | 7 872 |
| Elektronikwerk | 39 057 | 24 216 | 468 | 14 373 |
| Industriewerk | 22 593 | 13 979 | 468 | 8 147 |
| Werft | 23 516 | 14 912 | 468 | 8 135 |
| Arsenal | 40 426 | 25 832 | 468 | 14 126 |
| Manufaktur | 23 900 | 11 846 | 468 | 11 586 |
| Habitat | 3 600 | 2 285 | 468 | 847 |
<!-- /gen -->

### 6.4 Lieferung per Container und Traktorstrahl

**Container sind Dinge, keine Güter.** Jeder hat einen eigenen Eintrag mit seiner Ladung und gehört keinem Schiff (`design.md` §4.11). Gebaut werden sie am **Handelszentrum** und an der **Werft**; Rohstoffbörse und Depot halten sie auf Lager. Vorschlag: Der Bau kostet Legierung (klein `2`, groß `6`), ein neuer Container wird leer verkauft. Bau und Verkauf sind noch nicht umgesetzt.

1. Der Frachter wirft Außencontainer in der Lieferzone ab (höchstens `120` Einheiten vom Projektor).
2. Die Station nimmt nur Güter an, die sie kauft, für die Lager und Credits reichen. Sie nennt den Preis und reserviert Platz und Geld.
3. Die Projektoren ziehen ein, gleichzeitig so viele Container wie Projektoren.
4. **Mit dem Einlagern** wechseln Ware und Credits in einem Schritt den Besitzer. Der leere Container fliegt zum Schiff zurück (**angenommen, änderbar**; kein Pfand) oder bleibt als leerer Container bei der Station.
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
- Die Geldmenge bleibt unter `2 M0`; jede Buchung ist eine Umbuchung, außer der Ausgabe nach 6.3.
- Inaktive Sektoren rechnen mit denselben Erhaltungsregeln wie der aktive.

## 8. Umsetzungsschritte

### 8.1 Schritt 1: Güter und Stationsrezepte als Daten

**Umgesetzt** („Handel erstmal nur in Stationen die Rezepte und Datenbank“). Er enthält **kein** Kaufen oder Verkaufen, keine Credits, keine Preisfunktion, keine Händler, keine Lagerbestände, keine laufende Produktion, keine Oberfläche und ändert weder `step` noch den Spielstand.

**Vorlage:** die Daten in [`scripts/trade_balance.py`](../scripts/trade_balance.py) (`GOODS`, `RAW_PRICE`, `RECIPES`, `AMMO`, `MODULES`, Reaktorformel). Werte übernehmen, nicht neu erfinden. Der Basispreis wird als Zahl eingetragen (Ergebnis des Skripts, Tabellen in 3.2 und 4.4).

**Simulation** (`crates/simulation/src/`, zwei neue Module, in `lib.rs` eingebunden):

```rust
// goods.rs – alle stapelbaren Güter
pub struct GoodDefinition {
    pub id: &'static str,          // "ore", "hull_section", "cannon_ammo"
    pub name: &'static str,        // deutsch, ASCII wie bei AmmoDefinition
    pub tier: GoodTier,            // Raw, Refined, Intermediate, Component, End, Ammo, Luxury
    pub unit_volume: f32,
    pub unit_mass: f32,
    pub storage: StorageClass,     // Bulk, Tank, Cool, General, Secure
    pub restricted: bool,
    pub base_price: u32,
}
pub const GOODS: &[GoodDefinition];

// station_recipes.rs – Rezepte je Stationsart
pub enum RecipeOutput {
    Good(&'static str),
    Module { family: &'static str, size: ModuleSize },
    Reactor(&'static str),         // module.reactor.<variante>.<stufe>
}
pub struct StationRecipe {
    pub id: &'static str,          // "refinery.alloy", "refinery.alloy.salvage", "arsenal.autocannon.m"
    pub station: DockKind,
    pub line_group: &'static str,  // "ore", "ice", "ammo", "modules" …
    pub output: RecipeOutput,
    pub quantity: u32,
    pub inputs: &'static [(&'static str, u32)],   // (good_id, Menge)
    pub seconds: u32,
    pub energy_per_second: u32,
}
pub const STATION_RECIPES: &[StationRecipe];
pub fn recipes_for(station: DockKind) -> impl Iterator<Item = &'static StationRecipe>;
```

- **Güter:** die 38 Nicht-Munitionsgüter und die 24 Munitionssorten (62). Module und Waffen sind **keine** `GoodDefinition`; sie bleiben Modulinstanzen.
- **Stationsarten:** `DockKind::{Refinery, Chemistry, Farm, Electronics, Industry, Shipyard, Arsenal, Manufactory, Habitat}`. Die übrigen Arten haben keine Rezepte. `DockKind` selbst wird nicht geändert.
- **Bestehendes bleibt:** `ORE_CARGO`, `FOOD_CARGO`, `ALLOY_CARGO`, `CARGO_CLASSES` und `ALLOY_PRODUCTION_RECIPE` werden nicht angefasst. Die neuen Güter kommen **nicht** in `CARGO_CLASSES` (das änderte den Content-Hash und gehört zur Lagerung, später).
- **Modulfamilien:** Ein Rezept je Familie und Größe, nicht je Variante. Familiennamen wie in 4.4.

**Datenbank** (`crates/persistence/src/trade.rs`, Muster: `build_costs.rs`): Tabellen der Content-Datenbank außerhalb der versionierten Migration und des Content-Hash, bei jedem Öffnen in einer Transaktion neu geschrieben (`sync_trade`, Aufruf in `SqlitePersistence::open`). Die gehashten Tabellen `resources`, `recipes`, `recipe_stacks` bleiben unverändert.

| Tabelle | Spalten | Zeilen |
|---|---|---|
| `trade_goods` | `good_id` (PK), `name`, `tier`, `unit_volume`, `unit_mass`, `storage`, `restricted`, `base_price` | 62 |
| `station_recipes` | `recipe_id` (PK), `station` (`DockKind::asset_key`), `line_group`, `output_kind` (`good`, `module`, `reactor`), `output_id`, `output_size` (nur `module`), `quantity`, `seconds`, `energy_per_second` | 159 |
| `station_recipe_inputs` | `recipe_id`, `good_id`, `quantity`; PK (`recipe_id`, `good_id`) | je Eingang |

`docs/persistence.md` beschreibt die drei Tabellen.

**Nachweise (Headless-Tests):**

- `crates/simulation/tests/trade_data.rs`: eindeutige IDs; 62 Güter und 159 Rezepte; jeder Eingang und jeder Güterausgang ist ein Gut; jedes Gut außer den sechs Rohstoffen hat ein Rezept; alles ist aus Rohstoffen herstellbar (keine Zyklen); `energy_per_second <= 32`; jedes Güterrezept bleibt mit den Basispreisen im schlechtesten Fall im Plus (4.1); Munitionsgüter stimmen in ID, Volumen, Masse und Preis mit `AMMO_DEFINITIONS` überein; `ore`, `food`, `alloy` stimmen mit `CARGO_CLASSES` überein; die Bauteile decken `BUILD_GOODS` ab.
- `crates/persistence/tests/trade.rs`: Tabellen nach `open` gefüllt und gleich den Konstanten; zweites Öffnen verdoppelt nichts; Content-Hash unverändert.
- Der bestehende Test `only_energy_weapons_go_without_ammunition` liest dieses Dokument: Jede Munitions-ID muss als Tabellenzeile in 3.2 stehen.

### 8.2 Stationsproduktion mit Aufträgen und Frachtern – freigegeben

„Jede Station hat dann Aufträge wo was hingeliefert werden muss oder abgeholt werden muss. Handelsstation kann nur in Sektor mit Planet auftauchen. Hier ein Endknoten.“ Ohne Credits und Preise. Jeder Schritt beginnt in `crates/simulation` mit Headless-Tests; Speichern und der Lauf in inaktiven Sektoren gehören jeweils dazu.

| Nr. | Inhalt | Umsetzung | Nachweis durch Tests |
|---|---|---|---|
| 2 ✓ | Lager und Produktion | Güter als Frachtklassen (neuer Content-Hash), Bestand und Ziel je Station, Linien aus 5.4, ein Zustand für alle Sektoren | Reservierung der Eingänge, voller Ausgang, Determinismus, Speichern und Laden, gleicher Lauf mit und ohne den Spieler im Sektor |
| 3 ✓ | Rohstoffe und Verbrauch | fester Zufluss, Erzlieferung der Schürfer an die Raffinerie, Verbrauch der Stationen und des Planeten, Handelszentrum nur am Planeten | Stundenlauf, Depletion, Bauverbot ohne Planet |
| 4 ✓ | Auftragsbrett | Aufträge, Reservierung, Dringlichkeit, Abbruch (5.8); Lieferung zunächst nach Flugzeit | jeder Stand und Abbruch, Erhaltung der Mengen, Stundenlauf ohne stehende Linien |
| 5 ✓ | Sichtbare Frachter | alle Frachterklassen, Containertausch vor dem Terminal, Umlauf, Containertausch nach Zeit im fremden Sektor (5.9) | jede Klasse an jedem Terminal, Sektorwechsel mitten im Umlauf, Zerstörung, Rechenzeit |
| 6 ✓ | Startbestand, Anzeige, Spieler | gestreuter Startbestand, Lager und Auftragsbrett beim Andocken, Spieler fährt Aufträge | Annehmen, Holen, Liefern, Rückgabe; Tastatur und Touch |

### 8.3 Alle weiteren Schritte – später

Nicht beauftragt.

| Nr. | Inhalt (später) | Umsetzung | Nachweis durch Tests |
|---|---|---|---|
| 7 | Rohstoffförderung | `ice`, `silicate`, `crystal_raw` an Asteroiden und Börse als Ziel der Schürfer; ersetzt deren festen Zufluss. Der Gas-Scoop ist bereits implementiert und nicht Teil dieses offenen Restschritts | Depletion, Cargo-Grenzen, Nachschub deckt eine Referenzstunde |
| 8 | Nachladen aus Paketen (3.4) | Eigenfertigung aus `alloy`/`ore` ersetzen, Täuschkörper ebenso | Paketverbrauch, leeres Lager, angebrochene Pakete |
| 9 | Credits und Preisfunktion | 6.1 und 6.3 | Hin-und-Rück, geteilte Bestellung, leere Kasse, Atomarität, Obergrenze `2 M0` |
| 10 | Kaufen und Verkaufen | Marktrollen 6.2, Zahlung je Lieferung 6.4 | Stundenlauf ohne Verhungern und ohne Geldwachstum |
| 11 | Modulhandel, Ausstatter, voller Unterhalt | Modulinstanzen aus den Rezepten | Instanzerhalt, Erstmunition, leer verkauft |
| 12 | Bergung, Lizenzen und Zoll, Frachter zwischen Sektoren | Wrack-Obergrenze, 6.5 | Beschlagnahme, Offscreen-Erhaltung |

Der Bau von Schiffen und Stationen arbeitet schon mit den Güter-IDs dieses Dokuments und nimmt das Material aus Schiffsfracht oder Stationsbestand.

## 9. Offene Entscheidungen und Beweisgrenze

**Angenommen, änderbar:**

1. Änderungen Ä1–Ä12 (1.1), darunter Rolle 23 für die Manufaktur.
2. Verbrauchswerte gelten je echter Spielstunde; Gefechtshäufigkeit 2 je Stunde.
3. Leere Container gehen zum Schiff zurück, kein Pfand.
4. Kein Schmuggel und kein Schwarzmarkt; es bleibt bei der Beschlagnahme.
5. Schiffe verbrauchen vorerst weder `fuel` noch `power_cell`; das Depot ist Puffer.
6. Primärer Mining-Laser ist die Werkzeugfassung wie im Code.
7. Ein `repair_kit` stellt `100` Hull wieder her.
8. Fabrikenergie kommt aus eigenen Reaktoren und ist mit dem Rezeptwert abgegolten.
9. Munition zählt bei Prinzip 6 als eine Güterart.
10. Varianten einer Waffe kosten wie die Grundform.

**Offen:**

- Aufträge und Frachter (5.8 bis 5.10): Planetverbrauch, Frachterzahl und Zielbestände; ob der feste Zufluss auch für Erz bleibt; ob der Unterhalt, wenn er fehlt, die Produktion drosselt (vorerst nicht); Frachter zwischen Sektoren und ein zweites Handelszentrum in `AMBER`, das heute niemand beliefert.
- Balance von Energiepriorität, Cargo-Aufnahme und Beam-Dauer beim Schürfen sowie Feinabstimmung des bereits vorhandenen Gas-Scoops; die technischen Grundfunktionen sind vorhanden.
- `salvage` ist im Referenzsektor nicht eingerechnet: Wie viel die Gefechte als Wracks zurückbringen, ist nicht festgelegt.
- Die Linien der Station sind zum großen Teil schwach ausgelastet (Module, Kühlmittel, Bio-Extrakt); das ist die Untergrenze von einer Linie je Gruppe.
- Verkaufspreise für fertige Schiffe und Stationen.
- Nachfrage und Gefechtsmengen sind gesetzt, nicht gemessen; nach Schritt 6 aus 8.2 im Spiel prüfen. Umschlagdauer (`90 s`) und Fluggeschwindigkeit sind geschätzt; Schritt 5 misst sie.

Die lokale Interstellar-Pilot-Dokumentation beschreibt statisch generische Cargo Factories und Stationstypen. Sie belegt keine der hier vorgeschlagenen Güter, Rezepte oder Preise. Dieses Papier ändert weder die Analyse-Coverage noch einen Runlog oder einen `runtime_verified`-Status.
