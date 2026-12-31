# Schiffskonzepte für Navpoint

- **Status:** Reine Konzeptsammlung, nicht implementiert und nicht gerätetestet.
- **Umfang:** 30 Schiffe in 12 Klassen; jede Klasse enthält zwei oder drei Schiffe.
- **Ausrichtung:** Navpoint-eigene Weiterentwicklung, lose an reale Marine- und Hilfsschiffrollen angelehnt.
- **Implementierungsbezug:** Die M2-Abgrenzung bezieht sich auf Commit `9123513052588bf1e0833c2fcb0a5bae5341e39c` aus `feature/m2-complete` (PR #6). Dieser reine Docs-Branch enthält keine Codeänderungen.

Dieses Dokument ist weder eine Beschreibung des aktuellen Navpoint-Spiels noch eine Dokumentation von Interstellar Pilot. Die Schiffe, Klassen, Hardpoint-Zählungen und Sonderfunktionen sind Vorschläge für eine spätere Spezifikation und Umsetzung.

## Abgrenzung zum aktuellen M2-Stand

Der aktuelle M2-Stand besitzt `fixed_pulse` und `turret_pulse` sowie die Hardpoint-Typen `FixedForward`, `External` und `RotatingTurret`. Vorhanden sind außerdem massen- und energieabhängiger Flug, Frachttransfers an Stationen sowie Stationsmodule für Reparatur, Produktion und Verteidigung.

Die folgenden Konzepte gehen darüber hinaus. Insbesondere sind noch **nicht implementiert**:

- Missile Launcher und Raketenflug beziehungsweise Raketenführung,
- Utility-Hardpoints und universelle externe Hardpoints,
- Bau, Bergung, Schürfung, Gassammlung und Vermessung,
- Schiff-zu-Schiff-Transfers,
- Hangars sowie Start und Bergung mitgeführter Schiffe,
- Tarnung, Signaturverwaltung und elektronische Kriegsführung,
- Minen, Minenerkennung und Minenabwehr,
- Besatzungs-, Landungs- und Entermechaniken.

Die Hardpoint-Angaben beschreiben deshalb ein **Zieldesign**, keinen derzeit installierbaren Inhalt.

## Hardpoint-Notation

| Kürzel | Bedeutung |
| --- | --- |
| **F** | Feste Vorwärtswaffe |
| **T** | Drehbarer Turm |
| **M** | Missile Launcher; neues Konzept |
| **U** | Utility-/Nichtwaffen-Hardpoint für Sensoren, Fracht, Werkzeuge oder Transfersysteme; neues Konzept |

Bei den Pulse-Waffen bezeichnet `fixed_pulse` die vorhandene feste Waffe und `turret_pulse` die vorhandene drehbare Waffe. Alle anderen Waffentypen und Zusatzsysteme sind Konzeptbestandteile.

## Klassenübersicht

| Klasse | Schiffe | Maßstab (`LOD0`-Länge) | Min / Soll / Max-Crew | Rettungskapseln (immer >= Max-Crew) | Klassenrolle |
| --- | ---: | --- | --- | --- | --- |
| Bauschiff | 3 | `2.2×` (`114–123 u`) | `4 / 12–16 / 24` | `3× medium` (`24` Plätze) | Stationsbau + mobiler Bau kleinerer Schiffe, mobiles Reparieren und reine Bergung (klar getrennte Rollen) |
| Jäger | 3 | `1.0×` (`22–26 u`) | `1 / 1 / 1–2` | `1×` Cockpit-Kapsel (`2` Plätze) | Abfangen, Aufklärung und schneller Angriff |
| Händler | 3 | `1.0×`–`2.7×` (`27 / 97 / 162 u`) | `1–6 / 1–16 / 2–24` | `1×` Cockpit (`09`), `2× medium` (`08`), `2× large` (`07`) | Massengut, allgemeiner Handel und Eiltransport |
| Schürfschiff | 3 | `2.2×` (`101–110 u`) | `3 / 8–10 / 16` | `2× medium` (`16` Plätze) | Erzabbau, Gassammlung und Vermessung |
| Multiklass | 2 | `1.6×` / `2.2×` (`64 / 97 u`) | `2–3 / 4–10 / 8–16` | `1× medium` (`13`), `2× medium` (`14`) | Angedockte Wechsel zwischen Kampf- und Versorgungskonfigurationen |
| Fregatte | 3 | `2.7×` (`160–171 u`) | `8 / 18–24 / 32` | `2× large` (`32` Plätze) | Eskorte, U-Boot-Jagd, Luftabwehr und Dauereinsatz |
| Korvette | 3 | `1.6×` (`61–66 u`) | `2 / 4–6 / 8` | `1× medium` (`8` Plätze) | Patrouille, Signaturreduktion und Raketenangriff im Küstenraum |
| Kanonenboot | 2 | `1.6×` (`51–59 u`) | `2 / 4–5 / 8` | `1× medium` (`8` Plätze) | Glaskannen mit Raketen- und Energiewaffen |
| Tankschiff | 2 | `2.7×` (`157–173 u`) | `6 / 12–16 / 24` | `2× large` (`32` Plätze) | Mobile Flottenversorgung und stationäre Außenpostversorgung |
| Träger | 2 | `3.0×` (`245–264 u`) | `16 / 48–60 / 80` | `5× large` (`26`: `80`) / `6× large` (`25`: `96` Plätze) | Flugzeug- und amphibische Trägerkonzepte |
| Zerstörer | 2 | `3.0×` (`224–228 u`) | `12 / 32–48 / 64` | `4× large` (`64` Plätze) | Universelle Eskorte und Flächenluftabwehr |
| Minenabwehr | 2 | `2.2×` (`110–119 u`) | `3 / 8–12 / 16` | `2× medium` (`16` Plätze) | Routenräumung und Einzelminenbekämpfung |

*(M2-Klassen im selben System: `Scout` `1.0×` `28 u` / Max-Crew `1` / `1×` Cockpit-Kapsel / `1T` / `160` Schild-HP; `Standard` `1.0×` `33 u` / Max-Crew `2` / `1×` Cockpit-Kapsel / `1T` / `260` Schild-HP; `11 Schürfer` (`Miner`) `2.2×` `110 u` / Max-Crew `16` / `2× medium` / `2T` / `650` Schild-HP; `Hauler` `2.6×` `178 u` / Max-Crew `24` / `2× large` = `32` Plätze / `2F` + `4T` / `1.400` Schild-HP. Die 360°-Schilde und 360°-Türme mit Selbstverdeckung sind für diese vier Simulationsklassen umgesetzt; alle Besatzungswerte und die übrigen 29 Konzeptschiffe bleiben Zielwerte.)*

## Rundumschutz: 360°-Schilde & gestaffelte Turm-Kurve

Alle Schiffe behalten eine flache, landefähige `-Y`-Unterseite ohne vorstehende Türme. Rundumschutz entsteht aus der Kombination zweier Systeme:

1. **360°-Kugelschilde (nach Größe & Rolle gestaffelt):** Schützen das gesamte Schiff inklusive Unterseite, sind energiegekoppelt (`EnergyPriority::WeaponsDefense`) und besitzen Treffer-Delay sowie ein längeres Reboot-Delay nach Schildbruch (`+3.0 s`).
2. **Gestaffelte `+Y`-Turm-Kurve mit 360°-Drehkranz & No-Fire-Selbstschutz:** Rotierende Türme drehen voll um `360°`, wahren eine deckfreie Mindestelevation (`min_pitch`) und werden bei blockierter Sichtlinie durch eigene Bauteile (Rumpf, Brücke, Insel, Kran, Kapsel, Flügel) deterministisch über `FireBlockReason::SelfOccluded` am Selbstbeschuss gehindert.

| Klasse / Rolle | Schiffe | Türme (`+Y`, bündig versenkt) | Schild-HP (360°) | Regen (`HP/s`) | Treffer-Delay | Status |
| --- | --- | --- | ---: | ---: | ---: | --- |
| **Jäger** (`1.0×`) | `04`, `05`, `06` | `0T` | `120 – 180` | `12 – 18` | `3.0 s` | Konzept |
| **Scout / Kurier** (`1.0×`) | `Scout`, `09 Kurier` | `1T` | `160 – 200` | `16 – 20` | `3.0 s` | `Scout`: Sim; `09`: Konzept |
| **Standard** (`1.0×`) | `Standard` | `1T` (`+2F`) | `260` | `22` | `3.5 s` | Sim |
| **Kanonenboote** (`1.6×`) | `21`, `22` | `1T` | `220 – 260` | `18 – 22` | `4.0 s` | Konzept |
| **Korvetten / Wechselwerk** (`1.6×`) | `18–20`, `13` | `2T` (`13`: `4E`) | `420 – 580` | `26 – 34` | `4.5 s` | Konzept |
| **Mittel Arbeit / Survey / Mining** (`2.2×`) | `01`, `03`, `08`, `10`, `11`, `12`, `14`, `30` | `2T` | `600 – 800` (`11`: `650`) | `28 – 36` (`11`: `30`) | `5.5 s` | `11`: Sim-Klasse `Miner`; übrige: Konzept |
| **Mittel Werft / Eskorte** (`2.2×`) | `02`, `29` | `3T` (`02`) / `4T` (`29`) | `900 – 1.150` | `38 – 45` | `5.5 s` | Konzept |
| **Groß Frachter / Tanker** (`2.6–2.7×`) | `Hauler`, `07`, `23`, `24` | `2F` + `4T` (`Hauler`) / `3T` (`23`) / `4T` (`07`, `24`) | `1.300 – 1.800` (`Hauler`: `1.400`) | `40 – 55` (`Hauler`: `45`) | `6.5 s` | `Hauler`: Sim; übrige: Konzept |
| **Fregatten** (`2.7×`) | `16` / `15` / `17` | `4T` / `5T` / `6T` | `1.800 – 2.600` (`17`: `2.600`) | `60 – 85` | `6.0 s` | Konzept |
| **Zerstörer** (`3.0×`) | `28` / `27` | `6T` / `8T` | `3.800 – 4.400` | `95 – 115` | `7.5 s` | Konzept |
| **Träger** (`3.0×`) | `26` / `25` | `6T` / `8T` (Punktverteidigung) | `5.000 – 6.200` | `110 – 130` | `8.5 s` | Konzept |

## 1. Klasse „Bauschiff“

Massereiche Unterstützungsschiffe für Neubau, Reparatur und Bergung. Ihre Größe und ihr Energiebedarf begrenzen Geschwindigkeit und Wendigkeit.

### 01 – Bauschiff (stabile ID: `ship.concept.01.werft`)

- **Rolle:** Bauschiff — wird benötigt, um Stationen zu bauen, und kann mobil kleinere Schiffe bauen.
- **Funktion:** Ein künftiger Produktionsprozess würde Cargo, Module und Energie für den Stationsbau sowie den mobilen Bau kleinerer Schiffe verbrauchen. Vier U-Plätze repräsentieren Montagearme und Materialzuführungen; die hohe Eigenmasse macht das Bauschiff träge.
- **Hardpoints:** `0F · 2T · 0M · 4U`; beide Türme mit `turret_pulse` dienen ausschließlich der Selbstverteidigung (Bug- und Heckdeckung).

### 02 – Reparaturwerft (stabile ID: `ship.concept.02.reparaturwerft`)

- **Rolle:** Mobiles Reparieren beschädigter Schiffe (Rümpfe und defekte Module).
- **Funktion:** Ersatzteile aus dem Cargo und Energie würden Hull- und Modulwerte direkt im Raum wiederherstellen. Drei U-Plätze nehmen Reparaturarme auf; während der Reparatur ist das Schiff besonders schutzbedürftig. Kein Stations- oder Schiffsneubau.
- **Hardpoints:** `0F · 3T · 0M · 3U`; drei Türme zur rundum überlappenden Selbstverteidigung während Reparatureinsätzen.

### 03 – Bergungsschiff (stabile ID: `ship.concept.03.bergungswerft`)

- **Rolle:** Reines Bergungsschiff (Wrackbergung und -zerlegung). Keine Bau- oder Reparaturwerft.
- **Funktion:** Wrackmasse würde unter Energieverbrauch in verwertbare Fracht überführt. Cargo-Kapazität und verfügbare Energie begrenzen die Ausbeute; vier U-Plätze tragen Greif- und Sicherungsarme.
- **Hardpoints:** `0F · 2T · 0M · 4U`; zwei Türme zur Selbstverteidigung, keine Primärwaffen.

## 2. Klasse „Jäger“

Kleine, schnelle Schiffe für Abfangen, Aufklärung und kurze Angriffe. Wenig Cargo und Hull werden gegen Geschwindigkeit und Schadensspitzen eingetauscht.

### 04 – Sturmpfeil

- **Rolle:** Schneller Angriff gegen priorisierte Ziele.
- **Funktion:** Zwei feste Pulse und zwei künftige Raketenstarter ermöglichen kurze, schwere Angriffsläufe. Hoher Energiebedarf und geringe Ausdauer begrenzen längere Gefechte.
- **Hardpoints:** `2F · 0T · 2M · 0U`; F und M sind Primärwaffen, ohne separate Utility- oder Verteidigungsausrüstung.

### 05 – Pfeil

- **Rolle:** Schneller Abfangjäger.
- **Funktion:** Geringe Masse und auf Vortrieb konzentrierte Energie unterstützen schnelle Abfangmanöver. Die beiden vorhandenen `fixed_pulse` bilden die gesamte Bewaffnung.
- **Hardpoints:** `2F · 0T · 0M · 1U`; beide F sind Primärwaffen, der eine U-Platz ist frei für Ausrüstung.

### 06 – Spähpfeil

- **Rolle:** Aufklärung und Zielmeldung.
- **Funktion:** Zwei künftige Sensor-U-Plätze würden Kontakte erfassen und an verbündete Schiffe melden. Geschwindigkeit hat Vorrang vor Cargo und Bewaffnung.
- **Hardpoints:** `1F · 0T · 0M · 2U`; das einzelne `fixed_pulse` dient nur der Selbstverteidigung.

## 3. Klasse „Händler“

Handels- und Transportschiffe mit unterschiedlicher Cargo-Größe. Zusätzliche Frachtmasse verändert über die vorhandene Massenformel unmittelbar Beschleunigung und Wendigkeit.

### 07 – Karawane

- **Rolle:** Massenguttransport über große Distanzen.
- **Funktion:** Sechs U-Laderaumerweiterungen und große Cargo-Kapazität ermöglichen große Handelsmengen. Hohe Eigen- und Frachtmasse senken Geschwindigkeit, Beschleunigung und Wendigkeit.
- **Hardpoints:** `0F · 4T · 0M · 6U`; vier Türme (Bug, Flankenschultern, Heck) dienen nur der Selbstverteidigung.

### 08 – Kontor

- **Rolle:** Ausgewogener allgemeiner Handel.
- **Funktion:** Transportiert unterschiedliche Güter zwischen Stationen und bietet moderate Cargo- und Modulkapazität. Damit ist es flexibler als die Karawane, aber weniger spezialisiert.
- **Hardpoints:** `0F · 2T · 0M · 2U`; U erweitert den Laderaum, beide T sind leichte Selbstverteidigung.

### 09 – Kurier

- **Rolle:** Schneller Transport kleiner, zeitkritischer Ladungen.
- **Funktion:** Sehr geringe Masse und auf Vortrieb konzentrierte Energie ermöglichen kurze Lieferzeiten. Der kleine Cargo-Aufsatz ist für Dokumente, Ersatzteile oder hochwertige Einzelgüter gedacht.
- **Hardpoints:** `0F · 1T · 0M · 1U`; U ist ein Nichtwaffen-Cargo-Aufsatz, T nur Selbstverteidigung.

## 4. Klasse „Schürfschiff“

Ressourcen- und Forschungsschiffe mit waffenlosen Arbeits-Hardpoints. Extraktion und Datenerzeugung wären neue spielmechanische Systeme.

### 10 – Vermessungsstern

- **Rolle:** Vermessung, Forschung und Kartenerstellung.
- **Funktion:** Vier U-Sensorplätze würden Energie in Vermessungsdaten umwandeln. Diese Daten könnten als eigene Cargo-Art gespeichert und später ausgewertet werden; es findet kein Ressourcenabbau statt.
- **Hardpoints:** `0F · 2T · 0M · 4U`; beide T sind leichte Selbstverteidigung (Bug und Heck).

### 11 – Schürfer

- **Rolle:** Erzabbau und Erztransport.
- **Funktion:** Drei U-Extraktionsanlagen würden Energie verbrauchen und Ore in den Cargo überführen. Anlagenmasse und Cargo-Kapazität begrenzen die Ausbeute.
- **Hardpoints:** `0F · 2T · 0M · 3U`; alle U sind Nichtwaffen-Werkzeuge, beide T dienen der rundum überlappenden Selbstverteidigung (`MINER_HARDPOINTS`).

### 12 – Gassammler

- **Rolle:** Gassammlung, Verdichtung und Gastransport.
- **Funktion:** Drei U-Kollektoren würden eine neue Gasressource aus der Umgebung aufnehmen und im Cargo speichern. Dafür müssten Gasfracht, Sammelmechanik und Verarbeitung erst eingeführt werden.
- **Hardpoints:** `0F · 2T · 0M · 3U`; U sind Sammelsysteme, beide T nur Selbstverteidigung.

## 5. Klasse „Multiklass“

Modulare Mehrzweckschiffe, deren Rolle durch **angedockte Paketwechsel** verändert wird. Der Wechsel verändert Modulmasse und Energiebedarf.

### 13 – Wechselwerk

- **Rolle:** Modularer Mehrzweckkämpfer.
- **Funktion:** Vier universelle externe Hardpoints wären als Konzept zwischen zwei Konfigurationen wechselbar: vier `fixed_pulse` für gebündeltes Vorwärtsfeuer oder vier `turret_pulse` für flexible Zielverfolgung. Fracht und Modulmasse verändern zusätzlich die Flugwerte.
- **Hardpoints:** `4 universelle externe Plätze`; Konfiguration **Fest:** `4F · 0T · 0M · 0U`, Konfiguration **Drehbar:** `0F · 4T · 0M · 0U`.

### 14 – Allrounder

- **Rolle:** Modularer Fracht- und Versorgungsträger.
- **Funktion:** Drei U-Plätze würden angedockt zwischen Ore-/Alloy-Frachtpaketen und Generator-/Capacitor-Paketen wechseln. Reparatur und Ore→Alloy-Produktion bleiben dabei vorerst Stationsaktionen.
- **Hardpoints:** `1F · 2T · 0M · 3U`; F und beide T mit Pulse-Waffen dienen ausschließlich der Selbstverteidigung.

## 6. Klasse „Fregatte“

Mittlere Eskorten mit einer Mischung aus Primärbewaffnung, Selbstverteidigung sowie Energie- und Frachtreserven.

### 15 – Dauerwache

- **Rolle:** Langlebige Allroundfregatte für Patrouille und Eskorte.
- **Funktion:** Generator, Capacitor und Fracht auf drei U-Plätzen unterstützen lange Einsätze. Zwei feste Pulse bilden die Primärbewaffnung; Antrieb behält bei Energieknappheit Vorrang.
- **Hardpoints:** `2F · 5T · 0M · 3U`; F ist Primärbewaffnung, fünf gestaffelte T sichern alle Quadranten.

### 16 – Tiefenjäger

- **Rolle:** Eskortenfregatte gegen verborgene oder tief liegende Ziele.
- **Funktion:** Zwei künftige Tiefenladungs-Raketen und Sensoren bilden die Jagdausrüstung. Feste Pulse sichern zusätzlich den begleiteten Verband; Raketen- und Modullast beeinflussen die Wendigkeit.
- **Hardpoints:** `2F · 4T · 2M · 2U`; F und M sind Primärwaffen, vier T sichern Bug, Flanken und Heck, U trägt Sensorik und Energie.

### 17 – Konvoischild

- **Rolle:** Luftabwehr- und Konvoischutzfregatte.
- **Funktion:** Zwei Raketenstarter bekämpfen ferne Ziele, während zwei Türme nahe Angreifer abwehren. Energie- und Sensorpakete unterstützen längere Eskorten, ohne selbst die Angriffsspitze zu bilden.
- **Hardpoints:** `0F · 6T · 2M · 2U`; M ist Primärbewaffnung, sechs T bilden dichte Punkt- und Selbstverteidigung über Bug, Flankensponsons und Heck.

## 7. Klasse „Korvette“

Schnelle Küsten- und Patrouillenschiffe mit geringerer Ausdauer und Bewaffnung als Fregatten.

### 18 – Küstenschwarm

- **Rolle:** Raketenbewaffnete Angriffskorvette im Küstenraum.
- **Funktion:** Vier M-Starter tragen die gesamte Primärlast für schnelle Angriffe. Starter-, Munitions- und optionale Frachtmasse verschlechtern Geschwindigkeit und Wendigkeit.
- **Hardpoints:** `0F · 2T · 4M · 1U`; alle M sind Primärwaffen, beide T (Bug/Heck) dienen der Selbstverteidigung.

### 19 – Küstenspeer

- **Rolle:** Patrouillen- und Abfangkorvette.
- **Funktion:** Ein Kontakt wird manuell über TARGET gewählt und mit zwei `fixed_pulse` im Vorwärtsarc bekämpft. Ein Turm sichert beim Abdrehen ab; Energie oder kleine Fracht beeinflussen die Verfolgung.
- **Hardpoints:** `2F · 2T · 0M · 1U`; F ist Primärbewaffnung, beide T (Rücken/Heck) sichern 360° beim Abdrehen.

### 20 – Tarnessel

- **Rolle:** Patrouille mit reduzierter Signatur.
- **Funktion:** Zwei U-Plätze wären für künftige Signatur- und Energiemodule vorgesehen. Ohne diese neue Mechanik verhält sich das Schiff wie eine normale, leicht bewaffnete Patrouillenkorvette.
- **Hardpoints:** `1F · 2T · 0M · 2U`; F und beide versenkten T dienen nur der Selbstverteidigung, es gibt keine Primärwaffen.

## 8. Klasse „Kanonenboot“

Ausdrückliche **Glaskannen**: sehr hohe Schadensspitzen gegen sehr niedrige Hull, kleine Capacitor und kaum defensive Reserven.

### 21 – Glaskanne

- **Rolle:** Kombinierte Energie- und Raketen-Glaskanne.
- **Funktion:** Vier schwere feste Energiewaffen und zwei Raketenstarter erzeugen extreme Schadensspitzen. Die hohe Ladeenergie konkurriert mit dem Antrieb um den sehr kleinen Capacitor; jeder Treffer ist kritisch.
- **Hardpoints:** `4F · 1T · 2M · 1U`; F und M sind Primärwaffen, der einzige T bietet minimale Punktverteidigung, der eine U-Platz ist frei für Ausrüstung.

### 22 – Salve

- **Rolle:** Spezialisierte Raketensalven-Glaskanne.
- **Funktion:** Sechs M-Starter konzentrieren das gesamte Design auf maximale Salven. Der Verzicht auf F und U spart Masse, aber kleine Energieerzeugung und Capacitor begrenzen die Salvenfolge.
- **Hardpoints:** `0F · 1T · 6M · 0U`; alle M sind Primärwaffen, T ist die einzige minimale Selbstverteidigung.

## 9. Klasse „Tankschiff“

Versorgungsschiffe für Treibstoff, Wasser und Ersatzteile. Ihre Transferausrüstung ist unbewaffnet; Schiff-zu-Schiff-Transfers existieren in M2 noch nicht.

### 23 – Außenpostentank

- **Rolle:** Stationäre Versorgung eines festen Außenpostens.
- **Funktion:** Hohe Cargo-Kapazität für Treibstoff, Wasser und Ersatzteile. Die drei großen Drucktankröhren sind vorn und hinten mit gepanzerten Druckdom-Kappen sowie einem oberen Schutzschild abgekapselt; alle seitlichen Transferleitungen liegen geschützt in gepanzerten Leitungskanälen (keine freiliegenden Rohre). Sechs U-Plätze würden Lager-, Pumpen-, Transfer- und Energiemodule aufnehmen; die hohe Masse reduziert die Mobilität.
- **Hardpoints:** `0F · 3T · 0M · 6U`; drei Türme (Bug, Mitte, Heck) dienen nur der Selbstverteidigung.

### 24 – Tanker

- **Rolle:** Mobile Flottenversorgung.
- **Funktion:** Begleitet bewegliche Verbände und würde Treibstoff, Wasser und Ersatzmodule über vier U-Transferplätze weitergeben. Cargo- und Massebudget entscheiden über Reichweite und eskortenfähige Geschwindigkeit.
- **Hardpoints:** `0F · 4T · 0M · 4U`; U ist unbewaffnete Transferausrüstung, vier T (Bug, Flankenschultern, Heck) dienen nur der Selbstverteidigung.

## 10. Klasse „Träger“

Träger binden sehr viel Cargo, Masse und Energie für kleine Schiffe beziehungsweise Landemodule. Ihre eigene Bewaffnung bleibt auf Eigenschutz beschränkt.

### 25 – Kronenträger

- **Rolle:** Flottenflugzeugträger mit eigenem Luftgeschwader.
- **Funktion:** Acht U-Plätze würden Hangar, Start, Bergung, Energieversorgung und Reparatur von Flugmodulen bündeln. Diese Start- und Landesysteme müssten vollständig neu entwickelt werden.
- **Hardpoints:** `0F · 8T · 0M · 8U`; acht Punktverteidigungs-Türme entlang beider Flugdeck-Ränder nur zur Selbstverteidigung, keine eigenen Primärwaffen.

### 26 – Landungsfalke

- **Rolle:** Amphibischer Sturm- und Landungsträger.
- **Funktion:** Anstelle eines flottenweiten Luftgeschwaders transportiert er Landungs- und Sturmmodule. Sechs U-Plätze würden Hangar-, Start-/Bergungs-, Energie- und Reparaturfunktionen aufnehmen.
- **Hardpoints:** `0F · 6T · 0M · 6U`; sechs Türme (Bug, Flankenschultern, Heck) dienen ausschließlich der Selbstverteidigung.

## 11. Klasse „Zerstörer“

Schwere, primär bewaffnete Geleitschiffe. Raketenstart und -führung wären neue Mechaniken; Pulse-Waffen könnten auf dem vorhandenen System aufbauen.

### 27 – Luftschild

- **Rolle:** Dedizierter Flächenluftabwehrzerstörer.
- **Funktion:** Vier Raketenstarter und zwei U-Plätze für Feuerleitung, Sensoren und Energie schützen einen großen Raum. Die festen Pulse und Türme decken nur nahe Bedrohungen ab.
- **Hardpoints:** `2F · 8T · 4M · 2U`; M ist die Primärbewaffnung, F und acht gestaffelte T bilden dichte Sekundär- und Flächen-Punktverteidigung.

### 28 – Sturmgeleit

- **Rolle:** Universeller Geleitzerstörer.
- **Funktion:** Vier feste Pulse und zwei Raketenstarter ermöglichen flexible Geleit- und Angriffseinsätze. Zwei U-Plätze nehmen Sensor-, Energie- und Reparatursysteme auf; die Flächenluftabwehr bleibt dem Luftschild vorbehalten.
- **Hardpoints:** `4F · 6T · 2M · 2U`; F und M sind Primärwaffen, sechs T (Bug-Zitadelle, Flankenschultern, Heck) sichern alle Quadranten.

## 12. Klasse „Minenabwehr“

Spezialisierte Unterstützungsschiffe mit unbewaffneten Missionssystemen. Minenerkennung, Klassifikation und Neutralisation wären vollständig neue Mechaniken.

### 29 – Minengeleit

- **Rolle:** Routenräumung und Schutz von Geleitzügen.
- **Funktion:** Vier U-Plätze würden Routensensoren und Räum-Effektoren tragen, um Wege durch möglicherweise vermintes Gebiet freizumachen. Das Schiff untersucht nicht primär jede einzelne Mine.
- **Hardpoints:** `0F · 4T · 0M · 4U`; U ist nicht bewaffnete Missionsausrüstung, vier T (Bug, Schultern, Heck) sichern während der Räumung.

### 30 – Minenjäger

- **Rolle:** Suche und Neutralisation einzelner Minen.
- **Funktion:** Hochauflösende U-Sensoren würden Objekte erkennen und klassifizieren; weitere U-Effektoren würden die bestätigte Mine neutralisieren. Die präzisere Einzeluntersuchung unterscheidet ihn vom Minengeleit.
- **Hardpoints:** `0F · 2T · 0M · 4U`; alle U sind Sensor-/Effektorsysteme, beide T (Bug und Heck) dienen der Selbstverteidigung.

## Nachtrag: Bauschiff Polier

Der **Polier** (`ship.concept.39.polier`, Industrie, XL) kam nach den 30 Konzepten dazu und hat keinen Katalogeintrag. Er ist ein großes, träges Bauschiff für Stationen, Plattformen und Satelliten, mit Rundumschutz wie eine Fregatte und nur zwei Türmen zur Punktverteidigung. Werte: [Fixwerte der Schiffe](ship-stats.md), Modell: [Schiffsmodelle](ship-models.md#bauschiff-polier).

## Abgleich mit der Interstellar-Pilot-Dokumentation

- **Zeitpunkt:** 2026-12-26, read-only Abgleich der lokalen Dokumente.
- **Beweisgrenze:** Die Quellen beschreiben Interstellar Pilot 2.0.61/2061 statisch, nicht Navpoint und nicht das Original zur Laufzeit. `runtime_verified` bleibt unverändert bei null. Ein **NF**-Befund bedeutet nur „in den neun lokalen Dokumenten nicht gefunden“ und beweist nicht, dass das Original die Funktion nicht besitzt.

**Statuskürzel:** **D** = im Original statisch dokumentiert; **P** = nur teilweise oder als Analogie ableitbar; **NF** = im lokalen Korpus nicht gefunden. Keiner der 30 Navpoint-Schiffsnamen ist in den Dokumenten belegt. Die folgenden Zuordnungen sind daher Funktionsvergleiche, keine Bestätigung eigener Original-Schiffsklassen.

**Quellenkürzel:** [A](analysis/interstellar-pilot/interstellar-pilot-apk-analyse.md) = APK-Analyse, [K](analysis/interstellar-pilot/interstellar-pilot-komponentenvertiefung.md) = Komponenten, [W](analysis/interstellar-pilot/interstellar-pilot-wirtschaftvertiefung.md) = Wirtschaft, [Dock](analysis/interstellar-pilot/interstellar-pilot-docking.md) = Docking, [KI](analysis/interstellar-pilot/interstellar-pilot-ki-vertiefung.md) = KI.

| Navpoint-Klasse und Schiffe | Befund in der Interstellar-Pilot-Doku | Bewertung der Navpoint-Empfehlung |
| --- | --- | --- |
| **Bauschiff:** Werft, Reparaturwerft, Bergungswerft | **D/P:** Shipyard, Repair, Factory und Scrapyard sowie Bau-/Dismantling-Ticks, `RepairAll`, Scavenge, Tractor und Tow sind belegt (`A:58-69,101-112,421-437,551-567`; `W:325-341`). Baupläne, Kosten und vollständige Bauabläufe bleiben offen. | Stationsfunktionen sind starke Anknüpfungspunkte. Eine mobile Werft, eigenständige Reparaturklasse und durchgehende Bergung-zu-Recycling-Kette sind nur **P**; die konkreten drei Schiffe sind eigene Konzepte. |
| **Jäger:** Sturmpfeil, Pfeil, Spähpfeil | **D/P:** `Scout=1` und `Fighter=2` sind Hull-Flags; Scout/Explore, Zielscans und Zielscores sind dokumentiert (`Dock:110-131`; `A:452-475,521-526`; `KI:87-123`). | Pfeil und Spähpfeil haben funktionale Analogien. Sturmpfeil kann auf dokumentierte Missile-Mechanik verweisen, aber seine konkrete Rolle und `2F+2M`-Bestückung ist nicht belegt. |
| **Händler:** Karawane, Kontor, Kurier | **D/P:** CargoTrader mit Bestands- und Fraktionspreisen, Handelsrouten sowie Courier-Missionen und Passagiertransport sind dokumentiert (`W:154-309,396-432`; `A:427-433,489-512`). | Kontor und Kurier haben klare funktionale Gegenstücke. Karawane ist nur aus Flotten und Handelsrouten **abgeleitet**; ein eigener Karawanen-Ablauf ist **NF**. |
| **Schürfschiff:** Vermessungsstern, Schürfer, Gassammler | **D/P/NF:** Asteroiden-Mining mit Mining-Laser, Zufalls-Yield, Depletion und Cargo-Aufnahme ist direkt beschrieben (`A:329-341`; `K:127,386`). Generische Scans/Intel existieren (`A:521-526`). Gas Cloud ist als Unit-Typ belegt, aber kein Gasertrag (`A:246,553-557`). | **Schürfer** ist der stärkste direkte Funktionsvergleich. **Vermessungsstern** ist nur **P** über allgemeine Scans. **Gassammler** ist **NF** für Sammlung, Gasfracht und Verarbeitung. |
| **Multiklass:** Wechselwerk, Allrounder | **P/NF:** Generische Components, ComponentBays, Orders und Fraktionsflags sind belegt (`A:58-83,452-475`; `K:9-32`). Ein universeller externer Hardpoint oder angedockter Rollenwechsel ist nicht beschrieben. | Modulare Komponenten sind eine Analogie, aber beide konkreten Paketwechsel und ihre Hardpoint-Layouts bleiben eigene Navpoint-Konzepte. |
| **Fregatte:** Dauerwache, Tiefenjäger, Konvoischild | **D/P:** `Frigate=4`, Escort/Protect/Patrol, Schilde und Point Defence sind belegt (`Dock:110-131`; `A:381-419`; `K:235-305,399-419`). | Die drei Rollen sind plausible Ableitungen. Tiefenjagd, Konvoischild-Spezialregeln und die genauen F/T/M/U-Zahlen sind nicht dokumentiert. |
| **Korvette:** Küstenschwarm, Küstenspeer, Tarnessel | **D/P/NF:** Im dokumentierten Hull-Enum ist kein `Corvette`-Gegenpart gefunden (`Dock:110-131`). Cloak-Zustände, Detection-Multiplier, Decloak beim Docking und Feuer-Gates sind dagegen direkt beschrieben (`K:62-72,307-341`; `Dock:96-103`). | Küstenschwarm und Küstenspeer haben keinen direkten Klassengegenpart. **Tarnessel** ist über Cloak/Detection **P**, aber Name, Korvettenrolle und U-Layout bleiben eigene Konzepte. |
| **Kanonenboot:** Glaskanne, Salve | **P/NF:** Laser, Projektile, `BurstRounds`, Missiles, Ammo und Point Defence sind belegt (`A:291-327`; `K:366-419`). `Gunboat`, `Cannon` und `Pulse` sind als benannte Typen **NF**. | Projektile und Burst-Schaden sind Bausteine für Salve. Die Glaskannen-Regel „sehr hoher Schaden bei sehr niedriger Hull/Energie“ und beide konkreten Layouts sind nicht dokumentiert. |
| **Tankschiff:** Außenpostentank, Tanker | **P/NF:** General Cargo, Trade, Outpost und `MaxTransferCargoDistance=600` sind belegt (`W:100-152`; `A:421-437,563-567`; `Dock:248-263`). Treibstoff als Fracht, Tankkapazität und Refuelling sind **NF**. | General-Cargo-Transport ist eine Analogie. Die treibstoffspezifische Funktion beider Schiffe und ihr Transferalgorithmus sind eigene Konzepte. |
| **Träger:** Kronenträger, Landungsfalke | **D/P:** Stationen und Schiffe teilen `UnitHangar`/`UnitHangarBay`; Schiffsprefabs besitzen Hangars, beispielsweise `UnitMagnus` mit sechs und `UnitOverlord` mit drei Bays bis `Frigate` (`Dock:23-34,237-242`). Logisches Dock/Undock ist beschrieben (`Dock:92-104,164-210`). | **Kronenträger** hat einen starken statischen Hangar-Vergleich. Eine eigene Trägerdoktrin und vollständige Start-/Rückhollogik sind nur **P**. Amphibische Landung/Boarding ist für **Landungsfalke NF**. |
| **Zerstörer:** Luftschild, Sturmgeleit | **D/P:** `Destroyer=8`, Escort/Protect, sechs Schildsegmente, Point Defence und Raketen-Countermeasures sind belegt (`Dock:110-131`; `A:381-419`; `K:235-305,399-419`; `KI:212-292`). | Beide Rollen sind funktional ableitbar. Die konkreten Schiffe, Spezialregeln und Hardpoint-Zahlen sind nicht dokumentiert. |
| **Minenabwehr:** Minengeleit, Minenjäger | **D/P/NF:** Minen als Waffenkategorie und aktive Raketen-/Minenvermeidung sind belegt (`A:153-165,395-400`). Countermeasures richten sich gegen Raketen, nicht nachweislich gegen Minen (`KI:212-292`). Ein Räum-/Sweeping-Pfad ist **NF**. | Minengeleit ist nur über Vermeidung und Eskorte **P**. Für Minenjäger, Detektion, Klassifikation und Neutralisation fehlt im Korpus ein direkter Gegenpart. |

### Übergreifende Unterschiede bei Waffen, Reichweite und Masse

| Thema | Interstellar-Pilot-Doku | Navpoint-Einordnung |
| --- | --- | --- |
| **F/T/M/U-Hardpoints** | Turrets, `WeaponArc`, `ignoreFiringArc`, Missiles und ComponentBays sind belegt; die konkreten F/T/M/U-Slot-Typen und Layouts sind nicht belegt (`K:9-32,129-143`; `A:320-327`). | Die Notation und alle Stückzahlen in diesem Dokument sind Navpoint-eigene Zielvorgaben. |
| **Pulse versus Laser/Projektile/Missiles** | Energieaufladung, Laser-Schaden, Projektile, `TurretType.Missiles`, Ammo, Countermeasures und Point Defence sind statisch beschrieben (`A:291-327`; `K:36-127,366-419`). Ein Typ namens `Pulse` ist **NF**. | `fixed_pulse` und `turret_pulse` sind eigene Navpoint-Definitionen und nicht als originale Typübernahme belegt. |
| **Reichweite und Arc** | Der dokumentierte Pfad verwendet `GetDistance2D` mit **X/Z ohne Y**, strikte Min/Max-Grenzen und `abs(wrappedBearing) <= 0.5 * WeaponArc.y` (`K:129-143`). | Navpoint verwendet verbindlich den vollen 3D-Abstand einschließlich Y; die M2-Grenzen sind einschließlich. Das ist eine bewusste Abweichung, keine übernommene Originalformel. |
| **Schaden und Schilde** | Zufälliger Laser-/Projektilschaden, sechs Schildsegmente, Point Defence und eine statisch sichtbare doppelte `InactiveFireMultiplier`-Anwendung bei Offscreen-Projektilen sind dokumentiert (`A:268-327`; `K:235-305`). | Das aktuelle Navpoint-M2 verwendet deterministischen Schaden pro Salve und besitzt noch keine Projektile oder Schildsegmente. Originalmechaniken dürfen nicht als vorhanden angenommen werden. |
| **Cargo und Flugmasse** | `EnginePower / Drag / Mass` ist dokumentiert; eine allgemeine Cargo-Ladung→`Unit.Mass`-Kopplung ist im Korpus **NF** (`K:185-209`; `W:139-152`). | Navpoint berechnet ausdrücklich `total_mass = dry + Module + Cargo` und skaliert Flugwerte über `mass_factor`. Das ist eine eigene, getestete M2-Regel. |

**Gesamtergebnis:** Die stärksten Original-Anknüpfungspunkte sind **Asteroiden-Mining, Handel/Courier, Turrets und Missiles, Cloak/Detection, Schiffe mit Hangars sowie Flotten-/Eskortenlogik**. Die 30 konkreten Navpoint-Schiffe und ihre Hardpoint-Layouts sind davon zu unterscheiden. Besonders **Gassammler, treibstoffspezifische Tankschiffe, universelle U-Hardpoints, Glaskannen als Archetyp und vollständige Minenabwehr** bleiben eigene Konzepte. Der Abgleich ändert weder die Original-Coverage noch einen Implementierungs- oder Laufzeitstatus.

## Umsetzungshinweise

1. **Zuerst Klassenregeln festlegen:** Pro Klasse müssen Hull-, Masse-, Energie-, Cargo- und Hardpoint-Budgets spezifiziert werden, bevor einzelne Schiffe balanciert werden.
2. **Vorhandene Mechanik wiederverwenden:** Pulse-Waffen, 3D-Arcs, endliche Turret-Rotation, Massenwirkung und priorisierte Energieverteilung sind die natürliche Grundlage für erste Varianten.
3. **Neue Systeme separat spezifizieren:** Raketen, Utility-Hardpoints, Bau-, Schürf-, Gas-, Hangar- und Minenfunktionen benötigen eigene Architekturentscheidungen und Headless-Tests.
4. **Keine stille Übernahme:** Erst eine bewusst spezifizierte, implementierte und getestete Navpoint-Regel darf als implementiertes Navpoint-Feature gelten.
