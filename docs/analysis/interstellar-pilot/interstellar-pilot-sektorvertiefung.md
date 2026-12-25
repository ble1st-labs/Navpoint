# Interstellar Pilot: Sektor-, Offscreen- und Call-Pfad-Vertiefung

## 1. Scope und Beweisstufe

Diese Datei vertieft die statische ARM64-Analyse aus [der Basisdoku](interstellar-pilot-apk-analyse.md). Sie bezieht sich ausschließlich auf `libil2cpp.so` der APK 2.0.61/2061 mit SHA-256 `37fc995e33a160d0d1667fc9d1d7d78854cefd4c5dba0c3a53a4c6b0a9f27dc7`.

```text
Ghidra-Adresse = RVA + 0x100000
```

Unterschieden werden:

- **verifiziert:** eigener Formel- oder Branchpfad gegen ARM64-Befehle geprüft;
- **inventarisiert:** Methode, Branches und Calls maschinell erfasst, aber nicht jede Branch semantisch gedeutet;
- **offen:** indirektes Ziel, Override oder dynamisches Laufzeitverhalten nicht abschließend geklärt.

Die 597 Sektor-Methoden und 359 KI-Kandidaten sind **Inventare, keine Vollständigkeitsbehauptung über alle 74.073 Methodendeklarationen**. IL2CPP-Nullchecks und Fehlerhelfer sind in den Rohzahlen enthalten.

## 2. Maschinelle Inventare

| Maß | Sektor-Inventar | KI-Kandidateninventar |
|---|---:|---:|
| Methoden | 597 | 359 |
| Typen im KI-Inventar | – | 49 |
| Instruktionen | 42.214 | 24.352 |
| Conditional Branches | 4.967 | 3.184 |
| Unconditional Branches | 1.109 | 708 |
| Direct Calls | 6.143 | 3.248 |
| Indirect Calls (`BLR`) | 112 | 68 |
| Tail Calls gesamt | 309 | 137 |
| Returns | 429 | 316 |
| Predicated/Compare | 329 | 271 |
| Methoden mit Conditional Branches | 416 | 271 |

Die Sektor-Auswahl besteht aus 100 `curated_core`-, 473 `type_name`- und 24 `type_name+curated_core`-Methoden. Das KI-Inventar enthält 359 nach Typ- und Methodennamen selektierte Kandidaten; es ist keine Liste vollständig verstandener KI-Regeln.

### Call-Arten inklusive indirekter Tail Calls

| Call-Art | Sektor | KI |
|---|---:|---:|
| `direct` | 6.143 | 3.248 |
| `tail` | 287 | 129 |
| `indirect` | 112 | 68 |
| `indirect_tail` | 22 | 8 |
| **Summe** | **6.564** | **3.453** |

Damit gibt es 134 indirekte Sektor-Sites einschließlich Tail Calls in 66 Methoden; 52 Methoden enthalten mindestens einen direkten `BLR`. Im KI-Inventar sind es 76 indirekte Sites in 48 Methoden, davon 41 mit `BLR`.

Die vollständigen Zeilen liegen unter [`analysis/interstellar-pilot/sector/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/sector/) und [`analysis/interstellar-pilot/ai/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/ai/). Eine Branch in diesen Dateien ist nicht automatisch eine einzeln verstandene Spielregel.

## 3. Aktiver Sektor und Aktivitätswechsel

Zentrale Pfade:

| Methode | RVA | Statischer Befund |
|---|---:|---|
| `Sector.get_IsActive` | `0x1f2109c` | `sector.engine.activeSector == sector` |
| `Unit.CalculateShouldBeActive` | `0x1f44f60` | false bei fehlender Engine/Sektor oder Docking; sonst Vergleich mit `activeSector` |
| `Unit.CreateActiveUnit` | `0x1f4688c` | Erzeugt die aktive Unity-Repräsentation |
| `Unit.DestroyActiveUnit` | `0x1f42954` | Entfernt sie |
| `Unit.OnSectorChanged` | `0x1f45720` | Listen-, Aktivitäts-, Component-, Discovery- und Intel-Aktualisierung |
| `EngineASX.set_ActiveSector` | `0x1ee73c0` | Zentraler Wechsel inklusive Cleanup, Refresh und Hintergrund |
| `NpcPilot.Tick` | `0x1fb467c` | Verzweigt aktiv/inaktiv |
| `NpcPilot.UpdateWhenInActiveSector` | `0x1fb1bb8` | Aktiver KI-Pfad |
| `NpcPilot.tickInactive` | `0x1fb3bdc` | Abstrakter KI-Pfad |

`tickInactive` führt zuerst `UpdateCommon` aus. Ein erfolgreicher Navpoint-Pfad geht zu `MoveToNavpointInactive` (`0x1fb3c48`); andernfalls werden Throttle und gewünschte Richtung gelöscht. Die inaktive Bewegung verwendet Engine, Capacitor, maximale Geschwindigkeit und direkte Positions-/Rotationsänderungen statt der aktiven SphereCast-Pfadfindung.

Round-Robin-Einstiegspunkte:

- `EngineASX.UpdateInactiveUnits`, `0x1ef9f50`
- `EngineASX.UpdateInactiveFleets`, `0x1efa0d4`
- `EngineASX.UpdateInactiveGroupSpawners`, `0x1efa210`
- `EngineASX.GetInactiveUpdateCount`, `0x1efaa6c`

## 4. Exakte Inactive-Update-Budgetformel

Für `count`, `preferredTimeBetweenUpdates`, `deltaTime = Time.deltaTime` und `timeScale = Time.timeScale` lautet der native Zweig:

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

Für positive `count` entspricht das `min(count, max(1, raw))`. **Wichtiger Grenzfall:** Bei `count == 0` und `deltaTime != 0` liefert die tatsächliche Zweigreihenfolge `N = 1`, nicht `0`. Die vereinfachte Clamp-Formel darf daher nicht ohne diesen Sonderfall verwendet werden.

Standardwerte:

- `PreferredTimeBetweenUnitUpdates = 5.0`
- `PreferredTimeBetweenGroupUpdates = 6.0`

Kleine Listen können dadurch deutlich häufiger als im Nominalintervall aktualisiert werden. Das tatsächliche Verhalten leerer Listen und der Aufrufer mit `N = 1` bleibt ein dynamischer Prüfpunkt.

## 5. Kamera-, Draw- und Audio-Hysterese

`ActiveUnit.UpdateVisibility` (`0x1f25cbc`) setzt `nextCameraDistanceChk = realtimeSinceStartup + 2.0`. `UpdateCameraDistance` (`0x1f32248`) und `UpdateInCameraRangeChanged` (`0x1f3238c`) verwenden die Distanz ohne Y-Achse.

| Zustand zuvor | Wechselbedingung | Neue Aktion |
|---|---|---|
| `inAudioRange == true` | `distance > AmbientSoundPlayFar` | false, `RecycleAmbientSounds` |
| `inAudioRange == false` | `distance < AmbientSoundPlayNear` | true, `PlayAmbientSounds` |
| `inDrawRange == true` | `distance > DrawDistFar` | false, `SetDrawObjectsActive` |
| `inDrawRange == false` | `distance < DrawDistNear` | true, `SetDrawObjectsActive` |

Alle Vergleiche sind strikt. Zwischen Near und Far bleibt der alte Zustand unverändert. Offsets in `ActiveUnitClass`:

```text
AmbientSoundPlayFar  = 0x20
AmbientSoundPlayNear = 0x24
DrawDistFar          = 0x60
DrawDistNear         = 0x64
```

Der Asset-Export enthält jetzt alle 54 `ActiveUnitClass`-Instanzen mit beiden Draw-Distances, also 108 Werten. Rendering- und Audio-Reichweite stoppen nicht die Sektor-Simulation.

## 6. Offscreen-Schaden: statisch bestätigte Doppelmultiplikation

`ProjectileTurretComponent.InactiveFire` (`0x2125ff0`) bildet die Basis:

```text
wenn SetDamageUsingEnergyCost:
    basis = EnergyCost * EnergyToDamageConversion
            * Random.Range(MinAppliedDamage, 1.0)
sonst:
    basis = BurstRounds * ProjectileClass.Damage
```

Anschließend wird `GameSettings.InactiveFireMultiplier` (`GameSettings+0x428`, Default `0.800000011920929`) einmal multipliziert. `ApplyDamageWhenInactive` (`0x212617c`) liest denselben Wert bei `0x2126308` erneut und multipliziert bei `0x212630c` noch einmal:

```text
projectileDamage = basis * InactiveFireMultiplier * InactiveFireMultiplier
```

Die **doppelte Anwendung ist statisch bestätigt**. Ob sie beabsichtigtes Balancing ist, bleibt durch dynamische Tests offen.

Zum Vergleich:

- Laser `InactiveFire`, `0x21243d8`: genau eine Multiplikation; `applyDamageInactive`, `0x2124508`, übernimmt den Schaden unverändert.
- Tractor `InactiveFire`, `0x212807c`: kein Schadenmultiplikator; `UnitType == 1` führt zu `set_TractorTarget` (`0x2127d40`), `UnitType == 4` zu `TractorInCargo` (`0x2127f60`).
- Kampf und Mining laufen über `NpcPilot.UpdateCombatFiringWhenInactive` (`0x1fb65d0`) beziehungsweise `UpdateMiningWhenInactive` (`0x1fb55f0`) weiter.

## 7. Indirekte Calls und VTable-Abdeckung

Für die analysierten IL2CPP-VTables gilt:

```text
Offset = 312 + 16 * Slot
```

[`vtable-slots-by-type.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/sector/vtable-slots-by-type.tsv) enthält 8.529 Datenzeilen in 968 Engine-Typen. Die Auflösung der 134 indirekten Sektor-Sites ist:

| Auflösung | Sites |
|---|---:|
| `resolved-from-receiver-vtable` | 3 |
| `receiver-dependent-see-vtable-slots-by-type` | 92 |
| ohne Slot-Eintragung oder eindeutige Auflösung | 39 |

Die drei in der Sektordatei konkret eingetragenen Calls sind:

```text
0x2120ae8 / 0x2120bbc -> get_UsesAmmo
0x2120ae8 / 0x2120bd4 -> get_HasRequiredAmmo
0x2124164 / 0x2124188 -> CanChargeTurret
```

Weitere in der Formelanalyse kontextsicher aufgelöste Slots sind in [`formula-coverage.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/formula/formula-coverage.tsv) dokumentiert. Das bedeutet nicht, dass alle bereits in `sector-call-sites.tsv` eingetragen sind. Eine globale Zuordnung „Slot-Nummer = immer dieselbe Methode“ wäre ungültig; der Empfängertyp bleibt erforderlich.

## 8. Offene Prüfpunkte

1. Projectile-Doppelmultiplikator und Laser-Vergleich mit instrumentiertem Offscreen-Kampf dynamisch messen.
2. Inactive-Budgets für leere, kleine und große Listen sowie `deltaTime == 0` zur Laufzeit prüfen.
3. Die 92 empfängerabhängigen und 39 nicht aufgelösten Sektor-Sites anhand konkreter Receiver-Typen weiter auflösen.
4. Die rohen Branch-Inventare nicht als semantisch vollständig verstandene Spielregeln interpretieren; die separate Formel-Coverage bleibt auf 155 ausgewählte Methoden begrenzt.
