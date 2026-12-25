# Interstellar Pilot 2: Statische APK-Analyse

## 1. Untersuchungsgegenstand und Methode

Analysiert wurde die Basisversion ohne das optionale Skin-Paket aus dem [Release „Original“](https://github.com/eastcoastarcher/interstellar-pilot2/releases/tag/Original).

| Merkmal | Wert |
|---|---|
| Datei | `IP2_2061-original_32bit-64bit.apk` |
| Version | 2.0.61 / Build 2061 |
| Android-Paket | `com.pixelfactor.interstellarpilot2` |
| Einstiegspunkt | `com.unity3d.player.UnityPlayerActivity` |
| SHA-256 | `37fc995e33a160d0d1667fc9d1d7d78854cefd4c5dba0c3a53a4c6b0a9f27dc7` |
| Analysierte native Architektur | ARM64 (`lib/arm64-v8a/libil2cpp.so`) |
| Nicht analysierte Alternative | `IP2_2061-original_32bit-64bit_new-skins.apk` |

Die APK ist eine Unity-IL2CPP-Anwendung. `classes.dex` enthält überwiegend Android-, Unity- und Purchasing-Wrapper. Die eigentliche Spiellogik liegt in nativem ARM64-Code in `libil2cpp.so`; `global-metadata.dat` liefert die zugehörigen Typ-, Feld- und Methodennamen. Die mitgelieferten Dummy-DLLs enthalten nur Signaturen und leere Methodenrümpfe und sind daher keine Quelle der Implementierung.

Verwendet wurden:

- apktool und JADX für Manifest und Android-Ressourcen,
- UnityPy für `data.unity3d` und die Standard-Settings,
- IL2CPP-Metadaten für Typen, Felder, Signaturen und RVAs,
- Ghidra 12.2 für ausgewählte Decompilationen,
- `aarch64-linux-gnu-objdump` für die verlässliche Auswertung der nativen Befehle und Aufrufziele.

Der Metadatenindex umfasst unter anderem 8.972 Typen, 74.073 verwaltete Methodendeklarationen, 44.292 Felder, 154.433 native Methodeneinträge und 169.840 Funktionsadressen.

### Beweisführung und Grenzen

- Alle Aussagen in diesem Dokument beruhen auf einer **statischen Analyse**. Es wurde kein dynamischer Test auf einem Android-Gerät durchgeführt.
- Kleine Ghidra-Decompilationen waren teilweise sauber. Komplexe Methoden mit Tail Calls erzeugten dagegen unbrauchbare PIC- und Unreachable-Block-Warnungen. Diese Ausgaben wurden nicht als Beleg verwendet.
- Maßgeblich sind deshalb die originalen Metadaten-Signaturen, annotierte ARM64-Assembly und die dekodierten Unity-Assets.
- Genannte Settings sind Standardwerte aus den analysierten Assets. Szenarien, Savegames oder abweichende `GameSettings` können sie überschreiben.
- Die RVAs beziehen sich auf die analysierte ARM64-`libil2cpp.so`. Bei der verwendeten Ghidra Image Base `0x100000` gilt: `Ghidra-Adresse = RVA + 0x100000`.

### Vertiefungen und maschinenlesbare Nachweise

- [Sektor-, Offscreen- und Call-Pfade](interstellar-pilot-sektorvertiefung.md)
- [Wirtschaft, Preise und Reparatur](interstellar-pilot-wirtschaftvertiefung.md)
- [Komponenten, Schaden und Offscreen-Feuer](interstellar-pilot-komponentenvertiefung.md)
- [KI-Scores, Countermeasures und Rearm](interstellar-pilot-ki-vertiefung.md)
- [Datenlage, Coverage und Reproduzierbarkeit](interstellar-pilot-daten-reproduzierbarkeit.md)

Die separate Formel-Coverage umfasst 155 ausgewählte Methoden: 138 `verified`, 17 `partial_indirect_open` und 0 `disassembled_only`. Sektor- und KI-Inventare erfassen 597 beziehungsweise 359 Methoden; daraus folgt keine semantische Vollständigkeit über alle 74.073 Methodendeklarationen. Der Asset-Export enthält 738 Instanzen in 36 Klassen mit 19.447 Parameterzeilen und 0 Errors.

## 2. Öffentlicher Quellcode

In der durchgeführten Suche wurde kein vollständiger öffentlicher Original-Quellcode von Interstellar Pilot gefunden. Verifiziert wurden unter anderem:

- [pixelfactor/interstellar-pilot-editor-162](https://github.com/pixelfactor/interstellar-pilot-editor-162)
- [pixelfactor/Pixelfactor.IP.SavedGames.V162.Model](https://github.com/pixelfactor/Pixelfactor.IP.SavedGames.V162.Model)
- [SolacianAllie/InterstellarPilot-OpenFrontier](https://github.com/SolacianAllie/InterstellarPilot-OpenFrontier)
- [Phantom-101/dark-frontier](https://github.com/Phantom-101/dark-frontier)

Diese Repositories ersetzen nicht die vollständige originale Spielimplementierung. Bei OpenFrontier waren README und Lizenzdatei in der früheren Prüfung nicht konsistent; die Lizenz sollte vor einer Wiederverwendung gesondert geprüft werden.

## 3. Grundlegende Architektur

| Komponente | Aufgabe |
|---|---|
| `EngineASX` | Zentrale Engine für Sektoren, Einheiten, Flotten, Fraktionen, Missionen, Handel, globale Updates und Savegames |
| `Sector` / `SectorObject` | Sektorzustand und sektorbezogene Objekte; Einheiten werden zusätzlich nach `UnitType` gruppiert |
| `Unit` | Logischer Spielzustand: Sektor, Position, Fraktion, Components, Cargo, Andockstatus und Zerstörung |
| `ActiveUnit` | Unity-Darstellung im aktiven Sektor: Prefab, Rigidbody, Renderer, Audio, Partikel und Kamera-Distanzen |
| `UnitComponentHolder` | Verwaltung und gemeinsamer Tick der Schiffskomponenten |
| `NpcPilot` | KI für Zielauswahl, Orders, Navigation, Kampf, Mining, Cloaking und Countermeasures |
| `Fleet` / `FleetSpawner` | Gruppenbewegung, Formationen, Orders und Spawning |
| `Faction` / `FactionAIBase` | Diplomatie, Handel, Kriege, Expansion, Bau von Schiffen und Stationen sowie Flottenmanagement |
| `ActiveSectorData`, HUD und Kamera | Darstellung, Hintergrund und Benutzeroberfläche des aktiven Sektors |
| `SaveGame` und V2-Modelle | Export, Import und Serialisierung des Spielstands |

Wichtige zentrale Felder von `EngineASX` sind unter anderem:

- `activeSector`: Offset `0x2C8`
- `activeSectorData`: Offset `0x2D0`
- `fleets`: Offset `0x2E0`
- `curInactiveFleetIndex`: Offset `0x3E0`
- `curInactiveFleetSpawnerIndex`: Offset `0x3E4`
- `curInactiveUnitIndex`: Offset `0x3E8`
- `updatableUnits`: Offset `0x638`

`SectorObject` enthält `isInActiveSector` bei Offset `0x18` und `sector` bei Offset `0x20`. `Unit` erbt davon und besitzt unter anderem `components` bei `0x88` und `engine` bei `0xA0`.

## 4. Spielschleife

### 4.1 Globale Engine-Schleife

`EngineASX.Update`, RVA `0x1ef8ffc`, koordiniert unter anderem:

1. Cleanup zerstörter Einheiten und leerer Flotten.
2. Spielerbewegung, Positionsgrenzen und Wormhole-Kollision.
3. Neutralitäts- und Sektorsynchronisation.
4. Broadcaster und Trader Heatmap.
5. Asteroid-Respawning und Wormhole-Updater.
6. Unit Capture, Ditch Ship und Cargo-Updater.
7. HUD-Aktualisierung.
8. Inaktive Einheiten, Flotten und Group Spawner.
9. Automatische Entdeckung lokaler Einheiten.

### 4.2 Einheiten-Tick

`UnitComponentHolder.Tick`, RVA `0x1f52004`, verarbeitet unter anderem:

- Construction und Dismantling,
- Component-Updates, Recharge und Cloak,
- automatisches Nachladen und Turret-Updates,
- `NpcPilot.Tick`,
- Scans und Detection Radius,
- Auto-Turrets und Point Defence,
- Auto-Repair,
- Cargo Factories,
- Broadcasts und Angriffs-Historie.

Der Tick bestimmt die verstrichene Zeit aus `UnityEngine.Time.time` und dem vorherigen Tick. Ein selten aufgerufener inaktiver Tick kann daher einen größeren Zeitraum nachholen.

### 4.3 KI-Verzweigung

`NpcPilot.Tick`, RVA `0x1fb467c`, prüft `currentUnit.isInActiveSector` und verzweigt zu:

- aktiv: `UpdateWhenInActiveSector`, RVA `0x1fb1bb8`,
- inaktiv: `tickInactive`, RVA `0x1fb3bdc`.

Einheiten unter Construction oder Dismantling werden übersprungen.

## 5. Sektor-Handling

### 5.1 Drei Begriffe strikt trennen

1. **Aktiver Sektor:** steuert Simulation und aktive Unity-Objekte.
2. **Inaktiver Sektor:** wird weiterhin abstrakt simuliert.
3. **Kamera-/Draw-Range:** steuert Rendering, Audio, Effekte und teilweise Collider, nicht die grundsätzliche Sektor-Simulation.

### 5.2 Bestimmung des aktiven Sektors

`Sector.get_IsActive`, RVA `0x1f2109c`, vergleicht im Wesentlichen:

```text
sector.engine.activeSector == sector
```

Es existiert somit ein zentral von `EngineASX` verwalteter aktiver Sektor.

`Unit.CalculateShouldBeActive`, RVA `0x1f44f60`, liefert `false`, wenn Engine oder Sektor fehlen oder die Einheit angedockt ist. Andernfalls wird ebenfalls der Sektor der Einheit mit `engine.activeSector` verglichen.

Bei einer Aktivitätsänderung:

- `Unit.OnUnitActive` erzeugt beziehungsweise aktiviert die aktive Unity-Repräsentation.
- `Unit.CreateActiveUnit`, RVA `0x1f4688c`, instanziiert das Prefab und setzt Position, Rotation, `ActiveUnit`, Rigidbody und Components.
- `Unit.OnUnitInactive` und `Unit.DestroyActiveUnit`, RVA `0x1f42954`, entfernen die aktive Darstellung.
- Components erhalten `OnUnitActive`- beziehungsweise `OnUnitInactive`-Benachrichtigungen.

### 5.3 Simulation im aktiven Sektor

Der aktive Pfad verwendet die vollständige Unity-Integration:

- Rigidbody und Physik,
- Throttle und Steering,
- `Physics.SphereCast` für lokale Pfadfindung,
- Raketen- und Minenvermeidung,
- aktive Turrets und Projektile,
- Render- und Audio-Effekte,
- lokale Kollisionen.

`MoveToNavpointInActiveSector`, RVA `0x1fb2f84`, enthält unter anderem SphereCasts, blockierte Pfade, `NpcPathfinder`, gewünschte Richtung und Throttle.

### 5.4 Simulation in inaktiven Sektoren

Inaktive Sektor-GameObjects können mit `GameObject.SetActive(false)` deaktiviert werden. `EngineASX.DeactivateInactiveScenes`, RVA `0x1ef10a8`, deaktiviert alle Sektoren außer dem aktiven.

Die Simulation läuft trotzdem über separate Round-Robin-Listen weiter:

- `UpdateInactiveUnits`: RVA `0x1ef9f50`
- `UpdateInactiveFleets`: RVA `0x1efa0d4`
- `UpdateInactiveGroupSpawners`: RVA `0x1efa210`

Für Einheiten, Flotten und Spawner existieren eigene Indizes. Die Bearbeitung beginnt jeweils beim nächsten Listeneintrag und läuft am Ende wieder von vorn.

#### Budgetformel

`EngineASX.GetInactiveUpdateCount`, RVA `0x1efaa6c`, verwendet die folgende tatsächliche Zweigreihenfolge:

```text
wenn deltaTime == 0:
    N = 0
sonst:
    raw = trunc(timeScale * count * deltaTime / preferredTimeBetweenUpdates)

    wenn raw > count:
        N = count
    sonst wenn raw > 1:
        N = raw
    sonst:
        N = 1
```

Für positive `count` entspricht das `min(count, max(1, raw))`. **Sonderfall:** Bei `count == 0` und `deltaTime != 0` ist das Ergebnis durch diese Zweigreihenfolge `1`, nicht `0`.

Standardwerte:

- `PreferredTimeBetweenUnitUpdates = 5.0`
- `PreferredTimeBetweenGroupUpdates = 6.0`

Das ist kein garantierter fester Fünf-Sekunden-Timer pro Einheit. Wegen der Mindestanzahl von einem Update pro Frame können kleine Listen deutlich häufiger aktualisiert werden. Bei großen Listen nähert sich das Verhalten dem bevorzugten Intervall an. Das Aufruferverhalten im Sonderfall leerer Listen bleibt dynamisch zu prüfen; siehe [Sektorvertiefung](interstellar-pilot-sektorvertiefung.md#4-exakte-inactive-update-budgetformel).

### 5.5 Bewegung inaktiver NPCs

`tickInactive` führt im Wesentlichen aus:

1. `UpdateCommon`,
2. Abbruch bei statischen Einheiten,
3. `TrySetNavpoint`,
4. bei einem Navigationsziel `MoveToNavpointInactive`,
5. andernfalls Throttle und gewünschte Richtung löschen.

`MoveToNavpointInactive`, RVA `0x1fb3c48`, verwendet weiterhin:

- Engine Throttle,
- Capacitor und relative Engine-Kraft,
- maximale Geschwindigkeit,
- Flotten-Navpoint-Benachrichtigungen,
- `EngineASX.MoveShipToSectorPosition`,
- `EngineASX.TranslateShip`,
- Transform-Position und -Rotation.

Die aktive Physik wird dadurch durch eine direkte, vereinfachte Bewegung ersetzt. Die aktive lokale SphereCast-Pfadfindung sowie die aktive Raketen- und Minenvermeidung gehören nicht zu diesem Pfad.

### 5.6 Sektorwechsel

`Unit.EnterWormhole`, RVA `0x1f441c8`, enthält unter anderem:

1. Zielsektor, sichere Zielposition und Zielrotation bestimmen.
2. Faction Intel über Sektor-, Einheiten- und Wormhole-Eintritt aktualisieren.
3. Wormhole-Eintritt registrieren.
4. Tractor-Beziehungen prüfen und gegebenenfalls trennen.
5. Sektor sowie lokale Position und Rotation setzen.
6. Kräfte und Control Inputs entfernen.
7. Audio und `OnMoved` auslösen.

`Unit.OnSectorChanged`, RVA `0x1f45720`, aktualisiert anschließend:

- alte und neue Sektor-Listen durch `RemoveUnit` und `AddUnit`,
- `isInActiveSector`,
- aktive beziehungsweise inaktive Unity-Darstellung,
- Unit Components,
- Gas Cloud,
- Discovery und Faction Intel,
- spielerrelevante Sektor-Eigenschaften.

`NpcPilot.OnUnitSectorChanged` löscht außerdem gewünschte Richtung und Pfadfindungsdaten.

Beim Wechsel des zentralen aktiven Sektors führt `EngineASX.set_ActiveSector`, RVA `0x1ee73c0`, unter anderem aus:

- Pool-Objekte zurückgeben,
- Ambient Sounds, Gas Clouds, Shield Hits und HUD-Caches leeren,
- Sektoren neu positionieren,
- `RefreshIsInActiveSector` für Sektorobjekte,
- alte und neue Sektor-Einheiten aktualisieren,
- Hintergrund über `ActiveSectorData.OnSectorChanged` neu erzeugen,
- Gas Clouds, Kamera-Partikel und Recent Wormhole Entries aktualisieren,
- besuchte Sektoren und Faction-AI-Caches aktualisieren,
- Kameraausrichtung zurücksetzen.

## 6. Offscreen-Kampf, Mining und Tractor

Inaktive Sektoren werden nicht einfach eingefroren. Kampf und Mining laufen über eigene abstrakte Funktionen weiter.

### 6.1 Kampf

`NpcPilot.UpdateCombatFiringWhenInactive`, RVA `0x1fb65d0`:

- durchläuft die Turrets,
- berücksichtigt nächste Schusszeiten und Auto-Fire,
- prüft die Feuerbereitschaft,
- ruft `TurretComponent.Fire` auf.

Ohne aktive `ActiveTurret`-Objekte verzweigt `Fire` in die virtuellen `InactiveFire`-Implementierungen. Normale sichtbare Projektile und Laser-Effekte sind dafür nicht erforderlich.

Vorhandene Implementierungen:

- `LaserTurretComponent.InactiveFire`: RVA `0x21243d8`
- `ProjectileTurretComponent.InactiveFire`: RVA `0x2125ff0`
- `TractorTurretComponent.InactiveFire`: RVA `0x212807c`

Der Schaden wird direkt über `DestructableUnit.ApplyDamage` angewendet. Dabei wird ein zufälliger `shieldIndex` zwischen 0 und 5 gewählt; das passt zu den sechs Schildsegmenten à 60 Grad.

Im aktiven Kampf wird dagegen über `combatFiringCurrentCheckIndex` und `nextCheckTurretTime` ein Round-Robin über die Turrets verwendet. Der inaktive Kampfpfad enumeriert die Turrets in seiner jeweiligen Aktualisierung.

### 6.2 Offscreen-Schadensmodelle

#### Laser

Der statisch rekonstruierte Laserpfad verwendet sinngemäß:

```text
lastFireEnergy
× EnergyToDamageConversion
× Random.Range(MinAppliedDamage, 1.0)
× InactiveFireMultiplier
```

Anschließend werden Schaden, Mining-Schaden und Shield Damage Type in ein `DamageType`-Objekt übernommen.

#### Projektile

Je nach `ProjectileClass.SetDamageUsingEnergyCost` wird entweder aus Energy Cost und Energy-to-Damage oder aus folgender Basis gebildet:

```text
BurstRounds × ProjectileClass.Damage
```

**Statisch bestätigte Doppelmultiplikation:** `InactiveFire` multipliziert die Basis einmal mit `InactiveFireMultiplier`. `ApplyDamageWhenInactive`, RVA `0x212617c`, liest bei `0x2126308` denselben Wert erneut und multipliziert bei `0x212630c` noch einmal:

```text
projectileDamage = basis * InactiveFireMultiplier * InactiveFireMultiplier
```

Der Default ist jeweils `0.800000011920929`. Laser verwenden genau eine Multiplikation; Tractor verwendet im inaktiven Pfad keinen Schadenmultiplikator. Ob die doppelte Projektileanwendung beabsichtigtes Balancing ist, bleibt durch dynamische Tests offen. Details stehen in der [Komponentenvertiefung](interstellar-pilot-komponentenvertiefung.md) und [Sektorvertiefung](interstellar-pilot-sektorvertiefung.md#6-offscreen-schaden-statisch-bestätigte-doppelmultiplikation).

### 6.3 Raketenabwehr

Für `TurretType.Missiles` prüft `ShouldApplyInactiveFireDamage`, RVA `0x2125ae4`, zusätzlich:

- `TargetPilotEvadesMissileWithCountermeasures`,
- `TargetPilotShootsDownMissileWithPointDefence`.

Countermeasures und Point Defence werden somit auch im abstrakten Offscreen-Kampf berücksichtigt.

### 6.4 Mining

`NpcPilot.UpdateMiningWhenInactive`, RVA `0x1fb55f0`, führt für Mining-Laser unter anderem aus:

1. Ziel und Feuerreichweite prüfen.
2. Charge entfernen.
3. `CalculateMineTurretDamage` ausführen.
4. `Asteroid.RegisterDamage` ausführen.
5. Zufälligen Cargo-Yield-Typ und Menge bestimmen.
6. `DecreaseYieldAndDestroyIfDepleted` ausführen.
7. Cargo hinzufügen, sofern Frachtraum vorhanden ist.

Mining, Ressourcenverbrauch und Asteroid-Depletion laufen daher auch außerhalb des aktiven Sektors weiter.

### 6.5 Tractor

Im inaktiven Pfad:

- werden Schiffe direkt als Tractor Target gesetzt,
- werden geeignete Cargo-Objekte direkt per `TractorInCargo` aufgenommen.

## 7. Kamera-, Draw- und Audio-Range

`ActiveUnit.UpdateVisibility`, RVA `0x1f25cbc`, und `ActiveUnit.Update`, RVA `0x1f3157c`, prüfen die Kamera-Distanz etwa alle zwei Sekunden Realzeit. Verwendet wird `GetDistanceIgnoreY`, also die Distanz ohne Y-Achse.

`ActiveUnit.UpdateInCameraRangeChanged`, RVA `0x1f3238c`, verwendet Hysterese:

- Audio startet unter `AmbientSoundPlayNear` und stoppt oberhalb `AmbientSoundPlayFar`.
- Draw Objects starten unter `DrawDistNear` und werden oberhalb `DrawDistFar` deaktiviert.

Diese Werte stehen pro `ActiveUnitClass` und sind daher prefab- beziehungsweise schiffstypabhängig. `SetDrawObjectsActive` schaltet die entsprechenden GameObjects um. Der Asset-Export enthält alle 54 `ActiveUnitClass`-Instanzen mit beiden Draw-Distances, also 108 Werten; die instanzbezogenen Rohwerte liegen unter [`analysis/interstellar-pilot/assets/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/assets/).

Weitere Standard-Schwellen:

| Setting | Wert |
|---|---:|
| `UnitRollMaxDistance` | 400 |
| `UnitTrailsDrawLowerDist` / `UnitTrailsDrawUpperDist` | 180 / 200 |
| `MaxShieldHitDist` | 500 |
| `DisableCollidersInActiveSectorLowerDistance` | 800 |
| `DisableCollidersInActiveSectorUpperDistance` | 900 |
| `EjectedCargoPhysicsMaxRangeFromCamera` | 1500 |
| `CountermeasureParticlesMaxDistance` | 1000 |

Im Standardfall werden adaptive Collision Collider oberhalb etwa 900 Einheiten deaktiviert und unter etwa 800 wieder aktiviert. Der Code enthält zusätzliche globale und Time-Scale-Bedingungen.

**Das Deaktivieren von Renderern oder Draw Objects stoppt die Sektor-Simulation nicht.**

## 8. Mechanik-Katalog

Die folgende Liste erfasst die im Binary angelegten Mechanikmodule und Orders. Sie ist nicht mit einer vollständigen Rekonstruktion jeder Zahlenformel jeder Schiff- und Komponentenklasse gleichzusetzen.

### 8.1 Flug, Navigation und Flotten

- manuelle und autonome Steuerung,
- Engine Throttle, Capacitor und Recharging,
- Autopilot und Waypoints,
- lokale Pfadfindung und universumsweite Routenplanung,
- Wormholes und sichere Austrittspositionen,
- Docking und Undocking,
- Flottenformationen und Leader-Synchronisation,
- Move To, Move To Sector, Patrol, Protect, Explore und Return To Base,
- Join Fleet, Wait und Roam Locations,
- Tractor, Tow und Ditch Ship,
- Claiming und Unit Capture.

### 8.2 Kampf und Schiffssysteme

- Zielscans und Zielpriorisierung,
- aktive und inaktive Zielscan-Frequenzen: standardmäßig 2 beziehungsweise 6 Sekunden,
- bis zu 20 verarbeitete Zielscans pro Sekunde,
- Laser, Projektile, Raketen, Minen und Mining-Laser,
- Firing Arcs, Reichweiten, Charge und Energy Costs,
- Ammo und automatisches Nachladen,
- Auto-Turrets und Point Defence,
- sechs Schildsegmente sowie Hull- und Component-Schaden,
- Cloaking mit `Decloaked`, `Cloaking`, `Cloaked` und `Decloaking`,
- Countermeasures und Raketenvermeidung,
- Kollisions-, Explosions- und Flächenschaden,
- Debris, Loot und Cargo Leakage,
- Construction, Auto Repair, Rearm und Dismantling.

Standard-Countermeasure-Werte:

| Setting | Wert |
|---|---:|
| Deploy Cooldown | 2–6 Sekunden |
| Deployment Range | 125–280 |
| Deployment Probability | 0,15–1,0 |
| Update Interval | 0,75 Sekunden |
| Min/Max Missile Lifetime | 0,125 / 1,5 Sekunden |

### 8.3 Mining, Cargo und Wirtschaft

- Asteroid Yields und Depletion,
- Asteroid-Respawning mit sektorbezogenen Cooldowns,
- Mining Orders und autonome Mine Search,
- Cargo Bays, Collect, Dispose, Eject, Scavenge und Sell Cargo,
- lagerbestandsabhängige Kauf- und Verkaufspreise,
- Fraktionsmeinung und Preisaufschläge,
- Steuern und illegale Fracht,
- manuelle und autonome Handelsorders,
- Trade Routes mit maximaler Jump Distance und Mindestmeinung,
- Trader Heatmap,
- Schiffs-, Ausrüstungs- und Komponentenhandel,
- Repair und Rearm an Stationen,
- Cargo Factories mit Inputs, Outputs und Produktionszeit,
- Factory States `Idle`, `Producing` und `ProducedWaitingForFreeSpace`,
- Consumer Revenue und Produktion für eigene Stationen.

Ausgewählte Standardwerte:

| Setting | Wert |
|---|---:|
| `StationMiscTaxRate` | 0,10 |
| `StationShipSaleTaxRate` | 0,025 |
| `EquipmentCostMultiplier` | 0,87 |
| `AsteroidYieldQuantityMultiplier` | 1,30 |
| `TraderMarkupLower` / `TraderMarkupUpper` | 0,08 / 0,15 |
| `RepairCostPerHullPoint` | 0,01 |
| `HullValuePerHullPoint` | 12 |
| `PreferredProductionTimeCycle` | 60 Sekunden |

### 8.4 Fraktionen und strategische KI

Vorhandene Strategieflags:

- War,
- Scout,
- Trade,
- Scavenge,
- Mine,
- Bounty Hunt,
- Deal Equipment,
- Passenger Transport,
- Explore,
- Escort.

Spezialisierte Faction AIs existieren unter anderem für:

- Empire, Banditen und Outlaws,
- Trader, Miner und Scavenger,
- Bounty Hunter und Mercenaries,
- Explorer und Patrouillen,
- Passagiertransport,
- Equipment Dealer,
- Stationsbauer und Station Owners.

Weitere Systeme:

- Meinung, Neutralität, Allianzen, Krieg und Frieden,
- zeitlich abklingende Recent-Damage-Werte und automatische Hostilität,
- Distress Calls und Hilfeanfragen,
- Bounties und Pilot Rankings,
- Schiffs- und Stationsbau,
- Expansion und Sektor Control,
- Security Levels,
- Fleet Stances `NoAttack`, `NoInterception`, `InterceptIfUnderAttack` und `Normal`,
- Random Universe Events und Fleet Spawner.

### 8.5 Missionen und Passagiere

Vier dynamische Missionstypen:

1. `DestroyGroup`,
2. `Courier`,
3. `DeliverShip`,
4. `Breakdown`.

Dazu existieren:

- Mission Specs, Objectives, Stages und Trigger,
- Belohnungen und Abbruch-Strafen,
- Courier Reward nach Distanz und Ladung; Mindestbelohnung standardmäßig 300,
- Breakdown-Missionen mit Annäherungs-, Basis- und Jump-Distance-Bedingungen,
- Passenger Groups und Zielsuche,
- Passenger Modules und Fare Calculation,
- automatisches Replenish und Ablauf von Passagiergruppen.

Courier-Standardwerte:

- `RewardPerMetreTravelled = 0,15`
- `RewardLoadMultiplier = 12`
- `MinReward = 300`

Breakdown-Standardwerte:

- `RequiredDistanceFromBreakdownUnit = 150`
- `RequiredDistanceFromBase = 170`
- `MinDistanceFromMissionUnit = 4500`
- `MaxJumpDistanceFromMissionGiver = 8`

### 8.6 Kommunikation, Diplomatie und Intel

- Scanning und Discovery von Einheiten und Sektoren,
- Faction Intel und Intel Scanner,
- sektorweise und universumsweite Intel,
- Broadcasting von Positionen, Werbe- und Notrufmeldungen,
- dynamische Comms-Dialoge,
- Cargo-Handel über Comms,
- Truce,
- Pay Off Bounty,
- Hire Mercenary,
- Buy Sector Intel.

### 8.7 Weltgenerierung und Savegames

Seeding-Layer existieren unter anderem für:

- Asteroiden und Asteroid Cluster,
- Asteroid Yields und Depletion,
- Fleets und Fleet Orders,
- Trader Cargo und abandoned Cargo,
- Passagiere,
- Bounties,
- Faction Intel,
- Mining Orders,
- instabile Wormholes,
- Trader Heatmap.

Save/Load umfasst V2-Modelle, Binary Serialization, Import/Export, Legacy-Header, Autosave und Konsistenzvalidierungen.

### 8.8 Einheiten-, Sektor- und Stationsarten

`UnitType` umfasst:

- Ship, Station, Cargo, Wormhole,
- Asteroid, Debris, NavBuoy, Projectile,
- Planet, Asteroid Cluster, Gas Cloud, Waypoint.

`SectorType` umfasst:

- Deep Space, Planet, Asteroid, Nebula.

`StationPurpose` umfasst unter anderem:

- Refinery, Trade Station, Factory, Shipyard,
- Equipment, Repair, Defence,
- Satellite, Bar, Sector Control, Outpost, Scrapyard.

## 9. Zentrale Belegstellen

| Methode | RVA |
|---|---:|
| `EngineASX.Update` | `0x1ef8ffc` |
| `EngineASX.set_ActiveSector` | `0x1ee73c0` |
| `EngineASX.UpdateInactiveUnits` | `0x1ef9f50` |
| `EngineASX.UpdateInactiveFleets` | `0x1efa0d4` |
| `EngineASX.UpdateInactiveGroupSpawners` | `0x1efa210` |
| `EngineASX.GetInactiveUpdateCount` | `0x1efaa6c` |
| `Sector.get_IsActive` | `0x1f2109c` |
| `Unit.CalculateShouldBeActive` | `0x1f44f60` |
| `Unit.CreateActiveUnit` | `0x1f4688c` |
| `Unit.DestroyActiveUnit` | `0x1f42954` |
| `Unit.EnterWormhole` | `0x1f441c8` |
| `Unit.OnSectorChanged` | `0x1f45720` |
| `UnitComponentHolder.Tick` | `0x1f52004` |
| `NpcPilot.Tick` | `0x1fb467c` |
| `NpcPilot.UpdateWhenInActiveSector` | `0x1fb1bb8` |
| `NpcPilot.tickInactive` | `0x1fb3bdc` |
| `NpcPilot.MoveToNavpointInactive` | `0x1fb3c48` |
| `NpcPilot.UpdateCombatFiringWhenInactive` | `0x1fb65d0` |
| `NpcPilot.UpdateMiningWhenInactive` | `0x1fb55f0` |
| `LaserTurretComponent.InactiveFire` | `0x21243d8` |
| `ProjectileTurretComponent.InactiveFire` | `0x2125ff0` |
| `ProjectileTurretComponent.ApplyDamageWhenInactive` | `0x212617c` |
| `TractorTurretComponent.InactiveFire` | `0x212807c` |
| `ActiveUnit.UpdateVisibility` | `0x1f25cbc` |
| `ActiveUnit.UpdateInCameraRangeChanged` | `0x1f3238c` |

## 10. Offene Prüfpunkte

1. Das Inactive-Update-Verhalten bei kleinen, großen und leeren Listen dynamisch messen, insbesondere `count == 0` mit `deltaTime != 0` und das Aufruferverhalten bei `N = 1`.
2. Die statisch bestätigte doppelte Projektile-Multiplikation und den Laser-Vergleich mit instrumentiertem Offscreen-Kampf prüfen; die Balancing-Absicht ist offen.
3. `TurretComponent.chargeTurret` (`0x2128b5c`) dynamisch prüfen: Der Capacitor-Abzug verwendet `requested`, nicht das schadensmodifizierte `added`.
4. Shield-Unit-Reparatur (`0x1f747b4`) und `RepairHelper.ApplyMarkup` (`0x1f744d0`) dynamisch prüfen, einschließlich doppeltem `OwnedStationShipRepairMultiplier` im gleichen Fraktionspfad und der Markup-Reihenfolge.
5. Explosion-Force mit vorhandenem `activeUnit`, `lastDistanceFromCamera < 800.0` und vorhandenem `rBody` gegen das tatsächliche Rigidbody-Verhalten prüfen; `mass < 800` ist keine Bedingung.
6. Die Diskontinuität im NPC-Zielscore an `NegativeScoreLowerDistance` sowie Countermeasures mit `Fire` vor dem Evade-Zufallstest dynamisch prüfen.
7. Cargo-Stock-Verhalten mit den Defaults `LowStockMin = 0.5` und `LowStock = 0.4000000059604645` prüfen; das nominale Intervall `LowStockMin <= q < LowStock` ist leer. Ebenso den Same-/Null-Faction-Pfad ohne Multiplikation des übergebenen `priceMultiplier` testen.
8. Rearm-/Equipment-KI und offene Overrides wie `UnitCanUseEquipment` sowie Countermeasure-Readiness (Slots 27 und 28) für konkrete Empfängertypen weiter auflösen und testen.
9. Szenarioabhängige Werte und die weiterhin partiellen Decoder-Fälle `DefaultGameSettings` und `TractorBeamSettings` für eine vollständige numerische Neuimplementierung auswerten. Der vorhandene Export umfasst bereits 738 Instanzen; er ist keine vollständige Dekodierung aller Unity-Assets.
10. Sektorwechsel, Offscreen-Kämpfe und Offscreen-Mining mit instrumentierten Laufzeittests gegen die statischen Befunde verifizieren. Offene indirekte und virtuelle Pfade sind in der [Formel-Coverage](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/formula/formula-coverage.tsv) und der [Reproduzierbarkeitsdoku](interstellar-pilot-daten-reproduzierbarkeit.md) ausgewiesen.
