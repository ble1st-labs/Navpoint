# Universelle Module, Waffen und Loadouts für Navpoint

- **Status:** Reine Designvorlage, nicht implementiert, nicht gebaut und nicht gerätetestet.
- **Umfang:** Universeller Modul- und Waffenkatalog sowie Loadouts für alle 30 Schiffe aus [Ship Concepts](ship-concepts.md).
- **M2-Grundlage:** Commit `9123513052588bf1e0833c2fcb0a5bae5341e39c` aus `feature/m2-complete` (PR #6).
- **Konzeptgrundlage:** `docs/ship-concepts.md`, SHA-256 `bdf00e63fe348d5022bd388066c70d4bbebb6a56caa1d0613aba5a7f1fb00806`.
- **Erstellung:** Agent `universal-loadouts`, anschließend redaktionelle und rechnerische Prüfung der Klassen-, Hardpoint- und Katalogsummen.

„Bestand“ bezeichnet ausdrücklich übernommene M2-Werte. „Konzept“ bezeichnet neue Definitionen, Namen, Gehäuse oder Mechaniken. Universelle Namen und Gehäusemarken sind dabei ebenfalls Vorschläge und keine bereits vorhandenen universellen M2-Definitionen. Dieser Navpoint-Designentwurf verändert weder die Interstellar-Pilot-Coverage noch einen Laufzeitstatus.

## 1. Universalitäts- und Kompatibilitätsregeln

Ausschließlich **S/M/L** bezeichnen **Small/Medium/Large**. Produktmarken wie `Generator 1`, Gehäusemarken wie `H50` und Rollen-tags wie `Tiefe` sind keine zusätzlichen Größen.

**Universal** bedeutet: Dieselbe Definition kann klassenübergreifend verwendet werden, wenn Typ, Größe, Hardpoint, Mount, Waffen-ID, Rotation, Energie-/Frachtkapazität und Klassenbudget passen. Nicht jede Variante passt in jeden Slot.

Die vorhandenen M2-Gates bleiben verbindlich:

```text
interne Bucht = accepted_module_types ∧ accepted_sizes

Hardpoint = zusätzlich compatible_hardpoint_types ∧ accepted_weapon_ids
            ∧ gültige Ruhelage ∧ (weapon.rotating == hardpoint.is_rotating)

total_mass  = mass_dry + Σ installierte Module + cargo_mass
mass_factor = reference_mass / total_mass

Energiepriorität = Propulsion → WeaponsDefense → RepairProduction → Other
```

Bestehende Whitelists und Größenfreigaben werden nicht stillschweigend erweitert. Neue IDs, Gehäuse, Defense-Module und universelle External-Modi benötigen ausdrückliche Spezifikation.

`EngineDefinition` ist klassenbasiert. Engine S/M/L legt in M2 nicht automatisch das Propulsionsprofil fest. Für die 30 neuen Klassen müssen EngineDefinition, Trockenmasse, Hull, integrierte Energie-/Frachtwerte, Flugwerte, Referenzkonfiguration und interne Slots noch festgelegt werden.

Installierte Module einschließlich Waffen und Gehäusen zählen voll zu `total_mass` und `module_hull_max`, auch wenn sie deaktiviert sind. Stowed Module zählen erst nach einer erneuten Installation. Waffenladung wird genau einmal über die priorisierte Energieallokation bezahlt; `shot_energy = 0` verhindert im Entwurf eine zweite Abbuchung beim Schuss. Schaden bleibt deterministisch, Arcs bleiben voll 3D.

## 2. Universelle Core-Module

**Zellformat:** `Masse/Hull; Bedarf; Output/Kapazität`

| Familie (M2-Typ) | S | M | L |
|---|---|---|---|
| **Engine 1** (Engine) | 90/60; 0 E/s | 120/80; 0 E/s | 180/140; 0 E/s |
| **Generator 1** (Generator) | ersetzt durch die Reaktoren | siehe [reactors.md](reactors.md) | zehn Stufen, drei Varianten |
| **Capacitor 1** (Capacitor) | 40/20; Kapazität 40 | 60/30; Kapazität 120 | 100/60; Kapazität 160 |
| **Cargo 1** (Cargo) | 20/10; Volumen/Masse 60/60 | 40/20; Volumen/Masse 140/140 | 120/80; Volumen/Masse 300/300 |

An die Stelle von Generator 1 sind die [Reaktoren](reactors.md) getreten; wo die Listen unten `GEN` nennen, sitzt ein Reaktor. Die übrigen Core-Zahlen sind übernommene M2-Werte; die universellen Namen sind Vorschläge. **Generator 1 ist in jeder folgenden internen Loadout-Liste enthalten.**

Die vorhandenen klassenbasierten EngineProfile `idle/thrust/maneuver` sind:

| Profil | idle / thrust / maneuver |
|---|---|
| S – bisher Scout | 5 / 40 / 15 E/s |
| M – bisher Standard | 6 / 48 / 18 E/s |
| L – bisher Hauler | 8 / 60 / 20 E/s |

Diese Profile sind keine automatischen Moduloutputs. Das Mounten allein ändert in M2 kein Klassenprofil.

## 3. Universelle Rollenmodule

**Zellformat:** `Masse/Hull; Bedarf; Output/Kapazität`

| Familie (Typ) | S | M | L | Status |
|---|---|---|---|---|
| **Repair 1** (Repair) | 45/20; 12 E/s; 30 Hull/s | 90/40; 24 E/s; 60 Hull/s | 180/80; 48 E/s; 120 Hull/s | M: Masse/Hull/Bedarf von `repair_bay` Bestand; Outputs sowie Schiffs-/U-Betrieb Konzept |
| **Production 1** (Production) | 80/35; 16 E/s; max. 16 Rezept-E/s | 120/50; 24 E/s; max. 24 Rezept-E/s | 160/70; 32 E/s; max. 32 Rezept-E/s | L: Masse/Hull/Bedarf und 32er-Deckel Bestand; übrige Kapazitäten und Schiffsbetrieb Konzept |
| **Construction 1** (Production) | 70/35; 16 E/s; 5 Baupunkte/s, 1 Montageplatz | 140/70; 32 E/s; 10 Baupunkte/s, 2 Montageplätze | 280/140; 64 E/s; 20 Baupunkte/s, 4 Montageplätze | **Konzept** |
| **Mining 1** (Utility, Mining) | 30/15; 8 E/s; 2 Einheiten/s | 60/30; 16 E/s; 4 Einheiten/s | 120/60; 32 E/s; 8 Einheiten/s | **Konzept** |
| **Survey 1** (Utility, Survey) | 25/10; 6 E/s; 300 Reichweite; 1 Datensatz/s | 50/20; 12 E/s; 500 Reichweite; 2 Datensätze/s | 100/40; 24 E/s; 800 Reichweite; 4 Datensätze/s | **Konzept** |
| **Transfer 1** (Utility, Transfer) | 30/15; 8 E/s; 20 Volumen/s, 150 Reichweite | 60/30; 16 E/s; 50 Volumen/s, 350 Reichweite | 120/60; 32 E/s; 120 Volumen/s, 600 Reichweite | **Konzept** |
| **Hangar 1** (Utility, Hangar) | 80/40; 16 E/s; 1 Hangarplatz | 160/80; 32 E/s; 2 Hangarplätze | 320/160; 64 E/s; 4 Hangarplätze | **Konzept** |
| **Utility 1** (Utility, mit rollenspezifischer `role_id`) | 20/10; 4 E/s; 1 Spezialkanal | 40/20; 8 E/s; 2 Spezialkanäle | 80/40; 16 E/s; 4 Spezialkanäle | **Konzept** |

Repair und Production verwenden die Priorität RepairProduction, die neuen Utility-Rollen Other. Die M2-Stationsreparatur mit **2,5 Hull pro Energieeinheit** und das Rezept **`2 Ore + 2 s + 16 E/s → 1 Alloy`** bleiben Bestand. Schiffseigene Rollenanwendungen sind Konzept.

Weitere Regeln:

- **Repair 1:** Die Hull/s-Werte entsprechen bei voller Zuweisung 2,5 Hull pro Energieeinheit. Reparaturarme und Schiff-zu-Schiff-Reparatur sind neu.
- **Production 1:** Mehr Rezeptenergie erzeugt nicht automatisch mehr Output. Construction 1 und schiffseigene Produktion benötigen eigene Rezepte und Transaktionen.
- **Mining 1:** Die Nennrate gilt bei voller Energiezuweisung und wird deterministisch mit dem zugewiesenen Energieanteil skaliert. Gas benötigt eine neue Gasfracht, Umrechnungsregeln und Verdichtung.
- **Survey 1:** Vermessungsdaten sind eine neue Fracht-/Datenart und ersetzen keine Ziel- oder Minenerkennung.
- **Transfer 1:** Volumen, Masse, Bestand, Reichweite und beide Beteiligten werden atomar geprüft.
- **Utility 1:** Signatur, Gasverdichtung, Feuerleitung, Minenräumung und Minenneutralisation besitzen jeweils eigene deterministische Regeln. Minen-Effektoren sind nicht auf Schiffe zielbar. Ein Greifarm entfällt: Greifen und Sichern übernehmen die Traktorstrahlen, die jedes Schiff hat.

## 4. Universeller Waffenkatalog

**Zellformat:** `Masse/Hull; Ladung/Cooldown in s; Ammo/Schaden/Ladeenergie`

**Mounts:** F = fest/nicht rotierend, T = drehbar, M = Werfer (Raketen, Torpedo, Minen), passt auf feste und drehbare Fassungen. `–` in der Ammo-Stelle: Energiewaffe ohne Munition.

Die M- und L-Werte von Turret Pulse 1 sind im Code, an Stationstürmen (M, `station-design.md` §2.1) und auf großen Fassungen.

| Familie | S | M | L | Kompatibilität und Status |
|---|---|---|---|---|
| **Fixed Pulse 1** | 40/20 mit H40 **oder** 50/25 mit H50; 0,75/0,35; –/12/8 | 90/45; 0,90/0,40; –/24/16 | 160/80; 1,10/0,50; –/40/28 | Nur F; S-Waffenwerte Bestand, M/L Konzept |
| **Turret Pulse 1** | 70/35 mit H70; 1,10/0,55; –/18/12 | 120/60; 1,25/0,60; –/32/22 | 200/100; 1,45/0,70; –/52/36 | Nur T; S-Waffenwerte Bestand, M/L Konzept |
| **Defense Pulse 1** | 70/35; 1,10/0,55; –/18/12 | 110/50; 1,10/0,55; –/18/12 | 180/80; 1,40/0,70; –/32/20 | Nur T, Defense; M-Werte teilweise Bestand, S/L Konzept |
| **Missile 1** | 45/20; 1,40/1,80; 12/30/18 | 90/40; 1,80/2,20; 8/55/32 | 160/70; 2,40/2,80; 6/90/52 | Nur M; **Konzept** |
| **Heavy Fixed Energy 1** | 70/30; 1,50/0,90; –/35/28 | 140/60; 2,00/1,20; –/70/55 | 240/100; 2,80/1,60; –/120/90 | Nur F; **Konzept** |
| **Heavy Fixed Cannon 1** | 100/45; 1,80/1,40; 40/55/20 | 180/80; 2,40/1,90; 24/100/36 | 320/140; 3,20/2,60; 12/180/60 | Nur F; **Konzept**, benötigt Projektilflug |
| **Mining Beam 1-F** | 35/15; 0,80/0,40; –/6/6 | 70/30; 1,00/0,50; –/12/12 | 140/60; 1,30/0,70; –/24/24 | Nur F; **Konzept** |
| **Mining Beam 1-T** | 55/25; 1,10/0,55; –/8/9 | 90/40; 1,30/0,65; –/16/16 | 160/70; 1,60/0,85; –/32/30 | Nur T; **Konzept** |
| **Point Defense 1** | 40/20; 0,35/0,20; 160/4/3 | 80/40; 0,50/0,28; 120/7/5 | 150/75; 0,70/0,38; 90/12/8 | Nur T, Defense; **Konzept** |

Zusätzlicher Dauerbedarf in **S/M/L**:

| Familie | Dauerbedarf |
|---|---:|
| Defense Pulse 1 | 8/16/24 E/s; nur M mit 16 E/s Bestand |
| Mining Beam 1-F und 1-T | 4/8/16 E/s, Konzept |
| Point Defense 1 | 2/4/8 E/s, Konzept |
| Fixed Pulse, Turret Pulse, Missile, Heavy Fixed Energy, Heavy Fixed Cannon | 0/0/0 E/s |

Die **Extraktionsnennrate** von Mining Beam beträgt S/M/L `2/4/8 Einheiten/s`. Mining Beam ist eine Waffe und verwendet WeaponsDefense; Mining 1 auf U ist dagegen ein Nichtwaffen-Utility-Modul.

Missile-Nutzlast-tags wie `Standard`, `Tiefe`, `Flächenabwehr` und `Salve` sind keine Größen. Flug-, Führungs- und Trefferregeln müssen separat spezifiziert werden. Point Defense erfasst nur ausdrücklich freigegebene anfliegende Bedrohungen und umgeht keine M2-Gates. Heavy Fixed Cannon und Mining Beam bleiben Katalogoptionen; die folgenden Loadouts widmen keine vorhandenen Selbstverteidigungstürme um.

### 4.1 Waffenfamilien (Vorschlag)

| Familie | Verbraucht | Stark gegen | Schwach gegen | Gegenmittel |
|---|---|---|---|---|
| Energie | nur Energie | Schilde | Hülle | Schildverstärker |
| Kinetik | Munition | Hülle | Schilde | Abstand und Ausweichen |
| Raketen | wenige Schuss | hoher Einzelschaden | lange Nachladezeit | Punktverteidigung, Täuschkörper |

**Empfohlene Reihenfolge:** zuerst Pulslaser, Autokanone und die Schadensarten gegen Schild und Hülle, danach Raketen mit Punktverteidigung und Täuschkörpern.

### 4.2 Verhalten, Hardpoints und Werte

Werte stehen als **S · M · L**. **Ladung/Cooldown** in Sekunden; beides läuft gleichzeitig, die Schussfolge ist also der größere Wert. **Energie** ist die Ladeenergie je Schuss. **Herkunft:** *Bestand* = Pulswaffen, die es schon vorher im Spiel gab, *Katalog* = Konzeptwerte der Tabelle oben, *neu* = erster Vorschlag ohne Erprobung. Alle Zeilen und Varianten stehen als Definitionen in `crates/simulation` (Stand der Mechaniken: 4.5 und 4.6).

| Waffe | Verhalten | Hardpoint | Ladung/Cooldown | Munition | Schaden | Energie | Herkunft |
|---|---|---|---|---|---|---|---|
| Pulslaser fest (Fixed Pulse 1) | Salve aus 3 kurzen Laserstößen; Schaden je Salve | F | 0,75/0,35 · 0,90/0,40 · 1,10/0,50 | keine | 12 · 24 · 40 | 8 · 16 · 28 | Bestand/Katalog |
| Pulslaser Turm (Turret Pulse 1) | wie oben, zielt selbst | T | 1,10/0,55 · 1,25/0,60 · 1,45/0,70 | keine | 18 · 32 · 52 | 12 · 22 · 36 | Bestand/Katalog |
| Schwerer Laser (Heavy Fixed Energy 1) | lädt auf, ein starker Strahl; empfohlen ab M | F | 1,50/0,90 · 2,00/1,20 · 2,80/1,60 | keine | 35 · 70 · 120 | 28 · 55 · 90 | Katalog |
| Autokanone (Autoloader) | Dauerfeuer aus dem Magazin; am Turm Schaden −30 % | F, T | 0/0,15 · 0/0,20 · 0/0,30 | 400 · 300 · 200 | 3 · 6 · 11 | 0 | neu |
| Railkanone (Heavy Fixed Cannon 1) | einzelnes schnelles Geschoss, große Reichweite; empfohlen ab M | F | 1,80/1,40 · 2,40/1,90 · 3,20/2,60 | 40 · 24 · 12 | 55 · 100 · 180 | 20 · 36 · 60 | Katalog |
| Schwarmraketen | ein Schuss startet viele kleine (S 6, M 8), gegen Jäger | M (S, M) | 1,20/1,60 · 1,60/2,00 · – | 10 · 8 · – | 36 · 64 · – | 14 · 26 · – | neu |
| Lenkraketen (Missile 1) | folgen dem Ziel | M | 1,40/1,80 · 1,80/2,20 · 2,40/2,80 | 12 · 8 · 6 | 30 · 55 · 90 | 18 · 32 · 52 | Katalog |
| Torpedo | langsam, sehr stark, gegen Stationen und Großschiffe | M (L) | – · – · 4,00/6,00 | – · – · 3 | – · – · 260 | – · – · 80 | neu |
| Minenwerfer | legt Minen hinter dem Schiff | M | 1,00/2,00 · 1,20/2,50 · 1,60/3,00 | 10 · 8 · 6 | 40 · 70 · 120 | 10 · 18 · 30 | neu |
| Punktverteidigung (Point Defense 1) | beschießt nur Raketen, Minen und Drohnen; dazu 2 · 4 · 8 E/s | T | 0,35/0,20 · 0,50/0,28 · 0,70/0,38 | 160 · 120 · 90 | 7 · 10 · 14 | 3 · 5 · 8 | Katalog |
| Defense Pulse 1 | Selbstverteidigung von Stationen; dazu 8 · 16 · 24 E/s | T | 1,10/0,55 · 1,10/0,55 · 1,40/0,70 | keine | 18 · 18 · 32 | 12 · 12 · 20 | Katalog |
| Mining Beam 1-F | fester Bergbaustrahl, 2 · 4 · 8 Einheiten/s; dazu 4 · 8 · 16 E/s | F | 0,80/0,40 · 1,00/0,50 · 1,30/0,70 | keine | 6 · 12 · 24 | 6 · 12 · 24 | Katalog |
| Mining Beam 1-T | Bergbaustrahl am Turm, sonst wie 1-F | T | 1,10/0,55 · 1,30/0,65 · 1,60/0,85 | keine | 8 · 16 · 32 | 9 · 16 · 30 | Katalog |

**Türme:** S mit Pulslaser oder Punktverteidigung (drehen schnell, treffen Jäger), M mit Pulslaser oder Autokanone, L mit schweren Waffen (drehen langsam, treffen Kleines schlecht). Alle zielen selbst.

**Offen:**

- Türme sollten etwa 30 % weniger Schaden je Sekunde machen als feste Waffen. Die Pulswerte tun das nicht: Fest und Turm liegen fast gleichauf (S: `16,0` gegen `16,4` Schaden je Sekunde). Die Autokanone am Turm hat 70 % des Schadens.

### 4.3 Varianten (neu)

Jede Waffe hat neben der Grundform (4.2) drei Varianten, die etwas besser und etwas schlechter können. Werte stehen als **S · M · L**, berechnet aus Grundwert und Faktor, noch nicht erprobt. Turm-Fassungen von Pulslaser, Bergbaustrahl und Autokanone verwenden dieselben Faktoren auf ihre eigene Grundform; ihre Werte stehen unter der Tabelle.

| Waffe | Variante | Besonderheit | Ladung/Cooldown | Munition | Schaden | Energie |
|---|---|---|---|---|---|---|
| Pulslaser (fest) | **Schnellfeuer** | 5 schwache Stöße, gegen Jäger | 0,45/0,35 · 0,54/0,4 · 0,66/0,5 | keine | 7 · 13 · 22 | 5 · 10 · 17 |
| Pulslaser (fest) | **Brecher** | 2 starke Stöße, gegen Schild ×1,25 | 1,05/0,35 · 1,26/0,4 · 1,54/0,5 | keine | 15 · 30 · 50 | 12 · 24 · 42 |
| Pulslaser (fest) | **Fernpuls** | Reichweite ×1,4 | 0,9/0,35 · 1,08/0,4 · 1,32/0,5 | keine | 11 · 22 · 36 | 9 · 18 · 31 |
| Schwerer Laser | **Lanze** | Reichweite ×1,5 | 1,5/0,9 · 2/1,2 · 2,8/1,6 | keine | 30 · 60 · 102 | 28 · 55 · 90 |
| Schwerer Laser | **Schneider** | 1,5 s Dauerstrahl, Reichweite ×0,6 | 1,5/0,9 · 2/1,2 · 2,8/1,6 | keine | 42 · 84 · 144 | 28 · 55 · 90 |
| Schwerer Laser | **Überlader** | eigener Schild 3 s aus | 1,95/0,9 · 2,6/1,2 · 3,64/1,6 | keine | 56 · 112 · 192 | 42 · 83 · 135 |
| Autokanone | **Sturm** | streut | 0/0,09 · 0/0,12 · 0/0,18 | 400 · 300 · 200 | 2 · 4 · 8 | 0 · 0 · 0 |
| Autokanone | **Präzision** | genau, Reichweite ×1,3 | 0/0,27 · 0/0,36 · 0/0,54 | 400 · 300 · 200 | 5 · 10 · 18 | 0 · 0 · 0 |
| Autokanone | **Panzerbrecher** | gegen Hülle ×1,4 | 0/0,15 · 0/0,2 · 0/0,3 | 200 · 150 · 100 | 3 · 6 · 11 | 0 · 0 · 0 |
| Railkanone | **Wuchtgeschoss** | höchster Einzelschaden | 2,16/1,4 · 2,88/1,9 · 3,84/2,6 | 40 · 24 · 12 | 69 · 125 · 225 | 24 · 43 · 72 |
| Railkanone | **Durchschlag** | trifft das Ziel dahinter mit 50 % | 1,8/1,4 · 2,4/1,9 · 3,2/2,6 | 40 · 24 · 12 | 47 · 85 · 153 | 20 · 36 · 60 |
| Railkanone | **Schnelllader** | Reichweite ×0,7 | 1,26/0,98 · 1,68/1,33 · 2,24/1,82 | 50 · 30 · 15 | 36 · 65 · 117 | 14 · 25 · 42 |
| Schwarmraketen | **Jäger** | sehr wendig | 1,2/1,6 · 1,6/2 · – | 10 · 8 · – | 29 · 51 · – | 14 · 26 · – |
| Schwarmraketen | **Fläche** | explodiert in der Nähe, trifft mehrere | 1,2/1,6 · 1,6/2 · – | 10 · 8 · – | 25 · 45 · – | 14 · 26 · – |
| Schwarmraketen | **Dichtschwarm** | anderthalbmal so viele Raketen, schwer abzufangen | 1,5/2 · 2/2,5 · – | 8 · 6 · – | 45 · 80 · – | 18 · 34 · – |
| Lenkraketen | **Verfolger** | schwer abzuschütteln | 1,4/1,8 · 1,8/2,2 · 2,4/2,8 | 12 · 8 · 6 | 26 · 47 · 77 | 18 · 32 · 52 |
| Lenkraketen | **Schildknacker** | gegen Schild ×1,5, gegen Hülle ×0,5 | 1,4/1,8 · 1,8/2,2 · 2,4/2,8 | 12 · 8 · 6 | 30 · 55 · 90 | 18 · 32 · 52 |
| Lenkraketen | **Störfest** | ignoriert jeden zweiten Täuschkörper | 1,4/1,8 · 1,8/2,2 · 2,4/2,8 | 9 · 6 · 5 | 30 · 55 · 90 | 18 · 32 · 52 |
| Torpedo | **Belagerung** | gegen Stationen ×1,5, gegen Schiffe ×0,7 | – · – · 4/6 | – · – · 3 | – · – · 260 | – · – · 80 |
| Torpedo | **EMP** | Türme und Antrieb 5 s aus | – · – · 4/6 | – · – · 3 | – · – · 52 | – · – · 80 |
| Torpedo | **Leichttorpedo** | schneller, trifft wendigere Ziele | – · – · 2,8/4,2 | – · – · 5 | – · – · 156 | – · – · 56 |
| Minenwerfer | **Näherung** | zündet in der Nähe | 1/2 · 1,2/2,5 · 1,6/3 | 10 · 8 · 6 | 28 · 49 · 84 | 10 · 18 · 30 |
| Minenwerfer | **Lockmine** | tarnt sich als Fracht | 1/2 · 1,2/2,5 · 1,6/3 | 5 · 4 · 3 | 40 · 70 · 120 | 10 · 18 · 30 |
| Minenwerfer | **Haftmine** | klebt am Ziel und bremst es 5 s | 1/2 · 1,2/2,5 · 1,6/3 | 10 · 8 · 6 | 24 · 42 · 72 | 10 · 18 · 30 |
| Punktverteidigung | **Laser** | keine Munition | 0,49/0,2 · 0,7/0,28 · 0,98/0,38 | keine | 7 · 10 · 14 | 3 · 5 · 8 |
| Punktverteidigung | **Flak** | Splitterwolke, trifft mehrere Raketen | 0,7/0,2 · 1/0,28 · 1,4/0,38 | 160 · 120 · 90 | 11 · 16 · 22 | 5 · 8 · 12 |
| Punktverteidigung | **Nahwächter** | Reichweite ×0,5 | 0,21/0,2 · 0,3/0,28 · 0,42/0,38 | 160 · 120 · 90 | 7 · 10 · 14 | 2 · 4 · 6 |
| Defense Pulse | **Wachfeuer** | gegen Jäger | 0,77/0,55 · 0,77/0,55 · 0,98/0,7 | keine | 13 · 13 · 22 | 8 · 8 · 14 |
| Defense Pulse | **Bollwerk** | gegen Großschiffe | 1,54/0,55 · 1,54/0,55 · 1,96/0,7 | keine | 27 · 27 · 48 | 19 · 19 · 32 |
| Defense Pulse | **Lähmer** | Antrieb des Ziels 3 s aus | 1,1/0,55 · 1,1/0,55 · 1,4/0,7 | keine | 7 · 7 · 13 | 12 · 12 · 20 |
| Bergbaustrahl (fest) | **Sprengbohrer** | Förderung ×1,5, ein Viertel geht verloren | 0,8/0,4 · 1/0,5 · 1,3/0,7 | keine | 6 · 12 · 24 | 9 · 18 · 36 |
| Bergbaustrahl (fest) | **Feinstrahl** | Förderung ×0,75, holt wertvolles Erz zuerst | 0,8/0,4 · 1/0,5 · 1,3/0,7 | keine | 5 · 9 · 18 | 6 · 12 · 24 |
| Bergbaustrahl (fest) | **Weitstrahl** | Reichweite ×1,6, Förderung ×0,7 | 0,8/0,4 · 1/0,5 · 1,3/0,7 | keine | 4 · 8 · 17 | 6 · 12 · 24 |

Turm-Fassungen (Munition wie fest):

| Waffe | Variante | Ladung/Cooldown | Schaden | Energie |
|---|---|---|---|---|
| Pulslaser (Turm) | Schnellfeuer | 0,66/0,55 · 0,75/0,6 · 0,87/0,7 | 10 · 18 · 29 | 7 · 13 · 22 |
| Pulslaser (Turm) | Brecher | 1,54/0,55 · 1,75/0,6 · 2,03/0,7 | 23 · 40 · 65 | 18 · 33 · 54 |
| Pulslaser (Turm) | Fernpuls | 1,32/0,55 · 1,5/0,6 · 1,74/0,7 | 16 · 29 · 47 | 13 · 24 · 40 |
| Autokanone (Turm) | Grundform | 0/0,15 · 0/0,2 · 0/0,3 | 2,1 · 4,2 · 7,7 | 0 · 0 · 0 |
| Autokanone (Turm) | Sturm | 0/0,09 · 0/0,12 · 0/0,18 | 1,4 · 2,8 · 5,6 | 0 · 0 · 0 |
| Autokanone (Turm) | Präzision | 0/0,27 · 0/0,36 · 0/0,54 | 3,5 · 7 · 12,6 | 0 · 0 · 0 |
| Autokanone (Turm) | Panzerbrecher | 0/0,15 · 0/0,2 · 0/0,3 | 2,1 · 4,2 · 7,7 | 0 · 0 · 0 |
| Bergbaustrahl (Turm) | Sprengbohrer | 1,1/0,55 · 1,3/0,65 · 1,6/0,85 | 8 · 16 · 32 | 14 · 24 · 45 |
| Bergbaustrahl (Turm) | Feinstrahl | 1,1/0,55 · 1,3/0,65 · 1,6/0,85 | 6 · 12 · 24 | 9 · 16 · 30 |
| Bergbaustrahl (Turm) | Weitstrahl | 1,1/0,55 · 1,3/0,65 · 1,6/0,85 | 6 · 11 · 22 | 9 · 16 · 30 |

### 4.4 Reichweiten, Geschosse und Schadensarten (neu)

| Waffe | Reichweite S · M · L | Schadensart | Geschoss |
|---|---|---|---|
| Pulslaser (fest und Turm) | 500 · 650 · 800 | Energie | sofort |
| Schwerer Laser | 700 · 900 · 1100 | Energie | sofort |
| Autokanone | 350 · 450 · 550 | Kinetik | sofort |
| Railkanone | 1000 · 1300 · 1600 | Kinetik | Flug, 2500 u/s |
| Schwarmraketen | 600 · 800 · – | Sprengkopf | zielsuchend, 550 u/s |
| Lenkraketen | 900 · 1200 · 1500 | Sprengkopf | zielsuchend, 500 u/s, Verfolger wendiger |
| Torpedo | – · – · 2000 | Sprengkopf | zielsuchend, 250 u/s, träge |
| Minenwerfer (Zündradius) | 30 · 50 · 80 | Sprengkopf | liegt hinter dem Schiff |
| Punktverteidigung | 150 · 200 · 300 | Kinetik (Laser: Energie) | sofort, nur gegen Geschosse und Drohnen |
| Defense Pulse | 500 · 650 · 800 | Energie | sofort |
| Bergbaustrahl (fest und Turm) | 160 · 220 · 300 | – | sofort |

| Schadensart | gegen Schild | gegen Hülle | verbraucht |
|---|---:|---:|---|
| Energie | ×1,25 | ×0,8 | nur Energie |
| Kinetik | ×0,7 | ×1,25 | Munition |
| Sprengkopf | ×1,0 | ×1,0 | Munition |

Varianten ändern die Reichweite wie in 4.3 beschrieben. Keine Waffe reicht weiter als der Scanner der eigenen Schiffsklasse (S 1200, M 1600, L 2200). Die Reichweite gehört zur Waffe; die Fassung bestimmt nur die Winkel und den Mindestabstand. Munition wird wie Täuschkörper angedockt fabriziert; die Sorten stehen im [Handelskonzept](trade-concept.md) §3.2.

Die Faktoren der Schadensart gelten getrennt: Der Anteil eines Schusses, der auf den Schild trifft, wird mit dem Schildfaktor gerechnet, der durchschlagende Rest mit dem Hüllenfaktor. Stationen haben keinen Schild. Bergbaustrahlen haben keine Schadensart und wirken unverändert.

### 4.5 Umsetzung in der Simulation

**Kennungen:** `weapon.<familie>.<variante>.<s|m|l>`, das Modul dazu `module.<…>`; die Grundform heißt `base`. Die vier älteren Kennungen `fixed_pulse`, `turret_pulse`, `turret_pulse_m` und `turret_pulse_l` bleiben, weil Spielstände auf sie verweisen.

**Gehäuse (Masse/Hull) der Familien ohne Wert in der Tabelle oben**, Varianten wiegen wie die Grundform:

| Familie | S | M | L |
|---|---|---|---|
| Autokanone fest | 50/25 | 100/50 | 170/85 |
| Autokanone Turm | 80/40 | 130/65 | 220/110 |
| Schwarmraketen | 45/20 | 90/40 | – |
| Torpedo | – | – | 200/90 |
| Minenwerfer | 60/30 | 110/50 | 180/80 |

**Weitere Startwerte (ohne Erprobung):**

| Wert | S · M · L |
|---|---|
| Stöße je Salve: Pulslaser, Schnellfeuer, Brecher | 3, 5, 2 |
| Raketen je Schuss: Schwarm, Dichtschwarm | 6 · 8, 9 · 12 |
| Explosionsradius Flächenschwarm | 60 · 90 · – |
| Explosionsradius Flak | 20 · 30 · 45 |
| Näherungsmine: Zünd- und Explosionsradius | 60 · 100 · 160 |
| Wendegeschwindigkeit in rad/s: Schwarm, Jäger, Lenkrakete, Verfolger, Torpedo, Leichttorpedo | 3 · 5 · 2 · 3,5 · 0,8 · 1,4 |
| Fluggeschwindigkeit Leichttorpedo | 375 u/s |

**Munition:** Energiewaffen haben keine. Stationstürme und die Stationsverteidigung werden unbegrenzt versorgt. Schiffe füllen angedockt jede Fassung paketweise aus `alloy` und `ore` (zuerst Stationslager, dann eigener Frachtraum), je 82 Cr Paketpreis etwa 1 `alloy` und 1 `ore`, mit dieser Rate je Fassung in Schuss/s: Kanonen- 40, Panzerbrecher- 20, Abwehr- 20, Flakmunition 10, Railgeschosse 2, Raketen, Schwarm und Minen 0,5, Torpedos 0,1. Eine im Spiel neu montierte Waffe ist leer; eine wieder eingebaute behält ihren Bestand.

**Montage:** Feste Waffen passen auf feste, Turmwaffen auf drehbare Fassungen, Werfer auf beide. Die Waffenfassungen von Standard, Scout, Miner und Hauler haben keine Waffenliste mehr; drehbare nehmen auch Defense-Module. Große feste Waffen passen nur auf den Holk (seine zwei Bugfassungen M/L, die auch Werfer nehmen). Große Turmwaffen nehmen der Deckturm (L) des Holk und die L-Türme von Horizont, Galeone, Seeadler, Horst, Zisterne und Albatros. Die drei Außenfassungen des Holk nehmen nur M. Stationen bestücken ihre L-Fassungen mit großen Waffen (`station-design.md` §2.1). Modellviewer und Showroom zeigen auf den L-Türmen der großen Schiffe große Waffenmodelle. Angedockt wird die Waffe einer Fassung in einem Schritt getauscht.

### 4.6 Geschosse, Wirkungen und Turmmodi (neu)

**Geschosse:** Railgeschosse, Raketen, Torpedos und Minen sind eigene Objekte mit Flugbahn, Lebensdauer und Treffer. Schiffe, Stationen und Asteroiden halten sie auf; das eigene Schiff trifft sich nicht selbst. Railgeschosse halten vor, soweit der Winkel der Fassung reicht; zielsuchende Geschosse starten innerhalb des Fassungswinkels und drehen dann mit ihrer Wendegeschwindigkeit. Zielsuchende Geschosse fliegen höchstens die 1,5-fache Reichweite, eine Mine liegt 120 s. Flächenschwarm und Näherungsmine wirken im Umkreis. Geschosse, Minen und Täuschkörper bleiben beim Sektorwechsel in ihrem Sektor und stehen im Spielstand; solange der Sektor nicht geladen ist, läuft nur ihre Lebensdauer ab.

**Minen:** Abzug ohne Ziel, die Mine liegt hinter dem Heck. Jedes fremde Schiff, das ihr mit dem Rumpf auf den Zündradius nahe kommt, löst sie aus, auch ein neutrales. Die Lockmine sieht für andere wie ein Frachtbehälter aus und wird von deren Punktverteidigung nicht beschossen. Die Haftmine halbiert die Höchstgeschwindigkeit für 5 s.

**Punktverteidigung:** arbeitet in jedem Turmmodus selbst. Sie schießt nur auf fremde Geschosse und Minen (Drohnen gibt es in der Simulation noch nicht) und dreht sich schon auf ein Geschoss ein, bevor es in Reichweite ist. Ihr Schaden zählt ohne Faktor gegen die Trefferpunkte des Geschosses; Flak trifft alles im Splitterradius. Schon die kleine zerstört eine Lenkrakete mit einem Treffer; M und L machen je Sekunde so viel Schaden wie S (Grundform `20`, Laser `14,3`, Flak rund `16`, Nahwächter `33`). Sie dreht mit mindestens `6 rad/s`, unabhängig von der Fassung (Schiffe und Stationen, alle Varianten und Größen); andere Waffen drehen mit der Geschwindigkeit der Fassung. Damit fängt ein nach vorn stehender Turm eines M-Schiffs auch eine Rakete von achtern aus 900 u ab, soweit Rumpf und Reichweite es zulassen (`ship-verification.md`).

| Geschoss | Trefferpunkte |
|---|---:|
| Railgeschoss, Schwarmrakete | 4 |
| Lenkrakete | 7 |
| Dichtschwarm | 8 |
| Mine | 12 |
| Torpedo | 14 |

**Täuschkörper:** fliegen mit 150 u/s nach allen Seiten und brennen 4 s. Ein zielsuchendes Geschoss, das bis auf 500 u an eine Salve seines Ziels herankommt, folgt einem davon; jeder Täuschkörper zieht nur ein Geschoss. Störfest überhört die erste, dritte … Salve, der es begegnet.

**Wirkungen:** Überlader: eigener Schild 3 s aus. EMP-Torpedo: Türme und Antrieb 5 s aus. Lähmer: Antrieb 3 s aus. Ein Schiff ohne Antrieb treibt weiter. Schneider: 1,5 s Dauerstrahl, der Schaden verteilt sich darauf; er reißt ab, wenn das Ziel Reichweite oder Winkel verlässt. Durchschlag: das Geschoss fliegt durch ein Schiff weiter und trifft das nächste mit 50 %. Sturm: jenseits der halben Reichweite geht jeder zweite Schuss an einem Schiff vorbei. Wirkungen enden beim Sektorwechsel.

**Bergbaustrahlen** auf Waffenfassungen fördern und beschädigen keine Schiffe. Sie nehmen den gewählten Asteroiden, sonst den nächsten, solange der Abzug gehalten wird. Die Vorliebe des Feinstrahls für wertvolles Erz hat noch keine Wirkung, weil es nur eine Erzsorte gibt.

**Versorgung:** Bekommt eine Waffe ihren Dauerbedarf nicht voll, schießt sie nicht.

**Höhenwinkel:** Drehbare Schiffsfassungen zielen bis `10°` unter ihre Montageebene (bei Seitenfassungen von der Bordwand aus). Was der eigene Rumpf verdeckt, bleibt verdeckt. Stationstürme haben ihre eigene Grenze.

**Turmmodi:** eine Einstellung je Spielerschiff für alle drehbaren Fassungen mit Kanonen und Lasern. Türme feuern ohne Abzug, sobald Modul und Fassung eingeschaltet sind.

| Modus | Ziele |
|---|---|
| Verteidigen (Standard) | wer das Schiff in den letzten 60 s getroffen hat |
| Mein Ziel | das gewählte Ziel, sonst wie Verteidigen |
| Feuer frei | jeder Feind in Reichweite und Winkel: Angreifer, als feindlich markierte Schiffe und Stationen, die auf das Schiff schießen |
| Aus | nichts; die Türme ziehen keine Energie |

Jeder Turm nimmt für sich das nächste Ziel, das er erreicht. Raketenwerfer, Minenleger, Bergbaustrahlen und feste Waffen schießen weiter nur auf Befehl. Stationstürme folgen ihrer eigenen Regel (`station-design.md` §2.1).

### 4.7 Trefferzufall (neu)

Große Waffen treffen kleine Schiffe nicht immer. Deshalb lohnen sich gegen Jäger Pulslaser und Raketen.

| Waffengröße | gegen Schiffsklasse S | gegen M | gegen L, XL, XXL und Stationen |
|---|---:|---:|---:|
| S | 100 % | 100 % | 100 % |
| M | 90 % | 100 % | 100 % |
| L | 75 % | 90 % | 100 % |

- **Würfeln:** schwerer Laser (auch Schneider), Autokanone, Railkanone und Torpedo, gleich ob ein Schiff oder ein Stationsturm schießt.
- **Treffen immer:** Pulslaser (fest, Turm, Defense Pulse), Schwarm- und Lenkraketen, Minen, Punktverteidigung und Bergbaustrahlen.
- **Zielklasse:** die Schiffsgröße aus den Schiffsdaten (`ship_stats`), gilt also für jede Klasse.
- **Ein Wurf je Schuss:** Er entscheidet für jedes Schiff, dem der Schuss begegnet. Wer an einem S-Schiff vorbeischießt, trifft also auch kein zweites S-Schiff, das zufällig im Weg liegt; Stationen und größere Schiffe dahinter werden normal getroffen.
- **Fehlschuss:** Ladung, Cooldown und Munition sind verbraucht, das Ziel nimmt keinen Schaden und keine Wirkung, gilt aber als angegriffen (seine Türme antworten). Ein Sofortstrahl und der Schneider gehen 4 u am Rumpf vorbei und enden 60 u dahinter, ohne Einschlagblitz. Railgeschoss und Torpedo fliegen neben das Ziel (mit Vorhalt), ein Torpedo sucht dann nicht mehr, und ihr Sprengradius verschont das verfehlte Schiff. Das Ereignis `ShotMissed` folgt auf `WeaponFired`.
- **Sturm** (§4.6) behält seine feste Regel „jeder zweite Schuss jenseits der halben Reichweite“; diese Fehlschüsse sind jetzt ebenso sichtbar. Der Trefferwurf kommt dazu.
- **Zufall:** `HitRandom` (SplitMix64) mit festem Startwert für ein neues Spiel. Nur Waffen, die verfehlen können, ziehen eine Zahl, in der Reihenfolge der Schüsse eines Simulationsschritts. Der Stand wird gespeichert, ein geladenes Spiel würfelt genau weiter.

## 4a. Täuschkörper (Munition)

**Festgelegt:** Jedes Schiff hat fest eingebaute Täuschkörperwerfer; sie belegen weder U- noch Waffenplätze. Ein Täuschkörper ist eine heiße, glühende Kugel, die Raketen ablenken soll. Täuschkörper sind **Munition** und müssen **fabriziert** werden.

**In der Simulation** (`crates/simulation/src/equipment.rs`, Startwerte ohne Erprobung):

- **Salve:** je Werfer 4 Stück, danach `3 s` Nachladezeit. Im Sektor Taste `J`.
- **Fertigung:** angedockt entstehen `2,5` Täuschkörper je Sekunde; je 10 Stück kosten `1 Alloy + 1 Ore`. Das Material kommt aus dem Lager der Station, sonst aus dem eigenen Frachtraum. Unterwegs wird nichts gefertigt, und die Fertigung braucht noch keine Energie.
- **Wirkung:** zielsuchende Geschosse folgen ihnen statt dem Schiff (§4.6).

| Schiffsklasse | Werfer | Magazin je Werfer | Magazin gesamt | Salven |
|---|---:|---:|---:|---:|
| S | 2 | 12 | 24 | 3 |
| M | 2 | 16 | 32 | 4 |
| L | 4 | 20 | 80 | 5 |
| XL | 4 | 24 | 96 | 6 |
| XXL | 4 | 32 | 128 | 8 |

Ausnahme: Der Amboss (M) hat wie sein Modell 4 Werfer, also Magazin 64 und Salven zu 16.

## 4b. U-Plätze und Scanner in der Simulation

- **Scanner:** bei jedem Schiff fest eingebaut, ohne U-Platz. Reichweite S/M/L/XL/XXL: `1200 / 1600 / 2200 / 2800 / 3500`. Noch ohne Wirkung, weil es keine Erfassung gibt.
- **U-Plätze:** Belegen und Leeren nur angedockt und nur am eigenen Schiff (`fit_utility`); eine Bedienung im Spiel fehlt noch. Die Belegung wird mit dem Schiff gespeichert. Beim Dachs sind die drei Plätze Hardpoints mit Bergbaulasern.
- **Wirkung:** bisher nur der Schildverstärker (`+25 %` Schildkapazität je Stück).

**Zellformat:** `Energie/s; Reichweite; Dauer/Abklingen in s; Wirkung`

| Modul | S | M | L | Wirkung bedeutet |
|---|---|---|---|---|
| Tarnung | 20; –; 20/40 | 32; –; 15/45 | – | – |
| Störsender | 6; 500; –; 1,4 | 10; 650; –; 1,5 | 16; 800; –; 1,6 | Faktor auf die Erfassungsdauer |
| EMP | 0; 200; 2/30; 2 | 0; 300; 3/35; 3 | 0; 400; 4/40; 4 | Ausfall in Sekunden |
| Schildverstärker | 0,25 | 0,25 | 0,25 | Anteil Schildkapazität |
| Bergbau | 8; 160; –; 2 | 16; 160; –; 4 | 32; 160; –; 8 | Einheiten je Sekunde |
| Reparatur | 12; 120; –; 30 | 24; 150; –; 60 | 48; 180; –; 120 | Hülle je Sekunde |
| Transfer | 8; 150; –; 20 | 16; 350; –; 50 | 32; 600; –; 120 | Volumen je Sekunde |
| Hangar | – | – | 64; –; –; 4 | Hangarplätze |

XL und XXL verwenden die Werte für L.

### Standardbelegung

| Schiff | U-Plätze |
|---|---|
| Lotse, Kompass | leer |
| Holk | Transfer, leer |
| Depesche, Hornisse | Tarnung |
| Sperber, Passat, Habicht | Störsender |
| Maulwurf | Bergbau |
| Schwalbe, Kranich | Schildverstärker |
| Storch | Reparatur |
| Biber | Reparatur, Transfer |
| Kogge | Transfer, Schildverstärker |
| Meridian | 2 × Bergbau, Reparatur |
| Dachs | 3 × Bergbau |
| Amboss | 2 × Reparatur, 2 × Transfer |
| Albatros | Schildverstärker, Störsender |
| Horizont | 2 × Störsender, EMP |
| Zisterne | 3 × Transfer, Reparatur |
| Galeone | 4 × Transfer, 2 × Störsender |
| Seeadler | Störsender, EMP |
| Horst | 4 × Hangar, 2 × Schildverstärker, 2 × Störsender |
| Polier | 2 × Reparatur, 2 × Transfer, 2 × leer |

## 5. Rückwärtskompatibilität und Gehäusemarken

**Empfehlung:** wertidentische, vorgeschlagene universelle Gehäuse verwenden. H40/H50/H70 sind dabei **keine bereits implementierten universellen Definitionen**.

| Legacy-Definition | Vorgeschlagene universelle Zuordnung |
|---|---|
| `standard_engine` / `scout_engine` / `hauler_engine` | Engine 1-M / Engine 1-S / Engine 1-L; Werte und klassenbasierte EngineDefinitions unverändert |
| `standard_generator` / `scout_generator` / `hauler_generator` / `miner_generator` | Standardreaktoren der Stufen 3 / 3 / 5 / 6 ([reactors.md](reactors.md) §2) |
| `standard_capacitor` / `scout_capacitor` / `hauler_capacitor` | Capacitor 1-M / -S / -L; Werte unverändert |
| `standard_cargo` / `scout_cargo` / `hauler_cargo` | Cargo 1-M / -S / -L; Werte unverändert |
| `fixed_pulse_module` | Fixed Pulse 1-S/H50 mit vorhandenen 50/25; `fixed_pulse` unverändert |
| `scout_fixed_pulse_module` | Fixed Pulse 1-S/H40 mit vorhandenen 40/20; dieselbe Waffendefinition |
| `turret_pulse_module` | Turret Pulse 1-S/H70 mit vorhandenen 70/35; `turret_pulse` unverändert |
| `repair_bay` | Repair 1-M, 90/40, 24 E/s |
| `production_bay` | Production 1-L, 160/70, 32 E/s |
| `station_defense` | Defense Pulse 1-M, 110/50, 16 E/s, weiterhin `turret_pulse` |

Alte IDs können als Migrationsaliase erhalten bleiben. `definition_order`, stabile Installationsreihenfolge und Aktivierungsflags müssen bei einer Migration so erhalten oder ausdrücklich versioniert werden, dass sich die deterministische Energieallokation nicht unbemerkt ändert.

Bei leerer Fracht und wertidentischer Substitution bleiben die Legacy-Massen exakt:

| Klasse | Standardmodulmasse | Gesamtmasse | Referenzmasse | `mass_factor` |
|---|---:|---:|---:|---:|
| Standard | 420 | **1.420** | 1.420 | **1** |
| Scout | 250 | **950** | 950 | **1** |
| Hauler | 520 | **2.320** | 2.320 | **1** |

Leere Legacy-Hardpoints bleiben leer; inaktive installierte Waffen zählen weiterhin zur Masse. Ein einheitliches H50 für Scout würde bei alter Referenz dagegen 960 Gesamtmasse, `950/960 = 0,989583` und +5 Modul-Hull erzeugen. Die Gehäuselösung vermeidet diese Änderung.

## 6. Anzahltreue Loadouts für alle 30 Schiffe

**Codes:** `ENG/GEN/CAP/CRG` = Engine/Generator/Capacitor/Cargo 1; `REP/PRD/CON/MIN/SRV/TRF/HNG/UTL` = Repair/Production/Construction/Mining/Survey/Transfer/Hangar/Utility 1.

**Waffen:** `FP/TP/DP/MSL/HFE/HFC/MB-F/MB-T/PD` = Fixed/Turret/Defense Pulse 1, Missile 1, Heavy Fixed Energy/Cannon 1, Mining Beam 1 und Point Defense 1.

Suffix immer **S/M/L**; `TP-S` verwendet H70; **SD** = ausschließlich Selbstverteidigung; `×n` = n Buchten oder Hardpoints.

Alle Zeilen sind Zielkonzepte. U-seitige Core-Pakete und neue Waffen-IDs benötigen die oben genannten ausdrücklichen Slot-Freigaben. CON, MIN, SRV, TRF, HNG und UTL sowie die Nutzung von REP und PRD an Schiffen und auf U-Plätzen sind Konzept. Dasselbe gilt für MSL, HFE, HFC, MB, PD sowie FP/TP in M/L.

### 1. Bauschiff

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 01 – Werft | 0F·2T·0M·4U | ENG-L; 2×GEN-L; 2×CAP-L; CRG-L; PRD-L; REP-M | — | 2×TP-S (SD) | — | 2×CON-M + 2×TRF-M |
| 02 – Reparaturwerft | 0F·3T·0M·3U | ENG-L; 2×GEN-L; CAP-L; CRG-M; REP-M | — | 3×TP-S (SD) | — | 3×REP-M |
| 03 – Bergungswerft | 0F·2T·0M·4U | ENG-L; 2×GEN-L; CAP-L; CRG-L; MIN-M | — | 2×TP-S (SD) | — | 2×UTL-L (Sicherung) + 2×MIN-M (Zerlegung) |

### 2. Jäger

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 04 – Sturmpfeil | 2F·0T·2M·0U | ENG-S; GEN-M; CAP-S; CRG-S | 2×FP-S/H40 | — | 2×MSL-S | — |
| 05 – Pfeil | 2F·0T·0M·1U | ENG-S; GEN-S; CAP-S; CRG-S | 2×FP-S/H40 | — | — | frei (1×U) |
| 06 – Spähpfeil | 1F·0T·0M·2U | ENG-S; GEN-S; CAP-S; CRG-S | 1×FP-S/H40 (SD) | — | — | 2×SRV-S |

### 3. Händler

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 07 – Karawane | 0F·4T·0M·6U | ENG-L; GEN-L; CAP-L; CRG-L | — | 4×TP-S (SD) | — | 6×CRG-M |
| 08 – Kontor | 0F·2T·0M·2U | ENG-M; GEN-M; CAP-M; CRG-M | — | 2×TP-S (SD) | — | 2×CRG-S |
| 09 – Kurier | 0F·1T·0M·1U | ENG-S; GEN-S; CAP-S; CRG-S | — | 1×TP-S (SD) | — | 1×CRG-S |

### 4. Schürfschiff

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 10 – Vermessungsstern | 0F·2T·0M·4U | ENG-M; GEN-M; CAP-M; CRG-M | — | 2×TP-S (SD) | — | 2×SRV-S + 2×SRV-M |
| 11 – Schürfer | 0F·2T·0M·3U | ENG-M; GEN-L; CAP-M; CRG-L | — | 2×TP-S (SD) | — | 3×MIN-M (Ore) |
| 12 – Gassammler | 0F·2T·0M·3U | ENG-M; GEN-L; CAP-L; CRG-L; UTL-M (Verdichtung) | — | 2×TP-S (SD) | — | 3×MIN-M (Gas) |

### 5. Multiklass

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 13 – Wechselwerk | 4 externe; Fest: 4F·0T·0M·0U; Drehbar: 0F·4T·0M·0U | ENG-M; GEN-M; CAP-M; CRG-M | Fest: 4×FP-S/H50; Drehbar: — | Fest: —; Drehbar: 4×TP-S | — | — |
| 14 – Allrounder | 1F·2T·0M·3U | ENG-M; GEN-M; CAP-M; CRG-M | 1×FP-S/H40 (SD) | 2×TP-S (SD) | — | CRG-M (Ore/Alloy) + GEN-M + CAP-M |

### 6. Fregatte

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 15 – Dauerwache | 2F·5T·0M·3U | ENG-M; GEN-L; CAP-L; CRG-M | 2×FP-S/H50 | 5×TP-S (SD) | — | GEN-M + CAP-L + CRG-M |
| 16 – Tiefenjäger | 2F·4T·2M·2U | ENG-M; GEN-L; CAP-M; CRG-S | 2×FP-S/H50 | 4×TP-S (SD) | 2×MSL-S (Nutzlast Tiefe) | SRV-M + CAP-M |
| 17 – Konvoischild | 0F·6T·2M·2U | ENG-M; GEN-L; CAP-L; CRG-S | — | 6×PD-M (Punkt/SD) | 2×MSL-M (Nutzlast Flächenabwehr) | SRV-M + CAP-L |

### 7. Korvette

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 18 – Küstenschwarm | 0F·2T·4M·1U | ENG-S; GEN-M; CAP-M; CRG-S | — | 2×TP-S (SD) | 4×MSL-S | 1×CRG-S |
| 19 – Küstenspeer | 2F·2T·0M·1U | ENG-S; GEN-M; CAP-S; CRG-S | 2×FP-S/H40 | 2×TP-S (SD) | — | 1×CAP-S |
| 20 – Tarnessel | 1F·2T·0M·2U | ENG-S; GEN-M; CAP-M; CRG-S | 1×FP-S/H40 (SD) | 2×TP-S (SD) | — | UTL-S (Signatur) + CAP-S |

### 8. Kanonenboot

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 21 – Glaskanne | 4F·1T·2M·1U | ENG-S; GEN-S; CAP-S; CRG-S | 4×HFE-M | 1×PD-S (Punkt/SD) | 2×MSL-S | frei (1×U) |
| 22 – Salve | 0F·1T·6M·0U | ENG-S; GEN-S; CAP-S; CRG-S | — | 1×PD-S (Punkt/SD) | 6×MSL-S | — |

Beide behalten den Glaskannen-Tradeoff: nur S-Core, kein U-Modul verbaut, keine Reparatur und keine zusätzlichen Energie-/Frachtmodule. Konkrete Klassen-Hull- und Energiebudgets bleiben festzulegen.

### 9. Tankschiff

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 23 – Außenpostentank | 0F·3T·0M·6U | ENG-L; 2×GEN-L; CAP-L; 2×CRG-L | — | 3×TP-S (SD) | — | 2×CRG-L + 2×TRF-M + GEN-M + CAP-L |
| 24 – Tanker | 0F·4T·0M·4U | ENG-M; 2×GEN-L; CAP-L; 2×CRG-L | — | 4×TP-S (SD) | — | 4×TRF-M |

### 10. Träger

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 25 – Kronenträger | 0F·8T·0M·8U | ENG-L; 3×GEN-L; 2×CAP-L; 2×CRG-L | — | 8×PD-S (Punkt/SD) | — | 2×HNG-L + 2×REP-M + GEN-M + CAP-L + SRV-M + TRF-M |
| 26 – Landungsfalke | 0F·6T·0M·6U | ENG-L; 2×GEN-L; CAP-L; 2×CRG-L | — | 6×TP-S (SD) | — | 2×HNG-M + REP-M + GEN-M + CAP-M + UTL-M (Landung/Bergung) |

### 11. Zerstörer

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 27 – Luftschild | 2F·8T·4M·2U | ENG-L; 2×GEN-L; CAP-L; CRG-M | 2×FP-S/H50 (Nah/SD) | 8×PD-M (Punkt/SD) | 4×MSL-M (Nutzlast Flächenabwehr) | SRV-L (Feuerleitung/Sensor) + GEN-M |
| 28 – Sturmgeleit | 4F·6T·2M·2U | ENG-L; 2×GEN-L; CAP-L; CRG-M | 4×FP-M | 6×TP-M (SD) | 2×MSL-M | SRV-M + REP-M |

### 12. Minenabwehr

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 29 – Minengeleit | 0F·4T·0M·4U | ENG-M; GEN-L; CAP-L; CRG-M | — | 4×TP-S (SD) | — | 2×SRV-M (Route) + 2×UTL-M (Räum-Effektoren) |
| 30 – Minenjäger | 0F·2T·0M·4U | ENG-M; GEN-L; CAP-L; CRG-S | — | 2×TP-S (SD) | — | 2×SRV-L (hochauflösend) + 2×UTL-M (Neutralisation) |

Wechselwerk-Fest/Drehbar und Allrounder-Paketwechsel sind nur angedockt vorgesehen. Wechselwerk nutzt in beiden Alternativen dieselben vier physischen externen Plätze.

### 13. Zusätzliche v3-Schiffe (Vorschlag)

Diese Schiffe gehören nicht zu den 30 Katalogschiffen und haben keinen Katalogeintrag; Modelle in [Schiffsmodelle](ship-models.md). Ihre Simulationsklassen montieren die Standardausrüstung aus `crates/simulation/src/fleet.rs` ([Fixwerte](ship-stats.md)). Passagier- und Rettungspakete sind als `UTL` geführt.

| Schiff | HP | Intern | F | T | M | U |
|---|---|---|---|---|---|---|
| 31 – Maulwurf | 1F·1T·0M·1U | ENG-S; GEN-S; CAP-S; CRG-S | 1×MB-F-S | 1×TP-S (SD) | — | 1×MIN-S (Ore) |
| 32 – Schwalbe | 0F·1T·0M·1U | ENG-S; GEN-S; CAP-S; CRG-S | — | 1×TP-S (SD) | — | frei (1×U) |
| 33 – Kranich | 0F·2T·0M·1U | ENG-M; GEN-M; CAP-M; CRG-M | — | 2×TP-S (SD) | — | 1×UTL-M (Passagiere) |
| 34 – Albatros | 0F·4T·0M·2U | ENG-L; 2×GEN-L; CAP-L; CRG-L | — | 4×TP-S (SD) | — | 2×UTL-L (Passagiere) |
| 35 – Storch | 0F·1T·0M·1U | ENG-S; GEN-S; CAP-S; CRG-S | — | 1×TP-S (SD) | — | 1×UTL-S (Medizin) |
| 36 – Biber | 0F·2T·0M·2U | ENG-M; GEN-L; CAP-M; CRG-M | — | 2×TP-S (SD) | — | 2×UTL-M (Schleppen) |
| 37 – Habicht | 2F·1T·0M·1U | ENG-S; GEN-S; CAP-S; CRG-S | 2×FP-S/H40 | 1×TP-S (SD) | — | frei (1×U) |
| 39 – Polier | 0F·2T·0M·6U | ENG-L; 3×GEN-M; CAP-L; CRG-L | — | 2×PD-M | — | 2×Reparatur, 2×Transfer, 2×frei |

## 7. Nachgerechnete Sonderfälle

### 7.1 Glaskannen

Die folgenden Werte beziehen sich auf die **Primärwaffen ohne PD-S**:

- **Glaskanne:** `4×HFE-M + 2×MSL-S`
  - Schaden: `4×70 + 2×30 = 340`
  - Ladeenergie: `4×55 + 2×18 = 256`
  - Modul-Hull einschließlich S-Core und PD-S: **420**
- **Salve:** `6×MSL-S`
  - Schaden: **180**
  - Ladeenergie: **108**
  - Modul-Hull einschließlich S-Core und PD-S: **260**

Die Hull-Werte enthalten den PD-S und sind keine Gesamt-Schiffshull. Würde der PD-S zusätzlich in dieselbe Salve eingerechnet, kämen je 4 Schaden und 3 Ladeenergie hinzu: 344/259 beziehungsweise 184/111. Es existiert keine implementierte Salvenmechanik.

Beide Glaskannen besitzen nur die minimale Core-Bestückung S, kein verbautes U-Modul (die Glaskanne hat einen freien U-Platz, die Salve keinen; nicht eingerechnet), keine Reparatur und keine zusätzlichen internen Generator-, Capacitor- oder Cargo-Module. Bei Energieknappheit hat der Antrieb weiterhin Vorrang. Die hohen Ladeenergien begrenzen die Feuerfolge, ohne die M2-Priorität umzukehren.

### 7.2 Wechselwerk

| Konfiguration | Masse | Hull | Schaden | Ladeenergie | Ammo |
|---|---:|---:|---:|---:|---:|
| Fest: 4×FP-S/H50 | 200 | 100 | 48 | 32 | 480 |
| Drehbar: 4×TP-S | 280 | 140 | 72 | 48 | 320 |

Das sind Katalogsummen über vier Hardpoints. Bei gleicher Klassenreferenz und leerer Fracht gilt für die Drehbar-Konfiguration relativ zur Fest-Referenz `mass_factor = R/(R+80)`. Der Wechsel ist nur angedockt zulässig; alte Instanzen werden als Stowed Module geführt und nicht doppelt gezählt.

Ein universeller External-Hardpoint benötigt dafür eine neue Docked-only-Mount-Modus- oder Konfigurationsdefinition, weil das aktuelle statische `is_rotating()` und die Waffen-Whitelist nicht beide Modi gleichzeitig akzeptieren.

Allrounder behält genau drei U-Plätze. Die gezeigten CRG/GEN/CAP-M-Pakete können nur angedockt und mit ausdrücklicher Typ-/Größenakzeptanz getauscht werden; Masse, Energie und `mass_factor` werden nach jedem Wechsel neu abgeleitet.

## 8. Offene Mechaniken und Validierung

**Neue Mechanik:** U-/Nichtwaffen-Hardpoints und External-Modi; Raketen-, Kanonen- und Point-Defense-Flug-/Trefferlogik; Mining, Gas, Survey und Ship-zu-Ship-Transfer; schiffseigene Konstruktion/Produktion/Reparatur/Bergung; Hangar/Start/Bergung, amphibische Funktionen, Signatur/EW sowie Minenerkennung, Klassifikation, Räumung und Neutralisation. Diese Punkte sowie neue IDs, Slotlisten, EngineDefinitions und Klassenbudgets müssen überprüfbar und testbar spezifiziert werden.

- **Anzahl und Klassen:** 30 eindeutige Schiffszeilen in zwölf Klassen. Alle vorhandenen F/T/M/U-Zahlen und U-Zuweisungssummen (freie Plätze mitgezählt) stimmen mit `ship-concepts.md` überein. Wechselwerk bleibt eine Schiffzeile mit **Fest 4F·0T·0M·0U** und **Drehbar 0F·4T·0M·0U** auf denselben vier externen Plätzen.
- **Core-Vollständigkeit:** Jede der 30 internen Listen enthält `ENG`, `GEN`, `CAP` und `CRG`; mindestens ein Generator ist stets intern enthalten.
- **Glaskannen:** Die unter Abschnitt 7 genannten Schadens-, Energie- und Modul-Hull-Summen wurden rechnerisch geprüft.
- **Wechselwerk:** Fest `200 Masse / 100 Hull / 48 Schaden / 32 Ladeenergie / 480 Ammo`; Drehbar `280 / 140 / 72 / 48 / 320` in derselben Reihenfolge.
- **Legacy:** Standard/Scout/Hauler bleiben unter der wertidentischen Migrationsannahme bei **1.420/950/2.320** Gesamtmasse, unveränderten Referenzmassen und **`mass_factor = 1`**.
- **Grenze:** Aktuelle M2-Whitelists, `accepted_sizes` und die klassenbasierte `EngineDefinition` bleiben maßgeblich. Neue universelle IDs, Gehäuse, Hardpoint-Freigaben und sämtliche 30 Klassenbudgets müssen explizit spezifiziert werden. **Die Loadouts sind daher keine Energie-/Massenfreigabe.**

Es wird nicht behauptet, dass dieser Entwurf codiert, gebaut, laufzeitgetestet oder auf einem Gerät getestet wurde.

## 9. Quellen und Prüfstand

| Quelle | Stand / SHA-256 |
|---|---|
| M2-`definitions.rs` aus Commit `9123513052588bf1e0833c2fcb0a5bae5341e39c` | `daaaa4df587d8446e87b37c1238f8e04156d3757ece8a62fd31927a553df3d01` |
| M2-`modules.rs` aus demselben Commit | `46c01086db5398e877534387211471b7ca42d83862e6e7c86735415541f3e049` |
| M2-`state.rs` aus demselben Commit | `c0ee56d0fa65936a059e5dcee7ffa47468755613d883830c4a3f760b6b496b01` |
| M2-Fachdokument `docs/m2.md` aus demselben Commit | `05acdb093537fc138dee3855058ba436ca533ceea2165b8f45c6a1e1436fe9e2` |
| Konzeptgrundlage `docs/ship-concepts.md` | `bdf00e63fe348d5022bd388066c70d4bbebb6a56caa1d0613aba5a7f1fb00806` |

Die M2-Dateien wurden für diesen Entwurf aus `feature/m2-complete` gelesen. Der aktuell ausgecheckte Docs-Branch enthält diesen Code nicht. Es wurden keine Original-APK-, Assembly- oder Laufzeitanalysen durchgeführt und keine Interstellar-Pilot-Runlog- oder Coverage-Einträge verändert.
