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

| Klasse | Schiffe | Klassenrolle |
| --- | ---: | --- |
| Bauschiff | 3 | Neubau, Reparatur und Bergung |
| Jäger | 3 | Abfangen, Aufklärung und schneller Angriff |
| Händler | 3 | Massengut, allgemeiner Handel und Eiltransport |
| Schürfschiff | 3 | Erzabbau, Gassammlung und Vermessung |
| Multiklass | 2 | Angedockte Wechsel zwischen Kampf- und Versorgungskonfigurationen |
| Fregatte | 3 | Eskorte, U-Boot-Jagd, Luftabwehr und Dauereinsatz |
| Korvette | 3 | Patrouille, Signaturreduktion und Raketenangriff im Küstenraum |
| Kanonenboot | 2 | Glaskannen mit Raketen- und Energiewaffen |
| Tankschiff | 2 | Mobile Flottenversorgung und stationäre Außenpostversorgung |
| Träger | 2 | Flugzeug- und amphibische Trägerkonzepte |
| Zerstörer | 2 | Universelle Eskorte und Flächenluftabwehr |
| Minenabwehr | 2 | Routenräumung und Einzelminenbekämpfung |

## 1. Klasse „Bauschiff“

Massereiche Unterstützungsschiffe für Neubau, Reparatur und Bergung. Ihre Größe und ihr Energiebedarf begrenzen Geschwindigkeit und Wendigkeit.

### 01 – Werft

- **Rolle:** Neubau von Schiffen und Modulen.
- **Funktion:** Ein künftiger Produktionsprozess würde Cargo, Module und Energie für die Montage verbrauchen. Vier U-Plätze repräsentieren Montagearme und Materialzuführungen; die hohe Eigenmasse macht die Werft unbeweglich.
- **Hardpoints:** `0F · 1T · 0M · 4U`; der Turm mit `turret_pulse` dient ausschließlich der Selbstverteidigung.

### 02 – Reparaturwerft

- **Rolle:** Reparatur beschädigter Rümpfe und Austausch defekter Module.
- **Funktion:** Ersatzteile aus dem Cargo und Energie würden Hull- und Modulwerte wiederherstellen. Drei U-Plätze nehmen Reparaturarme auf; während der Reparatur ist das Schiff besonders schutzbedürftig.
- **Hardpoints:** `0F · 2T · 0M · 3U`; beide Türme sind nur Selbstverteidigung.

### 03 – Bergungswerft

- **Rolle:** Bergung und Zerlegung von Wracks.
- **Funktion:** Wrackmasse würde unter Energieverbrauch in verwertbare Fracht überführt. Cargo-Kapazität und verfügbare Energie begrenzen die Ausbeute; vier U-Plätze tragen Greif- und Sicherungsarme.
- **Hardpoints:** `0F · 1T · 0M · 4U`; ein Turm zur Selbstverteidigung, keine Primärwaffen.

## 2. Klasse „Jäger“

Kleine, schnelle Schiffe für Abfangen, Aufklärung und kurze Angriffe. Wenig Cargo und Hull werden gegen Geschwindigkeit und Schadensspitzen eingetauscht.

### 04 – Sturmpfeil

- **Rolle:** Schneller Angriff gegen priorisierte Ziele.
- **Funktion:** Zwei feste Pulse und zwei künftige Raketenstarter ermöglichen kurze, schwere Angriffsläufe. Hoher Energiebedarf und geringe Ausdauer begrenzen längere Gefechte.
- **Hardpoints:** `2F · 0T · 2M · 0U`; F und M sind Primärwaffen, ohne separate Utility- oder Verteidigungsausrüstung.

### 05 – Pfeil

- **Rolle:** Schneller Abfangjäger.
- **Funktion:** Geringe Masse und auf Vortrieb konzentrierte Energie unterstützen schnelle Abfangmanöver. Die beiden vorhandenen `fixed_pulse` bilden die gesamte Bewaffnung.
- **Hardpoints:** `2F · 0T · 0M · 0U`; beide F sind Primärwaffen.

### 06 – Spähpfeil

- **Rolle:** Aufklärung und Zielmeldung.
- **Funktion:** Zwei künftige Sensor-U-Plätze würden Kontakte erfassen und an verbündete Schiffe melden. Geschwindigkeit hat Vorrang vor Cargo und Bewaffnung.
- **Hardpoints:** `1F · 0T · 0M · 2U`; das einzelne `fixed_pulse` dient nur der Selbstverteidigung.

## 3. Klasse „Händler“

Handels- und Transportschiffe mit unterschiedlicher Cargo-Größe. Zusätzliche Frachtmasse verändert über die vorhandene Massenformel unmittelbar Beschleunigung und Wendigkeit.

### 07 – Karawane

- **Rolle:** Massenguttransport über große Distanzen.
- **Funktion:** Sechs U-Laderaumerweiterungen und große Cargo-Kapazität ermöglichen große Handelsmengen. Hohe Eigen- und Frachtmasse senken Geschwindigkeit, Beschleunigung und Wendigkeit.
- **Hardpoints:** `0F · 2T · 0M · 6U`; beide Türme dienen nur der Selbstverteidigung.

### 08 – Kontor

- **Rolle:** Ausgewogener allgemeiner Handel.
- **Funktion:** Transportiert unterschiedliche Güter zwischen Stationen und bietet moderate Cargo- und Modulkapazität. Damit ist es flexibler als die Karawane, aber weniger spezialisiert.
- **Hardpoints:** `0F · 1T · 0M · 2U`; U erweitert den Laderaum, T ist leichte Selbstverteidigung.

### 09 – Kurier

- **Rolle:** Schneller Transport kleiner, zeitkritischer Ladungen.
- **Funktion:** Sehr geringe Masse und auf Vortrieb konzentrierte Energie ermöglichen kurze Lieferzeiten. Der kleine Cargo-Aufsatz ist für Dokumente, Ersatzteile oder hochwertige Einzelgüter gedacht.
- **Hardpoints:** `0F · 1T · 0M · 1U`; U ist ein Nichtwaffen-Cargo-Aufsatz, T nur Selbstverteidigung.

## 4. Klasse „Schürfschiff“

Ressourcen- und Forschungsschiffe mit waffenlosen Arbeits-Hardpoints. Extraktion und Datenerzeugung wären neue spielmechanische Systeme.

### 10 – Vermessungsstern

- **Rolle:** Vermessung, Forschung und Kartenerstellung.
- **Funktion:** Vier U-Sensorplätze würden Energie in Vermessungsdaten umwandeln. Diese Daten könnten als eigene Cargo-Art gespeichert und später ausgewertet werden; es findet kein Ressourcenabbau statt.
- **Hardpoints:** `0F · 1T · 0M · 4U`; T ist leichte Selbstverteidigung.

### 11 – Schürfer

- **Rolle:** Erzabbau und Erztransport.
- **Funktion:** Drei U-Extraktionsanlagen würden Energie verbrauchen und Ore in den Cargo überführen. Anlagenmasse und Cargo-Kapazität begrenzen die Ausbeute.
- **Hardpoints:** `0F · 1T · 0M · 3U`; alle U sind Nichtwaffen-Werkzeuge, T dient der Selbstverteidigung.

### 12 – Gassammler

- **Rolle:** Gassammlung, Verdichtung und Gastransport.
- **Funktion:** Drei U-Kollektoren würden eine neue Gasressource aus der Umgebung aufnehmen und im Cargo speichern. Dafür müssten Gasfracht, Sammelmechanik und Verarbeitung erst eingeführt werden.
- **Hardpoints:** `0F · 1T · 0M · 3U`; U sind Sammelsysteme, T nur Selbstverteidigung.

## 5. Klasse „Multiklass“

Modulare Mehrzweckschiffe, deren Rolle durch **angedockte Paketwechsel** verändert wird. Der Wechsel verändert Modulmasse und Energiebedarf.

### 13 – Wechselwerk

- **Rolle:** Modularer Mehrzweckkämpfer.
- **Funktion:** Vier universelle externe Hardpoints wären als Konzept zwischen zwei Konfigurationen wechselbar: vier `fixed_pulse` für gebündeltes Vorwärtsfeuer oder vier `turret_pulse` für flexible Zielverfolgung. Fracht und Modulmasse verändern zusätzlich die Flugwerte.
- **Hardpoints:** `4 universelle externe Plätze`; Konfiguration **Fest:** `4F · 0T · 0M · 0U`, Konfiguration **Drehbar:** `0F · 4T · 0M · 0U`.

### 14 – Allrounder

- **Rolle:** Modularer Fracht- und Versorgungsträger.
- **Funktion:** Drei U-Plätze würden angedockt zwischen Ore-/Alloy-Frachtpaketen und Generator-/Capacitor-Paketen wechseln. Reparatur und Ore→Alloy-Produktion bleiben dabei vorerst Stationsaktionen.
- **Hardpoints:** `1F · 1T · 0M · 3U`; F und T mit Pulse-Waffen dienen ausschließlich der Selbstverteidigung.

## 6. Klasse „Fregatte“

Mittlere Eskorten mit einer Mischung aus Primärbewaffnung, Selbstverteidigung sowie Energie- und Frachtreserven.

### 15 – Dauerwache

- **Rolle:** Langlebige Allroundfregatte für Patrouille und Eskorte.
- **Funktion:** Generator, Capacitor und Fracht auf drei U-Plätzen unterstützen lange Einsätze. Zwei feste Pulse bilden die Primärbewaffnung; Antrieb behält bei Energieknappheit Vorrang.
- **Hardpoints:** `2F · 2T · 0M · 3U`; F ist Primärbewaffnung, beide T nur Selbstverteidigung.

### 16 – Tiefenjäger

- **Rolle:** Eskortenfregatte gegen verborgene oder tief liegende Ziele.
- **Funktion:** Zwei künftige Tiefenladungs-Raketen und Sensoren bilden die Jagdausrüstung. Feste Pulse sichern zusätzlich den begleiteten Verband; Raketen- und Modullast beeinflussen die Wendigkeit.
- **Hardpoints:** `2F · 1T · 2M · 2U`; F und M sind Primärwaffen, T Selbstverteidigung, U trägt Sensorik und Energie.

### 17 – Konvoischild

- **Rolle:** Luftabwehr- und Konvoischutzfregatte.
- **Funktion:** Zwei Raketenstarter bekämpfen ferne Ziele, während zwei Türme nahe Angreifer abwehren. Energie- und Sensorpakete unterstützen längere Eskorten, ohne selbst die Angriffsspitze zu bilden.
- **Hardpoints:** `0F · 2T · 2M · 2U`; M ist Primärbewaffnung, T Punkt- und Selbstverteidigung.

## 7. Klasse „Korvette“

Schnelle Küsten- und Patrouillenschiffe mit geringerer Ausdauer und Bewaffnung als Fregatten.

### 18 – Küstenschwarm

- **Rolle:** Raketenbewaffnete Angriffskorvette im Küstenraum.
- **Funktion:** Vier M-Starter tragen die gesamte Primärlast für schnelle Angriffe. Starter-, Munitions- und optionale Frachtmasse verschlechtern Geschwindigkeit und Wendigkeit.
- **Hardpoints:** `0F · 1T · 4M · 1U`; alle M sind Primärwaffen, T nur Selbstverteidigung.

### 19 – Küstenspeer

- **Rolle:** Patrouillen- und Abfangkorvette.
- **Funktion:** Ein Kontakt wird manuell über TARGET gewählt und mit zwei `fixed_pulse` im Vorwärtsarc bekämpft. Ein Turm sichert beim Abdrehen ab; Energie oder kleine Fracht beeinflussen die Verfolgung.
- **Hardpoints:** `2F · 1T · 0M · 1U`; F ist Primärbewaffnung, T Selbstverteidigung.

### 20 – Tarnessel

- **Rolle:** Patrouille mit reduzierter Signatur.
- **Funktion:** Zwei U-Plätze wären für künftige Signatur- und Energiemodule vorgesehen. Ohne diese neue Mechanik verhält sich das Schiff wie eine normale, leicht bewaffnete Patrouillenkorvette.
- **Hardpoints:** `1F · 1T · 0M · 2U`; F und T dienen nur der Selbstverteidigung, es gibt keine Primärwaffen.

## 8. Klasse „Kanonenboot“

Ausdrückliche **Glaskannen**: sehr hohe Schadensspitzen gegen sehr niedrige Hull, kleine Capacitor und kaum defensive Reserven.

### 21 – Glaskanne

- **Rolle:** Kombinierte Energie- und Raketen-Glaskanne.
- **Funktion:** Vier schwere feste Energiewaffen und zwei Raketenstarter erzeugen extreme Schadensspitzen. Die hohe Ladeenergie konkurriert mit dem Antrieb um den sehr kleinen Capacitor; jeder Treffer ist kritisch.
- **Hardpoints:** `4F · 1T · 2M · 0U`; F und M sind Primärwaffen, der einzige T bietet minimale Punktverteidigung.

### 22 – Salve

- **Rolle:** Spezialisierte Raketensalven-Glaskanne.
- **Funktion:** Sechs M-Starter konzentrieren das gesamte Design auf maximale Salven. Der Verzicht auf F und U spart Masse, aber kleine Energieerzeugung und Capacitor begrenzen die Salvenfolge.
- **Hardpoints:** `0F · 1T · 6M · 0U`; alle M sind Primärwaffen, T ist die einzige minimale Selbstverteidigung.

## 9. Klasse „Tankschiff“

Versorgungsschiffe für Treibstoff, Wasser und Ersatzteile. Ihre Transferausrüstung ist unbewaffnet; Schiff-zu-Schiff-Transfers existieren in M2 noch nicht.

### 23 – Außenpostentank

- **Rolle:** Stationäre Versorgung eines festen Außenpostens.
- **Funktion:** Hohe Cargo-Kapazität für Treibstoff, Wasser und Ersatzteile. Sechs U-Plätze würden Lager-, Pumpen-, Transfer- und Energiemodule aufnehmen; die hohe Masse reduziert die Mobilität.
- **Hardpoints:** `0F · 2T · 0M · 6U`; beide Türme dienen nur der Selbstverteidigung.

### 24 – Tanker

- **Rolle:** Mobile Flottenversorgung.
- **Funktion:** Begleitet bewegliche Verbände und würde Treibstoff, Wasser und Ersatzmodule über vier U-Transferplätze weitergeben. Cargo- und Massebudget entscheiden über Reichweite und eskortenfähige Geschwindigkeit.
- **Hardpoints:** `0F · 2T · 0M · 4U`; U ist unbewaffnete Transferausrüstung, T nur Selbstverteidigung.

## 10. Klasse „Träger“

Träger binden sehr viel Cargo, Masse und Energie für kleine Schiffe beziehungsweise Landemodule. Ihre eigene Bewaffnung bleibt auf Eigenschutz beschränkt.

### 25 – Kronenträger

- **Rolle:** Flottenflugzeugträger mit eigenem Luftgeschwader.
- **Funktion:** Acht U-Plätze würden Hangar, Start, Bergung, Energieversorgung und Reparatur von Flugmodulen bündeln. Diese Start- und Landesysteme müssten vollständig neu entwickelt werden.
- **Hardpoints:** `0F · 4T · 0M · 8U`; vier Türme nur zur Punkt- und Selbstverteidigung, keine eigenen Primärwaffen.

### 26 – Landungsfalke

- **Rolle:** Amphibischer Sturm- und Landungsträger.
- **Funktion:** Anstelle eines flottenweiten Luftgeschwaders transportiert er Landungs- und Sturmmodule. Sechs U-Plätze würden Hangar-, Start-/Bergungs-, Energie- und Reparaturfunktionen aufnehmen.
- **Hardpoints:** `0F · 2T · 0M · 6U`; beide Türme dienen ausschließlich der Selbstverteidigung.

## 11. Klasse „Zerstörer“

Schwere, primär bewaffnete Geleitschiffe. Raketenstart und -führung wären neue Mechaniken; Pulse-Waffen könnten auf dem vorhandenen System aufbauen.

### 27 – Luftschild

- **Rolle:** Dedizierter Flächenluftabwehrzerstörer.
- **Funktion:** Vier Raketenstarter und zwei U-Plätze für Feuerleitung, Sensoren und Energie schützen einen großen Raum. Die festen Pulse und Türme decken nur nahe Bedrohungen ab.
- **Hardpoints:** `2F · 2T · 4M · 2U`; M ist die Primärbewaffnung, F und T sind Sekundär- beziehungsweise Punktverteidigung.

### 28 – Sturmgeleit

- **Rolle:** Universeller Geleitzerstörer.
- **Funktion:** Vier feste Pulse und zwei Raketenstarter ermöglichen flexible Geleit- und Angriffseinsätze. Zwei U-Plätze nehmen Sensor-, Energie- und Reparatursysteme auf; die Flächenluftabwehr bleibt dem Luftschild vorbehalten.
- **Hardpoints:** `4F · 2T · 2M · 2U`; F und M sind Primärwaffen, T Selbstverteidigung.

## 12. Klasse „Minenabwehr“

Spezialisierte Unterstützungsschiffe mit unbewaffneten Missionssystemen. Minenerkennung, Klassifikation und Neutralisation wären vollständig neue Mechaniken.

### 29 – Minengeleit

- **Rolle:** Routenräumung und Schutz von Geleitzügen.
- **Funktion:** Vier U-Plätze würden Routensensoren und Räum-Effektoren tragen, um Wege durch möglicherweise vermintes Gebiet freizumachen. Das Schiff untersucht nicht primär jede einzelne Mine.
- **Hardpoints:** `0F · 2T · 0M · 4U`; U ist nicht bewaffnete Missionsausrüstung, beide T nur Selbstverteidigung.

### 30 – Minenjäger

- **Rolle:** Suche und Neutralisation einzelner Minen.
- **Funktion:** Hochauflösende U-Sensoren würden Objekte erkennen und klassifizieren; weitere U-Effektoren würden die bestätigte Mine neutralisieren. Die präzisere Einzeluntersuchung unterscheidet ihn vom Minengeleit.
- **Hardpoints:** `0F · 1T · 0M · 4U`; alle U sind Sensor-/Effektorsysteme, der einzige T dient der Selbstverteidigung.

## Umsetzungshinweise

1. **Zuerst Klassenregeln festlegen:** Pro Klasse müssen Hull-, Masse-, Energie-, Cargo- und Hardpoint-Budgets spezifiziert werden, bevor einzelne Schiffe balanciert werden.
2. **Vorhandene Mechanik wiederverwenden:** Pulse-Waffen, 3D-Arcs, endliche Turret-Rotation, Massenwirkung und priorisierte Energieverteilung sind die natürliche Grundlage für erste Varianten.
3. **Neue Systeme separat spezifizieren:** Raketen, Utility-Hardpoints, Bau-, Schürf-, Gas-, Hangar- und Minenfunktionen benötigen eigene Architekturentscheidungen und Headless-Tests.
4. **Keine stille Übernahme:** Erst eine bewusst spezifizierte, implementierte und getestete Navpoint-Regel darf als implementiertes Navpoint-Feature gelten.
