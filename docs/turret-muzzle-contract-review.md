# Unabhängige Review des MUZZLE-Vertrags V1

Stand: 01.01.2027. Reviewer: read-only Subagent `turret-muzzle-spec-review`. Geprüfter Entwurf: [turret-muzzle-contract-spec.md](turret-muzzle-contract-spec.md), Repo-Kopie **zum Reviewzeitpunkt** SHA-256 `8e1b7d77aa2061f1d9c5764ce7f9f3f682fa3111840c16adb965aa06e297752a`; Original SHA-256 `407e8bae1c2d1f9d5a0380d47465fa20e5e248ebda23dbb86c424d5b87340cda`. Die Integrationsnotiz der Repo-Kopie wurde erst nach der Review auf dieses Ergebnis aktualisiert.

## Urteil

**NO-GO für den vorliegenden Entwurf als vollständige V1-Spezifikationsgrundlage.** **GO nur für eine überarbeitete, deutlich reduzierte V0-Spezifikation** auf Basis der tragfähigen Geometrie- und Binding-Ideen. Ein späterer synthetischer Headless-Pilot soll zunächst auf **`N=P=1`** beschränkt bleiben.

**Produktiver Rollout bleibt NO-GO. Galeone bleibt vollständig ausgeschlossen.** Diese Review ist die eine vom Nutzer ausdrücklich zu Ende geführte Spezifikationsreview; es folgt keine weitere Review vor der dokumentierten Delivery.

Die Transformgrundlagen sind weitgehend tragfähig. Blockiert werden der Entwurf durch falsche beziehungsweise unbelegte Delivery-Regeln, einen nachweisbaren Balance-Eingriff durch atomare Parallelvolleys, unklare Strahl-/Treffer-Semantik sowie überdimensionierte Runtime- und Persistenzannahmen.

## 1. Blocker und erforderliche Korrekturen

### 1. Critical – `P=max(1, weapon.projectiles)` und die Instant-Regel bilden das Bestandsverhalten nicht ab

- `projectiles.rs:257-284` bestimmt die Projektilanzahl nur für `WeaponFamily::SwarmMissile`. Andere Projectile-/Homing-Waffen erzeugen derzeit ein Projektil mit vollem Schaden.
- Bei Legacy-Pulse-Waffen steht zwar `projectiles: 3` in `definitions.rs:958-1010`; die Simulation besitzt dafür derzeit keinen entsprechenden Puls-/Projektilverbrauch. Drei V1-Strokes wären neue Mechanik, keine Bestandsschonung.
- `turrets.rs:1381-1409` dispatcht zunächst nach Family: PD über `projectiles::intercept` einschließlich Flak-Blast, Mining über `beams::mine`, Sustained über Beamstart und periodischen Schaden über `BEAM_PULSE_TICKS`.
- Die pauschale Regel „genau eine sofortige Schadensanwendung“ widerspricht insbesondere `weapon_behaviour.rs:643-669`: Der Cutter wirkt über 1,5 Sekunden und bricht bei Reichweitenverlust ab.

**Korrektur:** explizite Delivery-Matrix statt generischer `P`-Regel:

| Waffenart | Zu erhaltende Semantik |
|---|---|
| PD | Ein `intercept` je logischem Mount-Volley, bestehender Blast; kein generischer Hull-`apply_volley` |
| Mining | Ein Erz-Puls je logischem Volley |
| Sustained | Ein Start-/Accuracy-Vorgang und ein Beam; Schaden über bestehende Pulse |
| Andere Instant-Waffen | Ein Luck-/Schadensansatz nach bestehender Accuracy-Regel je logischem Mount-Volley; stabile Aggregation über Mounts |
| Nicht-Swarm Projectile/Homing | Derzeit ein Projektil mit vollem Schaden |
| Swarm | `P` Projektile, `damage/P`, gemeinsamer Luck |
| Minen | Gesonderter Vertrag, zunächst ausgeschlossen |

### 2. Critical – Der atomare Parallel-Volley ist ein nachgewiesener Balance-Eingriff

Reproduktion mit dem realen Swarm-Asset:

```bash
python3 /tmp/navpoint-review-swarm-counterexample.py
# blocked=10/12; atomic_volley_fires=False
```

Eingaben: reales `weapon.swarm.dense.m.lod0.glb`, `p=(0,0,0)`, gemeinsame Richtung `-Z`, Ziel `(0,0,-50)`, Aim-Toleranz `0.035`, leere Own-Boxes, Range/Arc ansonsten gültig. Bereits Node 0 hat einen Aim-Fehler von `0.040036115`; nur Nodes 4/5 bestehen. Nach dem heutigen Solver wären dieselben Grundbedingungen schussfähig; `projectiles::launch` erzeugt anschließend zwölf Swarm-Projektile.

Das ist eine statische GLB-/Code-Gegenrechnung, **kein ausgeführter Rust-Test**, aber ein konkreter Beleg gegen „konservativ und bestandsschonend“. Die Inventarwerte sind dagegen plausibel:

```text
turret_pulse_m:     N=1,  P=3
turret_pulse_l:     N=2,  P=3
weapon.missile.base.m: N=4, P=1
weapon.swarm.dense.m:  N=12, P=12
Fixed Mining L:     N=3,  P=1
```

**Korrektur:** Multi-Stroke-Volleys nicht als reine Geometriekorrektur behandeln. Vor `N/P>1` sind eine ausdrückliche Volley-/Balance-Entscheidung und eine Katalogmatrix nötig. Für den ersten Piloten nur synthetisches `N=P=1`.

Bestandstests können unverändert ausschließlich als **Legacy-Nachweis** bleiben. Sie können nicht gleichzeitig unverändert bleiben und das Verhalten real umgeschalteter V1-Mounts beweisen. Neue V1-Tests müssen zusätzlich entstehen; keine stille Bestands-Testmigration.

### 3. High – Frames, `target_point`, `ray_end` und Treffer-Semantik sind nicht ausreichend getrennt

`HardpointInstance::aim_direction` ist laut `hardpoints.rs:14-17` normalisiert **schiffslokal**. Bei entsprechend benanntem Input ist `a_mount = R_m^T * a_ship` korrekt; ein zusätzliches `R_h^T` wäre hier falsch. Die Arc-Formel erwartet richtigerweise eine mount-lokale Richtung.

Problematisch ist die Entwurfsformel `ray_end_i = m_i^world + a_world * d_i`: Im Allgemeinen gilt `ray_end_i != target_point_i`. Gegenbeispiel:

```text
m=(0,0,0), a=-Z, q=(1,0,-50)
Winkel etwa 0,019997 < 0,035
target_point=(1,0,-50)
ray_end≈(0,0,-50.009999)
```

Der parallele Strahl trifft den Zielpunkt nicht. Trotzdem soll zielbasierter Instant-Schaden angewendet und Okklusion nur bis `ray_end` geprüft werden.

**Korrektur:** verbindlich festlegen:

```text
a_ship   = persistierter Aim
a_world  = R_h * a_ship
a_mount  = R_m^T * a_ship
u_ship   = R_h^T * u_world
u_mount  = R_m^T * u_ship
```

Arc auf `u_mount`, Rig-`φ/θ` aus `a_mount`. Zusätzlich explizit entscheiden: abstrakter zielbasierter Treffer innerhalb der Aim-Toleranz versus echter Strahltreffer; welche Größe Damage, Projektilkollision, Viewer und externe Okklusion jeweils steuert. `SELF_OCCLUSION_MIN_T=0.35`, `SELF_OCCLUSION_INFLATION=0.25` und Parallel-Epsilon `1e-8` bleiben unverändert.

### 4. High – Ein gemeinsames `eval_volley` für Selection, Energy und Solve ist nicht minimal mit dem bestehenden Step vereinbar

- `turrets.rs:445-450` trennt Basic-Charge-Gates bewusst von Range/Arc/Aim/Hull/Cooldown-Fire-Gates.
- PD lädt mit `TargetKind::Ahead` bereits ohne Ziel (`turrets.rs:728-733`).
- `fire_control.rs:224-299` hält auch außer Reichweite liegende Ziele zum Vorhalten der Aim.
- Energy Allocation erfolgt in Phase 3, Player Flight in Phase 4, Solve/Resolve erst in Phase 5 (`simulation/src/lib.rs:859-893`).

Ein volles Current-Aim-Gate bereits bei Selection/Energy kann ein anfänglich falsch ausgerichtetes automatisches Ziel verwerfen, bevor die erste Drehung erfolgt. Geometrieergebnisse dürfen nicht über Owner-Flight hinweg wiederverwendet werden.

**Korrektur:** Selection-/Tracking-Geometrie und Current-Aim-Fire-Gate trennen. Energy Requests bei den bestehenden Basic Gates belassen. Reine Geometriehelper dürfen geteilt werden; Ergebnisse nur mit expliziter Pose-Epoche verwenden und nach Flight neu berechnen. `StationDefense` und `step_station_turrets` für einen ship-only-Piloten ausdrücklich Legacy lassen; `station_turrets.rs:359-471` besitzt einen eigenen Pfad.

### 5. High – Resolve-Transaktion, RNG und stabile Schadensaggregation sind nicht ausreichend spezifiziert

- `scatters_past` liest post-shot `inventory.ammo % 2` (`turrets.rs:1360-1374`). Verzögertes Ammo-Commit ändert sonst die Scatter-Folge.
- Der RNG-Verbrauch bei einem erst nach Accuracy final blockierten Strahl ist nicht definiert; ein Rollback ist nicht trivial.
- `m2_turrets.rs:789-827` erwartet zwei `WeaponFired`, aber genau ein aggregiertes `HullDamaged`. Sequenzielles `apply_volley` je `PendingVolley` würde diese Stable-Volley-Semantik brechen.

**Korrektur:** Post-shot-Ammo-Parität beziehungsweise Scatter-Entscheidung explizit in den Volley-Snapshot aufnehmen, RNG-No-Fire-Regel festlegen und alle akzeptierten Instant-Treffer weiterhin in stabiler Reihenfolge gemeinsam aggregieren.

Für einen Headless-Piloten ist `MuzzleVolleyEvent` nicht nötig. Für einen rückwärtskompatiblen Multi-Stroke-Viewer wäre ein geordneter, versionierter Event-Envelope samt Legacy-Adapter erforderlich, einschließlich repräsentativem `PendingShot` für `WeaponFired`/`ShotMissed` und Drain-Reihenfolge in `game/src/logging.rs:856-893` und `screens.rs:695`.

### 6. High – Legacy/V1-Dispatch und Asset-Bindings sind unvollständig

- `WeaponContext` (`turrets.rs:222-236`) enthält weder `class_id` noch Contract-Version. Das öffentliche `solve_weapon` kann das vorgeschlagene `MountContractBinding{class_id,hardpoint_id}` daher nicht auflösen.
- Ein neues Pflichtfeld in `WeaponContext` würde zahlreiche Fixtures brechen.
- Ein globaler Schlüssel `weapon_id → asset_id` bildet Stationskontexte nicht ab: `game/src/station_turrets.rs:42-50` wählt Modelle nach Size/Family und beispielsweise HeavyLaser/Railgun gesondert.
- Das Inventar enthält 158 Manifeste, während `persistence/tests/schema.rs:111-116` 156 `weapon_definitions` erwartet; die Differenz sind zwei station-only Modelle.

**Korrektur:** Dispatch im world-aware `solve_ship_weapons` oder über einen separaten `solve_weapon_v1`-Einstieg. Öffentliche Legacy-Solver und Stationspfade ausdrücklich Legacy lassen. Station-only-Modelle zunächst aus V1 ausschließen. Mindestens diese Aliase ausdrücklich binden:

```text
fixed_pulse    → weapon.pulse_laser.base.s
turret_pulse   → weapon.pulse_turret.base.s
turret_pulse_m → weapon.pulse_turret.base.m
turret_pulse_l → weapon.pulse_turret.base.l
```

### 7. High – Die pauschale Aussage über zentrale `MUZZLE_`-Knoten ist durch den Builder widerlegt

`scripts/blender/v3/weapons/muzzles.py:185-209` erzeugt bei PD Base drei sichtbare Rohre über `_round(3,r*1.15)` und danach nur einen zentralen `s.muzzle(x,y,tip)`. `rotating.py:145-161` verwendet das für PD M mit `r=0.14`. Der Restknoten `(0,1.2,-2.25)` ist damit der Mittelpunkt dreier sichtbarer Endpunkte auf Radius `0.161`, nicht das Ende eines dieser Rohre.

**Korrektur:** logische Emitter-Knoten und sichtbare Barrel-Endpunkte getrennt klassifizieren und vermessen. Für den realen Polier-Piloten ist ein Node-to-visible-barrel-/Clearance-Nachweis nötig. Keine präventiven Mesh- oder Asset-Änderungen aus dieser Review ableiten.

Für einen synthetischen Exporter reichen statische GLB-TRS plus Output-/Source-Hashes grundsätzlich. Manifeste allein liefern wegen gerundeter kumulierter Restpositionen in `build_weapons.py:262-270` keine exakten `f32`-Bits; eine Manifest-Schemaerweiterung ist daher nicht zwingend. Viewer-`GlobalTransform`-Mittelung und Cuboid-Parität sind separate Produktivrollout-Themen.

### 8. High – Der reale Polier-Pilot scheitert bereits an der eigenen Pitch-Regel

- Alle 98 artikulierten Manifeste deklarieren Pitch `[0,1]`.
- Generierte rotierende Simulationsmounts verwenden `-π/18 .. 1.1` und `aim_tolerance=0.035` (`fleet.rs:308-326`).
- Der Builder deklariert `PITCH_LIMITS=(0.0,1.0)` und prüft nur die Posen `0.5` und `1.0` (`build_weapons.py:38-40,147-159`).
- Der Viewer verwendet `MAX_TURRET_PITCH=1.0` und eine eigene Untergrenze (`weapon_assets.rs:89-110`).

Nach der Entwurfsregel, dass deklarierte und vermessene Limits den gesamten Mount-Arc abdecken müssen, ist Polier somit **vor jedem Mesh-GO nicht V1-fähig**.

**Korrektur:** kein Intersection-Clamp `[0,1]` und keine Arc-Schwächung. Polier bleibt Legacy/NO-GO bis zur gesonderten Pitch-/Asset-Entscheidung und Inhaltsprüfung. Ein testlokaler Arc `[0,1]` beweist nur eine Teildomäne.

### 9. High – Die vorgeschlagene Content-Hash-Migration kann Bestandscontent ablehnen

Der Öffnungspfad validiert vorhandene Manifeste sofort (`persistence/src/content.rs:229-238`) und vergleicht den aktuellen Hash mit dem alten Manifest-Hash (`content.rs:352-359`). `schema.rs:478-495` hasht auch SQL-Text und Spaltennamen. Eine zusätzliche Tabelle verändert den Hash daher **auch bei null Rows**.

Ohne idempotente Migration von Tabelle, Rows, Content-Manifest und Infrastructure **vor** `validate_manifest` ist alter Content nicht kompatibel: fehlende Tabelle beziehungsweise `ContentHashMismatch`. Das Anhängen an `RELEASED_CONTENT_HASHES` hilft nur der Saved-Content-Prüfung, nicht der Validierung des alten Content-Manifests selbst.

**Korrektur:** für V0/V1 vollständig verschieben. Für Produktion entweder einen separaten `shot_contract_hash` außerhalb des Baseline-`content_checksum` führen oder eine explizit versionierte, crash-sichere Manifestmigration vor der Validierung spezifizieren. Die bestätigten Hash-Lücken (`slots` ohne `local_up`/`min_pitch`, `weapon_definitions` ohne unter anderem `range`/`projectiles`/`delivery`) rechtfertigen einen zukünftigen Shot-Hash, aber keine sofortige Schema-v2- oder Sidecar-Migration für einen Legacy-geschalteten Piloten.

### 10. High – Serial-Identität, Stowed und Sustained-Follow sind widersprüchlich; N=1-Sidecars sind overengineering

- Der Entwurf beschreibt `volley_serials` in aktiver Hardpoint-Reihenfolge, SQL dagegen über `weapon_runtime_id`, zusätzlich „jeder Hardpoint besitzt `s`".
- Aktuelle Snapshot-IDs unterscheiden Current und Stowed (`persistence/src/snapshot.rs:1390-1398`). `StowedModule` bewahrt den vollständigen `HardpointInstance`-Snapshot (`simulation/src/modules.rs:50-60`); ein ECS-Vektor über aktive Hardpoints bildet das nicht ab.
- `beams.rs:85-133` berechnet Sustained-Muzzle und Ziel derzeit jeden Tick neu aus `p`; Eigenschiff-Okklusion, Aim-Toleranz und Turn-Budget werden dort nicht geprüft. „Gleiches Ordinal“ legt nicht fest, ob der Beam trackt, einfriert oder abbricht.

**Korrektur:** vor einer späteren Serial-Migration `s` eindeutig als Mount-/Hardpoint-Zustand oder Waffenzustand festlegen, Waffenwechsel/`muzzle_set_hash` und Active/Inactive/Stowed abbilden. Reset-Regeln explizit testen.

Für den ersten Piloten gilt: Alle zwölf PD-Manifeste haben `N=1`; alle aktuellen Sustained-Cutter haben `N=1`. Dort ist `s mod N` stets 0 und `muzzle_ordinal` stets 0. `weapon_muzzle_runtime` und `sustained_beam_muzzle` tragen für diesen Piloten keine Information.

**Mindestlösung:** fehlender V1-Sidecar bedeutet **Legacy**. Nur eine ausdrücklich gewünschte automatische Alt-Save-V1-Migration benötigt `s=0`, Beam-Abbruch und Aim-/Target-/Trigger-Reset. Falls später Runtime-Sidecars nötig werden, müssen Clear/Read/Write/Restore/Recapture und ein used-only Runtime-Checksum integriert werden; alte Baseline-Save-Hashes dürfen nicht still verändert werden.

## 2. Bestätigt tragfähige Kernideen

- Transformbasis: `R_m=[r|u|-f]` mit `r=f×u`, kanonisches Fixed `R_m=I`, `R_h=Ry*Rx*Rz` und GLB-Yaw `φ=-ψ` passen zu den geprüften Codepfaden.
- Pulse-M-Gegenprobe: node-lokal `y=(0,0.400000006,0)`, `q=(0,1.450000048,0)`, `b=(0,-0.029999971,-3)`, Rest `(0,1.820000082,-3)`. Die 25 Positionsfälle hatten maximalen Fehler `1.90e-15`; 40 Richtungsfälle Fehler `0`.
- Inventar reproduziert: 158 Manifeste, 277 Muzzles, 98 artikulierte Limits; 72 direkte `Mount>MUZZLE`- und 205 Yaw/Pitch-Hierarchien. Alle 277 Skalen sind `[1,1,1]`, die Namen konsekutiv.
- Autoritative statische node-lokale TRS mit explizitem Binding und `Legacy`-Default ist tragfähiger als Viewer-Mittelung oder der universelle Offset `o=p+local_up*1.5`.
- `N` und `P` müssen getrennt bleiben. `(s+j) mod N` und Serialerhöhung erst nach akzeptiertem Volley sind deterministisch sinnvoll – erst nach Klärung von Balance und Serial-Identität.
- Shot, Eigenschiff-Okklusion und Viewer sollten langfristig dieselbe autoritative Strahlquelle verwenden, ohne stillen `p`-/`o`-/Mittelwert-/Cuboid-Fallback.
- Bestehende logische Schadensfakten und Sicherheitskonstanten sind erhaltenswert.
- Galeone bleibt NO-GO. Aus dieser Review folgen keine Mount-Appends, Arc-, Loadout-, Modell- oder Asset-Änderungen.

## 3. Minimale Stufenlösung

| Stufe | Umfang | Ausdrücklich nicht enthalten |
|---|---|---|
| **V0 – korrigierte Spezifikation und reine Geometrie** | Delivery-Matrix, Frame-Definitionen, `ray_end`/Trefferregel, Knoten-Klassifikation; testlokale Fixtures aus statischen GLB-TRS; f64-Orakel für Fixed/YawPitch, Side-Mount, Heading/Roll und Arc-Frames; Swarm-Gegenbeispiel als Negativtest | Keine Step-, Save-, Viewer-, Generator- oder Produktiv-Asset-Änderung |
| **V1 – synthetischer Headless-Pilot** | Nur testseitiges Binding, separater V1-Einstieg, zunächst `N=P=1`; bestehende Phasenfolge und Charge-Ahead-Semantik; ein `PendingShot` je logischem Volley; Tests für Energy/Ammo/Cooldown/RNG genau einmal, Self-/External-Occlusion, No-Fire und Folgeschuss | Keine SQL-Sidecars, Viewer-, Generator- oder produktiven Mount-Bindings; keine Multi-Stroke-Volleys |
| **V1+ – realer Polier-PD-Pilot** | Erst nach gesonderter Umsetzungsfreigabe, Pitch-/Asset-Entscheidung sowie Node-to-visible-barrel- und Mesh-/Clearance-Nachweis; alte Saves ohne Vertragseintrag bleiben Legacy | Keine Serial-/Beam-Sidecars für `N=1`; kein Cuboid- oder Vollrollout-Nachweis |
| **V2 – Produktivrollout** | Erst später Multi-Muzzle-Volley, Minen `+Z`, Mehrknoten-Sustained, Stationen/Legacy-Aliase, volle L/XL/XXL-Matrix sowie erforderliche Viewer-, Content- und PostgreSQL-Arbeit | Keine Ableitung einer Freigabe aus synthetischen oder statischen Einzelnachweisen |

## 4. Welche Nutzerentscheidungen werden jetzt wirklich gebraucht?

**Für das empfohlene reduzierte V0 und den synthetischen `N=P=1`-Piloten blockiert keine der fünf ursprünglichen Entscheidungen jetzt.** Diese Stufe ist nach der Review und der Delivery nicht automatisch beauftragt.

| Thema | Bewertung |
|---|---|
| Volley | Noch nicht für V0/`N=P=1`. Vor Multi-Stroke echte Nutzerentscheidung: atomar versus Teilsalve, Parallelrichtung versus Konvergenz und Nahbereichsbalance. Bestehende Instant-/Swarm-Schadensfakten sind aus dem Code bestätigt. |
| Minen | Jetzt keine Entscheidung. Aus V0/V1 ausschließen; später gesondert über `+Z`-Muzzle, hintere Clearance und Okklusion entscheiden. |
| Pitch/Assets | Für den synthetischen Piloten keine produktive Asset-Entscheidung. Vor realer Polier-Aktivierung: Limits und kontinuierliche Vermessung erweitern oder nicht aktivieren. Kein Clamp. |
| Persistenz | Jetzt keine additive Migration. Projektkonvention: fehlender Sidecar = Legacy. Nur bei gewünschter automatischer Alt-Save-V1-Migration sind `s=0`, Beam-Abbruch versus Legacy-Fortsetzung sowie Aim-/Target-/Trigger-Reset echte Nutzerentscheidungen. |
| Rollout-Gate | Aus Projektkonvention beantwortbar: Legacy-Default, Stationen/Sperber/out-of-scope ausgenommen, zuerst nur testseitiges Binding, kein Produktionsmount umschalten. Reale Polier-Aktivierung braucht gesonderte Produktivfreigabe sowie Pitch-/Mesh-GO. |

## 5. Ausdrücklich ungeprüfte Behauptungen

- Keine erneuten `cargo fmt`-, Build-, Workspace-Test- oder Clippy-Läufe durch den Reviewer; die grüne Baseline wurde aus `status-turret.md` §18 übernommen.
- Das Swarm-Gegenbeispiel ist eine statische Python-/GLB-/Code-Rechnung, kein ausgeführter Rust-Test. Eine vollständige Katalog-Balance-/Coverage-Matrix wurde nicht erstellt.
- Die 40/25-Framechecks wurden mit vorhandenen Stdlib-Skripten reproduziert und waren byte-identisch. Das ist keine vollständige unabhängige Rust-/Bevy-Laufzeitparität. Owner-Heading/Roll und Side-Mounts wurden nur algebraisch reviewed.
- Keine erschöpfende Prüfung aller Legacy-Frames, manuellen `fleet_manifest_data.rs`-Pfade oder sämtlicher Viewer-Aliase.
- Keine gerenderte Bevy-`GlobalTransform`-Parität, Cuboid-Optik-, Showroom-, Android- oder Desktop-Prüfung.
- Keine unabhängigen kontinuierlichen Full-3D-Mesh-Sweeps oder dynamischen Container-/Kapsel-/Drohne-/Docking-/Airlock-/Decoy-Pfade. Galeone-Messungen wurden gelesen, nicht wiederholt; NO-GO bleibt bestehen.
- Kein PostgreSQL-Connect, keine PostgreSQL-Migration/Laufzeit und keine plattformübergreifende Bit-Identität geprüft.
- Kein generierter Rust-Exporter und kein Bevy-Importer-`f32`-Bit-Paritätstest; geprüft wurden statische GLB-JSON/TRS-Daten.
- Kein implementierter Vorschlag und keine neuen Rust-Tests. Aussagen über künftige Testbrüche beruhen auf Code, dem konkreten Gegenbeispiel und dem vorhandenen Origin-Audit.

## 6. Redaktion und Integrität

Relevante redaktionelle Korrekturen am Entwurf: „Autorungsquelle“ → „Autoritative Quelle“ oder „Maßgebliche Quelle“; „der erforderliche Charge-Bedarf“ → „Der erforderliche Ladebedarf“; Anglizismen in deutscher Prosa vereinheitlichen. Englische Codebezeichner dürfen bleiben.

Die Primary-Spec blieb während der Review hash-identisch. `status-turret.md` wurde extern von 556 auf 581 Zeilen erweitert; das nachträglich ergänzte §22 wurde daher nicht als fehlend beanstandet. Der Reviewer hat keine Repo-Edits, Generatoren/Builds, Bestands-Testmigrationen oder produktiven Änderungen durchgeführt. Neue Prüfdateien lagen ausschließlich unter `/tmp`.
