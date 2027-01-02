# Status

Stand: 02.01.2027. Diese Datei wird nach jedem abgeschlossenen Schritt nachgeführt. Branch: `devel`.

## In Arbeit

- **Turret-Coverage und MUZZLE-Vertrag – vollständige technische Ausführung beauftragt:** Der Nutzer hat am 02.01.2027 alle technischen Phasen einschließlich reduced V0, synthetischem `N=P=1`-Pilot, realem Polier-PD-Pilot und V2 freigegeben. Verbindlich sind die [Ausführungsmatrix](docs/turret-execution-matrix.md) und seine Präzisierungen: Türme ab L auf Ober-/Unterseite, optional seitlich bei größeren Schiffen, Sperber ausgenommen, Polier nur PD, Holk gesondert und kein Eigenschuss/Eigentreffer. Konkrete Asset- und Save-Migrationsdiffs werden vor Ausführung gesondert vorgelegt. Phase 0 ist auf `48994ad` unabhängig bestätigt: fokussiert 43/21/3/7, Workspace 82 Suiten mit 848 bestandenen Tests, 0 Fehlschlägen und 2 ignorierten Tests sowie Format, Build, Clippy und Diff-Check jeweils Exit 0. Nach neuer ausdrücklicher Nutzerentscheidung wird nach jedem grün unabhängig reviewten und vollständig workspace-geprüften großen Schritt direkt auf `devel` committed und `origin/devel` gepusht; Tags und Releases bleiben gesondert freizugeben. Der alte volle V1-Entwurf und die konkreten Galeone-Geometriebefunde bleiben NO-GO.

- **TRS-V0-Teilpaket abgeschlossen:** Die auf exakte kartesische Ketten `[Muzzle]` und `[Yaw, Pitch, Muzzle]` begrenzte reine Geometrie ist implementiert und von der unabhängigen Review `trs-review` ohne konkreten Defekt mit **GO** bewertet ([Vertrag und Evidenz](docs/turret-muzzle-contract-v0.md)). Der Leitagent bestätigte 14/14 fokussierte Tests, Clippy mit `-D warnings`, TRS-Formatprüfung sowie anschließend Gesamt-`cargo fmt --check` und `git diff --check`, jeweils Exit 0. Der ursprüngliche Reviewvertrags-Hash bleibt durch einen restaurierten Vergleich nachweisbar `ecda639fd7c83d0cfd5ca1f0582c05d006ecf67bbec97d853a04f9859f81035a`. Ray V0 ist inzwischen als eigenes Teilpaket eng begrenzt GO (siehe unten); Swept folgt separat. Binding, Delivery, `step`, Persistenz, Viewer und reale Assets sind weiter offen. Dies ist weder ein Gesamt-V0- noch ein Produktiv- oder `runtime_verified`-GO. Der anschließende vollständige Workspace-Lauf nach Root Phase A/B ist ebenfalls abgeschlossen: Build, **84 Test-Ergebnisblöcke mit 931 bestandenen Tests, 0 Fehlschlägen und 2 ignorierten**, Clippy mit `-D warnings`, Format und Diff-Check jeweils Exit 0 ([Log](/home/gerd/tmp/navpoint-post-phase-b-workspace.log), SHA-256 `775768958902776c57b962d4e925da1e2ecb58484c794eec9459d13779a6ec75`).

- **Root-Migration Phase A und Call-Migration Phase B abgeschlossen – jeweils nur eng begrenzt:** Die neue root-freie default-deny-API ist nach mehreren adversarialen Reviews einschließlich Rotationsklassifikation, AABB-/Ignored-Mount-Boundary, Budgets, Pol-Logik, `exact_mul` und Tamper-Snapshots von `root-certified-review-4` mit **GO nur für die dokumentierte Phase-A-API** bewertet. Anschließend wurden genau **16 Calls in 11 Tests** auf `measure_turret_intervals_certified` migriert; **42 externe alte API-Calls bleiben ausdrücklich Legacy**, einschließlich direct-f32-Parität, Root-Events, REVIEW-2/3, realer Klassen-Horizontalaufrufe, Sampling und aller 2.522-/72-Goldens. Es existieren keine Game-/Produktionsaufrufe außerhalb `turret_coverage.rs`; alte Wrapper bleiben Legacy. `phase-b-migration-review` bestätigt **GO nur für diese Call-Migration**, nicht für Produktivcoverage, Runtime, formalen Real-/libm-Beweis, den Gesamtplan oder die L-Oben-/Unten-Umsetzung. Unabhängig wiederholt: migrierte Suite 32/32, certified 38/38, Simulation-Lib 40/40, `ship_verification` 27/27, Runtime-Parität 3/3 sowie Clippy, Format und Diff-Check jeweils Exit 0. Alle 26 retained INTERVAL- und 28 certified Metrikzeilen sind byte-identisch; die beiden migrierten NUMERIC-Zeilen wechseln dokumentiert die Domäne bei unveränderten 864/384 Fällen. Die elf migrierten Tests sind vorhandene certified-Duplikate und bringen **keine neue Coverage**. Details und Evidence: [status-turret.md](status-turret.md) §30. Produktive Mounts, Assets und Saves bleiben unangetastet. Die Ray-V0-Implementierung ist nach test-first F1-Korrektur und neuer unabhängiger Review ebenfalls **nur eng begrenzt GO**; Details stehen im folgenden Aufzählungspunkt und in [status-turret.md](status-turret.md) §31.

- **Ray-V0-Teilpaket nach F1-Korrektur eng begrenzt GO:** Die reine statische Ray-/AABB-Geometrie ist in `muzzle_ray_v0.rs` mit unabhängigem rational/algebraischem Testorakel umgesetzt; ECS/`step`, Binding, Delivery, Swept, Viewer, Assets, Saves und produktive Mounts bleiben ausgeschlossen. Parent und Review bestätigen **19/19** Ray-Tests, **40/40** Simulation-Lib-Tests und die unveränderte Matrix **252 = G 231/I 5/D 16** mit 16 erlaubten konservativen `Unresolved`. Die erste Implementierungsreview fand mit `min_t=max_t=3` hinter rohem `[1,2]` einen echten `InvariantViolation`-Blocker statt `Miss`; vier Regressionstests waren davor rot (16/3), die minimale Containment-Korrektur und der Original-Gegenfall sind jetzt grün. Die fresh Review `ray-v0-implementation-review-2` bewertet die finalen Hashes mit **GO nur für Ray V0** ([Report](/home/gerd/tmp/navpoint-ray-implementation/review-2/final-review.md), SHA-256 `1d50ee169bb60a1b7d4586c92c550c7cf5566c37276c71cf36c8b66d1872d07d`). Der anschließende Workspace-Lauf ist grün: Format, Build, Test, Clippy und Diff-Check Exit 0, **85 Blöcke, 950 bestanden, 0 fehlgeschlagen, 2 ignoriert** ([Log](/home/gerd/tmp/navpoint-ray-implementation/parent/fix-1-workspace.log), SHA-256 `41e2224d20b8719c97ef94d0fe3a50dc3ce4ed62df228b815d4373f33e5d031a`). Details und Beweisgrenzen: [Ray-V0](docs/turret-muzzle-ray-v0.md) §13 und [status-turret.md](status-turret.md) §31. Das ist kein `runtime_verified`- oder Produktiv-GO.

### Historischer Stand 01.01.2027

- **Turret-Coverage und Mount-Neuverteilung:** Der Nutzer hat **„MUZZLE-Vertrag spezifizieren“** gewählt. Die eine ausdrücklich zu Ende geführte unabhängige Review ist abgeschlossen: **NO-GO für den vollen V1-Entwurf**, GO nur für eine überarbeitete reduzierte V0-Spezifikation und später einen synthetischen `N=P=1`-Piloten ([Review](docs/turret-muzzle-contract-review.md), [Entwurf](docs/turret-muzzle-contract-spec.md)). Eine V0-Umsetzung oder ein produktiver Rollout ist dadurch nicht beauftragt; Mount-, Arc-, Modell-, Asset- und Save-Migrationen bleiben gesondert freizugeben. Der Origin-Audit hat mit sechs Kontrollläufen gezeigt, dass schon nur `o → p` mit unveränderten Bestands-Tests exakt die sieben Failures erzeugt ([Audit](docs/turret-origin-review.md)). Der Working Tree bleibt auf dem restaurierten Vor-Origin-Stand; fokussierte Tests (43/21/3/7), vollständiger Workspace-Test, Workspace-Build und Clippy mit `-D warnings` sind grün. Galeone bleibt **NO-GO für T0–T3 und den gespiegelten T1** ([Messbericht](docs/turret-galeone-measurement.md)). Verbindlicher Stand: [status-turret.md](status-turret.md) §§16–24. **Der Nutzer hat Commit/Push des gesamten Turret-Stands auf `devel` ausdrücklich freigegeben; nach erfolgreichem Push ist der bestätigte Rechner-Shutdown vorgesehen.**

## Hier geht es weiter

Abläufe, Befehle und was je Schritt fertig sein muss: [docs/orders.md](docs/orders.md).

| Nr. | Schritt | Inhalt | Stand |
|---|---|---|---|
| – | Turret-/MUZZLE-Ausführungsplan | Phasen gemäß [Ausführungsmatrix](docs/turret-execution-matrix.md) | Phase 0, Anforderungsmatrix, TRS, Root-Phase A/B und Ray V0 jeweils eng begrenzt abgeschlossen; Swept sowie übrige 2D-/Runtime-/Safety- und Mount-/Asset-/Save-Gates offen |
| 6 | Befehle 4: Arbeit | Bauen (Baustellen stellen Lieferaufträge), Minen legen, Bergen. | freigegeben, nicht begonnen |
| – | Bedienung der Befehle | siehe „Später (beauftragt, zurückgestellt)“ | freigegeben, zurückgestellt |
| – | NPC-Händler als Frachter | braucht eine Station mit Frachtterminal in einem zweiten Sektor; Vorschlag: Handelsstation in AMBER | Entscheidung offen |

Die Befehle gelten auch für die eigenen Schiffe des Spielers. Alle Flüge und Befehle werden samt Fortschritt im Spielstand gespeichert und laufen nach dem Laden unverändert weiter.

## Später (beauftragt, zurückgestellt)

- Bedienung und Darstellung der neuen Befehle und des Gassammelns im Spiel (Tasten, Touch, Anzeige der Gaswolken). Bisher gibt es nur Regeln und Speicherung in der Simulation; im Spiel kann niemand einen Befehl geben.

## Später (noch nicht beauftragt)

- Credits, Preise, Kaufen und Verkaufen (`docs/trade-concept.md` §6 und §8.3)
- Förderschiffe für Eis, Silikat und Rohkristall samt Rohstoffbörse statt des festen Zuflusses
- Modul- und Reaktorpreise als Daten

## Erledigt seit den Waffen (30.12.2026–01.01.2027)

- **Turret-Coverage-Planung:** Der Read-only-Subagent `coverage-planner` hat Ist-Analyse, Optionen und einen schrittweisen Plan mit Abnahmekriterien geliefert. Kernempfehlung: erst Anforderungsmatrix und Runtime-Parität an bekannten Lücken, danach kontinuierliche 0°-Intervallmessung; keine Produktivänderung umgesetzt ([Plan](docs/turret-coverage.md#planung-und-empfehlung-read-only-subagent)).
- **Polier und Bau:** Vom Nutzer ausdrücklich als in Ordnung bestätigt („Polier sieht gut aus und Bau auch in Ordnung“). Die zuvor erfolgreichen Format-, Build-, Workspace-Test- und Clippy-Läufe sowie die zwei Code-Reviews bleiben als Nachweise dokumentiert.
- Kombinierte Turret-Coverage gemessen und dokumentiert: statische Union aller drehbaren Fassungen über 2.522 AABB-Rasterrichtungen je Klasse plus separate 0°-Union über 72 Azimute für alle 26 Klassen. Golden-Tests, unabhängige mathematische Review, Format, Workspace-Build, vollständiger Workspace-Test und Clippy sind erfolgreich. Die Werte zeigen keine lückenlose Vollkugelabdeckung; horizontale Ausnahmen sind Lotse 65/72, Holk 70/72, Polier 68/72 und Sperber 0/72 (ohne drehbare Fassung). Keine Balance-, Turmpositions- oder Produktiv-Feuerregeländerung ([Messung](docs/ship-verification.md)).
- Dokumentationsabgleich am 01.01.: Aktuelle Ist-Aussagen zu Holk-Start, F5/F9, Zufall, GLB-Runtime, Gas, Handel und Polier korrigiert; historische Test-, APK-, Snapshot- und Performance-Nachweise ausdrücklich getrennt. Abschließende Read-only-Review ohne Blocker; `trade_balance.py --check-doc` erfolgreich. Der destruktive Migrationsfehlerpfad ist oben als offener Punkt dokumentiert.
- Befehle 2: Frachtfahrt, Handel, Schürfen und Gas sammeln als Befehle, auch für eigene Schiffe, samt Speicherung ([docs/orders.md](docs/orders.md) §5b)
- Handel beim Andocken: Brett mit Bestand und Aufträgen (`F1`–`F4`, Touch), eigene Frachtaufträge vom Annehmen bis zur Lieferung, gestreuter Startbestand ([docs/orders.md](docs/orders.md) §7)
- Befehle 1 (Leitstelle, Fliege nach, Docke an, Warten) und Befehle 3 (Haltungen, Patrouille, Bewachen, Eskortieren, Angreifen, Flucht) in der Simulation, samt Speicherung ([docs/orders.md](docs/orders.md) §5a)
- Flüge in nicht geladenen Sektoren rechnen mit den Grenzen ihres Sektors
- Schilde werden gespeichert
- Auftragsbrett und sichtbare Frachter aller Größen mit Containertausch am Frachtterminal (NPC-Händler noch nicht als Frachter)
- Gas sammeln: Gaswolken und NPC-Sammler in der Simulation (Darstellung und Bedienung zurückgestellt)
- Wechselbare Reaktoren, höhere Hüllen, Stationstürme mit eigener Energie
- Trefferzufall für M- und L-Waffen gegen kleine Ziele
- Alle 26 Schiffe als Simulationsklassen, Material und Bauzeit je Schiff, Prüfung je Schiff ([Ergebnis](docs/ship-verification.md))
- Kleine Schiffe docken mit dem Bug über eine Harmonika-Brücke
- Neue Werft mit offenen Docks, Bauschiff Polier, große Baudrohne
- Bauen: Aufträge, Material, Traktorstrahlen, Auslieferung, Animation, Bedienfeld, Übernehmen und Umsteigen
- Balance: Deck-Türme 10° nach unten, schnellere und stärkere Punktverteidigung, 4 Täuschkörperwerfer am Amboss
- Handel: Konzept mit balancierten Rezepten, Güter und Rezepte in der Datenbank, laufende Stationsproduktion

## Offen und ungeprüft

- **Turret-Coverage:** Messung und Read-only-Planung/Empfehlung liegen vor ([Plan](docs/turret-coverage.md#planung-und-empfehlung-read-only-subagent)); die Umsetzung ist beauftragt und wird in [status-turret.md](status-turret.md) geführt. Die statische Messung bleibt ein 5°-AABB-Raster, kein Mesh-/Laufzeittest; 72/72 bei 0° beweist keine kontinuierliche 360°-Abdeckung. Die `p`-Implementierung ist geparkt und der historische Vor-Origin-Code wiederhergestellt, ohne die Nutzerentscheidung still zurückzunehmen. Alle technischen Phasen sind am 02.01.2027 ausdrücklich beauftragt; das enge TRS-Teilpaket ist abgeschlossen. Die Root-Migration Phase A/B ist dagegen eng begrenzt abgeschlossen ([status-turret.md](status-turret.md) §30). Offen sind die in der Ausführungsmatrix genannten Fachentscheidungen und Diff-Gates für Multi-Stroke/reale Polier-Aktivierung/Alt-Save-Migration sowie das noch offene Swept-Paket (Ray V0 ist dagegen nach §31 eng begrenzt abgeschlossen), echte 2D-Vollkugel- und Referenzmatrix, unabhängige Mehrschritt-Runtime-/PD-Nachweise sowie kontinuierliche Galeone-Triangle-/Dynamik-Sweeps. Sämtliche bisherigen Galeone-Kandidaten sind NO-GO ([Messbericht](docs/turret-galeone-measurement.md)). Vollkugel-Anforderungsmatrix, Save-/Generator-Parität und die Mount-Neuverteilung für L/XL/XXL einschließlich Polier sind nicht abgenommen.
- **Save/Migration:** Bei `PersistenceError::Migration` löscht der aktuelle F5-Pfad Content-, Save- und Infrastruktur-Datenbanken samt Sidecars, bevor er neu öffnet. Externe Backups sind nötig; eine datenerhaltende Migration und Wiederherstellung sind offen ([Details](docs/persistence.md) §5.12).
- **NPC-Händler** steuern noch die alten Prototyp-Stationen; als Frachter brauchen sie eine Station mit Frachtterminal in einem zweiten Sektor (Entscheidung zur Welt).
- **NPC-Kapseln** verschwinden beim Sektorwechsel; sie werden nicht mit dem Sektor verpackt.
- **Händler ohne Befehl** steuern weiter die Stationsmitte an, nicht den Anflugpunkt der Leitstelle.
- **Auftragsbrett:** Frachter lassen nicht dringende Aufträge `300 s` für den Spieler liegen; der Wert ist gesetzt, nicht im Spiel erprobt. Lohn gibt es noch keinen.
- **Befehligte Schiffe** bekommen Frachtaufträge nur in Sektoren mit Frachtern. Die erste Frachtfahrt einer Klasse, die kein Frachter ist, kann etwa 0,5 s stocken; beim Verdrahten der Bedienung die Halteplätze dieser Klassen vorberechnen.
- **Geladener Spielerauftrag** hat keine Frist: Bleibt der Container liegen, bestellt der Empfänger erst nach `F4` neu.
- **Frachter** geben einen Containertausch nach 3 Minuten auf, wenn ein Schiff im Weg steht.
- **Im Spiel von Hand erprobt:** Polier und Bau sind vom Nutzer ausdrücklich als in Ordnung bestätigt. Die übrigen neuen Schritte und Schiffsfunktionen sowie nicht ausdrücklich bestätigte Detailprüfungen bleiben manuell offen. Headless-/Workspace-Tests und frühere Bildschirmfotos ersetzen diese Abnahme nicht.
- **Android:** seit diesen Änderungen kein APK gebaut und nichts auf dem Gerät geprüft.
- **Kompatible alte Spielstände** laden, bekommen aber weder Polier noch Baumaterial noch die neuen Schürfer. Der destruktive Migrationsfehlerpfad oben ist davon ausgenommen; nicht kompatible Stände werden nicht still migriert.
- **`Tab`** (Testtaste) entfernt das gesteuerte Schiff, auch ein übernommenes.
- **Bauanimation:** Drohnen aus der Ferne kaum sichtbar; große Drohnen tragen eine flache Platte statt des Bauteils.
- **Punktverteidigung:** Am langen Amboss kann eine Rakete das andere Rumpfende treffen, bevor sie in Reichweite ist.
- **Alte Turm-Modelle** unter `assets/runtime/reference/` haben keinen Generator; ob sie weg sollen, ist nicht entschieden.
- **`CLAUDE.md`** beschreibt den Stand der Waffen und Türme nicht mehr richtig.

## Angenommen, änderbar

- Fehlende Rohstoffe fließen den Stationen ohne Quelle zu.
- Die Handelsstation ist nur Endknoten (der Planet verbraucht), kein allgemeiner Markt.
- Weitere Annahmen zum Handel: `docs/trade-concept.md` §9.
