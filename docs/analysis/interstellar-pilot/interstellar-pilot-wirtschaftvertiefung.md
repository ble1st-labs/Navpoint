# Interstellar Pilot: Wirtschafts-, Preis- und Reparaturvertiefung

## 1. Scope

Alle Angaben sind statische Befunde aus der ARM64-`libil2cpp.so` der APK 2.0.61/2061. Es gab keine Android-Laufzeittests. `Ghidra-Adresse = RVA + 0x100000`. Standardwerte stammen aus den exportierten Unity-Assets und können durch Szenarien oder Savegames abweichen.

Die Formeln beschreiben die ausgewerteten eigenen Methodenpfade. Offene virtuelle Abhängigkeiten sind ausdrücklich markiert; die vollständige maschinenlesbare Abgrenzung steht in [`formula-coverage.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/formula/formula-coverage.tsv).

## 2. Komponentenkosten und Rundungen

### 2.1 Gemeinsame Preiskette

`ComponentClass.GetRawActualCost` (`0x2119748`) und `GetActualCost` (`0x2122738`, `0x2123bc8`):

```text
rawCost = BaseCost, wenn BaseCost >= 0
          sonst virtueller CalculateCost()

AdjustComponentPrice(price), 0x1f0de08 / 0x1f0ded0:
    price < 1 -> 0
    sonst RoundUpToInt(price * EngineEconomySettings.EquipmentCostMultiplier, 25)

GetActualCost = AdjustComponentPrice(rawCost)
```

Die Rundung auf 25 ist hier hardcodiert. Default `EquipmentCostMultiplier = 0.8700000047683716`. Die Basisimplementierung `ComponentClass.CalculateCost` (`0x2123c0c`) liefert 1000; abgeleitete Klassen überschreiben sie.

`ComponentBase.get_NormalizedDamage` (`0x21222b0`):

```text
1 - healthPoints / ComponentClass.MaxHealthPoints
```

Es gibt in diesem Getter keinen Clamp.

`ComponentBase.get_RepairCost` (`0x21225dc`):

```text
RoundToEven(
    NormalizedDamage
    * ComponentClass.GetActualCost()
    * GameSettings.ComponentRepairCostMultiplier
    * ComponentClass.RepairCostFactor)
```

Default `ComponentRepairCostMultiplier = 0.8500000238418579`; `RepairCostFactor` ist instanzbezogen.

`ComponentBase.CalculateMoneyValue` (`0x2122584`):

```text
value = max(0, ComponentClass.GetRawActualCost() - RepairCost)
return AdjustComponentPrice(value)
```

`UnitComponentHolder.GetCurrentComponentsMoneyValue` (`0x1f5596c`) summiert über die Komponenten:

- `ignoreDamage == true`: jeweils `ComponentClass.GetActualCost()`;
- sonst: jeweils `ComponentBase.CalculateMoneyValue()`.

Die Handelshelfer wenden teilweise erneut Markup und `RoundUpToInt(..., 25)` an:

- `GetComponentClassSaleCost`, `0x1f0db5c`: `GetActualCost`, optional Seller-Markup mit `TradeType.Sell = -1`, danach Rundung.
- `GetComponentClassBuyCost`, `0x1f0dc40`: `GetActualCost`, optional Buyer-Markup mit `TradeType.Buy = 1`, danach Rundung.
- `GetComponentBuyCost`, `0x1f0dd24`: `ComponentBase.CalculateMoneyValue`, optional Buyer-Markup, danach Rundung.

Da `GetActualCost`/`CalculateMoneyValue` bereits `AdjustComponentPrice` enthalten und `GetMarkedUpPriceAfterOpinionChange` auf ganze Credits rundet, ist die mehrfache Rundung ein realer statischer Befund.

### 2.2 Klassenspezifische Kostenformeln

```text
UnitEngineClass.CalculateCost, 0x21295c8:
    x = EnginePower * 0.5 - 5
    sum = powf(x, 3.3) + x * 1200 + 750
    result = 25 * ceil(sum / 25) + MinHullType * 400

CapacitorClass.CalculateCost, 0x211e5d0:
    25 * ceil((powf(Capacity - 300, 1.32) + 100) / 25)

PwrGeneratorClass.CalculateCost, 0x21267ac:
    min(
        25 * ceil((powf(PowerGenRate * 0.5 + 10, 2.82) + 500) / 25),
        100000000)

ShieldClass.CalculateCost, 0x2126c78:
    25 * ceil((powf(Capacities[0] - 25, 1.8) + 1750) / 25)
```

`ComponentClass.GetUpgradeTime` (`0x2123d94`) hängt von `MinHullType` ab:

| `MinHullType` | Zeit |
|---|---:|
| `Fighter = 2` | 1,25 |
| `Frigate = 4` | 2 |
| `Destroyer = 8` | 4 |
| `Cruiser = 16` | 8 |
| `Battleship = 32` | 16 |
| `Station = 64` | 32 |
| andere Werte einschließlich `None`, `Scout`, `Other`, `Any` | 1 |

## 3. Hull-, Units- und Cargo-Wert

```text
UnitClass.CalculateHullValue, 0x1f3afa0:
    RoundToEven(healthPoints * EngineEconomySettings.HullValuePerHullPoint)
    Default HullValuePerHullPoint = 12.0

DestructableUnit.get_HullRepairCost, 0x1f3ae0c:
    missing = max(0, MaxHealth - currentHealth)
    RoundToEven(UnitClass.RepairCostMultiplier * UnitClass.CalculateHullValue(missing))

CargoBayComponent.CalculateCargoValue, 0x211f4c0:
    Summe über Dictionary-Einträge: CargoClass.BasePrice * Menge
    CargoClass.IsReserved-Einträge werden übersprungen
    Addition und Multiplikation erfolgen als int

Unit.CalculateCurrentMoneyValue, 0x1f44d68:
    result = UnitClass.BaseCost
    wenn DestructableUnit vorhanden:
        result += UnitClass.CalculateHullValue(MaxHealth)
        result -= DestructableUnit.HullRepairCost
    wenn includeComponents:
        result += UnitComponentHolder.GetCurrentComponentsMoneyValue(false)
    wenn includeCargo:
        result += CargoBayComponent.CalculateCargoValue()
    return max(0, result)
```

`ShipTradeHelper.GetTradeInCost` (`0x2025bb4`):

```text
value = unitBeingSold.CalculateCurrentMoneyValue(true, true)
value = buyerFaction.GetMarkedUpPriceAfterOpinionChange(
    TradeType.Buy, value, sellerFaction, 1.0)
result = RoundUpToInt(value, EngineEconomySettings.ShipSaleRounding)
```

Default `ShipSaleRounding = 250`.

Weitere Cargo-Funktionen:

```text
GetVolumeOf(cargoType), 0x211f114:
    enthaltene Menge * cargoType.Volume, sonst 0

GetFreeSpaceFor(cargoClass), 0x211ef30:
    Volume <= 0 -> int.MaxValue
    sonst max(0, trunc(max(0, CargoCapacity - load) / Volume))

GetFreeSpaceFor(cargoClass, multiplier), 0x211ef94:
    Volume <= 0 -> int.MaxValue
    sonst max(0, trunc((CargoCapacity * multiplier - load) / Volume))
```

## 4. Faction-Markup und Opinion

### 4.1 Trader-Markup

`Faction.MarkupPriceMultiplier` (`0x20ca0e0`) verändert den Multiplikator nur wenn `EngineEconomySettings.ApplyTraderMarkup` true ist:

```text
greedClamped = clamp01(Greed)
traderMarkup = TraderMarkupLower
             + (TraderMarkupUpper - TraderMarkupLower) * greedClamped

result = priceMultiplier - traderMarkup * tradeType
```

`TradeType.Buy = 1`, `TradeType.Sell = -1`. Defaults:

- `TraderMarkupLower = 0.07999999821186066`
- `TraderMarkupUpper = 0.15000000596046448`

`GetMarkedUpPrice` (`0x20ca13c`) rundet `price * MarkupPriceMultiplier(tradeType, 1.0)` mit `RoundToEven`.

### 4.2 Opinion-Formel und Gates

`Faction.GetOpinionPriceMultiplierChange` (`0x20ca4f4`, statischer Kern `0x20ca5b8`):

```text
signFlag = 1,  wenn opinion >= 0
           -1, sonst

powered = powf(opinion, CargoGoodOpinionPower)
direction = -1 bei TradeType.Sell (-1), sonst +1

change = CargoGoodOpinionMultiplier * signFlag * powered * direction
```

Es wird **nicht** `powf(abs(opinion), power)` aufgerufen. Bei negativer Opinion und nichtganzzahliger Potenz kann `powf` daher NaN liefern. Mit Default `CargoGoodOpinionPower = 2.0` entspricht das Ergebnis für endliche Werte `opinion * abs(opinion)` bis auf das Vorzeichen-Gate. Default `CargoGoodOpinionMultiplier = 0.10000000149011612`.

`ApplyFactionOpinionToPriceMultiplier` (`0x20ca410`) wendet den Change nur an, wenn:

1. `otherTrader` vorhanden und von dieser Faction verschieden ist,
2. `ApplyGoodRelationsMarkup` true ist.

Danach:

```text
max(0, priceMultiplier + change)
```

### 4.3 Auffälliger `priceMultiplier`-Zweig

`GetMarkedUpPriceAfterOpinionChange` (`0x20ca228`) hat zwei statisch unterschiedliche Pfade:

```text
wenn otherTrader != null && otherTrader != this:
    m = MarkupPriceMultiplier(tradeType, priceMultiplier)
    m = ApplyFactionOpinionToPriceMultiplier(tradeType, otherTrader, m)
    return RoundToEven(price * m)
sonst:
    return RoundToEven(price)
```

Im zweiten Pfad wird der übergebene `priceMultiplier` nicht multiziert. Das ist als statischer Codebefund dokumentiert und sollte dynamisch gegen die beabsichtigte Preislogik geprüft werden.

## 5. CargoTrader: Bestände und Sonderpreise

### 5.1 Stock Levels

`CargoTrader.CreateStockLevels` (`0x1fd90d0`):

```text
LowStock     = RoundToEven(maxQuantity * CargoFactoryLowStock)
LowStockMin  = RoundToEven(maxQuantity * CargoFactoryLowStockMin)
HighStock    = RoundToEven(maxQuantity * CargoFactoryHighStock)
HighStockMax = maxQuantity
```

Defaults:

```text
CargoFactoryHighStock   = 0.75
CargoFactoryLowStock    = 0.4000000059604645
CargoFactoryLowStockMin = 0.5
```

Preis-Multiplikatoren:

| Trade | Maximum | Minimum |
|---|---:|---:|
| Buy | 1.4500000476837158 | 1.0 |
| Sell | 0.8500000238418579 | 0.6499999761581421 |

`GetPriceMultiplierFromStockLevels` (`0x1fda570`) verlangt vorhandene Stock Levels sowie `Bought` für Buy beziehungsweise `Sold` für Sell. Für Menge `q` und `midpoint = (maxPrice + minPrice) / 2`:

```text
q < LowStockMin:
    maxPrice

LowStockMin <= q < LowStock:
    t = clamp01((q - LowStockMin) / (LowStock - LowStockMin))
    maxPrice + t * (midpoint - maxPrice)

LowStock <= q < HighStock:
    midpoint

HighStock <= q <= HighStockMax:
    t = clamp01((q - HighStock) / (HighStockMax - HighStock))
    midpoint + t * (minPrice - midpoint)

q > HighStockMax:
    Buy  -> false
    Sell -> minPrice
```

Mit den Defaults ist `LowStockMin = 0.5 * maxQuantity` größer als `LowStock = 0.4 * maxQuantity`. Der zweite Intervallpfad ist deshalb leer. Praktisch ergibt sich:

```text
q < 0.5 * max                 -> maxPrice
0.5 * max <= q < 0.75 * max   -> midpoint
0.75 * max <= q <= max        -> midpoint -> minPrice
q > max                       -> Buy false / Sell minPrice
```

Das ist ein statischer Degenerationsbefund, keine geglättete Wunschformel.

### 5.2 Normal- und Price-Setter-Pfade

`CalculatePriceMultiplier` (`0x1fda36c`) initialisiert den Output mit 1 und verlangt zunächst `traderFaction.WillBuyCargoType(cargoClass)`.

Normalpfad:

```text
menge = CargoBayComponent.GetCountOf(cargoClass)
wenn Buy: menge += tradeQuantity
m = GetPriceMultiplierFromStockLevels(...)
danach traderFaction.MarkupPriceMultiplier(...)
```

Sonderpfad über `CargoTraderPriceSetter`:

```text
special =
    (cargoClass.IsEquipment
     && (SetAllEquipmentPrices || SetSpecificPrices.Contains(cargoClass)))
 || (cargoClass.IsDeployable
     && (SetAllDeployablePrices || SetSpecificPrices.Contains(cargoClass)))
```

Dieser Pfad überspringt die Bestandsformel und lässt den initialen Multiplikator 1 stehen. Trader-Markup wird nur angewandt, wenn `tradingFaction != traderFaction`; bei gleicher Faction wird mit `true` zurückgekehrt. `SetAllPrices` wird in diesem nativen Zweig nicht gelesen.

`GetPriceMultiplier` (`0x1fda22c`) wendet anschließend bei einem vorhandenen, anderen Trader `ApplyFactionOpinionToPriceMultiplier` an. `GetPrice` (`0x1fdac8c`) initialisiert den Preis mit -1 und berechnet bei Erfolg:

```text
pricePerUnit = ceil(CargoClass.BasePrice * priceMultiplier)
```

`GetBuyPrice` (`0x1fdaa2c`) und `GetSellPrice` (`0x1fdad44`) sind Wrapper mit TradeType 1 beziehungsweise -1.

## 6. Reparaturkosten

### 6.1 Gemeinsames Markup

`RepairHelper.ApplyMarkup` (`0x1f744d0`):

```text
wenn repairerFaction != null && repairerFaction != repairedFaction:
    repairerFaction.GetMarkedUpPriceAfterOpinionChange(
        TradeType.Sell, cost, repairedFaction, 1.0)
sonst:
    RoundToEven(cost)
```

### 6.2 Komponenten und Hull

Für jede Komponente (`GetComponentRepairCost`, `0x1f74380`) und die Hull (`GetHullRepairCost`, `0x1f74660`):

```text
cost = baseCost * repairingUnit.unitClass.RepairFacilitiesCostMultiplier
wenn repairerFaction == repairedFaction:
    cost *= GameSettings.OwnedStationShipRepairMultiplier
wenn cost > 0:
    result = ApplyMarkup(...)
sonst:
    result = 0
```

`baseCost` ist `ComponentBase.RepairCost` beziehungsweise `DestructableUnit.HullRepairCost`. `GetAllComponentsRepairCost` (`0x1f741d0`) summiert die bereits einzeln verarbeiteten Komponentenkosten.

Default `OwnedStationShipRepairMultiplier = 0.75`.

### 6.3 Shield-Punkte-Overload

`GetCostToRechargeShield(Faction, Faction, float)`, `0x1f74a14`:

```text
cost = damageShieldPoints * GameSettings.CostToRepairShieldPoint
if repairerFaction == repairedFaction:
    cost *= OwnedStationShipRepairMultiplier
result = ApplyMarkup(repairerFaction, repairedFaction, cost)
```

Default `CostToRepairShieldPoint = 2.0`. Anders als bei Komponenten/Hull gibt es hier vor `ApplyMarkup` keinen `cost > 0`-Guard.

### 6.4 Shield-Unit-Overload: doppelte Owned-Anwendung

`GetCostToRechargeShield(Faction, Faction, Unit, Unit)`, `0x1f747b4`, ruft zunächst den Punkte-Overload mit `unit.ShieldComponent.GetTotalDepletedShieldPoints()` auf. Dessen Ergebnis enthält bereits Markup und gegebenenfalls den Owned-Multiplier. Danach:

```text
cost *= repairingUnit.unitClass.RepairFacilitiesCostMultiplier
if repairerFaction == repairedFaction:
    cost *= OwnedStationShipRepairMultiplier   // zweites Mal
result = RoundToEven(cost)                     // kein zweites ApplyMarkup
```

Im gleichen Fraktionspfad ist der Owned-Multiplier statisch **zweimal** enthalten; der Facilities-Multiplier liegt **nach** dem Markup. Die dynamische Balancing-Absicht bleibt offen.

`GetCostToRepairAllDamage` (`0x1f74ad8`) ist `ShieldCost + AllComponentsCost + HullCost`. `RepairAll` (`0x1f74b48`) berechnet die Kosten, stellt Hull und Components wieder her, ruft virtuelles `RechargeFull` Slot 14 auf und registriert bei `repairedFaction` einen Trade mit `-cost`. Konkrete `RechargeFull`-Overrides bleiben offen.

## 7. Rearm

`RearmHelper.GetCostToRearmUnit` (`0x2080a1c`):

```text
pricePerUnit = currentRearmLocation.components.cargoTrader.GetSellPrice(
    item.CargoClass,
    unit.faction,
    item.RequiredQuantity,
    out pricePerUnit)

cost = pricePerUnit * item.RequiredQuantity
```

Ein fehlender Trader oder ein Preisresultat von false liefert null als `Nullable<int>`; der Fehlerpfad loggt zusätzlich.

`PerformRearmAndApplyTransaction` (`0x2080b24`) ruft `CargoBayComponent.get_IsOverloaded` bei `0x2080b88` auf, wertet dessen Rückgabewert aber nicht für eine Verzweigung aus. Direkt danach folgt:

```text
AddToCargo(item.CargoClass, item.RequiredQuantity, true)
RegisterNormalTradeWithFaction(..., -cost)
```

Das ist ein statischer Befund; daraus folgt ohne Laufzeittests keine Aussage über beabsichtigtes Überladen.

## 8. Passagierpreise

`PassengerFareCalculator.CalculateFare` (`0x1fbafec`), Normalpfad mit vorhandenem Distanzwert:

```text
basis = BaseCredits + distance * CreditsPerDistUnit
fare = basis * RewardPerPersonMultiplier * passengerCount

wenn destination.sector.SecurityLevel < 0.5:
    fare *= 1 + LowSecurityRewardBonusMultiplier
                * (1 - 2 * SecurityLevel)

wenn destination.IsShip:
    fare *= RewardForShipTargetMultiplier

randomFactor = 1 + (MaxRandomMultiplier - 1)
                   * clamp01(pow(Random.value, RandomMultiplierPower))

return Maths.RoundToInt(fare * randomFactor, Rounding)
```

**Korrektur zu früheren Notizen:** Der Low-Security-Term enthält keinen zusätzlichen Faktor `0,5`; die `0,5` im Code ist nur die Vergleichsgrenze für `SecurityLevel`.

Exportierte `PassengerFareSettings`:

| Parameter | Wert |
|---|---:|
| `BaseCredits` | 120 |
| `CreditsPerDistUnit` | 0.03999999910593033 |
| `Rounding` | 10 |
| `MaxRandomMultiplier` | 2.0 |
| `RandomMultiplierPower` | 8.0 |
| `RewardPerPersonMultiplier` | 1.0499999523162842 |
| `LowSecurityRewardBonusMultiplier` | 2.200000047683716 |
| `RewardForShipTargetMultiplier` | 2.0 |

Fehlt der nullable Distanzwert, wird ein Fehler geloggt und der Fallback mit `BaseCredits` ohne Distanzterm fortgesetzt. Das ist ein Fehlerpfad, nicht der normale Fare-Pfad.

## 9. Offene Abhängigkeiten und dynamische Checks

- `RearmHelper.PopulateRearmItems`, `0x2080174`: Herkunft aller `RearmComplement`-Einträge und PriorityQueue-Ordnung nicht final verifiziert.
- `TradeSearchOperation.GetBestSellLocation` und Equipment-Mengenpfade: indirekte `get_SectorPosition`- und `CanUseCargoClass`-Ziele offen.
- `FactionAIBase.GetUnitDefendOrderPriority`, `0x20cec5c`: nicht separat ausgewertet.
- Dynamisch prüfen: doppelte Owned-Shield-Reparatur, ignorierter `priceMultiplier` im Same-Faction-Pfad, degenerierter Low-Stock-Default, ungenutztes `IsOverloaded` und die tatsächliche Passagierpreisrundung.
