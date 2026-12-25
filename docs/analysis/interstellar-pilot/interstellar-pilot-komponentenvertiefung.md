# Interstellar Pilot: Komponenten-, Schadens- und Energievertiefung

## 1. Scope und Parameterquelle

Statische Analyse der ARM64-`libil2cpp.so` aus APK 2.0.61/2061; `Ghidra-Adresse = RVA + 0x100000`. Formeln sind gegen native Befehle geprüft, sofern nicht ausdrücklich als offen markiert. Instanzwerte stehen in [`asset-instances.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/assets/asset-instances.json) und flach in [`asset-parameters.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/assets/asset-parameters.tsv).

Der Export umfasst 36 Klassen, 738 Instanzen und 19.447 flache Parameterzeilen mit 0 Errors. Nichtfinite Floats werden in strict JSON als Strings `"NaN"`, `"Infinity"` oder `"-Infinity"` abgebildet; dadurch bleibt beispielsweise `TractorTurretClass.duration = Infinity` erhalten, ohne ungültiges JSON zu erzeugen.

## 2. ComponentBase

`get_IsPoweredAndEnergySupplied` (`0x21223b0`):

```text
userPowered
&& unitComponents != null
&& !unitComponents.IsUnderConstructionOrDismantling
&& energySupply > 0
```

`get_NormalizedDamage` (`0x21222b0`) ist `1 - healthPoints / ComponentClass.MaxHealthPoints` ohne Clamp. Reparatur- und Geldwerte sind in der [Wirtschaftvertiefung](interstellar-pilot-wirtschaftvertiefung.md) dokumentiert.

`ComponentBase.ApplyDamage` (`0x2122808`):

```text
applied = min(healthPoints, hullDamage)
set_HealthPoints(healthPoints - applied)
virtuelles processDamage(applied), Slot 17 / Offset 0x248
```

Es gibt keinen allgemeinen Clamp für negatives `hullDamage`; konkrete `processDamage`-Overrides bleiben offen.

Die Basis-Wrapper `RechargeFull` (`0x2115ac8`, Slot 14), `RemoveCharge` (`0x2122560`, Slot 15) und `RechargeTick` (`0x2122570`, Slot 16) sind ebenfalls von den Empfängeroverrides abhängig.

## 3. Turrets

### 3.1 Ammo und Feuerbereitschaft

Basiswerte:

- `get_UsesAmmo`, `0x21283f4`: `false`
- `get_GetAvailableAmmoCount`, `0x21283fc`: `0`
- `get_HasRequiredAmmo`, `0x2128404`: `false`

`ProjectileTurretComponent.get_UsesAmmo` (`0x2124aa8`) prüft eine vorhandene Ammo-Class. `get_HasRequiredAmmo` (`0x2124c14`):

```text
!UsesAmmo -> true
fehlende Ammo-Class -> false
sonst GetAvailableAmmoCount() >= ammoClass+0x40
```

`TurretComponent.CanChargeTurret` (`0x2128470`):

```text
(!get_UsesAmmo() || get_HasRequiredAmmo()) && !get_IsFiring()
```

Die früher notierte invertierte Ammo-Bedingung war falsch.

`TurretComponent.rechargeTick` (`0x2124164`) kehrt bei gesetztem `isCharged+0x71` sofort zurück; andernfalls verlangt es virtuelles `CanChargeTurret` Slot 25 und ruft `chargeTurret` auf.

`IsReadyToFire` (`0x2120ae8`) verlangt der Reihe nach:

1. `IsPoweredAndEnergySupplied`,
2. `Behaviour.enabled`,
3. `hasMinimumEnergyCharge+0x70`,
4. `IsUnitReadyToFire`,
5. bei vorhandenem `ActiveTurret` dessen `IsReadyToFire(target, ignoreFiringArc)`,
6. `!UsesAmmo || HasRequiredAmmo`,
7. bei `RequiresTarget+0xF0`: vorhandenes, gültiges Ziel und `IsTargetInFiringRange`.

`IsUnitReadyToFire` (`0x21285c4`) verlangt nicht angedockt, `IsFullyDecloaked` und `constructionState == Constructed (0)`. Konkrete Overrides von `IsReadyToFire`, `ActiveTurret.IsReadyToFire` und Ammo-Properties sind nicht alle ausgewertet.

### 3.2 Charge und Schaden

`GetChargeMultiplierFromDamage` (`0x2128cd4`):

```text
health / MaxHealth >= 1 -> 1
sonst 1 - NormalizedDamage * DamagedTurretChargeRateEffect
```

Default Effect `0.75`.

`chargeTurret` (`0x2128b5c`):

```text
requested = min(
    EnergyCost - chargedEnergy,
    EnergyChargeRate * EnergySupply * elapsedTime,
    CapacitorCharge)

requested <= 0 -> Return

added = requested
if NormalizedDamage > 0:
    added *= GetChargeMultiplierFromDamage()

added = max(added, 0.00009999999747378752)
chargedEnergy += added
CapacitorCharge -= requested
```

Der Capacitor-Abzug verwendet also weiterhin `requested`, nicht das schadensmodifizierte `added`. Das ist ein dynamischer Prüfpunkt.

Schadensformeln:

```text
TurretClass.GetRandomDamageFromEnergy, 0x21244d0:
    chargedEnergy * EnergyToDamageConversion
    * Random.Range(MinAppliedDamage, 1.0)

GetRandomDamageFromEnergyAtFullCharge, 0x2126148:
    EnergyCost * EnergyToDamageConversion
    * Random.Range(MinAppliedDamage, 1.0)

GetMaxDamageFromEnergyCost, 0x21282e8:
    EnergyCost * EnergyToDamageConversion

get_FireInterval, 0x21282d8:
    EnergyCost / EnergyChargeRate

LaserTurretClass.GetMinFireRequiredEnergy, 0x2124248:
    EnergyCost * 0.32499998807907104
```

Basis-`TurretClass.GetMinFireRequiredEnergy` (`0x2128300`) und die Tractor-Überschreibung (`0x2127b24`) liefern `EnergyCost`. Basis-`CanFireAt` (`0x21282f8`) liefert true; `get_IsWeapon` (`0x212839c`) ebenfalls. `get_IsMiningLaser` (`0x2128378`) prüft `ComponentBayType.BayType == Mining (11)`.

### 3.3 Reichweite und Firing Arc

`IsTargetInFiringRange(Unit, out distance)` (`0x212861c`) berechnet die 2D-Distanz und ruft die Float-Overload mit `ignoreMinFiringRange = false` auf.

`IsTargetInFiringRange(float, bool)` (`0x2128730`):

- Min Range nur wenn nicht ignoriert, `MinFiringRange > 0` und Unit aktiv: `distance > MinFiringRange`.
- Max Range immer: `distance < MaxFiringRange`.
- Beide Vergleiche sind strikt.

`GetDistance2D` (`0x21286b4`) verwendet X/Z und ignoriert Y. `IsLocalDirectionInFiringArcInternal` (`0x2128f08`) wrappt den Bearing und verlangt:

```text
abs(wrappedBearing) <= 0.5 * ComponentBay.WeaponArc.y
```

## 4. Engine

### 4.1 Energie und Kraft

`UnitEngineComponent.CalculateEnergy` (`0x21296c4`):

```text
wenn EnergySupply <= 0:
    actualEnergyApplied = 0
    actualEnergyUsed = 0
sonst:
    rate = EnginePower * GameSettings.EnginePowerToEnergyUsage
    requested = EnergySupply * rate * deltaTime

    actualEnergyUsed = requested
    wenn !ignoreAvailableCapacitorCharge:
        actualEnergyUsed = min(requested, CapacitorCharge)

    effectivePower = EnginePower
    wenn NormalizedDamage > 0:
        effectivePower *= 1 - NormalizedDamage
                              * DamagedEngineMaxPowerDrawEffect

    actualEnergyApplied = effectivePower * (actualEnergyUsed / rate)

    wenn NormalizedDamage > 0:
        actualEnergyApplied *= 1 - NormalizedDamage
                                  * DamagedEngineWastedEnergyEffect
```

Defaults:

- `EnginePowerToEnergyUsage = 0.6800000071525574`
- `DamagedEngineWastedEnergyEffect = 0.15000000596046448`
- `DamagedEngineMaxPowerDrawEffect = 0.5`

Es gibt keinen zusätzlichen Guard für `rate == 0` bei positiver EnergySupply; dieser numerische Grenzfall bleibt zu prüfen.

`CalculateRelativeForceAndReduceCapacitor` (`0x21298c0`) subtrahiert optional `actualEnergyUsed` vom Capacitor und liefert `actualEnergyApplied`. `ApplyForce` (`0x2129b68`) nutzt `Time.deltaTime`, `reduceChargeEnergy = true`, `ignoreAvailableCapacitorCharge = false` und ruft bei Ergebnis ungleich 0 `Rigidbody.AddRelativeForce(Vector3.forward * actualEnergyApplied, 1)` auf.

### 4.2 Geschwindigkeit

```text
UnitEngineClass.CalculateMaxSpeed(enginePower, drag, mass), 0x2129354:
    enginePower / drag / mass

CalculateMaxSpeed(Rigidbody), 0x212949c:
    null -> 0
    sonst EnginePower / r.drag / r.mass

CalculateMaxSpeed(drag, mass), 0x2129548:
    EnginePower / drag / mass

GetMaxEnergyUsage, 0x212941c:
    EnginePower * GameSettings.EnginePowerToEnergyUsage

UnitEngineComponent.GetCurrentMaxSpeedConsideringDamage, 0x2129828:
    effectivePower = EnginePower
    wenn NormalizedDamage > 0:
        effectivePower *= 1 - NormalizedDamage
                              * DamagedEngineMaxPowerDrawEffect
    speed = effectivePower / UnitClass.Drag / Unit.Mass
```

`GetCurrentMaxSpeed` (`0x212943c`) verwendet die Drag der `unit.unitClass` und `unit.Mass`; `GetDefaultMaxSpeed` (`0x212946c`) verwendet `unitClass.UnitPrefab.Mass`.

## 5. Generator und Capacitor

`PwrGeneratorComponent.rechargeTick` (`0x212690c`):

```text
rate = PowerGenRate
       * GameplaySettings.PowerGeneratorRateMultiplier
       * elapsedTime

wenn Generator.healthPoints < GeneratorClass.MaxHealthPoints:
    rate -= rate * NormalizedDamage * DamagedPowerGeneratorMaxAffect

wenn Capacitor vorhanden
     und Capacitor.healthPoints < CapacitorClass.MaxHealthPoints:
    rate -= rate * Capacitor.NormalizedDamage
            * DamagedCapacitorChargeMaxAffect

Capacitor.Charge += rate
```

Die zweite Reduktion arbeitet auf der bereits um die Generatorreduktion verringerten Rate. Defaults: Rate-Multiplier `1.25`, beide Damage Effects `0.6000000238418579`.

`CapacitorComponent.set_Charge` (`0x211e728`) clampt auf `0..Capacity`. Liegt das Ergebnis unter Capacity, setzt es `unitComponents.anyComponentRequiresRecharge+0x1B0` auf true; beim Erreichen der Capacity wird dieses Flag hier nicht zurückgesetzt.

## 6. Shield

### 6.1 Kapazitäten und Setzen

`ShieldClass.CalculateTotalCapacity` (`0x2126bc0`) und `CalculateCurrentTotalShieldPoints` (`0x21277ec`) summieren genau sechs Arrayeinträge. Kürzere Arrays laufen in einen IL2CPP-Rangefehler; längere werden nach sechs Einträgen abgeschnitten. `GetTotalCapacity` (`0x2127834`) liest dagegen das Feld `ShieldClass.TotalCapacity`.

`IsShieldDepleted` (`0x2126ec0`) ist `currentShieldPoints[index] <= 0`.

`SetShieldsPoints` (`0x2126dec`):

```text
wenn shieldPoints <= 0: neu = 0
sonst: neu = min(shieldPoints, Capacities[index])
currentShieldPoints[index] = neu
```

Beim Übergang in den depletierten Zustand wird `shieldPointRestoreTimes[index] = CalculateShieldRestoreTime(index)` gesetzt; anschließend wird die Gesamtsumme aktualisiert. `ChangeShieldPoints` (`0x2127344`) addiert auf den alten Wert und delegiert an `SetShieldsPoints`.

### 6.2 Restore-Zeit und Restore

`CalculateShieldRestoreTime` (`0x2126ef8`):

```text
capacity <= 0 -> 0
sonst:
    t = clamp01(capacity / MaxShieldRestoreDelayValue)
    delay = MinShieldRestoreDelay
            + t * (MaxShieldRestoreDelay - MinShieldRestoreDelay)
    return Time.time + delay
```

Defaults: Min `30.0`, Max `300.0`, MaxValue `2000.0`.

`RestoreShield` (`0x21271fc`) arbeitet nur bei `capacity > 0` und depletiertem Segment:

```text
SetShieldsPoints(
    index,
    GameSettings.ShieldRestoreNormalizedValue
    * Capacities[index]
    * ShieldClass.ShieldRestoreMultiplier)
```

Es wird gesetzt, nicht addiert. Default Normalized Value `0.019999999552965164`. Bei aktiver Unit folgt `PlayShieldsUpAudio`.

`RestoreDepletedShields` (`0x2127680`) prüft sechs Segmente und restauriert nur wenn `Time.time > restoreTime[index]`.

### 6.3 Regeneration und Tick

`RegenerateShields` (`0x21274f4`) überspringt Segmente mit Capacity `<= 0`, depletierten Segmenten und bereits vollen Segmenten:

```text
wanted = min(
    capacity - current,
    capacity * ShieldRelativeRegenRate
             * ShieldClass.RegenRateMultiplier
             * EnergySupply
             * elapsedTime)

energyLimited = min(wanted, CapacitorCharge / ShieldClass.RegenEnergyCost)

actual = energyLimited
         * (1 - NormalizedDamage * DamagedShieldRechargeAffect)

ChangeShieldPoints(index, actual)
CapacitorCharge -= actual * ShieldClass.RegenEnergyCost
```

Defaults: `ShieldRelativeRegenRate = 0.0017999999690800905`, `DamagedShieldRechargeAffect = 0.75`.

`rechargeTick` (`0x2127430`) verlangt eine Faction. Ist `lastShieldUpdateTime == 0`, wird sie auf `Time.time` gesetzt. Nur bei `Time.time - lastShieldUpdateTime > 3.0` folgen Regenerate und Restore; das an Regenerate übergebene elapsed ist diese Zeitdifferenz. Danach wird der Zeitstempel aktualisiert.

## 7. Cloak

States: `Decloaked = 0`, `Cloaking = 1`, `Cloaked = 2`, `Decloaking = 3`.

`set_CloakProgress` (`0x21209b0`):

```text
wenn value == aktueller Progress: return
wenn (state | 2) == 2: throw ArgumentException

Progress = value                 // kein Clamp
value <= 0 -> State Decloaked
value >= 1 -> State Cloaked
Unit.UpdateDetectionRadius
```

Der Guard betrifft die stabilen States 0 und 2; nur die transienten States 1 und 3 passieren ihn. Zwischen 0 und 1 bleibt der bisherige State bestehen.

`UpdateCloak` (`0x2121128`):

```text
Cloaking:   progress += elapsedTime / CloakTime
Decloaking: progress -= elapsedTime / DecloakTime
andere States: keine Änderung
```

`GetDetectionRangeMultiplier` (`0x212118c`):

```text
Cloaking/Decloaking: 1 - progress * (1 - DetectionMultiplier)
Cloaked:             DetectionMultiplier
sonst:               1
```

`StartCloak` (`0x2120c68`) ist ein Tail Call auf `TurretComponent.Fire(null)`; der vollständige Fire-Pfad ist nicht Teil der 155 Formelmethoden. `StartDecloak` (`0x2120dc4`) ruft bei `get_IsFiring()` virtuelles `OnFiringCancelled` Slot 33 auf; der Override ist offen. `CloakComponent.CanChargeTurret` (`0x21217f4`) liefert true.

## 8. Hyperdrive

`HyperdriveComponent.rechargeTick` (`0x2124090`) führt zuerst die Basis-`TurretComponent.rechargeTick` aus und verzweigt dann nach `state`:

```text
Charging = 1:
    chargeProgress += elapsedTime / HyperdriveClass.ChargeTime
    wenn chargeProgress >= 1:
        state = Activated = 2
        chargeProgress = 1

Activated = 2:
    wenn Unit und Transform vorhanden:
        transform.position += velocity * elapsedTime

Deactivated = 0 und andere Werte:
    kein zusätzlicher Hyperdrive-Zweig
```

Der Progress wird vor dem Vergleich gespeichert und erst beim Erreichen von 1 auf exakt 1 gesetzt.

## 9. Projectile, Tractor, Mining und Point Defence

### 9.1 Projectile

```text
ProjectileClass.GetFuzzyDamage, 0x1f23ad4:
    low  = Damage * (1 - DamageFuzziness)
    high = Damage * (1 + DamageFuzziness)
    return low + (high - low) * clamp01(Random.value)

ProjectileClass.GetDamage, 0x1f23bb4:
    SetDamageUsingEnergyCost:
        projectileTurretClass.EnergyCost
        * projectileTurretClass.EnergyToDamageConversion
    sonst:
        Damage

ProjectileClass.GetMissileMaxSpd, 0x1f23b24:
    Rigidbody aus ProjectilePrefab erforderlich
    ThrustPower / rigidbody.drag / rigidbody.mass
```

`NpcPilot.CalculateMineTurretDamage` (`0x1fb5d10`) multipliziert `TurretClass.GetRandomDamageFromEnergy(chargedEnergy)` mit `LaserTurretClass.MiningDamageMultiplier+0x140`.

### 9.2 Tractor

`TractorTurretClass.IsUnitTractorableType` (`0x21279bc`):

```text
(target.UnitType & GameSettings.TractorBeamSettings.TractorableUnitTypes) != 0
&& (target.components == null || UnitExtensions.GetPilot(target) == null)
```

`CanFireAt` (`0x21279b4`) delegiert genau an diese Funktion. Die fünf Zahlen in `TractorBeamSettings` sind wegen des ungelösten Asset-Decoders nicht zuzuweisen; siehe [Reproduzierbarkeitsdoku](interstellar-pilot-daten-reproduzierbarkeit.md#72-tractorbeamsettings).

### 9.3 Point Defence

`UnitComponentHolder.CalculateEstimatedPointDefenceEffectiveness` (`0x1f5a0f8`):

```text
alt = 0
für jeden Point-Defence-Turret mit Wirksamkeit e:
    alt = alt + e - alt * e
    = 1 - (1 - alt) * (1 - e)
```

Kein zusätzlicher Clamp. `UpdateEstimatedPointDefenceEffectiveness` (`0x1f5a0e0`) speichert das Ergebnis; der Getter (`0x1f5a0d8`) liest es aus `+0x40`.

`ProjectileTurretComponent.TargetPilotShootsDownMissileWithPointDefence` (`0x2125f04`):

```text
effectiveness = target.components.estimatedPointDefenceEffectiveness
return Random.value < effectiveness
```

Mit implizitem `this` ist `target` der native Parameter `x1` und wird verwendet; `targetPilot` (`x2`) wird nicht gelesen. Statistikzähler bei Engine-Daten: Erfolg Offset 296 (`0x128`), Misserfolg 300 (`0x12C`).

## 10. Explosion

`ExplosionClass.ApplyConventionalDamage` (`0x1f15974`), Kernpfad:

```text
distance = |explosionPosition - target.transform.position|
effectiveDistance = distance - UnitClass.ShieldRingRadius

DamageCollider.Raycast kann effectiveDistance durch RaycastHit.distance
ersetzen und die Position auf RaycastHit.point setzen.

nur wenn effectiveDistance < MaxDistance (+0x44):

    damageFalloff = pow(
        1 - effectiveDistance / MaxDistance,
        GameSettings.ExplosionDamageFalloutPower (+0x59C))

    damage = MaxDamage (+0x40) * damageFalloff
```

Default `ExplosionDamageFalloutPower = 30.0`.

Der Force-Zweig verlangt tatsächlich:

```text
unit.activeUnit != null                         Unit+0x70
activeUnit.lastDistanceFromCamera < 800.0       ActiveUnit+0x64
unit.rBody != null                              Unit+0xC0
```

Nicht `mass < 800`. Die Force-Formel lautet:

```text
forceFalloff = pow(
    1 - effectiveDistance / MaxDistance,
    ForceFalloutPower (+0x3C))

AddForce(
    normalizedDirection
    * damage
    * GameSettings.ExplosionDamageToForceRatio (+0x418)
    * ExplosiveForceMultiplier (+0x38)
    * forceFalloff,
    1)
```

Default `ExplosionDamageToForceRatio = 0.019999999552965164`. Die frühen Varianten mit `mass < 800` oder einem zusätzlichen `effectiveDistance`-Faktor waren Fehllesarten durch ARM64-Vektorregister-Aliase. Die nachgelagerten `DamageType`-/`ApplyDamage`-Konfigurationszweige sind nicht vollständig als eigene Formeln formalisiert; `applyToUnit` (`0x1f15624`) und `ApplyToUnit` (`0x1f15840`) bleiben teilweise offen.

## 11. Asset-Abdeckung und offene Overrides

Private-Feld-Entscheidungen des exakten Exports:

| Klasse | `include_private` | Exakt |
|---|---:|---:|
| `LaserTurretClass` | true | 7/7 |
| `TractorTurretClass` | true | 1/1 |
| `CargoFactoryProfile` | true | 20/20 |
| `ExplosionClass` | false | 22/22 |
| `FactionAISettings` | false | 57/57 |

Alle 26 `CompatibleProjectiles`-Referenzen sind aufgelöst. Alle 54 `ActiveUnitClass`-Instanzen besitzen `DrawDistNear` und `DrawDistFar`; alle 57 `FactionAISettings`-Instanzen haben `PreferenceToHaveAmmo = 0.5`.

Die 17 Methoden mit weiterhin offenen indirekten Pfaden und ihre RVAs sind in [`formula-coverage-summary.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/formula/formula-coverage-summary.json) aufgeführt; die [KI-Vertiefung](interstellar-pilot-ki-vertiefung.md) erläutert die KI-bezogenen Fälle. „Verified“ bedeutet nur, dass der eigene statische Formel-/Branchpfad ausgewertet wurde; abhängige Overrides können separat offen sein.

Dynamisch besonders zu prüfen: `chargeTurret` mit `requested` statt `added` am Capacitor, Explosion-Force-Grenze und Falloff, Shield-Restore-/Regenerationsreihenfolge sowie die konkreten Turret-, Cloak- und Component-Overrides.
