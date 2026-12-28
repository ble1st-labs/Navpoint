# Montagsfindings: Bewertung aller 33 Schiffe (Design, 90°-Seitenturrets & Rettungskapseln)

- **Datum:** 2026-12-28
- **Basis:** Vollständige Auswertung der 33 Schiffs-Manifeste (`assets/manifest.d/*/manifest.json`), Job-Definitionen (`scripts/blender/jobs/`), Simulationsdefinitionen (`crates/simulation/src/definitions.rs`) sowie visuelle Sichtung aller 33 `*.three_quarter.png`-Previews (`assets/previews/`).
- **Umsetzungsstand (2026-12-28):** Alle P0-, P1- und P2-Maßnahmen wurden vollständig umgesetzt:
  - **Simulation & App:** `HardpointDefinition::local_up`, `hardpoint_frame_basis`, 90°-Seitenturrets (`±X`) am Piloten `HAULER_HARDPOINTS` (`1× +Y + 2× ±X`), `SCOUT_SELF_OCCLUSION`-Heckfinne, `mount_rest_rotation` in `crates/game/src/hardpoint_view.rs` & `weapon_assets.rs`, Headless-Tests bestanden.
  - **Blender-Assets (13 aktualisierte Gruppen):** Alle 4 P0-Kapselbugs behoben (`22 Salve`, `26 Landungsfalke`, `07 Karawane`, `ship.m2.standard`), 90°-`±X`-Seitenturrets auf allen 13 Zielschiffen (`25`, `26`, `27`, `28`, `15`, `16`, `17`, `07`, `23`, `24`, `29`, `02`, `ship.m2.hauler`), seitliche `±X`-Rettungskapselbuchten auf allen 10 Zielschiffen (`25` mit 100 % freiem Flugdeck, `26` mit 6× large, `27`, `28`, `15`, `17`, `07`, `02` mit 4× medium, `ship.m2.hauler`, `23`), dunkle Militär-Kapselvariante (`dark_steel`) auf allen Kampfschiffen sowie alle P2-Sichtfeld-/Design-Verbesserungen (`01`, `03`, `05`, `08`, `10`, `12`, `14`, `16`, `27`, `30`).
  - **Offen (P3):** Multi-Pod-Simulation (`EscapePodBay`-Liste) in `crates/simulation` sowie formale `visual-review.json`/Repro-Gates.

---

## 1. Kurzfazit (TL;DR)

1. **Rettungskapseln (Anzahl):** In den Blender-Assets und Manifesten sind bereits gestaffelte Mehrfach-Kapseln (`1×` bis `6×`, immer `Plätze ≥ Max. Crew`) verbaut. **Vier konkrete Placement-/Design-Bugs** wurden jedoch in den Previews entdeckt:
   - **`22 Salve`**: Ein grauer Querbalken schneidet direkt durch die Rettungskapsel.
   - **`26 Landungsfalke`**: Schwarze Deckschienen laufen direkt durch die beiden vorderen Rettungskapseln (`escape_capsule_3/4`).
   - **`07 Karawane`**: Längs-Rohrleitungen/Schienen laufen durch die beiden Kapsel-Buchten auf dem Vordeck.
   - **`ship.m2.standard`**: Hinter der eigentlichen Brücke sitzt eine separate Mini-Cockpit-Kapsel mit blauem Visier, die wie ein zweites Cockpit wirkt.
2. **90°-Seitenturrets (`±X`):** Bisher sind **alle** Turrets der gesamten Flotte aufrecht auf `+Y` montiert (`local_direction = [0, 0, -1]`, Drehachse `Y`). Elf größere Schiffe haben zwar seitlich positionierte `+Y`-Flanken-Sponsons, aber **keinen einzigen um 90° nach `±X` gekippten Bordwand-Turm**. Dadurch haben alle großen, trägen Schiffe derzeit einen **komplett ungeschützten Bauch (`-Y`)**.
3. **Empfehlung 90°-Seitenturrets:** Echte 90°-Bordwand-Turrets (`mount_up = ±X`, Drehachse horizontal aus der Bordwand) sollten bei **12 Schiffen** (allen Trägern, Zerstörern, Fregatten, großen Frachtern/Tankern sowie `29 Minengeleit` und optional `02 Reparaturwerft`) eingeführt werden. Sie schließen die komplette untere Halbkugel (`-Y`), **ohne** die flache, landefähige Unterseite zu verletzen.
4. **Sichtfeld-/Aufbauten-Blocker:** Bei mehreren Mittelschiffen blockieren hohe Mittelaufbauten (Kranbügel bei `08 Kontor`, Portal-Gantry bei `01 Werft`, Sensor-Querbrücke bei `10 Vermessungsstern`, hoher gelber Dachcontainer bei `14 Allrounder`, Rückenfinne bei `16 Tiefenjäger`) die Schusslinien zwischen Bug- und Heck-Turm erheblich.

---

## 2. Systemempfehlung: 90°-Seitliche Bordwand-Turrets (`±X`)

### 2.1 Warum 90°-Seitenturrets das `-Y`-Problem sauber lösen

- Die Architekturregel **„flache landefähige Unterseite, keine ventralen (`-Y`) Hardpoints“** bleibt uneingeschränkt gültig.
- Ein auf `+Y` montierter Turm (selbst auf einem weit außen liegenden Sponson) hat mit `min_pitch = 0.0` eine **100 % tote untere Halbkugel (`-Y`)**. Bei wendigen kleinen Schiffen ist das taktisch gewollt (Rollen ins Feuerfeld); bei 150–265 u langen Großkampfschiffen, Frachtern und Trägern ist ein ungeschützter Bauch jedoch eine massive Schwachstelle.
- Ein **90° seitlich aus der Bordwand montierter Turm** (`mount_up = -X` auf Backbord, `mount_up = +X` auf Steuerbord) mit `min_pitch = 0.0` überstreicht mit voller 360°-Drehung um `±X` die **gesamte jeweilige Seiten-Hemisphäre**: nach vorn (`-Z`), achtern (`+Z`), **oben (`+Y`) UND unten (`-Y`)**!
- Ein Paar (`1× -X` + `1× +X`) schließt damit den kompletten Bauch unter dem Rumpf, während der Turm selbst sicher auf halber Rumpfhöhe (mit ≥ 2–4 u Bodenfreiheit über der `-Y`-Landeebene) sitzt.

### 2.2 Verbindliche Zuordnungsregel nach Schiffsklasse

| Kategorie | Empfohlene Doktrin | Begründung |
|---|---|---|
| **Klein (`1.0×`, `0–1T`)**: Scout, Standard, `04–06`, `09 Kurier` | **Rein dorsal (`+Y`)** | Wendig genug zum Rollen; 1T seitlich würde eine Seite blind lassen. |
| **Korvetten & Kanonenboote (`1.6×`, `1–2T`)**: `18–22` | **Rein dorsal (`+Y`)** | Noch wendig; bei `1T` oder `2T` schützt dorsal die ganze Oberseite ohne tote Mittellinie. |
| **Spezialfall `13 Wechselwerk` (`1.6×`, `4E`)** | **Rein dorsal (`+Y`) auf Außenholmen** | Die 4 External-Plätze müssen im Fest-Modus (`4F`) nach `-Z` zeigen; feste Bordwand-Montage würde das Wechsel-Konzept stören. |
| **Mittel (`2.2×`, `2T`)**: `01`, `03`, `08`, `10`, `11 Schürfer`, `12`, `14`, `30` | **Rein dorsal (`+Y`)** | Bei nur `2T` bietet Bug+Heck dorsal die beste Balance (nach Beseitigung von Sichtblockern). |
| **Mittel (`2.2×`, `3–4T`)**: `02 Reparaturwerft`, `29 Minengeleit` | **Misch-Doktrin (`+Y` + `±X`)** | `02` (`1× +Y` + `2× ±X`) und `29` (`2× +Y` + `2× ±X`) arbeiten stationär/langsam über Wracks bzw. Minenfeldern und brauchen Bauchschutz. |
| **Groß (`2.6×–2.7×`, `3–6T`)**: Hauler, `07`, `15–17`, `23–24` | **Misch-Doktrin (`+Y` + `±X`)** | Träge `160–185 u`-Rümpfe; 2× bis 4× `±X`-Kasematten decken Flanken & Bauch komplett ab. |
| **Capital – Zerstörer (`3.0×`, `6–8T`)**: `27`, `28` | **Misch-Doktrin (`+Y` + `±X`)** | `27 Luftschild`: `4× +Y` + `4× ±X` (sphärische Flak-Kuppel). `28 Sturmgeleit`: `4× +Y` + `2× ±X`. |
| **Capital – Träger (`3.0×`, `6–8T`)**: `25`, `26` | **Schwerpunkt `±X` (`6–8T`)** | `25 Kronenträger`: **alle `8× ±X`** unter dem Flugdeck-Rand (behebt den aktuellen Flugdeck-Überhang-Konflikt komplett!). `26 Landungsfalke`: `2× +Y` + `4× ±X`. |

### 2.3 Technische Voraussetzungen für die spätere Umsetzung (Simulation & Blender)

- **Simulation (`crates/simulation`):**
  - `HardpointDefinition` um `mount_up: Vec3` erweitern (Standard `Vec3::Y`, für Backbord `Vec3::NEG_X`, für Steuerbord `Vec3::X`) — alternativ volle Basis-Quaternion `mount_orientation: Quat`.
  - In `weapon_geometry.rs` und `turrets.rs` Yaw/Pitch im lokalen Mount-Koordinatensystem (`mount_up`, `rest_forward`, `mount_right`) berechnen; `min_pitch = Some(0.0)` verhindert dann automatisch das Schießen in die eigene Bordwand.
  - `LocalAabb`-Selbstverdeckung bleibt unverändert wirksam und schützt Flügel, Sponsons und Nachbar-Sektionen.
- **App (`crates/game`):**
  - `weapon_assets.rs` und `hardpoint_view.rs` richten Turm-Sockel und Arc-Gizmos nach `mount_up` aus (statt fest `+Y`).
- **Blender-Pipeline (`scripts/blender/jobs/`):**
  - `write_fleet_jobs.py`: `t_recess(..., axis="X" | "-X")` für echte seitliche Boolean-Zylinder-Vertiefungen in die Flanken-Sponsons und neue Quaternions `Q_PORT_WALL` (`+Y` → `-X`, `-Z` bleibt `-Z`) bzw. `Q_STBD_WALL` (`+Y` → `+X`, `-Z` bleibt `-Z`).
  - Bodenfreiheits-Check im Validator: seitliche Turm-Recesses müssen mindestens `turret_radius + 1.5 u` oberhalb `min_y` der Landeebene liegen.

---

## 3. Systemempfehlung: Rettungskapseln

### 3.1 Bewertung der aktuellen Stückzahlen

Die gestaffelte Crew-/Kapsel-Tabelle aus `docs/escape-capsules.md` ist logisch und konsistent (`Plätze ≥ Max. Crew` auf allen 33 Schiffen):
- **Klein (`1.0×`):** `1×` individuelle Cockpit-Kapsel (`2` Plätze)
- **Korvetten/Kanonenboote (`1.6×`):** `1× medium` (`8` Plätze)
- **Mittel (`2.2×`):** `2× medium` (`16` Plätze) bzw. Werften `01–03` `3× medium` (`24` Plätze)
- **Groß (`2.6×–2.7×`):** `2× large` (`32` Plätze)
- **Zerstörer (`3.0×`):** `4× large` (`64` Plätze)
- **Träger (`3.0×`):** `5× large` (`80` Plätze bei `26 Landungsfalke`) bzw. `6× large` (`96` Plätze bei `25 Kronenträger`)

### 3.2 Vier konkrete Empfehlungen für Rettungskapseln

1. **Sofortige Bereinigung der 4 Placement-Bugs:** `22 Salve` (Querbalken), `26 Landungsfalke` (Deckschienen), `07 Karawane` (Längsrohre), `ship.m2.standard` (Doppel-Cockpit-Optik).
2. **Seitliche Ausstoßbuchten (`±X`) — gezielte Empfehlung für 8 (+2 optionale) hohe Groß-/Capital-Schiffe:**
   - Voraussetzung für seitliche `±X`-Buchten ist genügend freie Bordwandhöhe (`≥ 10–12 u` für `large`, `≥ 6–8 u` für `medium`), sodass Bodenfreiheit zur flachen `-Y`-Landeebene bleibt und seitliche `±X`-Turrets nicht blockiert werden.
   - **Dringend empfohlen (4 Schiffe — räumt Flugdeck, Deckschienen oder Feuerlinien frei):**
     - **`25 Kronenträger`** (`6× large`): alle **`6× ±X` (`3 BB / 3 StB`)** in die hohen Rumpf-Galerien unterhalb des Flugdecks (alternativ `4× ±X` + `2×` an der Insel) → Flugdeck 100 % frei!
     - **`26 Landungsfalke`** (`5×` → empf. `6× large`): **`6× ±X` (`3 BB / 3 StB`)** in die hohen oberen Rumpfflanken → löst den Deckschienen-Bug komplett, räumt das Oberdeck frei und liefert 1 Reservekapsel (`96` Plätze für `80` Crew).
     - **`07 Karawane`** (`2× large`): **`2× ±X` (`1 BB / 1 StB`)** seitlich am hohen vorderen Zugkopf hinter der Brücke → löst den Längsrohr-Bug komplett.
     - **`02 Reparaturwerft`** (`3×` → opt. `4× medium`): **`2× ±X + 1× +Y`** oder symmetrisch **`4× ±X` (`2 BB / 2 StB`)** am hohen Heckrumpf → räumt die zentrale Feuerlinie zwischen den Türmen frei.
   - **Sehr sinnvoll für freie Geschützdecks & Star-Wars-Fluchtseiten (4 Schiffe):**
     - **`27 Luftschild`** (`4× large`): **`4× ±X` (`2 BB / 2 StB`)** an den hohen Achter-/Mittelflanken → freies Achterdeck für Flak-Türme.
     - **`28 Sturmgeleit`** (`4× large`): **`4× ±X` (`2 BB / 2 StB`)** in den hohen Zitadellen-Flanken unterhalb der Brücke → löst die gedrängte 4er-Reihe auf der schmalen Oberterrasse.
     - **`17 Konvoischild`** (`2× large`): **`2× ±X` (`1 BB / 1 StB`)** unterhalb der Radar-Zitadelle → freies Heckdeck für `T5`.
     - **`15 Dauerwache`** (`2× large`): **`2× ±X` (`1 BB / 1 StB`)** seitlich am hohen Mittschiff hinter der Brücke → freies Feld für `T0`.
   - **Optional (2 Schiffe — dorsal aktuell störungsfrei, seitlich aber gut möglich):**
     - **`ship.m2.hauler`** (`2× large`) und **`23 Außenpostentank`** (`2× large`): jeweils `1 BB / 1 StB` seitlich im hohen Bugkopf direkt hinter der Brücke.
   - **Klar dorsal (`+Y`) bleiben alle 23 übrigen Schiffe:** alle 6 kleinen Schiffe (`1.0×`, Cockpit-Kapsel), alle 6 Korvetten/Kanonenboote (`1.6×`, zu flache Bordwände) sowie `01`, `03`, `08`, `10`, `11`, `12`, `14`, `16`, `24`, `29`, `30` (Flanken bereits durch Tanks/Silos/Module belegt oder zu flach).
3. **Reserve-Kapsel bei 100 %-Auslastung prüfen:**
   - Derzeit haben `26 Landungsfalke` (`80/80`), `27/28 Zerstörer` (`64/64`), `15–17 Fregatten` (`32/32`) und `01–03 Werften` (`24/24`) exakt 0 Ersatzplätze. Falls spätere Schadensmodelle einzelne Kapselbuchten zerstören können, empfiehlt sich bei `26 Landungsfalke` die Anhebung auf `6× large` (`96` Plätze); bei Zerstörern optional `5×` oder symmetrisch `6×` (wenn seitlich 3+3 montiert).
4. **Dunkle Material-Variante für Stealth-/Militärschiffe:**
   - Auf dunklen Rümpfen (`20 Tarnessel`, `28 Sturmgeleit`) wirken perlweiße Kapseln wie Zielmarkierungen. Eine reine Materialvariante (`dark_steel` / `charcoal` mit dezentem Hazard-Rand, identische Geometrie/Schnittstelle) löst das ohne neues Geometrie-Asset.

---

## 4. Vollständige Einzelbewertung aller 33 Schiffe

**Legende Empfehlung Turrets:**
- **`+Y`** = aufrecht auf Oberdeck (wie bisher)
- **`±X (90°)`** = 90° seitlich aus Backbord-/Steuerbord-Bordwand bzw. Sponson

### 4.1 M2-Bestandsschiffe (aktiv in der Simulation)

| # | Schiff | Maßstab / Maße (L×B×H) | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 1 | **`ship.m2.scout`** (Scout) | `1.0×` · `28.1 × 25.6 × 5.3 u` | `1T` (`+Y`) · `1E` (Cockpit) | Sehr klare, ikonische Nadel-Silhouette. Cockpit-Kapsel und Heck-Turm sitzen sauber; Heckfinne ist in `SCOUT_SELF_OCCLUSION` bzw. hinter dem Turm leicht im Weg, wenn man genau geradeaus nach achtern feuert. | **Turrets:** `1× +Y` beibehalten (kein `±X`). **Kapsel:** 1× Cockpit-Kapsel beibehalten. **Feinschliff:** Heckfinne im Auge behalten (`SCOUT_SELF_OCCLUSION` ggf. um Finne ergänzen, damit kein Durchschuss nach exakt `+Z`). |
| 2 | **`ship.m2.standard`** (Standard) | `1.0×` · `33.4 × 28.8 × 4.9 u` | `1T` (`+Y`), `2F` · `1E` (hinter Brücke) | Solider, kompakter Keil. **Design-Manko:** Hinter der vorderen Front-Brücke sitzt eine zweite kleine verglaste Kapsel (`escape_capsule` bei `Z=-1.6`), was aus der 3/4-Ansicht wie zwei Cockpits hintereinander wirkt. Außerdem ist `standard_external_fixed` asymmetrisch nur an der rechten Flügelspitze (`X=+13.5`). | **Turrets:** `1× +Y` beibehalten. **Kapsel (P0):** Entweder die Front-Brücke selbst zur einzigen integrierten Cockpit-Kapsel machen (wie bei Scout/Jägern) ODER `escape_capsule` optisch klar als fensterlose Druckkapsel-Luke ohne zweites blaues Front-Visier ausführen. **Hardpoints:** Asymmetrie von `standard_external_fixed` ggf. mit Gegen-Sensorpod links optisch ausbalancieren. |
| 3 | **`ship.m2.hauler`** (Hauler) | `2.6×` · `177.7 × 58.1 × 25.9 u` | `3T` (alle `+Y`, `X=0`) · `2E` (`large`) | Sehr stimmiger schwerer Industrie-Frachter mit markanten seitlichen Drucktanks und guter neuer Brücken-Proportion. **Placement-Schwäche:** Alle 3 Türme liegen auf einer Linie ganz oben (`Y=13.1`); der 58 u breite Rumpf und die Seitentanks erzeugen einen riesigen toten Winkel seitlich-unten (`-Y`). | **Turrets (P1):** Umbau auf **`1× +Y` (Mittellinie/Heck) + `2× ±X (90°)`** an den oberen Bordwand-Schultern über den Frachtzylindern — oder auf `4T` (`2× +Y` + `2× ±X`) erweitern. **Kapseln:** `2× large` (32 Plätze für 24 Crew) sind gut; leicht vertiefte Schutzkragen vor den Kapseln schützen vor direktem Bugbeschuss. |

### 4.2 Bauschiffe / Werftschiffe (`construction_ships`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 4 | **`01 Werft`** (`ship.concept.01.werft`) | `2.2×` · `130.9 × 52.1 × 30.7 u` | `2T` (`+Y`) · `3E` (`medium`) | Sehr wiedererkennbare mobile Werft mit großem gelb-schwarzem Portal-Gantry. **Zwei klare Probleme:** (1) Das hohe Portal-Gantry in der Mitte blockiert `T1` (tief im Bug, `Y=7.0`) und `T0` (hoch im Heck, `Y=14.8`) massiv gegeneinander. (2) Die Kommandobrücke ist von vorn durch das Gantry fast verdeckt. | **Turrets:** Bei `2T` rein `+Y` belassen, aber `T1` entweder höher auf die vordere Gantry-Schulter setzen oder auf `4T` (`2× +Y` + `2× ±X` seitlich an den grauen Rumpfbacken) aufstocken, wenn die Werft beim Bauen Rundumschutz haben soll. **Design:** Brücke klar sichtbar erhöht am Heck-Aufbau vor den 3 Kapseln platzieren. **Kapseln:** `3× medium` (24/24) in sauberer Reihe achtern — sehr gut! |
| 5 | **`02 Reparaturwerft`** (`ship.concept.02.reparaturwerft`) | `2.2×` · `125.3 × 50.7 × 21.1 u` | `3T` (alle `+Y`, `X=0`) · `3E` (`medium`) | Kräftige Industriemaschine mit breiten braunen Werkzeug-Bolstern und guter Brücke. **Placement-Schwäche:** Alle 3 Türme stehen stur hintereinander auf `X=0`, und die 3 Kapseln sitzen genau zwischen `T0` und `T1` — hohe Selbstverdeckung in Längsrichtung und null Bauchschutz. | **Turrets (P1):** Ideal für **`1× +Y` (vorn/Mitte) + `2× ±X (90°)`** außen an den beiden braunen Seiten-Bolstern! Das löst die Längs-Verdeckung auf und schützt das Schiff beim Reparieren nach unten. **Kapseln:** `3× medium` (24/24) liegen dann komplett frei von Turm-Schusslinien. |
| 6 | **`03 Bergungswerft`** (`ship.concept.03.bergungswerft`) | `2.2×` · `127.1 × 55.7 × 22.0 u` | `2T` (`+Y`) · `3E` (`medium`) | Starke Bug-Bergungsklauen, sehr gute Materialkontraste und stimmige Brücke. **Placement-Schwäche:** Beide Türme (`T0` Mitte `Z=15`, `T1` Heck `Z=45`) liegen hinter der Brücke — nach vorn über die Klauen ist die Brücke komplett im Weg! | **Turrets:** `T0` nach vorn vor die Brücke (über den Klauen-Ansatz) verlegen, `T1` achtern lassen → saubere `2× +Y`-Abdeckung (bei `2T` kein `±X`). **Kapseln:** `3× medium` (24/24) hinter der Brücke sauber platziert. |

### 4.3 Jäger (`fighters`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 7 | **`04 Sturmpfeil`** | `1.0×` · `26.3 × 21.6 × 4.0 u` | `0T`, `2F`, `2M` · `1E` (Cockpit) | Top Jagdbomber-Silhouette! Negativ gepfeilte Flügel, rote Nasenkanten, bündiges Cockpit, doppeltes Leitwerk. Sehr stimmig. | **Turrets:** Keine (`0T`). **Kapsel:** `1×` Cockpit-Kapsel passt perfekt. **Feinschliff:** Keine zwingenden Änderungen; höchstens kleine Panel-/Waffenmündungs-Details beim späteren Textur-Pass. |
| 8 | **`05 Pfeil`** | `1.0×` · `22.1 × 17.1 × 3.7 u` | `0T`, `2F` · `1E` (Cockpit) | Schlanker Abfangjäger mit großen Außen-Gondeln und markanten orange-schwarzen Flügelstreifen. Sehr sauber und ikonisch. | **Turrets:** Keine (`0T`). **Kapsel:** `1×` Cockpit-Kapsel passt perfekt. **Feinschliff:** Die beiden Außen-Triebwerksgondeln wirken vorn etwas stumpf abgeschnitten — leichte Verjüngung/Einlass-Fase wäre noch eleganter. |
| 9 | **`06 Spähpfeil`** | `1.0×` · `25.7 × 19.6 × 4.5 u` | `0T`, `1F`, `2U` · `1E` (Cockpit) | Schicker leichter Aufklärer mit rundem Sensor-Dom hinter dem Cockpit. | **Turrets:** Keine (`0T`). **Kapsel:** `1×` Cockpit-Kapsel passt perfekt. **Feinschliff:** Sehr rundes Design; keine Placement-Probleme. |

### 4.4 Händler (`traders`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 10 | **`07 Karawane`** | `2.7×` · `170.6 × 50.2 × 24.2 u` | `4T` (`+Y`, 2 mittig + 2 Flanke) · `2E` (`large`) | Großartiger gegliederter Schwerlast-Frachtzug! **Zwei konkrete Probleme:** (1) Die beiden dunklen Längs-Rohre/Schienen laufen im Preview **direkt durch die beiden Rettungskapseln (`Z=-35.1`)**! (2) Alle 4 Türme stehen auf `+Y`; die riesigen seitlichen Container-Segmente haben nach unten keinerlei Deckung. | **Kapseln (P0):** Längsschienen vor den Kapseln enden lassen / drumherum führen ODER die `2× large` Kapseln sauber in seitliche Rumpfbuchten direkt hinter dem Zugkopf verlegen. **Turrets (P1):** `T0` (Bug) + `T1` (Heck) auf `+Y`, und **`T2`/`T3` als `90° ±X`** an die seitlichen Panzer-Gelenkblöcke des Mittelwagens! |
| 11 | **`08 Kontor`** | `2.2×` · `104.9 × 32.2 × 21.9 u` | `2T` (`+Y`) · `2E` (`medium`) | Sympathischer Küstenfrachter/Schlepper mit tollem gelb-blauem Industriestil. **Placement-Schwäche:** Der hohe gelb-schwarze Kranbügel auf dem Arbeitsdeck steht genau zwischen `T1` (tief vorn, `Y=5.6`) und der erhöhten Heck-Brücke (`T0`, `Y=15.1`) — `T1` kann praktisch nur nach vorn schießen. | **Turrets:** `T1` vorn höher auf eine kleine vordere Bug-Plattform setzen oder den Kranbügel deutlich schlanker/weiter achtern halten, damit `T1` ein saubereres Schussfeld hat. Bei `2T` rein `+Y` belassen. **Kapseln:** `2× medium` achtern direkt hinter dem Brückenhaus sind gut zugänglich und frei von Kollisionen. |
| 12 | **`09 Kurier`** | `1.0×` · `27.4 × 15.8 × 3.8 u` | `1T` (`+Y`) · `1E` (Cockpit) | Elegantes Hochgeschwindigkeits-Kurierschiff mit zwei großen Seiten-Gondeln und sauberem Heck-Turm. | **Turrets:** `1× +Y` beibehalten; beachten, dass die beiden hohen Seiten-Gondeln den Turm seitlich-tief leicht verdecken (`LocalAabb` später eintragen). **Kapsel:** `1×` Cockpit-Kapsel perfekt. |

### 4.5 Schürf- & Vermessungsschiffe (`survey_ships`, `mining_capsule`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 13 | **`10 Vermessungsstern`** | `2.2×` · `108.4 × 49.5 × 21.1 u` | `2T` (`+Y`) · `2E` (`medium`) | Sehr eigenständige Wissenschafts-Silhouette mit zwei Ring-Scannern an einem Querträger. **Placement-Schwäche:** Der quere Sensor-Balken trennt `T0` (Heck) und `T1` (Bug) wie eine Mauer, und die beiden Kapseln liegen sehr dicht vor dem Pylon. | **Turrets:** Bei `2T` rein `+Y` belassen; den Querträger leicht nach achtern versetzen und den Pylon flacher/stromlinienförmiger ausführen, um die Verdeckung zu reduzieren. **Kapseln:** `2× medium` etwas weiter nach vorn-seitlich weg vom Pylon. |
| 14 | **`11 Schürfer`** | `2.2×` · `109.5 × 37.0 × 14.9 u` | `2T` (`+Y`, Sim-aktiv) · `2E` (`medium`) | Nach dem Brücken-Redesign eines der stimmigsten Schiffe der Flotte! Klare Katamaran-Form, gute Proportionen, saubere `2× medium` Kapsel-Buchten hinter der Brücke, `T0` (Heck) & `T1` (Bug) decken sich mit der Brücke als sauberer Trennwand ab. | **Turrets:** `2× +Y` beibehalten (für `2T` optimal; kleinere Schürfer später als eigene 1T-Klasse). **Kapseln:** `2× medium` (16/16) sitzen perfekt. **Feinschliff:** Keine dringenden Änderungen; `MINER_SELF_OCCLUSION` ist bereits exakt abgeglichen. |
| 15 | **`12 Gassammler`** | `2.2×` · `115.1 × 35.9 × 24.6 u` | `2T` (`+Y`) · `2E` (`medium`) | Sehr charakteristischer vorderer Ring-Scoop und große weiße Gastanks mit lila Bändern. **Design-Manko:** Die Kommandobrücke ist aus der 3/4-Ansicht kaum als solche lesbar (zu klein/zu weit im hinteren Block verschmolzen). | **Design (P2):** Klar ablesbare, flach in den hinteren Aufbau integrierte Industrie-Brücke mit dunklem Visier-Schlitz ergänzen. **Turrets:** `2× +Y` (Bug über Scoop + Heck) beibehalten. **Kapseln:** `2× medium` achtern sitzen sauber. |

### 4.6 Multiklass (`multirole_ships`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 16 | **`13 Wechselwerk`** | `1.6×` · `67.3 × 36.9 × 9.3 u` | `4E` (`+Y` auf Außenholmen) · `1E` (`medium`) | Starke, unverwechselbare Dreirumpf-/Trimaran-Form! Die 4 External-Buchten auf den Außenholmen sind symmetrisch und haben exzellente Sicht. | **Turrets:** Wegen der Doppelfunktion (`4F` fest nach `-Z` ODER `4T` drehbar) **alle 4 auf `+Y` belassen** — kein `±X`. **Kapsel:** `1× medium` mittig hinter der Brücke sitzt sehr sauber. |
| 17 | **`14 Allrounder`** | `2.2×` · `104.4 × 38.1 × 17.2 u` | `2T` (`+Y`), `1F` · `2E` (`medium`) | Praktischer Modul-Frachter mit gelbem Rücken- und blauem Seiten-Modul. **Placement-Schwäche:** Der hohe gelbe Dachcontainer steht als massiver Klotz mitten zwischen `T1` (Bug) und `T0` (Heck) und sperrt beiden Türmen fast die halbe Hemisphäre! Zudem sitzen die 2 Kapseln sehr eng zwischen Brücke und gelbem Modul. | **Design/Placement (P2):** Gelbes Rückenmodul halb versenkt/flacher einlassen (ca. 35 % niedriger), sodass `T0` und `T1` darüber hinwegfeuern können. **Turrets:** Bei `2T` rein `+Y` belassen. **Kapseln:** `2× medium` leicht weiter auseinander setzen (`±4.8 u`). |

### 4.7 Fregatten (`frigates`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 18 | **`15 Dauerwache`** | `2.7×` · `163.5 × 54.3 × 24.5 u` | `5T` (`+Y`: 3 mittig + 2 Sponson), `2F` · `2E` (`large`) | Hervorragende olivgrüne Patrouillen-Fregatte! Neue Brücke passt proportional top. Die beiden seitlichen grauen Panzer-Sponsons (`T3`, `T4`) sind aktuell noch nach `+Y` offen — nach unten ist das Schiff blind. | **Turrets (P1):** **`T3`/`T4` auf `90° ±X`** an die Außenflächen der grauen Panzer-Sponsons kippen; `T0/T1/T2` bleiben `+Y` auf der Mittellinie → perfekte `3× +Y + 2× ±X`-Rundumdeckung! **Kapseln:** `2× large` (32/32) hinter der Brücke sitzen sauber. |
| 19 | **`16 Tiefenjäger`** | `2.7×` · `160.5 × 46.4 × 19.5 u` | `4T` (`+Y`: 2 mittig + 2 Sponson), `2F`, `2M` · `2E` (`large`) | Sehr schnittiger blau-lila Langstrecken-Jäger/Fregatte! **Zwei Punkte:** (1) Die grauen Flanken-Sponsons (`T2/T3`) sollten echte `90° ±X`-Türme tragen. (2) Die lila Rückenfinne in der Mitte blockiert `T0` (Heck) nach vorn. | **Turrets (P1):** **`T2`/`T3` auf `90° ±X`** an den Flanken-Sponsons; `T0` (Heck) & `T1` (Bug) bleiben `+Y`. **Design:** Rückenfinne etwas flacher halten. **Kapseln:** `2× large` (32/32) hinter der Brücke sauber platziert. |
| 20 | **`17 Konvoischild`** | `2.7×` · `170.8 × 54.7 × 32.0 u` | `6T` (`+Y`: 2 mittig + 4 Sponson), `2M` · `2E` (`large`) | Brutal gute Eskort-Fregatte mit Radar-Zitadelle und langen roten Flanken-Sponsons! Als reiner Punktverteidigungs-Schild ist ein toter Bauch (`-Y`) hier aber besonders schmerzhaft. | **Turrets (P1 — Top-Priorität):** **`T0–T3` (alle 4 Seiten-Sponson-Türme) als `90° ±X`** (2 BB / 2 StB) in die Seiten-Sponsons montieren; `T4` (Bug) + `T5` (Heck) bleiben `+Y` → echte **360°×360°-Konvoi-Schutzkuppel**! **Kapseln:** `2× large` (32/32) auf dem Achterdeck sitzen sauber und frei. |

### 4.8 Korvetten (`corvettes`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 21 | **`18 Küstenschwarm`** | `1.6×` · `66.0 × 26.4 × 10.5 u` | `2T` (`+Y`), `4M` · `1E` (`medium`) | Schöner robuster Keil mit markanten seitlichen Raketenkästen, gute Brückengröße. | **Turrets:** `2× +Y` beibehalten (kein `±X`). **Kapsel:** `1× medium` mittig zwischen Brücke und `T0` sitzt sauber. |
| 22 | **`19 Küstenspeer`** | `1.6×` · `62.6 × 29.4 × 7.1 u` | `2T` (`+Y`), `2F` · `1E` (`medium`) | Sehr elegante weiß-gelbe Schnellboot-Korvette! Klare Linien, gute neue Brücken-Proportion, saubere Canards und Leitwerke. | **Turrets:** `2× +Y` (`T0` Mitte, `T1` Heck) beibehalten; `T0` liegt etwas dicht hinter der Kapsel, ist aber noch sauber frei. **Kapsel:** `1× medium` passt sehr gut. |
| 23 | **`20 Tarnessel`** | `1.6×` · `60.8 × 34.1 × 5.4 u` | `2T` (`+Y`), `1F` · `1E` (`medium`) | Ultra-flacher Stealth-Rochen — großartige Silhouette! **Optisches Manko:** Die hellweiße Rettungskapsel leuchtet auf dem tiefschwarzen Stealth-Rumpf wie eine weiße Zielscheibe. | **Turrets:** `2× +Y` beibehalten (flacher Rumpf eignet sich ohnehin nicht für `±X`). **Kapsel (P2):** Dunkle Stealth-Materialvariante (`dark_steel`/`charcoal` mit dezentem Warnstreifen) verwenden oder flacher versenken. |

### 4.9 Kanonenboote (`gunboats`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 24 | **`21 Glaskanne`** | `1.6×` · `58.6 × 35.8 × 6.1 u` | `1T` (`+Y`), `4F`, `2M` · `1E` (`medium`) | Sehr coole, aggressive Zweizacken-Bugform mit markanten orangen Flügeln! Brücke, Kapsel und `T0` folgen sauber auf der Mittellinie. | **Turrets:** `1× +Y` beibehalten (Glaskannen-Tradeoff). **Kapsel:** `1× medium` sitzt leicht nah an der Brücke (`~1 u` Abstand) — 1–2 u weiter achtern gibt eine noch klarere Fuge. |
| 25 | **`22 Salve`** | `1.6×` · `55.7 × 30.2 × 8.5 u` | `1T` (`+Y`), `6M` · `1E` (`medium`) | Kompakter Raketen-Keil mit gestaffelten roten Seitenwerfern. **Echter Placement-Bug:** Im Preview schneidet ein grauer Querbalken (`HULL__...` auf dem Oberdeck) **mitten durch die Rettungskapsel (`escape_capsule`)**! | **Kapsel (P0):** Querbalken entfernen, splitten oder versetzen, sodass die Kapselbucht komplett frei liegt! **Turrets:** `1× +Y` beibehalten. |

### 4.10 Tankschiffe (`tankers`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 26 | **`23 Außenpostentank`** | `2.7×` · `184.4 × 67.9 × 34.0 u` | `3T` (alle `+Y`, `X=0`) · `2E` (`large`) | Beeindruckender, wuchtiger Koloss (`184 u`!) mit gekapselten gelben Mega-Tankröhren und gut geschützter Bug-Sektion. **Placement-Schwäche:** Alle 3 Türme liegen auf der Mittellinie — bei `68 u` Breite sind beide Flanken und der gesamte Bauch wehrlos. | **Turrets (P1):** Umbau auf **`1× +Y` (oben Mitte `T2` auf dem Tankrücken) + `2× ±X (90°)`** an den äußeren schwarzen Längs-Schutzträgern (oder Aufstockung auf `4T`: `2× +Y` + `2× ±X`). **Kapseln:** `2× large` (32/24 Crew, 8 Plätze Reserve!) hinter der Bug-Brücke sitzen sehr gut. |
| 27 | **`24 Tanker`** | `2.7×` · `166.5 × 53.7 × 19.9 u` | `4T` (`+Y`: 2 mittig + 2 Sponson) · `2E` (`large`) | Schlanker, super lesbarer Flotten-Versorger mit zwei langen Seitentanks und orangen Seiten-Schutzschilden. | **Turrets (P1):** **`T2`/`T3` als `90° ±X`** direkt auf die orangen Seiten-Schilde setzen (statt oben auf den schwarzen Deckeln); `T0` (Bug) + `T1` (Heck) bleiben `+Y` → ideale `2× +Y + 2× ±X`-Deckung! **Kapseln:** `2× large` (32/24) auf dem Mitteldeck sitzen sauber. |

### 4.11 Träger (`carriers`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 28 | **`25 Kronenträger`** | `3.0×` · `263.7 × 100.5 × 59.4 u` | `8T` (alle `+Y` unter Flugdeck-Rand!) · `6E` (`large`) | Spektakulärer 264-u-Großträger mit schrägem Flugdeck und Steuerbord-Insel! **Zwei große Placement-Befunde:** (1) Alle 8 Türme (`T0–T7`) sitzen auf `+Y` auf den schwarzen Rand-Sponsons **unterhalb des überhängenden Flugdecks** — das Flugdeck versperrt ihnen massiv das Schussfeld nach oben-innen, während unten (`-Y`) alles offen ist! (2) Vier der 6 Rettungskapseln liegen offen auf dem Steuerbord-Flugdeck (Start-/Landebahn-Rand). | **Turrets (P1 — Lehrbuch-Fall #1):** **Alle 8 Rand-Sponson-Türme als `90° ±X`** (4× Backbord `-X`, 4× Steuerbord `+X`) nach außen aus den Rand-Sponsons richten! Flugdeck bleibt 100 % frei, null Überhang-Verdeckung, volle Abdeckung nach oben, seitlich UND unten! **Kapseln (P2):** Die 4 Flugdeck-Kapseln vom Flugdeck runter in **seitliche Rumpf-Galeriebuchten (`2× -X` Backbord + `2× +X` Steuerbord)** verlegen (die 2 Insel-Kapseln bleiben an der Insel → `6× large` = 96 Plätze für 80 Crew, 1 Reservekapsel). |
| 29 | **`26 Landungsfalke`** | `3.0×` · `244.6 × 86.7 × 47.3 u` | `6T` (`+Y` Flanken) · `5E` (`large`) | Starker Sturm-Dockträger mit zweiflügeliger Bug-Rampe und roten Drop-Pod-Flanken! **Zwei klare Befunde:** (1) **Placement-Bug (P0):** Die schwarzen Längs-Schienen auf dem Vordeck schneiden **direkt durch `escape_capsule_3` und `escape_capsule_4`**! (2) Alle 6 Türme sind `+Y` — gerade ein Landungsträger braucht beim Anflug zwingend Feuerschutz nach unten (`-Y`). | **Kapseln (P0):** Vordere 2 Kapseln von den Deckschienen wegnehmen (entweder seitlich-außen neben die Schienen oder als seitliche Flankenbuchten `±X`). Optional auf **`6× large` (`96` Plätze für `80` Crew)** aufstocken für 1 Reservekapsel analog zu `25 Kronenträger`. **Turrets (P1):** **`2× +Y`** (Achterdeck-Ecken oder Bug/Heck) + **`4× ±X (90°)`** (2 BB / 2 StB an den roten Drop-Sponsons) → voller Bodenschutz beim Landeanflug! |

### 4.12 Zerstörer (`destroyers`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 30 | **`27 Luftschild`** | `3.0×` · `228.3 × 68.2 × 42.4 u` | `8T` (`+Y`: 2 mittig + 6 Flanke), `2F`, `4M` · `4E` (`large`) | Sehr markanter weiß-lila Flak-Zerstörer! **Zwei Befunde:** (1) Als dedizierter Flugabwehr-Zerstörer braucht er zwingend sphärische Abdeckung inkl. `-Y`. (2) Der hell leuchtende Cyan-Radar-Kristall auf der Brücke wirkt im Vergleich zum sonst realistischen Industrie-/Militärstil etwas spielzeughaft/klobig. | **Turrets (P1 — Top-Priorität):** **`4× +Y`** (`T0/T1` Mittellinie + `T2/T3` vordere Schultern) + **`4× ±X (90°)`** (`T4–T7`, 2 BB / 2 StB an den lila Seiten-Panzerbänken) → lückenlose 360°×360°-Flak-Kuppel! **Design (P2):** Radar-Aufsatz auf der Brücke als flacheres Phased-Array-/Drehradar mit dezentem Cyan-Streifen statt großem Leuchtblock gestalten. **Kapseln:** `4× large` (64/64) achtern sind sauber angeordnet; optional seitliche Buchten (`2× -X`, `2× +X`) prüfen. |
| 31 | **`28 Sturmgeleit`** | `3.0×` · `223.8 × 72.3 × 35.3 u` | `6T` (`+Y` Flanken), `4F`, `2M` · `4E` (`large`) | Eines der stärksten Kampfdesigns der gesamten Flotte! Dunkler Breitkeil, rote Akzente, tolle Terrassen-Geometrie. **Befunde:** (1) Die mittleren grauen Seitenblöcke (`T2/T3`) sind aktuell noch `+Y` statt `±X`. (2) Die 4 weißen `large` Kapseln sitzen etwas gedrängt und sehr kontrastreich direkt hinter der roten Brücke. | **Turrets (P1):** **`4× +Y`** (`T0/T1` Achter-Terrasse + `T4/T5` Bug-Terrasse) + **`2× ±X (90°)`** (`T2/T3` an den grauen Mittschiff-Kasematten). **Kapseln (P2):** Dunklere Militär-Materialvariante nutzen und/oder 2 der 4 Kapseln in seitliche Rumpfbuchten unterhalb der Brücke auslagern, damit das Oberdeck luftiger bleibt. |

### 4.13 Minenabwehr (`mine_countermeasures`)

| # | Schiff | Maßstab / Maße | Aktuell T / E | Bewertung Design & Placement | Konkrete Verbesserungen |
|---|---|---|---|---|---|
| 32 | **`29 Minengeleit`** | `2.2×` · `128.6 × 53.7 × 17.4 u` | `4T` (`+Y`: 2 mittig + 2 Heck-Flanke) · `2E` (`medium`) | Charakterstarke gelbe Minenräum-Stoßstange vorn, stimmige grüne Panzerung, gute Brücke und saubere 2×-Kapseln dahinter. | **Turrets (P1):** **`2× +Y`** (`T0` Bug, `T1` Mitte) + **`2× ±X (90°)`** (`T2/T3` an den grauen Seiten-Sponsons mittschiffs/achtern statt nur oben auf dem Heckdeck) → ermöglicht Bekämpfung auch von unter dem Schiff treibenden Minen! **Kapseln:** `2× medium` (16/16) sauber platziert. |
| 33 | **`30 Minenjäger`** | `2.2×` · `118.5 × 38.5 × 15.3 u` | `2T` (`+Y`) · `2E` (`medium`) | Sehr sauberer weiß-lila Minenjäger mit markanter Zweizacken-Sensornase und zentralem Sonar-Emitter. | **Turrets:** Bei `2T` rein `+Y` beibehalten (`T0` Heck, `T1` vor der Brücke). **Kapseln:** `2× medium` (16/16) sitzen sauber hinter der Brücke. **Feinschliff:** Die lila Seiten-Panzerkästen mittschiffs wirken etwas simpel rechteckig — kleine Fasen/Rippen werten sie auf. |

---

## 5. Übersichtstabelle: Ziel-Konfiguration der 12 empfohlenen 90°-Seitenturret-Schiffe

| Schiff | Länge | Gesamt T | Dorsal (`+Y`) | 90° Seitlich (`±X`) | Priorität |
|---|---:|---:|---:|---:|---|
| **`25 Kronenträger`** | `263.7 u` | `8T` | `0` *(Flugdeck frei!)* | **`8` (`4 BB / 4 StB`)** | **P1 (Kritisch — löst Flugdeck-Überhang)** |
| **`27 Luftschild`** | `228.3 u` | `8T` | `4` | **`4` (`2 BB / 2 StB`)** | **P1 (Sphärische Flak-Kuppel)** |
| **`26 Landungsfalke`** | `244.6 u` | `6T` | `2` | **`4` (`2 BB / 2 StB`)** | **P1 (Bodenschutz beim Landeanflug)** |
| **`28 Sturmgeleit`** | `223.8 u` | `6T` | `4` | **`2` (`1 BB / 1 StB`)** | **P1 (Großkampfschiff-Bauchschutz)** |
| **`17 Konvoischild`** | `170.8 u` | `6T` | `2` | **`4` (`2 BB / 2 StB`)** | **P1 (Rundum-Konvoi-PD)** |
| **`15 Dauerwache`** | `163.5 u` | `5T` | `3` | **`2` (`1 BB / 1 StB`)** | **P1 (Fregatten-Flankenschutz)** |
| **`16 Tiefenjäger`** | `160.5 u` | `4T` | `2` | **`2` (`1 BB / 1 StB`)** | **P1 (Fregatten-Flankenschutz)** |
| **`07 Karawane`** | `170.6 u` | `4T` | `2` | **`2` (`1 BB / 1 StB`)** | **P1 (Schwerlast-Frachter)** |
| **`24 Tanker`** | `166.5 u` | `4T` | `2` | **`2` (`1 BB / 1 StB`)** | **P1 (Flotten-Versorger)** |
| **`29 Minengeleit`** | `128.6 u` | `4T` | `2` | **`2` (`1 BB / 1 StB`)** | **P1 (Minenabwehr inkl. Unterseite)** |
| **`ship.m2.hauler`** | `177.7 u` | `3T` *(opt. 4T)* | `1` *(opt. 2)* | **`2` (`1 BB / 1 StB`)** | **P1 (Aktive Sim-Klasse — idealer Pilot!)** |
| **`23 Außenpostentank`** | `184.4 u` | `3T` *(opt. 4T)* | `1` *(opt. 2)* | **`2` (`1 BB / 1 StB`)** | **P1 (Größter Tanker)** |
| *Optional:* **`02 Reparaturwerft`** | `125.3 u` | `3T` | `1` | **`2` (`1 BB / 1 StB`)** | **P2 (Optional für stationäres Reparieren)** |

*Alle übrigen 20 Schiffe (Jäger, Scout, Standard, Kurier, Korvetten, Kanonenboote, Wechselwerk und 2T-Mittelschiffe) bleiben rein dorsal `+Y`.*

---

## 6. Empfohlene Umsetzungsreihenfolge (Roadmap)

1. **P0 — Sofortige Placement-Bugfixes (4 Schiffe):**
   - `22 Salve` (Querbalken aus Kapsel entfernen)
   - `26 Landungsfalke` (Deckschienen von vorderen Kapseln trennen)
   - `07 Karawane` (Längsschienen nicht durch Kapseln führen)
   - `ship.m2.standard` (Doppel-Cockpit-Optik bereinigen)
2. **P1 — 90°-Seitenturret-Technik zuerst an `ship.m2.hauler` als Pilot (Sim + App + Blender):**
   - `mount_up: Vec3` in `crates/simulation` (`definitions.rs`, `weapon_geometry.rs`, `turrets.rs`) inkl. Headless-Tests (360°-Drehung um `±X`, Schuss nach `-Y`, keine Selbstverdeckung/Durchschuss).
   - `crates/game` (`weapon_assets.rs`, `hardpoint_view.rs`) für korrekt gekippte Turm-Meshes & Arc-Gizmos.
   - `scripts/blender/jobs/` um `axis="X" / "-X"` Recesses und `Q_PORT_WALL / Q_STBD_WALL` erweitern und anschließend alle 12 (bzw. 13) Zielschiffe in Blender neu bauen & validieren.
3. **P2 — Design- & Sichtfeld-Feinschliff (Ausgewählte Schiffe):**
   - `25 Kronenträger`: 4 Deck-Kapseln in seitliche Galeriebuchten verlegen (Flugdeck 100 % frei).
   - `26 Landungsfalke`: optional 6. Kapsel ergänzen (`96` Plätze = 1 Reservekapsel).
   - `03 Bergungswerft`: `T0` nach vorn vor die Brücke; `01 Werft` / `08 Kontor` / `10 Vermessungsstern` / `14 Allrounder`: Sichtblocker entschärfen.
   - `12 Gassammler`: Brücke klarer herausarbeiten; `27 Luftschild`: Radar-Aufsatz realistischer gestalten; `20 Tarnessel` / `28 Sturmgeleit`: dunkle Kapsel-Materialvariante.
4. **P3 — Multi-Pod-Simulation (`crates/simulation`):**
   - Ejection-System von Einzel-Kapsel auf schiffsklassen-spezifische `EscapePodBay`-Listen mit eigener Position & Ausstoßrichtung (`+Y` oder `±X`) ausbauen.
