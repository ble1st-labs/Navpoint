# MUZZLE-Geometrie V0 – exakte TRS-Ketten

> **Status: TRS-TEILPAKET IMPLEMENTIERT UND UNABHÄNGIG GO – kein Gesamt-V0- oder Produktiv-GO.**
>
> Der erste Implementierungsschritt ist bewusst auf exakte kartesische TRS-Ketten begrenzt. Ray, Swept, Zielakquisition, Delivery, Binding, Resolve, Persistenz, Viewer und reale Assets sind **nicht** Bestandteil dieses Pakets und werden separat behandelt. Die unabhängige Review bezog sich auf den Vertrags-Hash `ecda639fd7c83d0cfd5ca1f0582c05d006ecf67bbec97d853a04f9859f81035a`; die folgenden Status- und Evidenzvermerke ändern die normativen §§1–7 nicht.

Grundlagen: [ursprüngliche MUZZLE-Review](turret-muzzle-contract-review.md), [verwerfener V1-Entwurf](turret-muzzle-contract-spec.md) und [Ausführungsmatrix R-01…R-11](turret-execution-matrix.md).

## 1. Verbindlicher Umfang

Dieses Paket beantwortet ausschließlich eine Frage: Wie wird eine ausdrücklich übergebene Kette direkter Parent-Transformationen unter einem Mount in Owner-Koordinaten ausgewertet?

Nicht beantwortet werden:

- woher Muzzle-, Ziel- oder Aim-Daten stammen,
- wie Root-Hierarchien realer GLBs aussehen,
- wie Fixed- und rotierende Mounts ihren Aim bilden,
- wie `fire_target_point`, `launch_target_point` oder Miss-Endpunkte entstehen,
- wie Strahlen, Projektile, Energie, Resolve, Save/SQL oder Viewer integriert werden.

Aus dem Paket folgt weder Coverage noch `runtime_verified` oder eine Produktivfreigabe.

## 2. Datei-Allowlist

| Datei | Erlaubter Umfang |
|---|---|
| `docs/turret-muzzle-contract-v0.md` | Dieses Spezifikationsdokument. |
| `crates/simulation/src/muzzle_contract_v0.rs` | Neu: ausschließlich seiteneffektfreie TRS-Typen und Hilfsfunktionen ohne ECS, Step, Save, Viewer oder Generatorzugriff. |
| `crates/simulation/src/lib.rs` | Nur `pub mod muzzle_contract_v0;`; `step` und alle übrigen Zeilen bleiben unverändert. |
| `crates/simulation/tests/muzzle_contract_v0.rs` | Neu: ausschließlich synthetische Fixtures und unabhängige rationale/f64-Gegenrechnungen. |

Jede andere Datei ist ausgeschlossen. Insbesondere bleiben `turrets.rs`, `fire_control.rs`, `projectiles.rs`, `weapon_geometry.rs`, `turret_coverage.rs`, Persistenz, Game, Skripte, Manifeste und Assets unverändert.

## 3. Exakte Rotationsdomäne

`CardinalRotation` besteht aus den Spalten `right`, `up`, `back`. Jede Spalte ist exakt eine der sechs Richtungen `±X`, `±Y`, `±Z`; die Spalten sind paarweise orthogonal und

```text
determinant = right · (up × back) = +1.
```

Zugelassen sind genau die 24 vorzeichenbehafteten Permutationsmatrizen mit Determinante +1.

- `identity()` bedeutet `right=+X`, `up=+Y`, `back=+Z`.
- `from_forward_up(forward, up)` bildet `right=forward×up` und `back=-forward`.
- Fixed verwendet `forward=-Z`, `up=+Y`; daraus folgen `right=+X`, `back=+Z` und exakt die Identität.
- `rotate` und `compose` verwenden nur exakte Vorzeichen und Permutationen. Es gibt kein Normalisieren, Orthogonalisieren, Clamp oder Fallback.
- Quats, beliebige Winkel und reale f32-Grenzframes sind nicht Bestandteil dieses Pakets.

## 4. Owner, Mount und Knoteneingaben

### 4.1 Owner und Mount

```text
OwnerPose {
    position: Vec3,             // endlich
    rotation: CardinalRotation  // Owner-Scale ist definitionsgemäß exakt 1
}

MountFrame {
    position: Vec3,             // endlich, ausdrücklich p=local_position
    rotation: CardinalRotation  // Mount-Scale ist definitionsgemäß exakt 1
}
```

`MountFrame` ist eine direkte Kindtransformation des Owner. Root-Transformationen sind in diesem Paket **verboten**. Es gibt keine versteckten Root-, Owner- oder Mount-Offsets oder -Skalen.

### 4.2 Knotenkette

`NodeRole` unterscheidet `Root`, `Mount`, `Yaw`, `Pitch` und `Muzzle`. `NodeTrs` enthält:

```text
role: NodeRole,
translation: Vec3,             // endlich
rotation: CardinalRotation,
scale: Vec3                    // muss exakt Vec3::ONE sein
```

`nodes` enthält ausschließlich **Nachfahren des Mount**, nicht den Mount selbst und keinen Root. Zulässig sind nur diese beiden Rollenfolgen:

- `[Muzzle]` für `Mount → MUZZLE`,
- `[Yaw, Pitch, Muzzle]` für `Mount → YAW → PITCH → MUZZLE`.

Leere Ketten, zwei Knoten, mehr als drei Knoten, jede andere Rollenfolge sowie jede Root-/Mount-Wiederholung werden mit einem definierten `GeometryError` abgelehnt. Die reale Namens- und Hierarchieklassifikation ist ein späteres Asset-Paket.

## 5. Eindeutige Auswertungsvorschrift

Die Kette startet ausnahmslos mit:

```text
t = (0,0,0)
R = I
```

Für jeden direkten Kindknoten `(b_i,R_i)` in der übergebenen Reihenfolge gilt:

```text
t' = t + R * b_i
R' = R * R_i
```

Danach:

```text
m_ship = mount.position + mount.rotation * t
R_ship = mount.rotation * R

m_world = owner.position + owner.rotation * m_ship
d_world = owner.rotation * R_ship * (-Z)
```

`owner.rotation * R_ship` wird als `R_world` bezeichnet. Richtungen werden nicht nachträglich normalisiert; in dieser exakten Domäne bleibt `-Z` exakt normiert.

Alle Positionsrechnungen verwenden `DVec3`. f32-Eingaben werden vor der ersten Rechnung exakt nach f64 gecastet. Da Owner, Mount und höchstens drei Knoten endliche f32-Werte besitzen und alle Rotationskoeffizienten exakt `-1`, `0` oder `1` sind, bleibt die Summe in f64 endlich. Das Ergebnis wird dennoch auf Endlichkeit geprüft; ein nicht endliches Ergebnis ist ein `GeometryError`, kein stiller Fallback.

## 6. Fehlermodell

`GeometryError` unterscheidet mindestens:

- `InvalidRotation`,
- `NonFiniteInput`,
- `InvalidScale`,
- `InvalidChainLength`,
- `InvalidNodeSequence`,
- `RootOrMountNodeNotAllowed`,
- `NonFiniteOutput`.

Es gibt kein `Unresolved`-Ergebnis in diesem engen Paket: Entweder liegen die Eingaben vollständig in der definierten Domäne und das Ergebnis ist berechenbar, oder die Eingabe wird mit einem benannten Fehler abgelehnt. `Unresolved` wird erst für spätere numerische Grenzdomänen benötigt.

## 7. Verbindliche Tests

Die neue Testdatei definiert alle Fixtures selbst. Das Orakel verwendet unabhängige rationale beziehungsweise f64-kartesische Rechnung ohne Produktionshelper.

1. **Rotationen:** alle 24 zulässigen Matrizen, Determinante +1, Fixed-Identität und Ablehnung paralleler/nicht kardinaler Achsen.
2. **Komposition:** nicht kommutierende Mount-/Knotenrotationen mit kartesisch von Hand berechneten Erwartungswerten.
3. **Direkte Kette:** ein Muzzle-Knoten mit Owner-/Mount-/Knoten-Translationen.
4. **Artikulierte Kette:** YAW/PITCH/MUZZLE mit nicht kommutierenden Rotationen und Translationen.
5. **Negativfälle:** Root-Knoten, Mount-Wiederholung, leere Kette, zwei Knoten, mehr als drei Knoten, `scale != ONE`, nicht endliche Eingaben und ungültige Rotationen.
6. **Bestandsschutz:** Diff-/Statusreview durch den Leitagenten; die Unit-Testdatei allein beweist nicht, dass andere Dateien unverändert blieben.

Nach der Implementierung sind `cargo fmt --all -- --check`, der fokussierte Test `muzzle_contract_v0` und Clippy für dieses Target auszuführen. Der Leitagenten führt danach den vollständigen Workspace-Lauf aus.

## 8. Ausdrückliche Folgepakete

- **Ray:** erst mit normalisierter Richtung, definiertem Rückgabetyp, abgeleiteter Endlichkeitsprüfung und rationalen Grenzfällen.
- **Swept:** erst mit eindeutigem World-Unit- oder Fraktionsmodell, face-parallelen Regeln, rohem versus akzeptiertem `min_t`-Intervall und Start-inside-Fällen.
- **G1:** Zielakquisition, Aim-Epochen, Binding, Delivery und öffentlicher 60-Hz-`step`.
- **G2/V2:** reale GLB-/Root-Hierarchien, Coverage, Mesh, Viewer, Persistenz und Produktivrollout mit gesonderten Asset-/Save-Diffs.

Dieses Dokument beansprucht keine Erledigung der ursprünglichen B01–B10 oder aller R-01…R-11. Es definiert nur das erste kleine TRS-Paket. Bestands-Fixtures, Assertions, Goldens und die Sicherheitskonstanten `0.35`, `0.25`, `1e-8` bleiben unverändert. Es gibt keine Commit-, Push-, Tag- oder Release-Freigabe.

## 9. Implementierungs- und Prüfvermerk am 02.01.2027

Das enge TRS-Teilpaket ist in `crates/simulation/src/muzzle_contract_v0.rs` und `crates/simulation/tests/muzzle_contract_v0.rs` umgesetzt; `crates/simulation/src/lib.rs` enthält netto nur die zusätzliche Moduldeklaration. Die unabhängige statische Review `trs-review` ergab **GO ohne konkreten Defekt im engen Vertrag**. Sie bewertete insbesondere alle 24 Rotationen, die Transformationsreihenfolge, die f32→f64-Kette, die Fehlerpriorität und das unabhängige Matrixorakel.

Der Leitagent wiederholte anschließend:

- `cargo test -p navpoint-simulation --locked --test muzzle_contract_v0`: **14 bestanden, 0 fehlgeschlagen**;
- `cargo clippy -p navpoint-simulation --locked --test muzzle_contract_v0 -- -D warnings`: Exit 0;
- `rustfmt --edition 2024 --check` nur für die beiden neuen TRS-Dateien: Exit 0;
- `cargo fmt --all -- --check` und `git diff --check` im anschließenden gemeinsamen Working Tree: jeweils Exit 0.

Rot-/Grün- und Parent-Logs liegen während der Ausführung unter `/tmp/navpoint-trs-v0/`; der Rot-Nachweis vor der Implementierung endete mit 0/14 bestandenen Tests, der finale Parent-Lauf mit 14/14. Ein vollständiger Workspace-Build-/Testlauf nach dieser Implementierung steht noch aus. Die optionalen Review-Anmerkungen zu einer wörtlich zusätzlichen externen Fixture und weiteren Negativfalltests sind keine festgestellten Implementierungsdefekte. Aus diesem reinen Geometriepaket folgen weiterhin weder `runtime_verified` noch eine Binding-, Asset-, Save- oder Produktivfreigabe.
