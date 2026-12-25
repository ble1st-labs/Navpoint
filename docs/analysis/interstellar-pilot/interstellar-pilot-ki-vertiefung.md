# Interstellar Pilot: KI-Vertiefung

## Scope und Beweisstatus

Diese Datei vertieft die statisch ausgewerteten KI-Pfade der ARM64-`libil2cpp.so` aus APK 2.0.61 (Build 2061). Es handelt sich nicht um dynamische Android-Laufzeittests. Die Adressumrechnung bleibt:

```text
Ghidra-Adresse = RVA + 0x100000
```

`clamp01(x)` bedeutet hier `min(1, max(0, x))`. Die Formeln beschreiben die ausgewerteten nativen Pfade; offene virtuelle Aufrufe und nicht separat ausgewertete Hilfsmethoden werden ausdrücklich benannt.

Die KI-Dateien unter [`analysis/interstellar-pilot/ai/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/ai/) sind ein **Inventar von 359 Kandidatenmethoden in 49 Typen**, keine Behauptung, dass alle 359 Methoden einzeln semantisch rekonstruiert wurden. Sie enthalten 24.352 Instruktionen, 3.184 conditional Branches, 708 unconditional Branches und 3.453 Call-Sites. Darin sind auch IL2CPP-Nullchecks und Fehlerhelfer gezählt.

## 1. Kopfgeld: Bewertung und Platzierung

### 1.1 `BountyHunterSearchOperation.GetBountyScore`

Statische Formel bei RVA `0x20bc9a8`, Instanz-Wrapper bei `0x20bc8a8`:

```text
score =
    10 * odds
    - clamp(jumpDist, 0, 8)
    + 10 * clamp01(bounty / 100000)
          * (0.5 + 0.5 * clamp01(greed))
```

Wichtig: Der Distanzterm wird **nicht** mit 10 multipliziert. Der Kopfgeldterm skaliert mit höchstens 10; der Greed-Faktor liegt nach dem Clamp zwischen 0,5 und 1,0.

### 1.2 `FactionBountySeeder.GetBountyValue`

RVA `0x210f87c`:

```text
multiplier = BountyGroupMinRewardMultiplier
           + (BountyGroupMaxRewardMultiplier
              - BountyGroupMinRewardMultiplier)
             * clamp01(pow(Random.value, randomPower))

result = RoundToEven(bountyRefVBalue * multiplier)
```

Exportierte Defaults:

```text
BountyGroupMinRewardMultiplier = 0.05000000074505806
BountyGroupMaxRewardMultiplier = 0.5
```

`GetBountyValueToPlaceOnUnit` (`0x210fa68`) verwendet `unit.unitClass.SaleCost` an Offset `+0xC0` und `Random.Range(6.0, 8.0)` als `randomPower`. Der abschließende Rundungspfad ist `RoundToEven`, nicht eine immer aufrundende oder abschneidende Conversion.

## 2. Verzögerung bei eingeschränkten Waffen

### 2.1 `NpcPilot.GetRestrictedWeaponFireDelayTime`

RVA `0x1fb8c74`:

```text
basis = 0.8 * NpcPilotSettings.CombatEfficiency       (+0x18)
      + 0.2 * NpcPilotSettings.RestrictedWeaponPreference (+0x1C)

factor = clamp01(pow(
    basis,
    TurretClass.AiFireProbabilityPower                (+0xA0)))

delay = TurretClass.AIMaxTimeBeforeFire               (+0xA4)
      + (TurretClass.AIMinTimeBeforeFire              (+0xA8)
         - TurretClass.AIMaxTimeBeforeFire            (+0xA4))
        * factor
```

Die Interpolation läuft von `AIMaxTimeBeforeFire` zu `AIMinTimeBeforeFire`. Vor `pow` wird `basis` in diesem Pfad nicht zusätzlich auf `[0,1]` geclampt; das Clamp erfolgt auf dem Potenzergebnis.

### 2.2 `NpcPilot.SetTurretNextFireTime`

RVA `0x1fb44e4`:

```text
turret.AiNextRestrictedWeaponsFireTime (+0x68) = Time.time + delay
```

Damit ist dies ein absoluter Zeitpunkt auf Basis von `Time.time`, kein decrementender Countdown.

## 3. NPC-Zielscore

### 3.1 `NpcPilotTargetter.GetHostileTargetScore`

RVA `0x2069e90`; die Distanzsettings liegen in `GameSettings+0xF0`. Mit `NegativeDistanceScore+0x28`, `NegativeScoreLowerDistance+0x2C` und `NegativeScoreUpperDistance+0x30` lautet der statische Distanzpfad:

```text
wenn distance <= lower:
    NegativeDistanceScore
    * clamp01((distance - 50) / (lower - 50))

wenn distance > lower:
    NegativeDistanceScore
    * (distance - lower) / (upper - lower)
```

Der obere Ast wird nicht zusätzlich geclampt. Exportierte Defaults sind `NegativeDistanceScore = -15`, `Lower = 500` und `Upper = 4000`.

Daraus folgt eine statisch sichtbare Diskontinuität: Bei `distance == lower` liefert der erste Ast `NegativeDistanceScore`, mit den Defaults also `-15`. Unmittelbar oberhalb von `lower` strebt der zweite Ast gegen `0`. Ob diese Sprungstelle im Spiel beabsichtigt ist, ist durch dynamische Tests offen.

Weitere additive Terme im ausgewerteten Pfad:

| Beitrag | Settings-Offset | Exportierter Default |
|---|---:|---:|
| bestehendes Target | `AITargetSearchExistingScore+0x1C` | `2.0` |
| Target vor dem Pilot, bei `distance < 500` und positivem Dot | `AITargetSearchInFrontScore+0x18 * dot` | `4.0` |
| Turret | `+0x34` | `3.0` |
| Armed | `+0x38` | `10.0` |
| Armed Pilotted | `+0x3C` | `5.0` |
| gleicher HullType | `+0x40` | `ClassScore = 2.0` |
| Recent Attacks | `+0x44` | `RecentAttacksBaseScore = 6.0` |

Am Ende steht:

```text
max(0, score + Random.value * AITargetSearchScoreRandomness (+0x50))
```

Der exportierte Default für `ScoreRandomness` ist `1.0`. Zwei indirekte Aufrufe bei `0x206a070` und `0x206a090` betreffen unter anderem die Sektorpositionsabfrage; nicht jede konkrete `get_SectorPosition`-Implementierung wurde einzeln ausgewertet. Die vollständige boolesche Vorbedingungsmatrix aller kategorialen Bonuszeilen ist deshalb nicht als vollständig abgeschlossen dargestellt; die rohen Branches und Calls sind im KI-Inventar nachvollziehbar.

### 3.2 Combat Rating

`DecreaseHostileTargetScoreBasedOnCombatRating` (`0x206ad74`):

```text
wenn probability < 0.5:
    score += 2 * (0.5 - probability)
             * NpcTargetSearchSettings.AITargetSearchLowCombatRatingNegativeScore (+0x54)
```

Der exportierte Default des letzten Faktors ist `-6.0`. `GetTargetCombatRating` (`0x206ade0`) verwendet bei vorhandener Flotte `Fleet.cachedCombatRating+0x178`, sonst `Unit.get_CombatRating`.

## 4. Faction-Angriffsscore

`FactionAIAttackModule.ScoreHostileTargetForAttack` (`0x20ceadc`):

```text
borderMultiplier = 5
    wenn Sector.IsSectorANeighbourOfControllingFaction,
    sonst 1

score = GetUnitDefendOrderPriority(unit) * borderMultiplier
        - 5 * jumpDistance
        + 5 * Random.value
```

Danach wird **einmalig** `+10` addiert, wenn mindestens eine der beiden Bedingungen gilt:

1. Zielsektor == `Faction.homeSector`, oder
2. Zielsektor.`controllingFaction` == eigene Faction.

Home wird zuerst geprüft und überspringt bei Erfolg den zweiten Vergleich. Die Boni sind daher nicht kumulativ. `FactionAIBase.GetUnitDefendOrderPriority` (`0x20cec5c`) ist als Abhängigkeit weiterhin offen; der hier gezeigte Score ist verifiziert, sein vollständiger Zahlenwert aber nicht ohne diese Hilfsmethode.

## 5. Auto-Turret-Zielscore

`AutoTurretTargetter.GetHostileTargetScore` (`0x214b3e0`):

```text
basis = PreferredTurretTargetScore
        wenn target dem bereits ausgewählten Target entspricht,
        sonst 0

score = basis
        - DistanceScore
          * clamp01(targetDistance / ReferenceMaxDistance)
```

Exportierte Defaults:

```text
PreferredTurretTargetScore = 10
DistanceScore = 10
ReferenceMaxDistance = 1000
```

Der Distanzabzug ist wegen `clamp01` auf den konfigurierten DistanceScore begrenzt. Der Preferred-Bonus wird nur bei Übereinstimmung mit dem bereits ausgewählten Target addiert.

## 6. Flotten: Cargo- und Distanzbewertung

### 6.1 `Fleet.ScoreCargoCollectFromValue`

RVA `0x1f75df0`:

```text
return 1 wenn
    (1 - Faction.Greed) * 10000 + 3000
    < CargoClass.BasePrice * availableQuantity
sonst 0
```

Der Vergleich ist strikt `<`. Es gibt in diesem Pfad keinen Greed-Clamp; `BasePrice * availableQuantity` wird als int multipliziert.

### 6.2 `Fleet.GetDistanceScorePerMetreTravelled`

Wrapper `0x1f76318`, Formel `0x1f76388`:

```text
basis = EngineEconomySettings.AITradeSearchScorePerMetreTravelled

wenn groupMinSpd >= 50:
    return basis
sonst:
    return basis * (1 + 2 * clamp01(1 - groupMinSpd / 50))
```

Unter 50 Geschwindigkeitseinheiten kann der Faktor damit bis zu 3 erreichen; ab 50 bleibt er 1.

## 7. Countermeasures und Raketenabwehr

### 7.1 periodische Prüfung

`NpcPilot.UpdateCountermeasureDeployment` (`0x1fb6f78`) führt den Rumpf nur aus, wenn `Time.time > nextCheckTime+0xE8`:

```text
nextCheckTime = Time.time + settings.UpdateInterval (+0x3C)

probability = MinDeploymentProbability (+0x34)
            + (MaxDeploymentProbability (+0x38)
               - MinDeploymentProbability)
              * clamp01(NpcPilotSettings.CombatEfficiency (+0x18))

nur wenn Random.value < probability:
    nearest missile suchen und DeployCountermeasuresForMissile aufrufen
```

Die eigene Wahrscheinlichkeitsformel ist verifiziert. Der aufgerufene Deployment-Pfad enthält weiterhin einen offenen virtuellen Readiness-Aufruf.

### 7.2 Reichweite und Reaktionszeit

`GetCountermeasureMaxDeploymentRange` (`0x1fb8c0c`):

```text
MaxDeploymentRangeUpper (+0x2C)
+ (MaxDeploymentRangeLower (+0x30) - MaxDeploymentRangeUpper)
  * clamp01(CombatEfficiency)
```

`MissileFiredWithinReactionTime` (`0x1fb8ba0`):

```text
threshold = MaxMissileLifetimeUpper (+0x1C)
          + (MinMissileLifetimeLower (+0x18)
             - MaxMissileLifetimeUpper)
            * clamp01(CombatEfficiency)

return missile.LifeTime > threshold
```

Beide Vergleiche und Interpolationsrichtungen sind statisch sichtbar; die Benennung „Upper/Lower“ darf nicht ohne diese Formeln als Zahlenreihenfolge interpretiert werden.

### 7.3 `DeployCountermeasuresForMissile`

RVA `0x1fb8ac4`; ausgewertete Reihenfolge:

1. Reaction-Time-Prüfung.
2. Strikt `maxDeploymentRange > missileDistance`.
3. Virtueller `IsReadyToFire`-Aufruf, VTable-Slot 28.
4. `DeploymentEnabled+0x20` muss erfüllt sein.
5. `Fire(null)`.
6. Nächste Prüftime:

```text
Time.time + Random.Range(MinDeployCooldownTime+0x24,
                         MaxDeployCooldownTime+0x28)
```

Der konkrete Override von `IsReadyToFire` bleibt offen. Deshalb ist die Kette bis zum tatsächlichen Feuervorgang nicht für jede Countermeasure-Klasse vollständig aufgelöst.

### 7.4 `TargetPilotEvadesMissileWithCountermeasures`

RVA `0x2125be8`. Hier werden im Gegensatz zum Point-Defence-Pfad beide native Argumente verwendet: `target` (`x1`) und `targetPilot` (`x2`). Readiness und eine vorhandene Countermeasure-Class sind erforderlich. **`Fire` erfolgt vor dem Zufallstest.**

Danach:

```text
base = abs(sqrt(CountermeasureClass.Effectiveness (+0x18)))

threshold = base
          * (0.8 + 0.2 * clamp01(UnitClass.RelativeShipSaleCost (+0x18)))

evade = Random.value < threshold
```

Die Operationsreihenfolge ist `sqrt`, danach `fabs`. Der Readiness-Override über Slot 27 bleibt offen. Asset-Defaults:

```text
CountermeasureClassECMI:  Effectiveness = 0.800000011920929
CountermeasureClassECMII: Effectiveness = 0.8999999761581421
```

## 8. Rearm- und Equipment-KI

### 8.1 Flottenpräferenz

`FactionAIRearmer.GetFleetEquipmentUsageWhenRearming(Fleet)` (`0x20e4c14`) liest `fleet.faction.AISettings.PreferenceToHaveAmmo+0x74`; falls kein Wert vorhanden ist, wird `0.5` verwendet. Der Overload bei `0x20eb2dc` setzt `p = clamp01(preference)`:

| `FleetStrategy` | Ergebnis |
|---|---:|
| `War = 1` | `0.15 + 0.65 * p` |
| `Explore = 256` | `0.15 + 0.65 * p` |
| `Scavenge = 8` | `0.1 + 0.1 * p` |
| `BountyHunt = 32` | `0.5 + 0.4 * p` |
| `DealEquipment = 64` | `0` |
| andere Werte einschließlich `Trade`, `Mine`, `PassengerTransport`, `Escort`, `Unspecified`, `Any` | `0.1 + 0.2 * p` |

Der Asset-Export enthält 57 `FactionAISettings`-Instanzen; bei allen ist `PreferenceToHaveAmmo = 0.5` exportiert. Das ist ein Asset-Befund, kein Beweis, dass zur Laufzeit kein anderer Wert zugewiesen werden kann.

### 8.2 `WillFactionBuyEquipment`

RVA `0x20e47f0`; `UnitCanUseEquipment` ist erforderlich, seine Overrides bleiben offen:

```text
targetCapacity = RoundToEven(
    GetFleetEquipmentUsageWhenRearming(fleet)
    * tradingUnit.CargoBayComponent.Capacity)

free = targetCapacity - tradingUnit.CargoBayComponent.equpmentLoad (+0x34)

free <= 0 -> false
sonst:
    maxQuantity = trunc(free / cargoClass.Volume)
    return true mit Nullable<int> maxQuantity
```

`GetRequiredCountOFEquipment` (`0x20e4cac`) liefert im ausgewerteten Pfad immer null. Das darf nicht mit `WillFactionBuyEquipment` gleichgesetzt werden: Dort kann eine `maxQuantity` zurückgegeben werden.

### 8.3 `WillFactionTradeItem`

RVA `0x20e4264`; eine Flotte ist erforderlich. Sofort true werden:

- `Scavenge = 8`,
- `Mine = 16 && cargoClass.IsOre`,
- `Trade = 4 && cargoClass.IsTraded`.

Übrige Pfade erlauben nur `TradeType.Buy && cargoClass.IsEquipment` und delegieren dann an `WillFactionBuyEquipment`; sonst false.

### 8.4 `GetCargoPrice`

RVA `0x20e43f0`:

```text
wenn cargoClass.IsEquipment:
    multiplier = 1.5 bei aiTradeType == Buy, sonst 1.2
sonst:
    multiplier = 1.0

return faction.GetMarkedUpPriceAfterOpinionChange(
    aiTradeType, cargoClass.BasePrice, otherFaction, multiplier)
```

Für die nachgelagerte Markup-/Opinion-Verarbeitung und den Same-/Null-Faction-Sonderpfad siehe die [Wirtschaftsvertiefung](interstellar-pilot-wirtschaftvertiefung.md). Dort ist auch dokumentiert, dass der Same-/Null-Pfad den übergebenen `priceMultiplier` statisch nicht multiziert.

## 9. Offene Punkte und Abgrenzung

- Virtuelle Readiness-Aufrufe bei Countermeasures (Slots 27 und 28) sowie `UnitCanUseEquipment` sind nicht für jede konkrete Klasse aufgelöst.
- `GetUnitDefendOrderPriority` (`0x20cec5c`) ist eine offene Eingangsimplementierung des Faction-Angriffsscores.
- Die 359 KI-Kandidaten und 3.453 Call-Sites sind ein systematisches Inventar. Einzelne Formeln oben haben den Status `verified`; das überträgt sich nicht auf alle aufgerufenen Methoden.
- Die Formel-Coverage umfasst insgesamt 155 Methoden: 138 `verified`, 17 `partial_indirect_open`, 0 `disassembled_only`. Sie enthält 33 indirekte Sites in 25 Methoden.
- Statisch sichtbare Auffälligkeiten wie die NPC-Score-Diskontinuität oder die Reihenfolge `Fire` vor dem Evade-Zufallstest benötigen dynamische Tests, um Spielabsicht und tatsächlichen Laufzeiteffekt zu bestimmen.

Maschinelle Nachweise: [Formel-Coverage](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/formula/formula-coverage.tsv), [KI-Branch-Inventar](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/ai/ai-branch-inventory.tsv), [KI-Branch-Sites](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/ai/ai-branch-sites.tsv), [KI-Call-Sites](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/ai/ai-call-sites.tsv) und [VTable-Slots](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/sector/vtable-slots-by-type.tsv).
