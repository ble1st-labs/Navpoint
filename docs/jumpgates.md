# Jumpgates und Sektorverbindungen für Navpoint

- **Status:** Designvorlage. Ein erster Prototyp-Slice ist implementiert und getestet: zwei Sektoren (Startsektor und Blausektor mit einer blauen Station), deterministische Gatepaare als lila Raute, atomarer Ein-Sektor-Wechsel mit vollständigem Spielerzustandserhalt und Headless-Tests. Laden, Abklingzeit, Kapazität, Maut, Zoll, Richtlinien, Warteschlangen und Offscreen-Transits sind weiterhin nicht implementiert.
- **Zweck:** Nachvollziehbare Verbindungen zwischen Sektoren für Handel, Passagiere, Patrouillen und militärische Logistik.
- **Zugehörige Dokumente:** [Handels- und Produktionskonzept](trade-concept.md) und [Stationskatalog mit 22 Rollen](station-catalog.md).

Jumpgates sind **eigene sektorübergreifende Infrastruktur und keine 21. Stationsrolle**. Ein Gate kann einen Passagier- oder Zolldienst besitzen, ohne dass daraus ein eigenes Passagierterminal oder eine neue Stationsklasse entsteht.

## 1. Netzwerkmodell

Ein Sektor wird als Knoten und eine Jumpgate-Verbindung als Kante eines Routennetzes modelliert. Ein Schiff kann nicht ohne eine verfügbare Verbindung beliebig zwischen Sektoren wechseln.

Vorgeschlagene Definitionen und Zustände:

```text
SectorDefinition
├── sector_id
├── sector_policy
└── gate_endpoints[]

GateEndpointDefinition
├── endpoint_id                 # stabile physische Endpunkt-ID
├── sector_id
├── position: Vec3              # Y ist Höhe
├── gate_class
├── approach_radius
├── docking_radius
└── link_id

GateLinkDefinition
├── link_id                     # separate ID der Verbindung
├── endpoint_a
├── endpoint_b
├── allowed_gate_classes
├── base_transit_time
└── route_flags

GateRuntime
├── charge
├── cooldown
├── capacity
├── congestion
├── operational_state
└── queue

SectorPolicy
├── policy_version
├── security_rules
├── customs_rules
├── jumpgate_permissions
├── toll_rules
└── blockade_state
```

Die aktiven Sektorpositionen und Reichweiten verwenden weiterhin `Vec3` mit **Y als Höhe**. Annäherung, Ausrichtung und Docking prüfen den vollen 3D-Abstand. Die Regellogik bleibt in `crates/simulation`; Meshes, Routendarstellung und Eingaben gehören zu `crates/game`.

## 2. Transit als deterministischer Zustandsautomat

Ein Transit durchläuft beispielsweise folgende Zustände:

```text
Idle -> Approach -> Docked -> Charging -> Ready -> Transit -> Exit -> Cooldown
  |          |          |          |         |         |        |
  +----------+----------+----------+---------+---------+--------+-> Blocked/Aborted
```

Vor dem irreversiblen Transfer müssen mindestens geprüft werden:

- gültige Endpunkt- und Link-ID sowie betriebsbereites Gate,
- korrektes Docking und Ausrichtung im vollen 3D-Raum,
- Geschwindigkeits- und Masselimit der Gate-Klasse,
- Fracht-, Passagier- und Berechtigungsregeln,
- ausreichende Energie beziehungsweise Ladung,
- freie Kapazität und ein sicherer Ausstieg am Ziel,
- Ausreise-, Einreise-, Zoll- und Blockade-Richtlinie,
- ausreichende Credits für die ausdrücklich angekündigte Maut.

Ladung, Abklingzeit, Kapazität und Auslastung sind **Gate-Zustand**. Das Sektorhauptquartier darf Richtlinien ändern, überschreibt diese Laufzeitwerte aber nicht nach Belieben. Warteschlangen werden deterministisch, beispielsweise FIFO mit stabiler Transit-ID, abgearbeitet.

Ein späterer Treibstoffverbrauch ist nicht vorausgesetzt. Das erste Konzept kann ausschließlich die vorhandene Energie-/Ladungslogik verwenden; jede andere Verbrauchsregel wäre ein eigener Slice.

## 3. Atomare Transaktion und Zustandserhalt

Jeder Transit erhält eine eindeutige `transit_id`. Berechtigungs-, Zoll-, Maut-, Massen-, Fracht-, Kapazitäts- und Sektortransferprüfungen bilden zusammen mit den Buchungen **eine atomare Transaktion**.

```text
1. Ausgangs- und Zielrichtlinie in einer festen Version lesen.
2. Alle Gate-, Schiffs-, Fracht-, Kapazitäts- und Kreditbedingungen prüfen.
3. Benötigte Kapazitäten und die genau definierten Buchungen reservieren.
4. Transfer und sämtliche Buchungen genau einmal verbuchen.
5. Reservierungen auflösen und Zielzustand sowie Abklingzeit setzen.
```

Bei Fehlschlag entstehen **weder ein Transfer noch eine dauerhafte Abbuchung**. Bei Erfolg wird jede definierte Buchung genau einmal ausgeführt. Schiff, Rumpf, Fracht, Passagiere und Modulinstanzen einschließlich Munition, Ladung und Abklingzeit bleiben erhalten. Zielposition, Austrittsgeschwindigkeit und Undock-Freiraum sind ausdrücklich definiert; ein blockierter Ausgang wird vor der Verbuchung abgelehnt oder in eine deterministische Warteschlange überführt.

Es darf keine Kopie des Schiffs im Ausgangssektor zurückbleiben und kein Verlust von Fracht oder Modulzustand durch einen Tick- oder Sektorwechsel entstehen.

## 4. Sektorhauptquartier, Zoll und Maut

Das **Sektorhauptquartier (Rolle 20)** ist die einzige autoritative logische Richtlinieninstanz pro Sektor. Es verwaltet ein versioniertes Register für Sicherheitsregeln, Zoll, Jumpgate-Berechtigungen und Maut. Redundante Gebäude erzeugen keine zweite Hoheit.

Die Zuständigkeiten bleiben getrennt:

| Rolle | Jumpgate-Bezug |
|---|---|
| **16 Verteidigungsstation** | Physische Verteidigung oder Blockade; keine Zoll-, Maut- oder Berechtigungsrichtlinie. |
| **17 Polizeistation** | Lokale Kontrollen, Patrouillen und Verfolgung im zugewiesenen Bezirk; keine eigene Sektor-Zollpolitik. |
| **18 Flottenstützpunkt** | Patrouillen-, Eskorten- und Flottenlogistik; keine Sektorhoheit. |
| **19 Fraktionshauptquartier** | Fraktionsweite Rahmenrichtlinien und Diplomatie; kein paralleles sektor-lokales Zoll- oder Jumpgate-Register. |
| **20 Sektorhauptquartier** | Autoritative sektorweite Richtlinien, Zoll, Berechtigungen und Maut; koordiniert die Ausführungen, ersetzt sie aber nicht. |

Rollen 16–19 erhalten nur ausdrücklich delegierte Ausführungs- oder Leserechte und führen keine parallelen Zoll-, Maut- oder Berechtigungsregister.

Für jeden Transit gilt:

- Das **Ausgangs-HQ** prüft Ausreise und Blockade und erhebt **genau eine Transitmaut**.
- Das **Ziel-HQ** prüft Einreise und Zoll, erhebt aber **keine zweite Transitmaut**.
- Eine Zollkontrolle kann Fracht, Passagiere und Kontrakte prüfen. Zollgebühren sind im ersten Konzept nicht eingeführt; falls sie später kommen, müssen sie ausdrücklich in derselben atomaren Transaktion definiert werden und dürfen keine versteckte Doppelabbuchung erzeugen.
- Eine abgelehnte Kontrolle oder Blockade verhindert den Transfer vor der Verbuchung.

## 5. Wirtschaftliche und militärische Wirkung

Jumpgates machen Sektorhandel als Routenentscheidung plausibel:

- Maut, Transitzeit, Gate-Kapazität und Auslastung beeinflussen Routenkosten.
- Schiffsklasse, Masse und Fracht bestimmen, welche Gates benutzt werden dürfen.
- Blockaden, Schaden oder Berechtigungsentzug können alternative Routen erforderlich machen.
- Unterschiedliche Sektorknappheit kann weiterhin profitable Handelsrouten erzeugen, ohne dass eine Station unbegrenzt Waren oder Credits erzeugt.
- Passagiere nutzen den Standard-Passagierdienst bemannter Gate-Einrichtungen; es entsteht kein separates Terminal.

Militärische Nutzung umfasst physische Jumpgate-Verteidigung, Patrouillen, Geleit, Kontrollen und Blockaden. Dabei bleiben Ausführung und Richtlinien getrennt: Eine Verteidigungsstation kann eine Blockade physisch unterstützen, aber keine eigene Maut erheben; das Sektorhauptquartier kann eine Richtlinie erlassen, aber keine Türme oder Patrouillen ersetzen.

## 6. Vorgeschlagene Umsetzungsschritte

1. **Netzwerk und Geometrie:** statische Gatepaare, stabile Endpunkt-/Link-IDs, Routengraph und 3D-Annäherung/Docking mit Headless-Tests.
2. **Transitkern:** Ladung, Abklingzeit, Kapazität, Massen-/Frachtprüfungen und atomarer Sektortransfer mit Zustandserhalt.
3. **Darstellung:** Gate-Meshes, Ausrichtung, Warteschlange und Routendarstellung in `crates/game` nach dem Simulationskern.
4. **Richtlinien und Handel:** versionierte Sektor-Richtlinien, genau eine Transitmaut, Zollkontrolle, Credits und Routenpreise.
5. **Sicherheit und Offscreen:** Blockaden, Schaden/Reparatur, Eskorten und spätere abstrakte Offscreen-Transits mit denselben Erhaltungsregeln.

## 7. Offene Werte und Beweisgrenze

Vor der Implementierung müssen Jumpgate-Klassen, Masselimits, Ladezeiten, Energiebedarf, Kapazitäten, Abklingzeiten, Warteschlangenregeln, Austrittsgeschwindigkeit, Mautformeln, Zollregeln und Fraktionsbesitz festgelegt werden. Auch das spätere Offscreen-Modell und die Behandlung beschädigter oder blockierter Verbindungen bleiben zu spezifizieren.

Dies ist ein eigenständiges Navpoint-Konzept. Es werden keine implementierten Navpoint-Funktionen, Interstellar-Pilot-Mechaniken oder Laufzeitnachweise behauptet. Analyse-Coverage und Runlogs werden durch dieses Dokument nicht verändert.
