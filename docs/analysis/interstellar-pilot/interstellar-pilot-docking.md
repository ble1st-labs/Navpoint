# Interstellar Pilot 2: Docking-Kern, Hangars und Undock-Logik

## 1. Scope und Belegstatus

Analysiert wurde APK **2.0.61 / Build 2061** (`com.pixelfactor.interstellarpilot2`), ausschließlich statisch aus ARM64-`libil2cpp.so`, Metadaten und serialisierten Unity-Assets. Es gab keine Android-Laufzeittests. Die APK-SHA-256 ist `37fc995e33a160d0d1667fc9d1d7d78854cefd4c5dba0c3a53a4c6b0a9f27dc7`.

Alle folgenden Adressen sind **RVAs**. Bei der verwendeten Ghidra Image Base `0x100000` gilt:

```text
Ghidra-Adresse = RVA + 0x100000
```

Lauf `003-docking-core` dokumentiert **77 Funktionen**: **72 `static_verified`** und **5 `partial`**. Die führende Liste inklusive Überladungen, semantischer Kurzfassung, offener Abhängigkeiten und Evidenz ist [`runs/003-docking-core/functions.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/runs/003-docking-core/functions.tsv). `static_verified` bezieht sich auf den tatsächlich ausgewerteten eigenen Pfad; dort genannte offene aufgerufene Funktionen sind nicht automatisch mitverifiziert.

| Offene Funktion | RVA | Grund für `partial` |
|---|---:|---|
| `Faction.RequestDock(Unit,Faction)` | `0x20c6be4` | Virtuelle `FactionAIBase.RequestDock`-Overrides und Empfängertypen offen |
| `Fleet.TryToDockControllerAtNavpoint` | `0x1f79ce4` | Cooldown-Implementierung und virtuelle ActiveOrder-Callbacks offen |
| `Unit.OnUnitActive` | `0x1f41e30` | Zahlreiche ActiveUnit-/Prefab-Zweige und `CreateActiveUnit` offen |
| `Unit.OnUnitInactive` | `0x1f420d8` | Einzelne Destroy-/Early-out-Zweige offen |
| `ActiveUnit.UpdateVisibility` | `0x1f25cbc` | Sichtbarkeitshelfer und Delegate-Ziele offen |

## 2. Objektmodell: Stationen und Schiffe verwenden denselben Hangar-Kern

Die zentralen Objekte sind:

- `Unit`: logische Spieleinheit mit `Components`, `Faction`, `Sector` und optionaler `ActiveUnit`.
- `UnitComponentHolder`: hält unter anderem `unit`, `hangarComponent`, `dockedInHangarBay`, Turrets, Cloak und Hyperdrive.
- `UnitHangar`: verwaltet `bays`, `unoccupiedBays`, `dockedShips` und `largestDockableHullType`.
- `UnitHangarBay`: besitzt `BayId`, `MaxHullType`, `dockedUnit` und `hangar` sowie den Transform für Position und Ausrichtung.

**Wichtige Eigenheit:** `UnitComponentHolder.get_IsDockable` (`0x1f566d8`) verlangt nicht nur eine gültige, fertige Einheit, sondern auch eine eigene nicht-null `hangarComponent`. `Unit.get_IsDockable` (`0x1f43e94`) verlangt zusätzlich Components und Faction. Dockfähigkeit setzt also im aktuellen Code eine Hangar-Komponente am dockenden Schiff voraus; freie Bays sind dafür nicht nötig.

Die Asset-Ausgabe enthält Hangars sowohl an Stationen als auch an Schiffsprefabs. Im untersuchten Kern gibt es daher **keinen getrennten Station-/Schiffs-Dockingalgorithmus**: Beide werden über `UnitHangar` und `UnitHangarBay` abgewickelt. Unterschiede entstehen durch Prefab-Hierarchie, Bay-Anzahl, `MaxHullType`, Fraktion, UI und spätere Facilities. Der sichtbare Docking-Screen ist ein eigener Folge-Untersuchungsgegenstand.

## 3. Spieler-Docking von der HUD-Anfrage bis zur Bay

### 3.1 Voraussetzung und Reichweite

`HudScreen.CanRequestDockAtUnit` (`0x21f356c`) verlangt:

1. einen Ziel-Hangar,
2. `CanUnitFitInHangarIgnoreOccupancy` für das Spieler-Schiff,
3. `AllowDockAtTarget`,
4. `IsInDockableRangeOf`.

Die aktuelle Belegung wird in dieser Vorprüfung **nicht** kontrolliert.

`AllowDockAtTarget` (`0x21f3860`) verlangt PlayerUnit, Target und Target-Faction, keine Hostility zur Playereinheit, keinen NPC-Piloten, `GameSettings.AllowPlayerDock`, `EngineASX.AllowPlayerDock` und `target.IsDockable`.

`IsInDockableRangeOf` (`0x21f3a6c`) berechnet:

```text
DebugSettings.IgnoreDockingDistance == true
    -> true
sonst:
    distance3D(player.position, dock.position)
    - player.UnitClass.ShieldRingRadius
    - dock.UnitClass.ShieldRingRadius
    < GameSettings.DockableDistance
```

Der Vergleich ist strikt `<`. Der serialisierte Default für `DockableDistance` ist `150.0`.

### 3.2 Anfrage, Fraktionspermission und Fehlermeldungen

`HudScreen.RequestDockAtTarget` (`0x21f3668`) unterdrückt wiederholte Anfragen an dasselbe Target innerhalb von **3 Sekunden**. Bei einer fremden Nicht-Spielerfraktion wird deren `Faction.RequestDock` abgefragt:

- Permission verweigert: QuickMsg **`Dock Denied`**.
- anschließendes `TryDockInUnit` erfolglos: QuickMsg **`No available bays in hangar`**.

`Faction.RequestDock(Unit,Faction)` (`0x20c6be4`) verhält sich ohne Faction-AI wie folgt:

```text
requestorFaction == null       -> false
requestorFaction == this       -> true
andere Fraktion                -> RequestDockByAttitude(requestorFaction)
mit Faction-AI                 -> virtueller FactionAIBase.RequestDock-Slot 36
```

Der AI-Slot ist in [`vtable-slots-by-type.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/sector/vtable-slots-by-type.tsv) mit VTable `0x378` für die Funktion und `0x380` für die MethodInfo belegt. Die Overrides sind noch offen.

**Korrektur zu einer früheren Arbeitsnotiz:** `RequestDockByAttitude` (`0x20c6cf8`) enthält **keinen ausgewerteten Spielerfraktions-Freigabezweig**. Der Rückgabewert des aufgerufenen `get_IsPlayerFaction` wird überschrieben und nicht verwendet. Tatsächlich gilt:

```text
GetNeutralityWith(requestor) == -1             -> false
requestor.IsCivilianFromFactionType == true    -> true
GetAttitude(requestor) == null                 -> true
sonst attitude.+0x1C >= -0.4f                  -> true/false entsprechend Wert
```

### 3.3 Lokale Docking-Transition

`TryDockInUnit` (`0x1f5676c`) bestimmt den Hangar und delegiert an `TryDockInHangar` (`0x1f565a4`). Letztere prüft Ziel, nicht zerstörte eigene Unit, Components und `IsDockable`. Ein bereits gleicher Hangar liefert `true`; sonst wird eine freie Bay gewählt und `SetDockedInHangarBay(bay,true)` aufgerufen.

`SetDockedInHangarBay` (`0x1f4fa94`) ist die zentrale Transition:

- bei unveränderter Bay Abbruch;
- Docking auf die eigene Root-Unit wird abgelehnt;
- Holder und Bay werden in beide Richtungen synchronisiert;
- `lastKnownVelocity` wird auf `Vector3.zero` gesetzt;
- beim Docking werden Turretfeuer abgebrochen, fehlende Fraktionsreferenzen ergänzt, Auto-Turret-Ziele gelöscht, der Dock-Sektor übernommen sowie `CloakState.Decloaked` und `HyperDriveState.Deactivated` gesetzt;
- beim Undocking werden Position/Rotation berechnet, GasCloud aktualisiert sowie Forces und Control Inputs entfernt;
- alte Bay, Parent, ActiveState und `EngineASX.NotifyUnitHangarBayChanged(unit,oldBay,newBay)` werden behandelt.

`UnitHangarBay.set_DockedUnit` (`0x1f50320`) spiegelt diese Beziehung auf Bay-Seite und vermeidet durch Gleichheitsprüfungen unendliche gegenseitige Setter-Rekursion.

## 4. Bay-Auswahl und Kapazität

### 4.1 Reihenfolge und Hull-Vergleiche

`FindBays` (`0x1f613e0`) verwendet `GetComponentsInImmediateChildren<UnitHangarBay>(includeInactive=true)`. Es gibt **keine Sortierung** in dieser Methode. `RefreshUnoccupiedBays` (`0x1f61cd4`) leert und rekonstruiert sowohl `unoccupiedBays` als auch `dockedShips` in Bay-Reihenfolge; eine `Distinct`-Prüfung existiert nicht.

`CalculateLargestDockableHullType` (`0x1f61274`) startet bei `Scout=1` und maximiert numerisch über die `MaxHullType`-Werte aller Bays. Die Enum-Werte sind Flags, werden hier aber als Zahlen verglichen:

| Name | Wert |
|---|---:|
| `None` | 0 |
| `Scout` | 1 |
| `Fighter` | 2 |
| `Frigate` | 4 |
| `Destroyer` | 8 |
| `Cruiser` | 16 |
| `Battleship` | 32 |
| `Station` | 64 |
| `Other` | 128 |
| `Any` | 65535 |

`GetBestUnoccupiedBay` (`0x1f62024`) prüft `hangar.largestDockableHullType >= requestedHull` und `list.Count >= 1` und liefert dann das **erste** Listenelement. `UnitHangarBay.CanUnitFit` (`0x1f6321c`) vergleicht ebenfalls mit `hangar.largestDockableHullType`, **nicht** mit `bay.MaxHullType`.

Daraus folgt ein statisch belegter Risikofall: Wenn eine Bay mit hoher `MaxHullType` den Hangar-Maximumwert erhöht, kann eine früher in der Liste stehende freie Bay mit niedrigerem eigenem `MaxHullType` ausgewählt werden. Ob konkrete Prefabs diese Kombination zur Laufzeit auslösen, ist ein dynamischer Check und nicht als bestätigter Bug bezeichnet.

### 4.2 Gruppenprüfung und exaktes Füllen

`CanUnitsFitInHangar` (`0x1f626b8`) bestimmt Anzahl und maximale angefragte Hull und verlangt:

```text
maxRequestedHull <= hangar.largestDockableHullType
count < availableBays.Count
```

Der strikte `<`-Vergleich lehnt **exaktes Füllen** in dieser Gruppenprüfung ab. `TryDockInHangar` kann die letzte freie Bay trotzdem über `GetBestUnoccupiedBay` verwenden. `get_IsFull` (`0x1f62c44`) ist nur `unoccupiedBays.Count == 0`.

`CanDockAllAtUnit` (`0x1f7ee1c`) erbt diese Gruppenregel für `npcShips`; `CanDockAllAtUnitIgnoreOccupancy` (`0x1f7ef00`) prüft dagegen nur die Hull-Eignung und ruft nicht `dock.IsDockable` auf.

## 5. NPC-Flotten und Dock-Orders

`Fleet.TryToDockControllerAtNavpoint` (`0x1f79ce4`) prüft Dockfähigkeit und Cooldown, bei fremder Fraktion die Permission und anschließend `Hangar.IsFull`. Die Reasons sind:

```text
Refused=1
DockingBaysFull=2
Other=3
```

Bei Full werden Trader-Target und NPC-Trader-Targets ausgeschlossen. Erfolg ruft `TryDockInUnit` und `SetDockCooldownTime`. Die virtuellen Callback-Pfade und die Cooldown-Berechnung bleiben `partial`.

`Fleet.DockAll` (`0x1f7ec84`) iteriert `pilots`, versucht das Docking jeder Pilot-Unit, setzt bei Erfolg den Cooldown und positioniert die Flotte abschließend zum Leader-Schiff. Diese Methode prüft Permission und Kapazität nicht selbst vorab.

`ActiveDockOrder.tick` (`0x209464c`) fragt nach strikt mehr als **5 Sekunden** die Permission erneut ab; bei `false` wird invalidiert. `onFleetReachedTarget` (`0x20947a8`) ruft zunächst `Fleet.AllUnitsAtDock` und bei Erfolg virtuell `OnComplete(silent=false)` über Slot 18 auf. `OnNpcUnableToDockAtNavpoint` (`0x2094894`) invalidiert bei `Refused`; bei anderen Reasons wird nur beim ersten Mal `isIdle` gesetzt und `ResetTimeoutTime` aufgerufen.

## 6. Sichtbare Darstellung angedockter Schiffe

`Unit.CalculateShouldBeActive` (`0x1f44f60`) liefert `false`, wenn Engine oder Sektor fehlt oder die Unit gedockt ist. Sonst muss `sector == engine.activeSector` gelten. `UpdateIsActive` (`0x1f42938`) übernimmt genau dieses Ergebnis.

Gleichzeitig parentet `SetParentToDockingBay` (`0x1f56b88`) das logische GameObject an die Bay und setzt `localPosition=Vector3.zero`. Die Konstante wurde gegen `Vector3.zeroVector` und dessen statischen Konstruktor bei RVA `0x28240f8` bestätigt.

**Daraus folgt:** Ein angedocktes Schiff besitzt keine normale aktive Unit-Darstellung im Hangar. Das logische GameObject kann an der Bay geparentet sein; die sichtbare Docked-Übersicht ist UI und nicht ein aktiv simuliertes Schiff im Hangar. Die konkreten Screens, Listen und Facilities werden in Lauf 004 analysiert.

## 7. Undock-Position, Rotation und Kollisionsvermeidung

### 7.1 Richtung und Abstand

`GetUndockRotation` (`0x1f50704`) verwendet die Weltrotation der Bay oder `Quaternion.identity`. Letztere wurde über `identityQuaternion`, den statischen Konstruktor bei RVA `0x282603c` und die Konstante bei VA `0x2b41810` als **`(0,0,0,1)`** bestätigt.

`GetUndockSectorPosition` (`0x1f507d4`) berechnet:

```text
mit Bay:
    world = bay.position
            + bay.forward * (undockedUnitRadius * distanceMultiplier
                             + GameSettings.UndockDistance)

ohne Bay:
    world = dock.transform.TransformPoint(
        Vector3.forward
        * (dock.ShieldRingRadius + undockedUnitRadius + GameSettings.UndockDistance)
        * distanceMultiplier
    )

result = dock.Sector.ToLocalPosition(world)
```

`GetSafeUndockSectorPosition` (`0x1f50568`) verwendet `dock.ShieldRingRadius` (oder `0`), anschließend `PhysicsNonOverlappingPositionFinder.FindSectorPosition` mit `dock.Sector`, **`GameController.NonOVerlappingUnitsMask`** und `iterations=4`.

### 7.2 Positionsfinder

`FindSectorPositionOrNull` (`0x1fe32dc`) führt zunächst `Physics.CheckSphere` mit dem ursprünglichen Radius und `QueryTriggerInteraction.Collide` aus. Bei Überlappung gilt mit `r' = 1.1 * radius`:

```text
NumDirectionChecks = 6                         (statischer Konstruktor 0x1fe3954)
Startdistanz       = max(1.5 * r', 10)
Ringzuwachs        = 1.5 * (r' + 40)
Richtungen pro Ring= 6, zufälliger Startwinkel
Ringe              = iterations, beim sicheren Undock 4
```

Kandidaten werden mit `UnitOutOfBoundsValidator.IsLocalPositionWithinBounds` (`0x1f63ff8`) und erneutem `CheckSphere` mit `r'` geprüft. Die Bounds sind inklusiv `-maxDistance <= x,z <= maxDistance`; optional gilt `abs(y) <= 0.1`. Hier wird `maxDistance = MaxUnitDistanceFromOriginUpperBound - r'` und `checkY=false` verwendet.

Bei Erfolg wird die lokale Kandidatenposition geliefert, sonst eine Warning und `null`. Der Wrapper `FindSectorPosition` (`0x1fe31e0`) liefert in diesem Fall die **ursprüngliche Position** zurück; diese kann also weiterhin überlappt sein.

## 8. Serialisierte Hangar-Assets

Die Ausgaben liegen unter [`analysis/interstellar-pilot/docking/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/docking/):

| Merkmal | Ergebnis |
|---|---:|
| `UnitHangar`-Instanzen | 187 |
| `UnitHangarBay`-Instanzen | 2.817 |
| `ActiveUnitHangarBay`-Marker | 7 |
| Bay-Dekodierung `exact` | 2.817 |
| Unaufgelöste Bay-Parents / Unit-Roots | 0 / 0 |
| Exportfehler | 0 |

Die Zahlen bezeichnen serialisierte Szenen-/Prefab-Instanzen, nicht 2.817 verschiedene Bay-Layouts. Die Verteilung der Bay-Anzahl über die 187 Hangar-Instanzen ist:

| Bays pro Hangar | Hangar-Instanzen |
|---:|---:|
| 3 | 15 |
| 6 | 14 |
| 8 | 5 |
| 16 | 103 |
| 20 | 50 |

`MaxHullType` über alle 2.817 Bays: **1.935 Frigate**, **674 Cruiser**, **208 Battleship**.

Schiffsprefab-Beispiele:

| Prefab | Bays | Maximum |
|---|---:|---|
| `UnitMagnus`, `UnitMagnusA`, `UnitMagnusX`, `UnitMagnusEQ` | je 6 | `Frigate` |
| `UnitOverlord`, `UnitOverlordA`, `UnitOverlordX` | je 3 | `Frigate` |

**Korrektur der früheren Beispielnotiz:** `level10` PathID `454` ist `Bay_20_Cruiser` mit **BayId `20`, MaxHullType `Cruiser`**, Transform `250`, localPosition `(14.5,0,16.200000762939453)` und Parent-Hangar `457 / OutpostHangar`. **BayId `170` mit `Frigate` gehört stattdessen zu PathID `495`**. Der Outpost-Hangar `457` besitzt im Export **16 Bays** und Maximum `Battleship`.

Sieben `ActiveUnitHangarBay`-Marker liegen in `resources.assets` unter `ActiveUnitShipyard` (GameObject PathID `1762`; siehe [`active-undock-points.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/docking/active-undock-points.tsv)). Für diesen Typ wurden keine verwalteten Feld-/Methodenreferenzen außer dem Konstruktor gefunden. **Ihre Verwendung ist offen; insbesondere wird nicht behaupten, dass `GetUndockSectorPosition` diese Marker verwendet.** Der nachgewiesene Pfad verwendet `UnitHangarBay`.

## 9. Docking-Defaultwerte

Acht Werte wurden sequenziell aus `DefaultGameSettings`, `sharedassets0.assets` PathID `5639`, exportiert ([`settings.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/docking/settings.tsv)):

| Feld | Default |
|---|---:|
| `DockableDistance` | 150.0 |
| `UndockDistance` | 0.75 |
| `AllowPlayerDock` | true |
| `MaxTransferCargoDistance` | 600.0 |
| `AIDockMinCoolDownTime` | 10.0 |
| `AIDockPlayerOwnedMinCoolDownTime` | 5.0 |
| `AIDockPlayerOwnedPreferredCoolDownTime` | 3.0 |
| `AIDockPreferredCoolDownTime` | 30.0 |

Jedes Zielfeld ist `exact_sequential_field`. Das Gesamtobjekt ist weiterhin nur partiell dekodiert, weil der Decoder später bei `RandomTitles` mit `ValueError: Ungültige Stringlänge 1634038343 bei Offset 1800` stoppt. Dieser Stopp ist in [`settings-summary.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/docking/settings-summary.json) ausdrücklich gespeichert.

## 10. Offene Checks und nächste Läufe

1. **Lauf 004:** `DockUI`, `DockFacilitiesUI`, `DockUIHeader`, `DockedShipsScreen`, `DockedShipItemList`, `DockedShipItemUI`, `DockingBayButtonController`, `HangarBayItem`, `HangarBayList`, `CurrentUnitUI`, Screen-Navigation und zugehörige Prefab-Hierarchien.
2. Faction-AI-Overrides von `RequestDock`, NPC-Cooldown-Formeln und ActiveOrder-Callbacks auflösen.
3. `Unit.OnUnitActive`, `Unit.OnUnitInactive`, `CreateActiveUnit` und `ActiveUnit.UpdateVisibility` vollständig rekonstruieren.
4. Dynamisch prüfen: exaktes Füllen trotz `<`, Auswahl einer zu kleinen ersten Bay, tatsächliche Undock-Kollisionen und Sichtbarkeit während Dock-/Undock-Übergängen.
5. Verwendung der sieben `ActiveUnitHangarBay`-Marker und Save-/Import-Pfade `ExportDockedUnits`, `ImportHangars`, `ImportHangar` untersuchen.
6. Erst danach die übrigen UI-Screens sowie Seeding, Spawning, Wirtschaft, Bau, Module, Turrets, Identität und Savegames in eigenen dokumentierten Läufen vertiefen.
