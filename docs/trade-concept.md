# Handels- und Produktionskonzept für Navpoint

- **Status:** Reine Designvorlage, nicht implementiert, nicht gebaut und nicht gerätetestet.
- **Umfang:** Ressourcenketten, Stationswirtschaft, Preise, Transaktionen, Produktion und schrittweise Umsetzung.
- **Verbindliche Werkzeugentscheidung:** Mining-Laser zuerst, Bohrer später als kontaktbasiertes Spezialmodul und Gas über ein eigenes Scoop-System; Details in Abschnitt 3.3. Die Entscheidung ändert den Nicht-Implementierungsstatus nicht.
- **Ergänzende Dokumente:** [Stationskatalog mit 22 Rollen](station-catalog.md) und [Jumpgates und Sektorverbindungen](jumpgates.md).
- **Konzeptgrundlage:** [Schiffskonzepte](ship-concepts.md) und [universelle Module, Waffen und Loadouts](universal-loadouts.md).

Dieser Entwurf beschreibt einen möglichen zukünftigen Navpoint-Wirtschaftsraum. Er ist keine Beschreibung des aktuellen Spiels und keine Übernahme von Interstellar-Pilot-Mechaniken. Die Bezeichnung „Bestand“ bezieht sich nur auf den in `universal-loadouts.md` dokumentierten M2-Stand aus Commit `9123513052588bf1e0833c2fcb0a5bae5341e39c`; sie ist keine neue Laufzeitprüfung in diesem Dokumentationsbranch.

## 1. Ziel und Grundprinzipien

Der Spieler soll verschiedene wirtschaftliche Rollen ausüben können:

- **Schürfer und Gassammler** liefern Rohstoffe.
- **Händler und Tanker** transportieren Rohstoffe, Raffinate, Baugruppen und Versorgungsgüter.
- **Raffinerien und Modulwerke** verwandeln gelieferte Inputs in höhere Wertstufen.
- **Werften** verbauen Module, reparieren Schiffe und bauen später vollständige Schiffe.
- **Sektor- und Fraktionsstellen** regeln später Verträge, Sicherheit, Zoll und Sektorverbindungen.

Verbindliche Designprinzipien für den Entwurf:

1. **Jedes Gut braucht Quelle und Senke.** Lagerung oder ein höherer Preis allein ist keine Verbrauchssenke.
2. **Nichts entsteht aus dem Nichts.** Produktion verbraucht ausdrückliche Inputs, Zeit, Energie und begrenzte Stationskapazität.
3. **Stapelbare Fracht und eindeutige Instanzen bleiben getrennt.** Oreähnliche Güter sind stapelbar; Module, Schiffe und ihre Zustände sind individuelle Instanzen.
4. **Physische Bündelung ändert keine Buchhaltung.** Ein Stationskomplex kann mehrere Rollen beherbergen, besitzt aber getrennte Rezept-, Bestands-, Preis- und Berechtigungsdaten.
5. **Der erste Handel bleibt klein.** Neue Rohstoffe, Mining, Gas, Modulfertigung und Sektorwechsel werden nicht in einem einzigen Slice eingeführt.
6. **Simulation vor Darstellung.** Neue Regeln gehören zuerst mit Headless-Tests in `crates/simulation`; Meshes, UI und Eingaben folgen in `crates/game`.

## 2. Vorhandene M2-Grundlage

Die folgenden Punkte sind der Ausgangspunkt und keine neuen Funktionen dieses Papiers:

| Thema | Dokumentierter Ausgangspunkt |
|---|---|
| Frachtklassen | `ore`: 2 Volumen / 4 Masse pro Einheit; `food`: 1 / 1; `alloy`: 1,5 / 3 |
| Bestehendes Rezept | `2 ore + 2 s + 16 E/s -> 1 alloy` |
| Massenwirkung | `total_mass = mass_dry + installierte Module + cargo_mass`; `mass_factor = reference_mass / total_mass` |
| Energiepriorität | `Propulsion -> WeaponsDefense -> RepairProduction -> Other` |
| Frachttransfers | Angedockt, berechtigungsgeprüft und atomar; Volumen, Masse und Bestand werden vor der Änderung geprüft |
| Produktion | Inputs werden reserviert; ein endlicher Pending-Output-Puffer verhindert Verlust und doppelte Ausgabe |
| Simulationsschritt | Feste 60 Hz über die gemeinsame Simulationsgrenze; gleiche Anfangszustände und Eingaben sollen denselben Folgezustand erzeugen |
| Flug und Reparatur | Der bisherige Antrieb ist energiebasiert; die bisherige Reparatur ist energiebasiert. Beide werden durch dieses Konzept nicht stillschweigend verändert |

Dynamische Preise, Credits und echte Kauf-/Verkaufstransaktionen gehören nach der bisherigen Roadmap zu **M3**, nicht zu einem vermeintlich bereits vorhandenen M2-Handel.

## 3. Güterkatalog und Wertstufen

### 3.1 Stapelbare Fracht

| Stufe | Güter | Quelle und vorgesehene Senke |
|---|---|---|
| Bestand | `ore`, `food`, `alloy` | Vorhandene M2-Frachtklassen. `food` bleibt zunächst ein endlicher Handelsbestand; die Produktion in der Farmstation (Rolle 21) und die Nachfrage sind ein späterer Slice. |
| Neue Rohstoffe | `ice`, `silicate`, `gas` | Eis- und Silikatasteroiden beziehungsweise Gaswolken; Verarbeitung in Raffinerie oder Gasraffinerie. |
| Neue Raffinate | `water`, `silicon`, `fuel`, `coolant` | `water` und `silicon` aus der Raffinerie; `fuel` und `coolant` aus der Gasraffinerie. Verwendung in Baugruppen und Modulrezepten. |
| Neue Baugruppen | `structure`, `electronics`, `power_cell` | Herstellung im Modulwerk aus Raffinaten; Verwendung in langlebigen Modulen und später in Schiffs-Stücklisten. |
| Spätere Sondergüter | `salvage`, `polymer`, `superalloy`, `pulse_ammo`, `repair_kit` | Nur mit eigener Quelle, Rezeptur und Verbraucher. Sie sind nicht Bestandteil des ersten Handelsslices. |
| Daten und Verträge | `survey_data`, Passagier- und Warenkontrakte | Keine gewöhnliche Ore-Fracht. Daten, Berechtigungen und Verträge erhalten eigene Zustands- und Preisregeln. |

`fuel`, `power_cell` und `coolant` sind zunächst **Fertigungs- und Handelsgüter**. Ihre Existenz erzeugt weder automatisch einen Treibstoffverbrauch des M2-Antriebs noch eine Wärme- oder Kühlmechanik. Eine spätere betriebliche Verwendung muss separat spezifiziert und getestet werden.

### 3.2 Ressourcenketten

| Kette | Verarbeitung | Endverwendung |
|---|---|---|
| `ore -> alloy -> structure` | Raffinerie, danach Modulwerk | Modulrahmen, Waffen, Triebwerke, Generatoren und später Schiffe |
| `silicate -> silicon -> electronics` | Raffinerie, danach Modulwerk zusammen mit `alloy` | Elektronik für Waffen, Triebwerke, Generatoren, Capacitoren und spätere Verbrauchsgüter |
| `ice -> water` | Raffinerie | `coolant`, später Food-/Passagier- und Lebenserhaltungsketten |
| `gas -> fuel -> power_cell` | Gasraffinerie, danach Modulwerk zusammen mit `alloy` | Triebwerks- und Generatorfertigung; später gegebenenfalls Munition |
| `water + gas -> coolant` | Gasraffinerie | Capacitor- und Generatorfertigung; keine automatische Schiffskühlung |
| Wrack -> `salvage` | Bergungs- und Recyclingstation | Verlustbehaftete Rückgewinnung begrenzter Materialien oder geborgene Modulinstanzen |
| Vermessung -> `survey_data` | Schiffe, Sensoren und Forschungs-/Vermessungszentrum | Vorkommens-/Routeninformationen und spätere Forschungsfreischaltungen |

Asteroidenvorkommen und Gaswolken sind im Zielbild endlich. Nach Depletion bleibt eine Quelle erschöpft, bis ein ausdrückliches, deterministisch kontrolliertes Respawn- oder Neubelegungsereignis erfolgt. Ein solches Ereignis ist nicht Bestandteil des ersten Slices.

### 3.3 Mining-Werkzeuge und Extraktionsfolge

**Verbindliche Designentscheidung:** Der erste Extraktionsslice verwendet einen Mining-Laser. Ein Bohrer folgt erst später als kontaktbasiertes Spezialmodul für dichte metallische Asteroiden. Gas wird unabhängig davon durch ein eigenes Scoop-/Sammelsystem erschlossen. Alle Werkzeuge bleiben derzeit Konzepte; diese Festlegung ist keine Implementierungs- oder Laufzeitzusage.

| Werkzeug | Verbindliche Rolle | Anforderung für die Umsetzung |
|---|---|---|
| **Mining-Laser** | Standardwerkzeug des ersten Extraktionsslices | Endliche Asteroidenprofile, volle 3D-Zielprüfung, ausdrücklicher Energieverbrauch, deterministischer Ertrag, Depletion und explizite Cargo-Aufnahme |
| **Bohrer** | Späteres Spezialmodul für dichte metallische Asteroiden | Kontakt, Relativgeschwindigkeit, Anchoring, Verschleiß und direkte Förderung; eigener Prototyp und eigene Tests vor der Integration |
| **Gas-Scoop** | Eigenständiges System für Gaswolken | Separate Sammlung, Verdichtung und Gasfracht; weder Laser noch Bohrer |

Für den ersten Laser-Slice gelten zusätzlich:

- Der Ertrag folgt deterministisch aus Asteroidenprofil und zugewiesener Energie. Unkontrollierte Zufallserträge sind ausgeschlossen; spätere Bonuswürfe benötigen ein separates, kontrollierbares RNG-Konzept.
- Energieverbrauch und Beam-Dauer werden ausdrückliche Simulationsgrößen. Eine Wärme-/Coolant-Mechanik wird nicht allein durch diese Werkzeugentscheidung freigegeben und benötigt bei Verwendung einen eigenen Slice.
- Aus dem Asteroiden gelöstes Material benötigt eine festgelegte Cargo-Aufnahme mit Volumen-, Masse- und Kapazitätsprüfung. Sammler-/Traktor-Modul oder direkte Extraktionsstrecke müssen vor der Implementierung ausgewählt und spezifiziert werden; es gibt keine latente Gratis-Fracht.
- Die bestehenden Konzepte `Mining 1` (Utility) und `Mining Beam 1-F/T` (Waffe) bleiben getrennte Laser-Varianten. Vor dem ersten Slice ist die primäre Variante einschließlich Mount und Energiepriorität auszuwählen; ihre Konzeptwerte werden nicht stillschweigend zusammengeführt.

## 4. Beispielhafte Rezepturen

### 4.1 Energie- und Kapazitätsgrenze

Die universelle Modulvorlage nennt Rezept-Deckel von **S 16 / M 24 / L 32 E/s**. Die folgenden neuen Zahlen sind deshalb nur **Balance-Hypothesen für eine ausdrücklich als L-Linie spezifizierte Anlage mit 32 E/s Rezeptdeckel**. Vor einer Implementierung müssen die tatsächlich verwendeten Stationsmodule, deren Grundbedarf und die Frage geklärt werden, ob Grundbedarf und Rezeptenergie additiv sind. Für S/M-Linien werden eigene Werte benötigt.

Alle Mengen sind abstrakte Spieleinheiten, keine zugesagte physikalische Massenerhaltung.

| Station | Rezeptvorschlag |
|---|---|
| Raffinerie | `2 ice + 2 s + 12 E/s -> 1 water` |
| Raffinerie | `2 silicate + 3 s + 18 E/s -> 1 silicon` |
| Gasraffinerie | `2 gas + 3 s + 18 E/s -> 1 fuel` |
| Gasraffinerie | `1 water + 1 gas + 2 s + 14 E/s -> 1 coolant` |
| Modulwerk | `2 alloy + 3 s + 16 E/s -> 1 structure` |
| Modulwerk | `1 silicon + 1 alloy + 4 s + 24 E/s -> 1 electronics` |
| Modulwerk | `1 fuel + 1 alloy + 3 s + 20 E/s -> 1 power_cell` |
| Farmstation | `1 water + 4 s + 10 E/s -> 2 food` |

Bei getrennten Lagern für `water` und `gas` muss die Reservierung für `coolant` über beide Reservoirs atomar erfolgen oder als ausdrücklicher interner Transfer modelliert werden.

### 4.2 Beispielhafte Endprodukt-Stücklisten

Vorläufige Waffenrezepte für die Größen S und M stehen im [Stationsdesign](station-design.md), Abschnitt 4.

Die folgenden Beispiele zeigen nur die gewünschte Tiefe der Kette. Sie sind **keine vollständige und keine freigegebene BOM-Matrix**:

| Linie | Beispielhafte Struktur |
|---|---|
| Waffen | `structure + electronics + Zeit/Energie -> Fixed/Turret Pulse`; Gehäuse und Munition benötigen eigene Regeln |
| Triebwerke | `structure + electronics + power_cell + Zeit/Energie -> Engine 1` |
| Generatoren | `structure + electronics + power_cell + coolant + Zeit/Energie -> Generator 1` |
| Capacitoren | `structure + electronics + coolant + Zeit/Energie -> Capacitor 1` |
| Cargo | `structure + Zeit/Energie -> Cargo 1` |

Vor einer Umsetzung müssen alle Familien, S/M/L-Größen, H40/H50/H70-Gehäuse, Turret-/Defense-/Repair-/Production-Module und Schiffs-BOMs vollständig festgelegt werden. Insbesondere sind zu prüfen:

- Ressourcen- und Kreditkosten gegen den späteren Verkaufserlös,
- Generator-Amortisation und mögliche positive Rückkopplung durch selbst hergestellte Generatoren,
- Massen-, Rumpf-, Energie- und Hardpoint-Budgets der Klassen,
- Erstmunition und Nachladen neuer Waffen,
- eine ausdrückliche Verbraucherregel für `repair_kit`.

Bis diese Punkte geklärt sind, werden keine Waffen mit kostenloser Munition und keine Repair-Kits als spielbare Produktionsangebote angenommen.

## 5. Handelsmodell

### 5.1 Bestände und Preise

Pro Station und Gut werden mindestens geführt:

```text
CargoDefinition
├── stable_id
├── base_price
├── unit_volume
├── unit_mass
├── category
└── legal_class

StationStock
├── available
├── reserved
├── target_stock
├── station_role_demand
└── station_credits
```

Raffinerien zahlen eine Prämie für passende Rohstoffe, Modulwerke für Raffinate und Baugruppen, Werften für Module und Materialien für den Schiffbau. Die Handelsstation bildet den allgemeinen Markt, das Frachtterminal nur unpreislichen Umschlag und das Versorgungsdepot einen spezialisierten Puffer.

Eine beispielhafte, noch nicht finale Preisformel ist:

```text
scarce = 1 - clamp(available / target_stock, 0, 1)
ask = ceil(base_price * (0.85 + 0.50 * scarce))
bid = floor(base_price * (0.65 + 0.45 * scarce))
```

- `ask` ist der Preis, zu dem die Station an den Spieler verkauft.
- `bid` ist der Preis, zu dem die Station vom Spieler kauft.
- Rollen-, Mengen-, Fraktions- und Zollfaktoren dürfen erst nach einer eigenen Balance- und Testphase hinzugefügt werden.
- Nach **jeder** Rundung und mit allen Modifikatoren muss `ask > bid` für denselben Stationszustand gelten.

Ein Preisangebot berücksichtigt den Bestand vor der Transaktion und die gesamte Bestellmenge. Ausführung und Buchung sind atomar. Das Aufteilen von Bestellungen und die Rundung erhalten eigene Regressionstests.

### 5.2 Credits und Arbitrage

Jede Station besitzt endliche Credits. Einnahmen aus Verkäufen und Dienstleistungen stehen Ausgaben für Inputs, Energie, Unterhalt und Reparaturen gegenüber. Bei unzureichendem Guthaben wird die gesamte Bestellung abgelehnt.

Für hergestellte Güter ist langfristig rekursiv über die BOM zu prüfen:

```text
output_revenue <= input_procurement_cost + processing_cost
                  + explicitly_limited_subsidy
```

Preisunterschiede zwischen verschiedenen Stationen dürfen gewollt bleiben. Der Spielergewinn ergibt sich aus:

```text
route_profit = sale_revenue - purchase_cost - fees
               - transport_and_energy_cost - risk_cost
```

Frachtmasse, Transportzeit, Gate-Kapazität, Maut, Zollkontrolle und Eskortenrisiko beeinflussen diese Rechnung. Arbitrage innerhalb desselben Eigentümers und unendliche NPC-Kaufaufträge sind ausdrücklich zu verhindern.

### 5.3 Passagiere und Sektorgrenzen

Passagierdienste sind nach dem [Stationskatalog](station-catalog.md) eine Standardfunktion jeder bemannten Station; automatisierte Ausnahmen werden dort markiert. Es gibt **kein eigenes Passagierterminal** und keine automatische Simulation von Besatzung oder Lebenserhaltung durch diesen Entwurf.

Sektorüberschreitender Handel verwendet die in [Jumpgates und Sektorverbindungen](jumpgates.md) beschriebene Infrastruktur. Das Sektorhauptquartier verwaltet die sektorweiten Richtlinien für Zoll, Maut und Jumpgate-Berechtigungen; einzelne Handels- oder Polizeistationen erzeugen keine parallele Zollpolitik.

## 6. Produktions- und Instanzinvarianten

- Rezeptinputs werden vor Produktionsstart atomar reserviert.
- Reservierte Inputs zählen weiterhin gegen die Stationskapazität.
- Ein voller Pending-Output-Puffer blockiert die weitere Produktion, ohne Inputs oder Outputs zu löschen.
- Abbruch, Rückbuchung, Restenergie und Progress-Reste werden pro 60-Hz-Tick ausdrücklich definiert.
- Unterversorgung folgt der vorhandenen Energiepriorität und darf keine doppelten Outputs erzeugen.
- Spieleraktionen sind angedockt und berechtigungsgeprüft; NPC- und Offscreen-Produktion folgt erst später mit denselben Erhaltungsregeln.
- Module werden als exakte Instanzen mit Rumpf, Munition, Ladung, Abklingzeit und Ausrichtung übertragen.
- Für transportierte oder gelagerte Module muss vor dem Handel eine Masse-/Volumenregel festgelegt werden; sie dürfen nicht masselos werden.
- Beim Recycling sind Wrackinhalt und Instanzidentität die Obergrenze. Es entstehen keine neuen langlebigen Module aus dem Nichts.

## 7. Vorgeschlagene Umsetzungsschritte

1. **Handelgrundlage:** zwei Stationen, vorhandene `ore`/`food`/`alloy`, Credits, Bestände, atomare Preisangebote und eine Schiffsfracht mit sofortiger Massenwirkung.
2. **Kleiner Produktionsslice:** bestehendes `ore -> alloy`-Rezept und danach `alloy -> structure -> cargo`-Beispiel mit Pending Output und Abbruchtests.
3. **Extraktion:** zuerst endliche Asteroidenprofile und Laser-Mining gemäß Abschnitt 3.3 mit deterministischem Ertrag, Energieverbrauch, Depletion und expliziter Cargo-Aufnahme; der Bohrer folgt erst als späterer eigener Slice. Danach separat Gaswolken, Gassammlung, Verdichtung und Gasfracht.
4. **Industrie:** Raffinerie/Gasraffinerie und Modulwerk mit vollständiger BOM-Matrix sowie exakten Modulinstanzen.
5. **Werft und Verbrauchsgüter:** Schiffs-BOMs, Schiffbau, Bergung/Recycling sowie Munition und Repair-Kits erst mit geklärten Verbrauchern.
6. **Sektorwirtschaft:** Passagierdienste, Fraktionen, Polizei, Sektor-HQ, Jumpgates, Zoll und später Offscreen-Wirtschaft als eigene Slices.

Der erste Slice enthält keine neuen Rohstoffe, kein Mining, keine Gasmechanik, keine Modulfertigung und keinen Sektortransfer.

## 8. Offene Entscheidungen und Beweisgrenze

Vor einer Implementierung müssen mindestens festgelegt werden:

- Grundpreise sowie Volumen und Masse jedes neuen Guts,
- Zielbestände, Stationskredite, Lagerkapazitäten und Produktionslinien,
- vollständige Rezept- und Schiffs-BOMs einschließlich aller Größen und Gehäuse,
- Besitz-, NPC-Routen-, Fraktions- und Offscreen-Regeln,
- eine mögliche spätere betriebliche Verwendung von `fuel`, `power_cell` und `coolant`,
- Passagierkontrakte, Besatzungs-/Lebenserhaltungsgrenzen und Zollgebühren,
- die primäre Laser-Variante (`Mining 1` oder `Mining Beam 1-F/T`) einschließlich Mount, Energiepriorität und Cargo-Aufnahme,
- eine optionale Wärme-/Coolant-Mechanik und etwaige spätere, kontrollierbare RNG-Bonusregeln,
- Materialkompatibilität, Anchoring, Verschleiß, Energiebedarf und Ertrag des späteren Bohrers.

Die lokale Interstellar-Pilot-Dokumentation beschreibt statisch generische Cargo Factories und Stationstypen wie `Refinery`, `Trade Station`, `Factory` und `Shipyard`. Sie belegt nicht die hier vorgeschlagenen konkreten Ressourcenlisten oder Rezepte. Ein dokumentierter `Gas Cloud`-Typ belegt insbesondere keine Gassammlung oder Gasraffination. Diese Navpoint-Konzepte verändern weder die Analyse-Coverage noch einen Runlog-Eintrag oder einen `runtime_verified`-Status.
