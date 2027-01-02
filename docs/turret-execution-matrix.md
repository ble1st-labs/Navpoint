# Ausführungsmatrix Turret-Coverage und MUZZLE-Vertrag

Stand: 2027-01-02 (UTC). Branch: `devel`, Ausgangscommit `48994ad3e8132a9e3d64ef38614754e3b2870a07`.

Diese Matrix hält den Nutzerauftrag „arbeite den Plan komplett ab“ und die anschließend präzisierten Fachentscheidungen fest. Sie ersetzt weder `AGENTS.md` noch `STATUS.md`; technische Ist-Aussagen werden an Code und ausgeführten Tests gemessen.

## 1. Freigabe und Grenzen

- Freigegeben sind alle technischen Phasen einschließlich reduced V0, synthetischem `N=P=1`-Pilot, realem Polier-PD-Pilot und V2.
- Konkrete **Asset- und Save-Migrationsdiffs werden vor ihrer Ausführung gesondert vorgelegt**. Das schließt Quelldateien, generierte Ausgaben, Manifeste, Hashes und Restore-/Inactive-Pfade ein.
- **Delivery-Rhythmus nach neuer ausdrücklicher Nutzerentscheidung:** Nach jedem großen Schritt wird erst die unabhängige Review und der vollständige Workspace-Lauf grün abgewartet; danach wird direkt auf `devel` committed und `origin/devel` gepusht. Tags und Releases bleiben gesondert freizugeben. Vor jedem Push wird der Remote-Stand erneut geprüft.
- Die allgemeine Phasenfreigabe beseitigt keine konkrete Geometrie- oder Numerikblockade. Galeone bleibt bis zu neuen kontinuierlichen Mesh-/Dynamiknachweisen NO-GO.
- Bestehende Fixtures, Assertions und 2.522-/72-Goldens bleiben als Legacy-Nachweis unverändert. Sicherheitskonstanten `0.35`, `0.25` und `1e-8` bleiben unverändert.

## 2. Nachweisstand Phase 0

Am Ausgangscommit wurden unabhängig ausgeführt:

- `weapon_behaviour`: 43/43 bestanden,
- `turret_intervals`: 21/21 bestanden,
- `turret_runtime_parity`: 3/3 bestanden,
- `ship_verification combined`: 7/7 bestanden,
- vollständiger Workspace-Test: **82 Suiten, 848 bestanden, 0 fehlgeschlagen, 2 ignoriert**,
- `cargo fmt --all -- --check`, `cargo build --workspace --locked`, Clippy mit `-D warnings` und `git diff --check`: jeweils Exit 0.

Das vollständige Log liegt während der Ausführung unter `/tmp/navpoint-plan-phase0.log`, SHA-256 `324a69a86fa7245ae4520d3cee2f5e8e8c78af25c1642e3577af8db4be158e6d`, und endet mit `PHASE0_OK`. Die 74 fokussierten und 848 Workspace-Testausführungen werden nicht als 922 eindeutige Tests ausgegeben.

## 3. Verbindliche Fachanforderungen

| ID | Anforderung | Abnahme und Beweisgrenze |
|---|---|---|
| R-01 | Ab Schiffsklasse **L** sind Türme auf **Ober- und Unterseite** vorzusehen. | Eine datengetriebene Oberflächenmatrix führt jede erforderliche Klasse und jeden tatsächlichen Mount. Jeder vorhandene rotierende Mount wird gemessen; fehlende Pflichtmounts oder ungemessene Mounts sind Blocker. |
| R-02 | Bei größeren Schiffen sind **zwei seitliche Türme optional** vorgesehen; zusätzliche Türme sind zulässig. | Optionale Seitenmounts werden nicht pauschal für jede Klasse erzwungen. Jeder tatsächlich vorhandene oder neu hinzukommende Seitenmount geht in dieselbe Coverage- und Safety-Matrix ein. Neue Positionen brauchen Mesh-/Clearance-Nachweis und Diff-Vorlage. |
| R-03 | Neue Ober-, Unter- und Seiten-Türme werden ausdrücklich in Tests und Coverage einbezogen. | Die Required-IDs sind Teilmenge der Messmatrix; zusätzlich bleibt eine Vollständigkeitsprüfung vorhanden, die jeden tatsächlichen rotierenden Mount erfasst. Ordinalpräfixe und Bestands-IDs bleiben stabil. |
| R-04 | **Sperber ausnehmen.** | Sperber wird nicht in die rotierende Turret-Union aufgenommen. Fixed-Forward-Verhalten und No-Fire-Selbstschutz werden separat geprüft. |
| R-05 | **Polier nur PD.** | Die Abnahme erfolgt über anfliegende Raketen und Interception, nicht über die normale Schiffsziel-Union. Eine rohe diagnostische Union darf weiter ausgegeben werden, ist aber keine Polier-Abnahme. |
| R-06 | **Holk gesondert prüfen.** | Manuelle Legacy-Frames und `±X`-Mounts werden von generierten Mounts getrennt behandelt. Standard-Loadout und explizite Referenzbestückung bleiben getrennte Fälle; alle vorhandenen Holk-Mounts werden gemessen. |
| R-07 | Schiffe dürfen **nicht durch sich selbst schießen oder sich selbst treffen**. | Direktes Selbstziel wird abgelehnt. Jeder emittierte Strahl und jedes fortbewegte Projektilsegment wird unabhängig gegen die eigene Hülle geprüft. Schon ein Eigentreffer ist ein Blocker; keine Fixture- oder Assertionmigration zur Grünen. **Aktuell Unresolved:** Die Swept-Own-Hull-Prüfung für alle Projektilsegmente und ihre Integration sind noch nicht implementiert; bis dahin besteht kein produktives Safety-Gate. |
| R-08 | Beweisarten bleiben getrennt. | Diskretes AABB-Raster, kontinuierliche Intervalle, öffentlicher 60-Hz-`step`, statische GLB-/Mesh-Messung, gerenderte Laufzeit und Gerätetest werden getrennt ausgewiesen. `Unresolved` zählt nie als `Covered`; aus statischen Nachweisen folgt kein `runtime_verified`. |
| R-09 | MUZZLE wird stufenweise eingeführt. | V0 enthält nur Spezifikation und reine Geometrie. Der Pilot verwendet ausschließlich testseitige Bindings mit `N=P=1` und einem `PendingShot`. Fehlendes Binding bedeutet Legacy; vorhandenes ungültiges Binding bedeutet No-Fire. Keine SQL-, Viewer- oder produktiven Mount-Bindings im Piloten. |
| R-10 | Asset- und Save-Änderungen bleiben diff-gesteuert. | Vor der Ausführung werden semantischer Diff, Dateiliste, Binär-/Manifest-Hashes, Content-Hash-Auswirkung und Restore-/Inactive-/Stowed-Pfade vorgelegt. |
| R-11 | Bestehende Sicherheitsgrenzen bleiben verbindlich. | `SELF_OCCLUSION_MIN_T=0.35`, `SELF_OCCLUSION_INFLATION=0.25` und Parallel-Epsilon `1e-8` werden nicht zur Coverage-Verbesserung verändert. |

## 4. Mess- und Rollenmatrix

1. **Bestandsdiagnostik:** Die vorhandenen 2.522 Richtungen und 72 horizontalen Samples bleiben unveränderte historische Vergleichswerte.
2. **Pflichtmatrix:** Für L/XL/XXL werden Ober- und Unterseite sowie jeder tatsächlich vorhandene optionale Seitenmount erfasst. Zusätzliche Mounts vergrößern die Matrix, ohne Bestands-IDs zu verändern.
3. **Konfigurationsmatrix:** Standard-Loadout und theoretische Mount-/Waffenkombinationen werden getrennt ausgewiesen. Referenzfälle nennen Waffe, Zielklasse, `R`, Muzzle, tatsächliche Distanz und `arc_for(weapon)`.
4. **Rollenausnahmen:** Sperber, Polier-PD und Holk erhalten eigene Abnahmepfade statt stiller Filter in der Rohmessung.
5. **Safety-Matrix:** Für jeden Fall werden geprüfter Okklusionsstrahl, tatsächlich emittierter Strahl und fortbewegte Projektile gegen dieselbe vertragspezifische Muzzle-Quelle und eigene Hülle geprüft.

## 5. Noch zu entscheidende spätere Gates

Diese Punkte werden nicht still durch die allgemeine Phasenfreigabe beantwortet:

- konkrete Klassen und Positionen zusätzlicher optionaler Seitenmounts,
- Multi-Stroke-Semantik: atomar versus Teilsalve, Parallelrichtung versus Konvergenz und Nahbereichsbalance,
- Minen-`+Z`-Drop-, Clearance- und Okklusionsvertrag,
- Sustained-Beam-Verhalten: tracken, einfrieren oder abbrechen,
- Serial-Zugehörigkeit zu Mount oder Waffeninstanz über Active/Inactive/Stowed und Waffenwechsel,
- akzeptierter logischer PD-Emitter versus sichtbare drei Barrel-Enden,
- reale Pitch-/Asset-Erweiterung und automatischer Alt-Save-V1-Migrationsumfang.

Die zugehörigen Diffs und Messdaten werden vor der jeweiligen Umsetzung vorgelegt.

## 6. Arbeitsreihenfolge und Dateizuständigkeit

1. Baseline und diese Matrix,
2. unabhängige Safety-/Validator-Regressionen, Coverage-Intervallen und Runtime-Nachweise,
3. reduced V0 und reine Geometrie,
4. synthetischer `N=P=1`-Pilot,
5. reale Asset-/Polier-Messungen und Diff-Vorlage,
6. V2 erst mit den jeweils konkret freigegebenen Fachentscheidungen und Diffs.

Gemeinsam genutzte Dateien wie `weapon_geometry.rs`, `turret_coverage.rs`, `turrets.rs`, `lib.rs::step`, Persistenzdateien und `STATUS.md` werden sequenziell oder nach einem vorher festgelegten gemeinsamen Vertrag bearbeitet. Generierte Schiffdaten werden nicht manuell editiert.

## 7. Aktueller Nachweisstand nach Root-Phase A/B

- **Root-Phase A:** `root-certified-review-4` vergibt **GO nur für die eng dokumentierte root-freie default-deny-API** ([Report](/home/gerd/tmp/navpoint-root-certified-review-4/final-review.md)). Source-SHA-256 `b8dfb5cafdb3ee4c73f7fbb62ebc6bb3bb7b499709cf25062e7d6e5d35252bec`, certified Tests `e613cf8d3d54a6cab1259c6561a2d5d9031db2ecc14b48374f98291c4e170416`.
- **Call-Migration Phase B:** Exakt **16 Calls in 11 Tests** wurden auf `measure_turret_intervals_certified` umgestellt; **42 externe alte API-Calls bleiben Legacy**. `phase-b-migration-review` bestätigt **GO nur für diese Migration** ([Report](/home/gerd/tmp/navpoint-phase-b-review/final-review.md)). Migrierte Testdatei-SHA-256 `3c1a262d1f15b1d36b63f28f86a3159193fc4f7363412519e14051773a8dec37`.
- Unabhängig bestätigt sind 32/32 migrierte Intervall-Tests, 38/38 certified Tests, 40/40 Simulation-Lib-Tests, 27/27 `ship_verification`, 3/3 Runtime-Parität sowie Clippy, Format und Diff-Check. Alle 26 retained INTERVAL- und 28 certified Metrikzeilen sind byte-identisch. Die beiden migrierten NUMERIC-Zeilen wechseln dokumentiert die Domäne bei unveränderten 864/384 Reports; Assertions, Fixtures, Oracles, 24+24 Fälle und 2.522-/72-Goldens wurden nicht geändert.
- Der anschließende vollständige Workspace-Lauf ist ebenfalls grün: Build, **84 Test-Ergebnisblöcke mit 931 bestandenen Tests, 0 Fehlschlägen und 2 ignorierten**, Clippy mit `-D warnings`, Format und Diff-Check jeweils Exit 0 ([Log](/home/gerd/tmp/navpoint-post-phase-b-workspace.log), SHA-256 `775768958902776c57b962d4e925da1e2ecb58484c794eec9459d13779a6ec75`).
- Die elf migrierten Tests sind certified-Duplikate und bringen **keine neue Coverage**. Direct-f32-Parität, Root-Events, REVIEW-2/3, reale Horizontalaufrufe und Sampling bleiben Legacy. Alte Wrapper werden nicht umgeleitet; es gibt keine Game-/Produktionsaufrufe außerhalb `turret_coverage.rs`.
- **Weiter offen:** Swept (Ray V0 ist jetzt in §8 eng begrenzt abgeschlossen), echte 2D-Vollkugel-/Referenzmatrix, unabhängige Mehrschritt-Runtime-/PD- und übrige Safety-Nachweise, synthetischer Pilot, reale Polier-/Asset-/Save-Diffs und V2. Das durable Ziel „Plan vollendet und Türme oben und unten ab Schiffsklasse L“ bleibt aktiv; **R-01 ist damit nicht als umgesetzt abgehakt**. Produktive Mounts, Assets und Saves bleiben bis zu ihren konkreten Diff-Gates unverändert.

## 8. Aktueller Nachweisstand nach Ray V0

- **Implementierung:** Neu sind `crates/simulation/src/muzzle_ray_v0.rs` (SHA-256 `6b8f45088d4654a5f20e97db87c860f4f0adbef1835e7e5e2b780712eab50da3`) und `crates/simulation/tests/muzzle_ray_v0.rs` (SHA-256 `60b9b2427023ed0f94df156529559fb8dbe95b0fd8bffdd57628fc11cd37681e`); `lib.rs` erhielt netto genau `pub mod muzzle_ray_v0;`. Öffentliche `t`-Werte bleiben World Units, rohe `q`-Slabs werden erst mit `t=q*N` umgerechnet und danach akzeptiert. Es gibt keine ECS/`step`-, Binding-, Delivery-, Save-, Viewer-, Generator-, Asset- oder produktive Mount-Integration.
- **Review und F1:** Die erste unabhängige Implementierungsreview sprach wegen eines reproduzierten Equal-Bound-Fehlers **NO-GO** aus. Vier Regressionstests waren vor der minimalen Korrektur mit 16 bestanden/3 fehlgeschlagen rot. Die fresh Review `ray-v0-implementation-review-2` schloss F1 und bewertet die finalen Hashes mit **GO nur für Ray V0** ([Report](/home/gerd/tmp/navpoint-ray-implementation/review-2/final-review.md), SHA-256 `1d50ee169bb60a1b7d4586c92c550c7cf5566c37276c71cf36c8b66d1872d07d`). Sie prüfte unter anderem 19/19 Ray-Tests, 40/40 Lib-Tests, die 252 Pflichtmutationen, beide Tangenzmutationen, 48.000 Prior-Seed- und 7.633 neue adversarielle Fälle, 25.000 Arbitrary-Bit-Abfragen und 4.193 Orakel-Vektoren ohne neuen Blocker. Das ist kein erschöpfender Formalbeweis.
- **Workspace:** Der anschließende vollständige Parent-Lauf ist grün: Format, Build, Test, Clippy mit `-D warnings` und Diff-Check jeweils Exit 0; **85 Test-Ergebnisblöcke (82 Running + 3 Doc-tests), 950 bestanden, 0 fehlgeschlagen, 2 ignoriert, 0 measured** ([Log](/home/gerd/tmp/navpoint-ray-implementation/parent/fix-1-workspace.log), SHA-256 `41e2224d20b8719c97ef94d0fe3a50dc3ce4ed62df228b815d4373f33e5d031a`).
- **Grenzen und nächster Schritt:** `Unresolved`/Error werden niemals zu `Clear`, `Covered` oder Nichtkontakt. Aus dem statischen Headless-GO folgt kein `runtime_verified` und keine produktive Schussfreigabe. **Swept wird als nächstes eigenes Spezifikations-/Implementierungspaket mit konsistentem Parametermodell, Face-parallel-Regeln, rohem versus akzeptiertem `min_t`, Start-inside, Tangency, Nullsegmenten und Moving-Owner-Integration separat reviewt.** Danach bleiben Safety-Nachweise und der synthetische `N=P=1`-Pilot mit eigenen Gates an der Reihe; R-01 bis R-11 werden nicht still als erfüllt umgedeutet.
