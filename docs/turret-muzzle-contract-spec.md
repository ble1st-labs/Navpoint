# MUZZLE-Vertrag V1 – Spezifikationsentwurf

> **Integrationsvermerk des Hauptagenten, 01.01.2027:** Der folgende Text ist der unveränderte Arbeitsbericht des read-only Subagenten `turret-muzzle-spec`. Original `/tmp/navpoint-muzzle-contract-spec.md`: 282 Zeilen, 34.147 Bytes, SHA-256 `407e8bae1c2d1f9d5a0380d47465fa20e5e248ebda23dbb86c424d5b87340cda`. Die inzwischen abgeschlossene unabhängige Review urteilt **NO-GO für diesen Entwurf als vollständige V1-Spezifikation** und **GO nur für eine überarbeitete, reduzierte V0-Spezifikation sowie später einen synthetischen `N=P=1`-Piloten**. Dieser Text ist daher ein überarbeitungsbedürftiger Entwurf, keine abgenommene Spezifikation und keine Umsetzungs-, Produktiv- oder Asset-Freigabe. Ergebnis und Korrekturen: [turret-muzzle-contract-review.md](turret-muzzle-contract-review.md), aktueller Stand: [status-turret.md](../status-turret.md) §§21–24. Produktive Mount-, Arc-, Modell-, Loadout- und Asset-Änderungen sowie Bestands-Testmigrationen bleiben blockiert und brauchen eine gesonderte Freigabe.

# MUZZLE-Vertrag V1 – read-only Spezifikation und Machbarkeit

## Ergebnis und Beweisstand

**Empfehlung:** Den folgenden V1-Vertrag fachlich reviewen; **noch nicht produktiv aktivieren**. Die Datenextraktion ist mit den vorhandenen zwei Rig-Formen und ohne neue Runtime-Abhängigkeit machbar. Der volle Umbau ist kein Minimal-Patch: Volley-Semantik, finale Strahlprüfung, Content-Hash, Save-Sidecars, Pitch-Assets und Mesh-Nachweise sind vorher zu schließen.

- **Ist-Code:** `hardpoints.rs::muzzle_world_position` sowie Zieloffset/`PendingShot` nutzen `p=local_position`; `weapon_geometry.rs::occlusion_origin_local` nutzt bei rotierenden Mounts weiterhin `o=p+local_up*1.5`. `turrets.rs`, `fire_control.rs`, `beams.rs` und `projectiles.rs` enthalten weitere `p`-Aufrufe. Die aktuellen Hashes entsprechen `status-turret.md` §16 (`weapon_geometry.rs dde55a6b…`, `turret_coverage.rs 758c69f4…`).
- **Ist-Viewer:** `game/src/ordnance.rs::muzzle_position` und `combat_beams.rs::muzzle_tip` mitteln GLB-`GlobalTransform`-Positionen; das ist weder Simulationswahrheit noch ein realer Knoten. `weapon_assets.rs` clamped Pitch unabhängig auf `[-π/18,1.0]`; `fleet.rs` simuliert bei generierten Mounts `[-π/18,1.1]`; alle 98 artikulierten Manifeste deklarieren `[0,1]`.
- **Vorhandene Evidence:** Der Audit in `docs/turret-origin-review.md` isoliert mit sechs Kontrollläufen die sieben Bestands-Failures und findet auch unter `o` einen eigenen AABB-Treffer. `docs/turret-galeone-measurement.md` bleibt für alle Kandidaten NO-GO. Die dortigen `p`-/`o`-A/B-Werte sind geometrische Evidence, keine V1-Messung.
- **Neue read-only Evidence:** `/tmp/navpoint_muzzle_inventory.json` (Skript `/tmp/navpoint_muzzle_inventory.py`) zählt 158 Waffenmanifeste, 277 Muzzles, 60 Fixed-/36 Launcher-/62 Turret-Modelle. Beobachtete Knotenzahlen: 1, 2, 3, 4, 6, 8, 9, 12; 261 Richtungen `-Z`, 16 Minenrichtungen `+Z`. Es gibt nur `Mount>MUZZLE` (72) und `Mount>PIVOT_YAW>PIVOT_PITCH>MUZZLE` (205), durchgehend Einheitsskalen und konsekutive Namen. `/tmp/navpoint_muzzle_frame_check.json` bestätigt 40 Richtungsfälle ohne f64-Abweichung und 25 Pulse-M-TRS-Fälle mit maximal `1,90e-15` Positionsfehler.
- **Nicht ausgeführt:** Builds, Bestands-Tests, Generatoren, Blender, gerenderter Viewer, Geräte- oder PostgreSQL-Lauf. Alle folgenden V1-Regeln sind **Vorschlag**, bis sie separat freigegeben und getestet sind. Von mir wurden keine Repository-Dateien geändert; temporäre Dateien liegen nur unter `/tmp`.

## 1. Autoritative Daten und Datenmodell

### Autoritätskette

1. **Autorungsquelle Waffen:** `scripts/blender/v3/weapons/{kit,fixed,rotating,launchers,muzzles}.py`, insbesondere `Weapon.rig()` und `Weapon.muzzle()`. Sie besitzt Pivot- und Muzzle-Angaben.
2. **Autorungsquelle Mounts:** modellgeneriert `scripts/blender/v3/ships/*.py::LAYOUT` → `export_ship_sim_data.py` → `ship_model_data.rs` → `fleet.rs::mount`; Legacy weiterhin `definitions.rs` und die manuellen Viewer-Tabellen. Diese Spezifikation ändert keine Socket-Koordinaten.
3. **Generierte Laufzeit-Sicht:** `build_weapons.py` erzeugt BLEND/GLB/Manifest. Ein neuer, reiner Stdlib-Exporter `scripts/blender/v3/export_weapon_muzzle_data.py` erzeugt aus einer exakten Manifest-Erweiterung **`crates/simulation/src/weapon_muzzle_data.rs`**. GLB und Manifest werden gegen dieselbe Quelle und ihre Hashes verifiziert; Viewer-`GlobalTransform` ist niemals Exportquelle.
4. **Manuelle Regeln/Bindings:** Neues `crates/simulation/src/muzzle_contract.rs` enthält Algorithmus, Validierung, Legacy-/V1-Registry und Runtime-Typen. Gameplay-Werte bleiben in `weapon_catalog.rs`/`definitions.rs`; sie werden nicht aus Mesh-Details abgeleitet (`design.md` §5.3).

Die derzeitigen Manifest-`position`-Werte sind kumulative, auf vier Dezimalstellen gerundete Restpositionen. Die Inventarprüfung misst bis `4,4708e-05` Abweichung zur GLB. Für V1 exportiert der Generator daher **node-lokale TRS als exakte f32-Bits** (`f32::from_bits`) und prüft sie gegen die freigegebene GLB; die gerundeten Restpositionen reichen nicht.

### Vorgeschlagenes Schema

```rust
pub enum MuzzleContractVersion { Legacy, V1 }
pub enum MuzzleParent { Mount, Pitch }

pub struct WeaponAssetBinding {
    pub weapon_id: &'static str,
    pub asset_id: &'static str,
}

pub struct MountContractBinding {
    pub class_id: ShipClassId,
    pub hardpoint_id: &'static str,
    pub version: MuzzleContractVersion,
}

pub struct WeaponMuzzleSet {
    pub contract_version: u16,                 // V1 == 1
    pub asset_id: &'static str,
    pub size: ModuleSize,                      // Kreuzprüfung mit WeaponDefinition
    pub variant: WeaponVariant,                // Kreuzprüfung mit WeaponDefinition
    pub rig: MuzzleRig,
    pub muzzles: &'static [MuzzleNode],        // sortiert nach ordinal
    pub source_manifest_sha256: &'static str,
    pub source_glb_sha256: &'static str,
}

pub enum MuzzleRig {
    Fixed,
    YawPitch {
        yaw_offset: Vec3,                  // Mount -> PIVOT_YAW, node-lokal
        pitch_offset: Vec3,                // PIVOT_YAW -> PIVOT_PITCH, node-lokal
        verified_yaw_rad: (f32, f32),
        verified_pitch_rad: (f32, f32),
    },
}

pub struct MuzzleNode {
    pub ordinal: u8,                           // stabil, 0..N-1, N == 1..=12
    pub name: &'static str,                    // MUZZLE_<asset_id>_<ordinal>
    pub parent: MuzzleParent,
    pub local_position: Vec3,                  // relativ zum parent in Restpose
    pub local_rotation: Quat,                  // Identity oder documented special frame
}

pub struct ActiveMuzzleBeam {
    pub volley_serial: u64,
    pub muzzle_ordinal: u8,
}

#[derive(Component, Default)]
pub struct MuzzleRuntime {
    pub volley_serials: Vec<u64>,              // harte Hardpoint-Reihenfolge
    pub active_beams: BTreeMap<usize, ActiveMuzzleBeam>, // key = hardpoint_index
}

pub struct MuzzleStroke {
    pub shot: PendingShot,                     // bestehender Typ bleibt unverändert
    pub muzzle_ordinal: u8,
    pub stroke_index: u8,
    pub target_point: Vec3,
    pub ray_end: Vec3,
}

pub struct PendingVolley {
    pub owner: Entity,
    pub hardpoint_index: usize,
    pub target: Entity,
    pub weapon: &'static WeaponDefinition,
    pub volley_serial: u64,
    pub strokes: Vec<MuzzleStroke>,            // aufsteigend stroke_index
}

pub struct MuzzleVolleyEvent {
    pub volley: PendingVolley,                 // V1-Sidecar-Ereignisstream
}
```

- `WeaponDefinition.id`, `size` und `variant` bleiben die Gameplay-Identität. `WeaponAssetBinding` bildet explizit auf das Asset ab; Legacy-Aliase wie `fixed_pulse → weapon.pulse_laser.base.s` und `turret_pulse_m → weapon.pulse_turret.base.m` werden ausgeschrieben, nicht zur Laufzeit aus Strings geraten. Katalog-IDs mappen identisch. Size/Variant von Definition, Binding und Manifest müssen übereinstimmen.
- `HardpointDefinition.local_position = p` wird dokumentarisch zum **Mount-Root**, nicht mehr zum Muzzle. `local_direction = f` und `local_up = u` bilden den Mount-Frame; `firing_arc` bleibt mount-spezifisch. Die installierte Waffe wählt über `weapon_id → asset_id → WeaponMuzzleSet` die Muzzles. Dadurch ist dieselbe Waffe auf verschiedenen Mounts und verschiedene Waffen auf demselben Mount ohne kopierte Mount-Muzzle-Tabellen darstellbar.
- `MountContractBinding` steuert den Rollout pro Klasse/Mount; nicht gelistete Mounts bleiben ausdrücklich `Legacy`. So bleibt Sperber und anderer Out-of-scope-Code unverändert, obwohl der Solver gemeinsam genutzt wird. Stations-Mounts bleiben zunächst Legacy.
- **Bestandsschonung:** Keine neuen Pflichtfelder an `WeaponDefinition`, `HardpointDefinition`, `HardpointInstance`, `WeaponStep` oder `PendingShot`. Neue Sidecar-Typen/Registry vermeiden, dass bestehende Fixtures und Assertions migriert werden müssen. `MuzzleRuntime` ist eine zusätzliche Komponente; V1 verwendet `PendingVolley` neben dem Legacy-Pfad. V1-Ereignisse laufen über den separaten `MuzzleVolleyEvent`-Stream; bestehende `CombatEvent`- und `PendingShot`-Fixtures bleiben unverändert.

Validierung vor Ladung oder Target Selection: genau ein Binding je Weapon/Mount, `N=1..=12`, eindeutige konsekutive Namen/Ordinale, endliche TRS, normierte Rotation, Einheitsskalen, erwarteter Parent und bekannte Rig-Form, Achsen `+Y`/`+X`, Restrotation Identity, gültige Hashes und ausreichend deklarierte Yaw/Pitch-Limits. Unbekannte künftige Hierarchien werden abgelehnt, nicht still flach gerechnet.

## 2. Deterministische Regel für 1–12 Muzzles

### Volley und Auswahl

- `N` ist die validierte Muzzle-Anzahl. `P = max(1, weapon.projectiles)` ist die vorhandene Zahl von Projektilen/Pulses pro logischem Schuss; für V1 zunächst `P=1..=12` validieren. `N` und `P` sind nicht gleichzusetzen: Beispiele sind `turret_pulse_m` mit `P=3,N=1`, `weapon.missile.base.m` mit `P=1,N=4` und `weapon.swarm.dense.m` mit `P=12,N=12`.
- Jeder Hardpoint besitzt einen persistenten `volley_serial = s`, anfangs 0. Für Stroke `j=0..P-1` gilt:

```text
muzzle_ordinal(j) = (s + j) mod N
ray = m_[muzzle_ordinal(j)] + a * t       // gemeinsame Rig-Richtung a
```

- Erst nach einem vollständig akzeptierten Volley gilt `s ← s+1`. Blockade, Target Selection, Ladung, Cooldown, Speichern und Laden erhöhen `s` nicht. Bei `P>N` wird ein Knoten mit unterschiedlichem `stroke_index` wiederholt; bei `P<N` rotiert der Start über die vollen Schussfolgen. Beispiel `N=4,P=2`: `[0,1]`, `[1,2]`, `[2,3]`, `[3,0]`, `[0,1]`.
- **Keine Positionsmittelung als Emitter.** Ein Mittelpunkt ist kein `MUZZLE_`-Knoten und kann innerhalb der Hülle liegen. **Keine individuellen Konvergenzwinkel:** Ein starrer Yaw/Pitch-Turm kann mehrere getrennte Rohre nicht exakt gleichzeitig auf einen Punkt ausrichten, ohne Rohr- und Strahlrichtung zu entkoppeln. Alle Strokes verwenden deshalb dieselbe parallele Rig-Richtung; Zielpunkt, Distanz, Arc, Aim-Fehler und Okklusion werden je Strahl geprüft.
- **Atomarer Volley:** Mindestens ein ungültiger/okkludierter Stroke blockiert den gesamten Volley. Es gibt keine Teilsalve und keine Kosten für einzelne Strokes. Das ist konservativ und vermeidet Schaden-/Munitionsmehrdeutigkeit.

### Aim, Kosten und Schaden

- `p` dient ausschließlich als stabile **Aim-Referenz für die Drehbewegung**, nicht als Emitter, Reichweiten-, Arc- oder Okklusionsursprung. Aus `r = owner_position + R_heading*p` und einem Referenzziel `q_ref` wird `a_des=normalize(q_ref-r)` gebildet und mit der vorhandenen Arc-Route um höchstens `turn_rate*dt` gedreht. Statische Ideal-Ausrichtung verwendet dieselbe Vorschrift genau einmal, ohne iterativen Fixpunkt; die Runtime wiederholt sie pro Tick.
- Nach der Drehung werden die echten Muzzles neu berechnet. Je Stroke wird das Ziel nach denselben Regeln muzzle-lokal bestimmt: Schiffmittelpunkt, `StationFrame::hit_point(m_i, …)`, Asteroidenoberfläche ab `m_i`, Projektilposition oder `intercept_point(m_i, …)` für Lead. Damit hängen finale Richtung/Distanz nicht von `p` ab.
- Charge/Energy und Cooldown verändern die Muzzle-Transformation nicht. Es gibt im Ist-Code kein Recoil-System; V1 setzt daher keinen Viewer-only-Recoil an. der erforderliche Charge-Bedarf wird weiterhin über die priorisierte Energy Allocation einmal je Volley geführt, beim Feuern nicht erneut roh abgebucht. Ammo und Cooldown werden einmal je Volley, nicht einmal je Knoten verbraucht/gesetzt. `OwnShieldDown`, Attacker-Eintrag und Accuracy-Luck ebenfalls einmal je Volley.
- **Instant:** ein Accuracy-Luck und genau eine Schadensanwendung mit `weapon.damage` je Volley; `P` steuert Strahlen/Pulses, vervielfacht den Schaden nicht. **Projectile/Homing:** genau `P` Projektile in Stroke-Reihenfolge; die bisherige Schadensaufteilung bleibt erhalten (insbesondere Swarm `damage/P`, andere derzeit `P=1`). `projectiles::launch_direction` darf die Richtung nicht später erneut vom Ziel ableiten; es verwendet die gespeicherte Strahlrichtung und deterministische Spread-/Miss-Modifikatoren.
- **Point Defense, Mining und Sustained Beam:** im ersten V1 nur `P=1` zulassen; der aktuelle Katalog erfüllt das. PD-Flak darf so nicht durch Muzzle-Anzahl vervielfacht werden. Ein Sustained Beam speichert `volley_serial` und `muzzle_ordinal` im Sidecar und folgt bis zum Abbruch demselben Knoten; `has_running_beam` verhindert einen neuen Volley.
- **Minenwerfer:** nicht stillschweigend in V1 übernehmen. Die 16 `+Z`-Knoten sind reale Sonderfälle, aber `solve_mine_layer` und `lay_mine` ignorieren derzeit die tatsächliche Mündung und legen mittig hinter dem Schiff ab. Ihr Drop-/Okklusionsvertrag bleibt eine ausdrückliche Restentscheidung und blockiert insbesondere jeden Minen-Rollout.

### Fehlende Nodes und Cuboid-Fallback

- Fehlt ein autoritatives Set oder ist es ungültig, lautet das Gate **`InvalidWeapon`/No-Fire**, bereits vor Energy Request und Target Selection. Es gibt kein stilles `p`-, `o`-, Mittelwert- oder Cuboid-Feuerfallback.
- Der Cuboid-Fallback wird aus demselben analytischen `WeaponMuzzleSet` und denselben Pivots gebaut; seine sichtbaren Rohrenden und Strahlen stimmen mit der Simulation überein. Ist auch dieses Set ungültig, bleibt der Cuboid ein inert markierter Platzhalter.
- Fehlt erst zur Laufzeit ein GLB-Knoten trotz gültigem Set, ist das ein Asset-Deployment-/Viewer-Fehler. Die deterministische Simulation darf nicht von Bevy-Szenengraph-Reihenfolge abhängen; der Viewer protokolliert den Paritätsfehler und zeichnet höchstens die bereits von `PendingVolley` berechneten Strahlen, niemals einen neu gemittelten Ursprung. Vor Produktivaktivierung muss der Loader GLB und Set ohnehin paarweise validieren.

## 3. Frame-, Transform- und Pitch-Vertrag

### Koordinaten und Formeln

Y ist Höhe, `-Z` vorn, `+X` rechts. Für Owner-Heading gilt `R_h = Ry(heading.yaw) * Rx(heading.pitch) * Rz(heading.roll)`; das ist die vorhandene `Heading::rotation()`-Convention und zu `local_to_world_direction` äquivalent.

```text
f = normalize(local_direction)
u = normalize(local_up)
r = normalize(f × u)                         // f·u == 0 strikt verlangt
R_m = [r | u | -f]                           // Spalten, kanonisch -> schiffslokal
p = local_position                           // Mount-Root, nicht Muzzle

m_i^ship = p + R_m * m_i^weapon
d_i^ship = R_m * d_i^weapon
m_i^world = owner_position + R_h * m_i^ship
d_i^world = R_h * d_i^ship
```

Für Fixed Mounts verlangt V1 zur Erhaltung der bisherigen kanonischen Arc-Semantik `R_m=I` (`f=-Z,u=+Y`). Für rotierende Mounts werden nicht normierte, parallele oder nicht orthogonale Frames abgelehnt; der bisherige Fallback in `hardpoint_rest_basis_with_up` darf nicht still verwendet werden. Die vollständige Bestandsprüfung aller Legacy-Frames steht noch aus.

Für ein artikuliertes Weapon mit node-lokalen Offsets `y=yaw_offset`, `q=pitch_offset`, `b_i=local_position` und Muzzle-Rotation `ρ_i`:

```text
R_rig = Ry(φ) * Rx(θ)
m_i^weapon = y + Ry(φ) * (q + Rx(θ) * b_i)
d_i^weapon = Ry(φ) * Rx(θ) * ρ_i * (-Z)

T_world = T_owner * T(p) * R_m
          * T(y) * Ry(φ) * T(q) * Rx(θ) * T(b_i) * R(ρ_i)
```

Fixed Weapon: `m_i^weapon=b_i`, `d_i^weapon=ρ_i*(-Z)`. Ein Launcher-Rig auf einem nicht rotierenden Mount verwendet dieselbe articulated Formel mit `φ=θ=0`. Für normale Zielwaffen ist `ρ_i=I`; dann gilt `d_i^ship = aim_direction` exakt für jeden Stroke. Die 16 Minenknoten mit `ρ_i=Ry(π)` werden nur im gesonderten Minenvertrag behandelt.

**Pulse-M-Gegenprobe:** GLB-lokal `y=(0,0.4,0)`, `q=(0,1.45,0)`, `b=(0,-0.03,-3)`; Rest `y+q+b=(0,1.82,-3)`. Der Manifest-Pitch-Eintrag `1.85` ist kumulativ und darf nicht als node-lokales `q` verwendet werden.

### Yaw/Pitch und Zielstrahl

```text
a_m = R_m^T * aim_direction                   // common forward, mount-lokal
ψ = atan2(a_m.x, -a_m.z)                      // horizontal == 0 -> ψ = 0
θ = atan2(a_m.y, hypot(a_m.x, a_m.z))
φ = wrap_[-π,π)(-ψ)                           // GLB-Rig-Yaw
```

Die Simulation definiert positives `ψ` nach `+X`; `Heading.yaw` und das GLB-`Ry(φ)` drehen `-Z` bei positivem Winkel nach `-X`. Deshalb ist `φ=-ψ`, nicht `φ=ψ`. Viewer und Simulation verwenden denselben gemeinsamen Konverter; das derzeit doppelte `turret_yaw_pitch` wird nicht unabhängig weitergeführt. Pole und die Naht `±π` haben eine feste kanonische Regel; Quats werden richtungs-, nicht vorzeichenbitweise verglichen.

Für jeden Stroke nach der Aim-Bewegung:

```text
v_i = q_i - m_i^world
d_i = |v_i|                                   // volle 3D-Distanz
u_i = v_i / d_i
arc_for(weapon).contains_local_direction(R_m^T R_h^T u_i, d_i)
angle(a_world, u_i) <= aim_tolerance           // rotierend, für jedes i
ray_end_i = m_i^world + a_world * d_i
```

Fixed Mounts behalten ihre bisherige Ausnahme ohne Aim-Tolerance und feuern kanonisch nach vorn; Arc/Range gilt dennoch je echtem Muzzle. `arc_for(weapon)` ersetzt weiterhin nur `max_range` durch `weapon.range`.

Eigenschiff-Okklusion läuft schiffslokal ab **exakt `m_i^ship` entlang `a_ship` bis `d_i`**; externe Stations-/Held-Hull-Prüfungen laufen weltseitig von `m_i^world` bis `ray_end_i`. `PendingShot.muzzle_position`, `.direction` und `MuzzleStroke::{target_point,ray_end}` speichern genau diese Größen. Viewer, Beam, Projektilstart und Kollision verwenden sie, statt neu zu mitteln oder das Ziel neu anzurechnen.

`SELF_OCCLUSION_MIN_T=0.35`, `SELF_OCCLUSION_INFLATION=0.25` und der Parallel-Epsilon `1e-8` bleiben unverändert und werden mit Coverage in gemeinsamen crate-sichtbaren Helfern geführt. Auch finale Accuracy-/Miss-/Spread-Richtungen werden vor Emission erneut okkludiert; ein geblockter finaler Strahl verhindert den ganzen Volley und löst keine Kosten aus.

### Die drei Pitch-Domänen

| Domäne | Ist | V1-Regel |
|---|---|---|
| Simulation | Generierte Mounts `[-π/18,1.1]`; andere Mounts können eigene Arcs haben | `arc_for(weapon).lower_pitch_bound()/upper_pitch_bound()` je Mount ist führend. Kein globaler Clamp und keine Arc-Schwächung. |
| Viewer | `MAX_TURRET_PITCH=1.0`, Untergrenze aus `arc.min_pitch.unwrap_or(0)` | Entfernt als eigene Feuerregel. Der Viewer stellt exakt das simulierte `aim_direction` mit dem gemeinsamen Konverter dar; `lower_pitch_bound()` statt `unwrap_or(0)`. |
| GLB/Builder | Alle 98 artikulierten Manifeste `[0,1]`; Yaw gerundet `[-3.1416,3.1416]` | Deklariertes Asset-Limit, nicht still als weicher Prüfbereich umdeuten. Eine Waffe/Mount-Kombination ist nur V1-fähig, wenn ihre deklarierten und vermessenen Limits den gesamten kompatiblen Mount-Arc abdecken. |

Negative Pitch- und `1.0…1.1`-Posen sind mathematisch definiert, aber aktuell nicht durch Builder/Mesh nachgewiesen. Entweder Asset-Limits und Vermessung werden in einem gesondert freigegebenen Content-Change erweitert oder die Kombination bleibt Legacy/NO-GO. Ein Intersection-Clamp auf `[0,1]` ist keine zulässige „Parität“. Die gerundete Yaw-Grenze braucht ebenfalls eine explizite Nahtregel beziehungsweise einen vollpräzisen Content-Export.

## 4. Integration in `navpoint_simulation::step` und Persistenz

### 60-Hz-Ablauf

1. **Phase 2 (Ist-Reihenfolge behalten):** Cooldowns einmal mit `fixed_delta_seconds=1/60` fortschreiben.
2. **Phase 3:** `fire_control::select_targets` und Energy Requests verwenden dasselbe neue `eval_volley` wie der Solver – aktuelle Pose, gleicher `s`, gleiche Stroke-Auswahl und gleiche geometrische Ziel-/Okklusionsregeln, jedoch ohne Accuracy-Würfelzug. `Mount::reach` und `nearest_to_track` dürfen nicht weiter von `p+o` ausgehen. Das Nearest-Ranking darf die Referenzdistanz `|q_ref-r|` mit Entity-Bits als Tie-Break nutzen; die Feuerberechtigung entsteht nur aus den echten Strokes.
3. **Phase 4 nach Player Flight:** Owner-Position/Heading und Zielpunkte werden neu aufgebaut; keine Muzzle-Position aus der Selection wird über eine Owner-Bewegung hinweg wiederverwendet. Ein inzwischen ungültiges `auto_target` wird deterministisch neu bewertet/ausgewählt beziehungsweise feuert nicht. Aim dreht höchstens `turn_rate*dt`.
4. **Vorläufige Volleys:** `solve_ship_weapons` erzeugt in stabiler Mount-Reihenfolge `PendingVolley` plus Kosten-Transaction. BlockReason enthält zusätzlich `stroke_index` und `muzzle_ordinal`; Aim-Bewegung darf wie bisher auch bei No-Fire committed werden, die Schussentnahme von Ammo/Charge, das Setzen des Cooldowns und die Erhöhung von `s` jedoch nicht.
5. **Resolve:** In derselben stabilen Reihenfolge wird genau ein Luck je Volley gezogen, werden finale Lead-/Miss-/Spread-Richtungen gebildet und sämtlich eigene/externe Okklusion erneut geprüft. Erst danach werden die Schusskosten verbucht und `s` erhöht sowie Events, Schaden oder Projektile erzeugt. Dadurch bleibt auch ein durch Accuracy veränderter realer Strahl sicher. Legacy behält seinen bisherigen Resolve-Pfad. Bereits in Phase 3 zugewiesene Ladeenergie bleibt bei No-Fire wie im Ist-Code im lokalen Charge-Speicher; nur die Schussentnahme unterbleibt. Die Transaction stellt den Stand nach Phase 2/3 vor dem Schuss wieder her, nicht den Tick- oder passiven Cooldown-Verlauf.
6. **Danach:** Projektilbewegung, Sustained-/Mining-Beams und Viewer verwenden die gespeicherten Strahlen. Gleicher Anfangszustand plus gleiche Eingaben/RNG liefern gleiche Serien von `s`, Ordinale, Events und Zuständen; plattformübergreifende Bit-Identität wird nicht versprochen.

### Content-Hash und Save-Kompatibilität

**Ein migrationsloser Rollout ist nicht sicher; ein Save-Schema v2 ist dafür aber nicht automatisch nötig.**

- Die aktuellen SQL-Daten reichen für den Hash nicht: `slots` enthält weder `local_up` noch `min_pitch`; `weapon_definitions` enthält unter anderem keine Muzzle-TRS und nicht `range`/`projectiles`. Schon heute können schussrelevante Änderungen daher ohne Content-Hash-Änderung bleiben.
- Vor V1 wird ein kanonischer **`shot_contract_hash`** über Algorithmusversion, Mount `p/f/u`/Arc/`min_pitch`/Toleranz/Contract-Binding, Weapon-ID/Asset-Binding/Size/Variant/`range`/`projectiles`/Delivery, Rig und sämtliche Muzzle-TRS/Ordinale/Parents/Limits sowie GLB-/Manifest-Hashes gebildet. Eine additive Content-Sidecar-Tabelle `content_shot_contract_hashes` wird in `CONTENT_CHECKSUM_TABLES` aufgenommen. Der neue Seed-Hash wird nach tatsächlicher Erzeugung an `RELEASED_CONTENT_HASHES` angehängt; kein Hashwert wird jetzt geraten.
- Die `0001`-Migrationen werden nicht nachträglich verändert und Bestands-Content-DBs nicht destruktiv neu befüllt. Nötig ist eine **additive, datenerhaltende Sidecar-Migration** für Content-Hash und Runtime; der derzeitige Baseline-only-Migrationsrunner muss dafür erweitert und für SQLite/PostgreSQL gleich behandelt werden. Das ist keine Begründung, vorschnell Save-Schema v2 auszurufen.
- Runtime-Sidecars: `weapon_muzzle_runtime(weapon_runtime_id, volley_serial, muzzle_set_hash)` und `sustained_beam_muzzle(ship_id, beam_ordinal, volley_serial, muzzle_ordinal)`. Ein separater `MuzzlePersistenceSnapshot` wird in derselben SQL-Transaction wie der Bestandssnapshot geschrieben/gelesen und erneut verglichen, ohne bestehende Snapshot-Fixtures um Felder zu ergänzen.
- Hardpoint-IDs, `definition_index`/`slot_ordinal`, Fixed→Turret→Launcher-Reihenfolge, Weapon-IDs/Aliase und Muzzle-Ordinale bleiben stabil. Ein Ordinal bezeichnet dasselbe physische Rohr; neue Rohre werden nicht durch Neusortieren „migriert“. `fill_missing_hardpoints` bleibt append-only.
- Alte Saves durchlaufen eine **ausdrückliche Geometrie-Migration**, nicht die generische stille Alt-Hash-Akzeptanz: gültige normalisierte Aims gegen aktuellen Frame/`arc_for` bitgleich behalten; ungültige Aims auf `local_direction` zurücksetzen und `target`/`auto_target`/`triggered` löschen. `s=0` nur als dokumentierter Migrationsstart; aktive Sustained Beams abbrechen statt einen beliebigen neuen Ursprung zuzuordnen; bereits fliegende Projektile mit Weltposition/-richtung unverändert lassen. Erst nach erfolgreichem Recapture wird der neue Content-Hash gepinnt.
- Mutationstests müssen zeigen: Jede Änderung an `local_up`, `min_pitch`, Muzzle-TRS/Parent/Ordinal, Asset-Binding, `range`, `projectiles`, Contract-Version oder GLB-Hash ändert den Hash; Ordinal-Vertauschung wird abgelehnt. Active-, Inactive-/Stowed-Pfade und alte Save-Hashes werden separat geprüft.

## 5. Headless-Test- und Machbarkeitsmatrix

Alle neuen Tests verwenden eigene V1-Fixtures. Bestehende Fixtures/Assertions und 2.522-/72-Goldens bleiben unverändert im Legacy-Nachweis; bekannte `o`-/`p`- oder Mesh-Hits werden nicht durch Zielverlegung oder abgeschwächte Erwartungen grün migriert. Das Orakel castet f32-Eingaben exakt nach f64. Transformvergleiche verwenden einen reviewten Ulp-Fehlerbound; sicherheitsrelevante Fälle nahe einer Rundungsgrenze werden `Unresolved`, nicht durch ein neues Epsilon grün gerechnet.

| Beweisart | Konkrete Fälle und unabhängiges Orakel | Abnahmegrenze |
|---|---|---|
| **Statische Geometrie** | Testseitiges f64-DVec3/DQuat und Slab-Orakel ohne Produktionshelper. D/B/S/V (`+Y,-Y,+X,-X`), Heading mit Yaw/Pitch/Roll, Fixed/Launcher/Turret, Rest und animierte Posen; kartesische Pulse-M-/PD-Erwartungen. Synthetische `N=1..12` einschließlich 5/7/10/11 und `P<N,=N,>N`; vollständige Serienfolge. Arc/Range/Aim/AABB-Grenzen exakt und `±ε`, Near-Grenze `0.35`, Inflation `0.25`, Parallel `1e-8`, Start innerhalb/roher Treffer. | Jede Transform und jeder BlockReason stimmt mit unabhängiger Rechnung; invalide Frames/Nodes sind No-Fire/Unresolved. Wiederholung liefert identische Serial-/Eventfolgen. |
| **Kontinuierliche Intervalle** | Zweidimensionale Azimut/Elevation-Partition inklusive Polkappen, `±π`-Naht und Rig-Yaw/Pitch-Intervalle. Auswärts gerundete f64-Bounds für animierte `m_i(a)`, `q_i`, `d_i`, Arc/Aim und AABB-Entry/Exit; synthetische Lücken <5°, Muzzle-Hüllübergänge und ein blockierter Stroke im Volley. Alle Start-`s=0..N-1` werden getrennt ausgewertet; Worst-Case ist Abnahme, Any-Start nur Diagnose. | `Covered` nur bei lückenlos bewiesener Partition und aufgelöster Mindestzellzahl; jeder Rest `Unresolved`. Vorher müssen die Blocker aus `status-turret.md` §15 (Point vor Open, Exact-/Nullradius-/Pol-Pads, f32-Fehlerhülle, gemeinsame Helper) geschlossen sein. Die aktuelle Fixed-Origin-Intervallmessung ist kein V1-Nachweis. |
| **Runtime, öffentliches `step` bei 60 Hz** | Mehrere hundert Ticks mit Kaltstart `charge=0`, `auto_target=None`, Rest-Aim, bewegtem Owner/Ziel und Heading/Roll. Pro Tick ein f64-Protokollorakel für Muzzles, Ziele, Gates, Aim-Budget, EnergyState, Charge, Ammo, Cooldown, `s`, Events, Projektilposition/HP und Owner Hull/Shield. Manuell/Turret-Modi/PD, OutsideArc versus Akquisitions-`NoTarget`, Station/Held-Hull, Underpowered, NoAmmo, Folgeschuss und Save/Load mitten in der Serie. | Erster/Folgeschuss-Tick und Impact-Zeit aus Bahn plus `hull_spheres` unabhängig bestätigt; Aim pro Tick `≤turn_rate/60`; Kosten genau einmal je Volley; keine Schusskosten/Serialänderung bei No-Fire; kein finaler Strahl schneidet eigene AABB; kein Owner-Schaden. PD: Interception vor unabhängigem Impact, No-PD-Kontrolle, mehrere Raketen und Kaltstart. Instant Luck/Schaden einmal; Sustained Beam bleibt auf Ordinal. |
| **Echte GLB-Nodes und Mesh-Sweeps** | Stdlib-JSON/BIN-Parser und unabhängiges f64-Möller–Trumbore. Zuerst alle 158 Manifeste/277 Nodes gegen exakte lokale TRS; danach jede tatsächlich kompatible Waffe×Mount-Matrix über volle Yaw/Pitch-Domänen gegen LOD0, Cuboid-Fallback und dynamischen Keep-outs. Rohhits bei `t=0` und Hits nach `0.35` getrennt berichten; AABB und Mesh niemals vermischen. Bevy-Transform-Propagation headless, gerenderter Viewer/Geräte gesondert. | Node-/TRS-Parität und reproduzierbare Hashes; kontinuierliche Sweeps mit Fehlerbounds, nicht nur Posen-Samples. Jeder ungeklärte Triangle-/Dynamikpfad ist NO-GO/Unresolved. Aus statischen GLB-Checks wird kein `runtime_verified` abgeleitet. |
| **Persistenz/Migration** | Alte und neue Content-Hashes, SQLite und PostgreSQL-SQL-Parität, Active/Inactive/Stowed, gültige/ungültige Aims, laufende Beams, fliegende Projektile und Serial-Fortsetzung. Hash-Mutationen für jedes schussrelevante Feld. | Kein stiller Alt-Hash-/Geometriewechsel, keine destruktive Reseed-Migration, Roundtrip einschließlich Sidecar exakt. PostgreSQL nur als tatsächlich verbunden getestete Aussage ausweisen. |

## 6. Rollenumfang, minimaler Pilot und Galeone

- **Umfang:** Horizont/Holk/Galeone/Zisterne/Albatros (L), Seeadler/Polier (XL), Horst (XXL), mit Polier ausschließlich eigener PD-Matrix gegen anfliegende Raketen und separater Baufunktions-Regression. Sperber sowie nicht freigegebene S/M-Klassen und Stationen bleiben explizit Legacy. Keine Mount-Neuverteilung, Arc-, Loadout- oder Modelländerung in diesem Vertrag.
- **Erster Headless-Pilot nach GO:** zunächst synthetische `N=1..12`-Geometrie und Serial-Tests mit einem testseitig voll vermessenen Rig. Der reale **`polier_turret_0` bei `p=(0,9,-11)`** aus `ship_model_data.rs` mit **`weapon.point_defense.base.m` (`P=1,N=1`, Restmuzzle waffenlokal `(0,1.2,-2.25)`)** folgt erst, wenn dessen Asset-Limits den Arc abdecken und der tatsächliche V1-Mesh-Sweep bestanden ist. Dann: Kaltstart gegen eine benannte Referenzrakete, unabhängige Impact-Zeit, Energie/Ammo/Cooldown und kein Own-Hit; danach beide Polier-Mounts und alle vier PD-Waffen in der PD-Matrix. Ein testlokaler Arc `[0,1]` wäre nur ein Teildomänennachweis, keine Vollkugel- oder Voll-V1-Abnahme.
- **Produktiver Viewer-Pilot:** zusätzlich erst nach gesonderter Freigabe und gültigem Content-Hash/Save-Migrationsnachweis. Ein späterer Mehrrohr-Pilot (z. B. testweise `swarm.dense.m` auf einem Seeadler-Launcher) benötigt einen eigenen Mesh-/Loadout-Review und ist nicht Teil des Minimalpiloten.
- **Galeone bleibt ausgeschlossen:** Die folgenden Zahlenpaare bezeichnen wie im Messbericht bei R500 jeweils `p-AABB-frei+Mesh / historisch-o-AABB-frei+actual-p-Mesh`. T0 Ringkontakt (`+0,1800008392/-0,0199999237`) und R500-A/B-Blocker `416/484`; T1 Zero-Gap-Hullkontakt und `0/43`; T2/T3 Zero-Gap-Seitenkontakt, RCS-Prüfrisiko und jeweils `0/276`; Mirror definitiver strict-interior RecessWall-/Container-NO-GO. Kontinuierliche M/L-Sweeps und 17 offene dynamische Keep-out-Fälle sind ungeklärt; 733 Hüllen und 7.179 Posenchecks sind kein Clearance-Beweis. Die neuen V1-Strahlen verändern die Messgrößen, daher müssen alle A/B- und Mesh-Sweeps neu gerechnet werden; alte `p`-Werte dürfen nicht als V1-Freigabe weiterverwendet werden.

## 7. Restentscheidungen und empfohlene Arbeitsreihenfolge

### Explizit zu entscheiden

1. **Volley-Semantik:** die oben empfohlene serielle Round-Robin-Auswahl, gemeinsame Parallelrichtung, atomare Gates sowie Instant-Schaden/Luck einmal und Projektil-Schadensaufteilung wie bisher bestätigen. Konvergierende Einzelrohrstrahlen oder Teilsalven erfordern ein neues Articulations-/Balance-Konzept und sind nicht still als Alternative einzubauen.
2. **Minen:** tatsächlichen `+Z`-Muzzle mit definiertem hinterem Clearance und Okklusion einführen oder Minen vorerst ausdrücklich vom V1-Rollout ausnehmen. Empfohlen: erster Pilot ohne Minen, eigener Folgeauftrag.
3. **Pitch/Assets:** Erweiterung der deklarierten Builder-/Manifest-Limits und kontinuierlichen Vermessung auf den jeweiligen Simulations-Arc freigeben, oder betroffene Kombinationen nicht aktivieren. Kein Viewer-/Simulations-Clamp als Ersatz.
4. **Persistence:** additive Sidecar-/Hash-Migration und die genannten alten Save-Regeln bestätigen; insbesondere aktiver Beam-Abbruch und `s=0` als Migrationsstart. Alternativ müssten historische Geometrie-Versionen vollständig versioniert mitgeliefert werden – deutlich größerer Aufwand.
5. **Rollout-Gate:** pro Mount `Legacy/V1`-Registry, Stationen/Sperber ausgenommen und erst nach unabhängigem Review auf V1 setzen; Polier als ersten realen PD-Piloten bestätigen.

### Empfohlene Arbeitspakete

1. Unabhängige Spec-Review und Entscheidungen 1–5; nur read-only Beweis-Tests, Bestandscode unverändert.
2. Exaktes Manifest-Schema, Stdlib-Exporter, generierte Rust-Sets/Bindings und vollständige Validierungsliste; kanonischen `shot_contract_hash` und Sidecar-Migration entwerfen/testen.
3. Reine `muzzle_contract`-Geometrie plus unabhängige statische/f64- und GLB-TRS-Tests; gemeinsame Sicherheitshelper ohne Zahlenänderung.
4. Hinter Legacy-Default geschaltete V1-Target-Selection, `PendingVolley`, transaktionales Resolve und Mehrschritt-`step`-Tests; Sperber/Bestands-Tests unverändert.
5. Persistenz-Sidecars und alte Save-Migration, danach Viewer/Cuboid/Showroom (`hardpoint_view.rs`, `weapon_assets.rs`, `ordnance.rs`, `combat_beams.rs`, `fleet_assets.rs`, `fleet_manifest_data.rs`, `ship_layout_data.rs`, `model_catalog`) auf dieselben Strahlen umstellen.
6. Pitch-Limits und reale statische/kontinuierliche/dynamische GLB-Sweeps schließen; erst danach Polier-Pilot, PD-Matrix und klassensweise L/XL/XXL-Rollout. Abschließend unabhängige Re-Reviews sowie volle Workspace-Build/Test/Clippy-Abnahme.

### Nicht verifiziert und deshalb offen

- Vollständige Orthonormalitäts-/Fixed-Identity-Prüfung aller Legacy-Hardpoints und die Bindings alter/stationsspezifischer Weapon-IDs (`fleet_manifest_data.rs`, insbesondere station-only Heavy/Rail-Turmmodelle).
- Tatsächlich gerenderte Bevy-`GlobalTransform`-Parität, Cuboid-Optik, Showroom und Android/Desktop-Geräte; die neuen Checks dekodierten statische GLB-TRS, aber keinen gerenderten Frame.
- Kontinuierliche Full-3D-Waffen-Mesh-Sweeps und vollständige dynamische Container-/Kapsel-/Drohne-/Docking-/Airlock-/Decoy-Pfade für tatsächliche V1-Strahlen.
- Finale Balance-Auswirkungen der atomaren Multi-Stroke-Gates und der geänderten Lead-/Accuracy-Reihenfolge; sie müssen mit unveränderten Bestands-Tests und neuen erwarteten No-Fire-Fällen sichtbar gemacht werden.
- PostgreSQL-Laufzeitmigration und plattformübergreifende Bit-Identität; beides wird nicht behauptet.
