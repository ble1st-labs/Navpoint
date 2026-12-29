# Hardpoint-Empfehlung: Ober- und Unterseite aller 33 Schiffe

> Die Ordner `assets/assets-old/` und `assets/oldv2/` sind gelöscht; Pfade dorthin in diesem Dokument sind Historie.

- **Status:** Analyse und Designempfehlung (`concept`), keine implementierte Mechanik und keine Asset-Freigabe.
- **Stand:** 2026-12-26; 33 Schiffe, 178 vorhandene Hardpoint-Frames und 28 separat aktive Waffenmodelle.
- **Asset-Bezug:** Die 33 Schiffs-Assets und ihre Jobs sind als Graybox-/Review-Historie unter `assets/assets-old/` beziehungsweise `scripts/blender/jobs-old/` archiviert. Durch diesen Bericht werden keine Frames, Rust-Dateien, Jobs oder Binärdateien verändert.
- **Quellen:** `design.md` Abschnitt 3.1, `docs/ship-design-proposals.md`, `docs/ship-concepts.md`, `docs/universal-loadouts.md`, `crates/game/src/model_catalog/data.rs`, `crates/simulation/src/definitions.rs` und die archivierten Schiffs-Jobs.

## 1. Ergebnis in Kürze

1. **Bestand:** 178 Frames bestehen aus **6 `simulation_definition`** bei Standard/Scout/Hauler und **172 `catalog_proposal`** bei den 30 Konzeptschiffen. Alle 178 Ist-`local_direction`-Werte lauten `(0, 0, -1)`.
2. **Hauptproblem:** Die Konzeptpositionen folgen einer generischen Formel, nicht den schiffsspezifischen Lagen aus `design.md` Abschnitt 3.1. Utilities liegen dadurch überwiegend achtern, mehrere Türme paarweise vorn und einzelne Utilities immer auf Steuerbord.
3. **Ober-/Unterseite:** Türme, Punktverteidigung, Feuerleitung und geeignete Sensoren gehören bevorzugt nach `+Y`. Vermessung, Mining, Bergung, Landung sowie passende Fracht-/Transfer- und Servicemodule können nach `−Y`. **Nicht jedes Schiff braucht einen ventralen Slot.** Eine freie Unterseite ist besser als ein nur zur Flächenfüllung verlagerter Hardpoint.
4. **Richtung ist nicht Montagefläche:** Ein dorsal liegender Turm behält seine Ruhelage `−Z`; ein ventraler Sensor kann dagegen eine Funktionsrichtung mit `−Y`-Anteil benötigen. Mount-Normale, Funktionsrichtung und Quaternion müssen künftig getrennt festgelegt werden.
5. **Zusätzlicher Baseline-Konflikt:** Bei den Schiffen 01–06 unterscheiden sich die Längen und damit mehrere Z-Positionen zwischen aktueller `data.rs` und archiviertem Job. Vor einem Rebuild muss diese Grundlage ausdrücklich gewählt werden.
6. **M2-Dokumentationskorrektur:** `standard_external_fixed` liegt bei `X=13.5` an der **Steuerbord-Flügelspitze**, nicht an der Flügelwurzel. Scout und Hauler besitzen exakt die untenstehenden Rust-Frames; abweichende historische Archivnotizen sind keine Framequelle.

## 2. Koordinaten, Kürzel und Beweisgrenze

| Angabe | Bedeutung |
|---|---|
| `+Y` | Oberseite/dorsal |
| `−Y` | Unterseite/ventral |
| `−Z` | Bug/vorne |
| `+Z` | Heck/hinten |
| `+X` | Steuerbord/rechts; `−X` ist Backbord |
| World Units | Navpoint-Einheiten, keine erfundene Meterzuordnung |

- `F`, `T`, `M`, `U`, `E` bedeuten Fixed, Turret, Missile, Utility und External. Bei Konzeptschiffen ist `F0` die Kurzform für `<Schiffs-ID>.F.0`; entsprechend gelten die anderen Kürzel. Dies sind Katalogarten, keine neuen Simulations-`HardpointType`-Werte.
- `F0/1(∓x,y,z)` bedeutet `F0=(-x,y,z)` und `F1=(+x,y,z)`. Positionen sind zur Lesbarkeit auf höchstens drei Nachkommastellen gerundet; die exakten f32-Werte stehen in den Jobs.
- **Sim** bedeutet verbindliche `simulation_definition`: Position, Art, Richtung, Arc und Rotation dürfen nicht allein für Optik verändert werden.
- **Katalog** bedeutet veränderbarer `catalog_proposal`: Eine Änderung bleibt ein Konzept, bis Katalog, Jobs, Assets und Tests gemeinsam aktualisiert und geprüft wurden.
- Die Modulzuordnungen in `docs/universal-loadouts.md` gelten schiffsweise, nicht automatisch für eine bestimmte `U0/U1…`-ID. Die folgenden ID-Zuordnungen sind deshalb Empfehlungen, keine bestehenden Installationsfreigaben.

## 3. Verbindliche Gestaltungs- und Prügregeln

| Zone | Bevorzugte Funktion | Wichtige Grenze |
|---|---|---|
| `+Y` | Türme, Point Defense, Feuerleitung, geeignete Sensoren; bei entsprechenden Arcs auch Deckstarter | Turmrotation und Feuerarcs müssen frei bleiben; ein Träger-Flugdeck bleibt von unnötigen Aufbauten frei. |
| `−Y` | Survey-/Mining-Optik, Greif- und Bergungswerkzeuge, Lande-/Bergungssysteme sowie geeignete Fracht-, Transfer- und Servicebuchten | Hüllenkontakt, Boden-/Andockfreiheit und Funktionsrichtung prüfen; keine Waffen nur wegen freier Fläche nach unten verlegen. |
| Bug `−Z` | Fixed-Forward-Waffen, Scoops, Arbeits- und Bergungswerkzeuge | Fixed bleibt buggerichtet; Konvergenz, Rückstoß und freie Mündung prüfen. |
| Seite `±X` | Missile-Batterien, Fracht-, Tank-, Transfer- und Galeriebuchten | Symmetrie, Modulgröße, Blast-/Transferraum und turmfreie Sektoren prüfen. |
| Heck `+Z` | Hangartore, Service- und ausgewählte Transferanschlüsse | Die bisherige pauschale Richtung `−Z` ist für ein Hecktor nicht automatisch richtig. |

Für jeden späteren Umbau gelten zusätzlich:

- geschlossene Hülle und nachweisbarer physischer Kontakt zwischen Socket und Hüllenoberfläche;
- echte, in die Hülle geschnittene Aufnahme statt eines additiven Rahmens, der eine fehlende Vertiefung nur verdeckt;
- Prüfung aller LODs und der groben Kollisionshülle;
- Modulgröße, Hardpoint-Kompatibilität und gegebenenfalls externe Core-Modulfreigabe;
- voller **3D-Abstand einschließlich Y**, Feuerarc, Turmrotation an beiden Limits sowie Mündungs-, Blast- und Arbeitsraum;
- getrennte Angabe von Mount-Normale, Funktionsrichtung und lokaler Quaternion;
- keine Hochstufung zu `implemented`, `runtime_verified` oder `device_tested` ohne eigenen Nachweis.

## 4. Systemische Korrekturen vor einem neuen Modellbau

1. **Formel durch explizite Schifflayouts ersetzen:** `concept_hardpoint_position()` bildet derzeit die Textlagen aus `design.md` nicht ab. Künftige Positionen sollten pro Schiff und Hardpoint festgelegt und in `data.rs`, Generator, Job und Tests synchron gehalten werden.
2. **Utility-Formel korrigieren:** Mehrere U erhalten derzeit abwechselnd Backbord/Steuerbord mit `Z=+0.30L−1.7·row`; ein einzelnes U liegt immer auf `+X/+Y/+Z`. Ungerade Anzahlen erzeugen damit eine zusätzliche Backbord-Belegung. Das ist Formelverhalten, keine schiffsspezifische Designentscheidung.
3. **Turmformel korrigieren:** Ein einzelner Turm liegt bei `(0,dorsal,0)`, mehrere stets paarig bei `X=±0.30W` und überwiegend vorn. Bug-/Heck-, Zitadellen- und Heckflankenlayouts sind so nicht darstellbar. Die Regel `X=0` für kleine Schiffe darf nicht ohne Klassenprüfung auf jedes große Schiff übertragen werden; `design.md` nennt `X=0` zusätzlich ausdrücklich bei einigen Großschiffen.
4. **Richtungen pro Funktion festlegen:** Die archivierten Utility-Bays öffnen nach `−Z`, obwohl viele an achtern Sponsons liegen. Bugwerkzeug, ventrale Optik, Seitenbucht und Heck-Hangartor brauchen eigene Richtungsdefinitionen.
5. **Geometrie-Baseline bei 01–06 entscheiden:** Erst danach werden neue Koordinaten aus einer tatsächlich gemessenen Hüllenoberfläche abgeleitet. Die bisherigen Zahlen werden nicht durch geschätzte neue Koordinaten ersetzt.

## 5. Empfehlung pro Schiff

### 5.1 M2-Basisschiffe — verbindliche Simulationsframes

| Schiff / Quelle | Vorhandene IDs und Ist-Positionen | Empfehlung und Risiko |
|---|---|---|
| **Standard** `ship.m2.standard` — **Sim** | `standard_fixed_forward` FixedForward `(0,-0.5,-14.5)`; `standard_external_fixed` External/fest `(13.5,0,6)`; `standard_rotating_turret` RotatingTurret `(0,1.55,6)` | Fixed Forward als Bugwaffe `−Z` belassen. External Fixed als **Steuerbord-Wingtip** belassen; die zuvor falsche Flügelwurzel-Angabe wurde in den Designdokumenten korrigiert. Rotating Turret dorsal `+Y` auf `X=0` mit Ruhelage `−Z` belassen und Hüllenkontakt/Rotation prüfen. Keinen ventralen Slot erfinden. |
| **Scout** `ship.m2.scout` — **Sim** | `scout_fixed_forward` FixedForward `(0,-0.5,-14.5)`; `scout_external_turret` External/rotierend `(0,1.55,6)` | Fixed Forward am Bug belassen. External Turret dorsal auf `X=0`, exakten Frame und `−Z`-Ruhelage behalten; die geringe Y-Höhe erfordert eine echte Hüllenkontaktprüfung. Kein ventraler Umzug und keine Umbenennung des Simulations-Typs. |
| **Hauler** `ship.m2.hauler` — **Sim** | `hauler_external_defense` External/rotierend `(0,5.05,9)` | Defense-Turm dorsal und heckseitig auf `X=0` belassen; Frame und Ruhelage `−Z` nicht verändern. Die Rumpflänge des Graybox-Designs beträgt 66 World Units. Keine zusätzliche Unterseitenwaffe ableiten. |

**Dokumentationsabgleich:** In `design.md` Abschnitt 3.1 und `docs/ship-design-proposals.md` ist Standard `F1` jetzt als Steuerbord-Flügelspitze mit `X=13.5` korrigiert. Historische Notizen mit Scout `(8,1.5,6)` oder Hauler `(0,9,9)` widersprechen Rust und dürfen nicht als Grundlage verwendet werden.

### 5.2 Bauschiffe und Jäger 01–06 — sämtliche Frames **Katalog**

| Schiff | Vorhandene IDs und Ist-Positionen | Empfohlene Zielzone, Funktion und Prüfrisiko |
|---|---|---|
| **01 Werft** | `T0(0,9.96,0)`; `U0/1(∓11.8,1.44,23.4)`; `U2/3(∓12.15,2.34,21.7)` | `+Y`: T0 auf dem Brücken-Rückenblock und U0/U1 am Oberdeck; `±X`: U2/U3 an den Schultern. Alle U liegen derzeit achtern statt an Oberdeck/Schultern. Construction-/Transferarme brauchen eigene Arbeitsrichtungen; Portalkran, geschlossene Hülle und T0-Arc dürfen sich nicht behindern. |
| **02 Reparaturwerft** | `T0/1(∓5.1,9.13,-5.76)`; `U0/1(∓11.2,1.32,21.6)`; `U2(-11.55,2.22,19.9)` | `+Y`: T0/T1 bündig auf dem zentralen Schutzdeck. Bug `−Z`: U0 an der Front-Arbeitsplattform; `±X`: U1/U2 in den Seiten-Bolstern, vorzugsweise als echtes Links/rechts-Paar. Derzeit liegen alle U achtern und U2 erzeugt eine zusätzliche Backbord-Belegung. Reparaturreichweite und beide Turm-Arcs gemeinsam prüfen. |
| **03 Bergungswerft** | `T0(0,9.96,0)`; `U0/1(∓12.4,1.44,21.6)`; `U2/3(∓12.75,2.34,19.9)` | `+Y`: T0 mittig auf dem Oberdeck. Bug `−Z`: U0/U1 innen an den geschlossenen Bug-Zangen; bugseitige `±X`: U2/U3 an den Schultern. Sämtliche U liegen derzeit achtern. Greif-/Zerlegwerkzeuge brauchen freien Arbeitsraum; keine offene Skeletthülle als vermeintliche Zange verwenden. |
| **04 Sturmpfeil** | `F0/1(∓2.24,-0.6,-12.24)`; `M0/1(∓4.86,-0.25,0.72)` | F0/F1 als tiefe Bug-Wangen `−Z` und M0/M1 halbversenkt an den Flügelwurzeln `±X` belassen. Keine ventrale Zusatzbelegung nur wegen freier Fläche. Fixed-Konvergenz, Raketen-Blast und Flügelstruktur prüfen. |
| **05 Pfeil** | `F0/1(∓1.92,-0.48,-12.24)` | Beide Fixed eng links/rechts der Nadelspitze am Bug `−Z` belassen. Keine dorsal/ventrale Umverteilung erforderlich; Mündungsfreiheit und schmale Nase prüfen. |
| **06 Spähpfeil** | `F0(0,-0.6,-13.68)`; `U0/1(∓5.2,0.48,10.8)` | F0 unter/in der Nase mit Aim `−Z`; U0/U1 bündig in Flügel-/Flanken-Pods `±X` belassen. Die aktuelle generische Hecklage und Richtung `−Z` bilden keine individuellen Sensor-Pods ab. Sensorblick und Winglet-/Triebwerksfreiheit festlegen; kein ventraler Slot erzwingen. |

### 5.3 Händler, Schürfschiffe und Multiklass 07–14 — sämtliche Frames **Katalog**

| Schiff | Vorhandene IDs und Ist-Positionen | Empfohlene Zielzone, Funktion und Prüfrisiko |
|---|---|---|
| **07 Karawane** | `T0/1(∓6,11.774,-4.8)`; `U0/1(∓13,1.68,18)`; `U2/3(∓13.35,2.58,16.3)`; `U4/5(∓13.7,1.68,14.6)` | U0–U5 als 3×2 seitliche Frachtplätze `±X` belassen. `+Y`: T0 auf dem Bug-Deck und T1 auf der Heck-Brücke, gemäß `design.md` jeweils `X=0`. Derzeit steht ein vorderes Paar bei `X=±6`. Frachtzug-Gelenke, Containerwechsel und beide Rotationsräume prüfen; die Mittellinienwahl ist eine schiffsspezifische Entscheidung, keine globale Großschiffsregel. |
| **08 Kontor** | `T0(0,8.41,0)`; `U0/1(∓10,1.2,13.2)` | `+Y`: T0 auf dem Brückendach `X=0`. U0/U1 als zwei Containerbuchten **vor** der hohen Heck-Brücke am tiefen Arbeitsdeck; Seite versus ventrale Bucht erst nach Hüllenmessung festlegen. Derzeit liegt das Paar bei `Z=+13.2` hinter/neben der Brücke. Kranausleger und Cargo-Zugang dürfen T0 nicht blockieren. |
| **09 Kurier** | `T0(0,5.046,0)`; `U0(5.58,1.2,5.04)` | `+Y`: T0 mittig hinter dem Cockpit `X=0`; **`−Y`: U0 als mittiger, bündiger Bauch-Tresor**. Derzeit ist U0 steuerbord, über der Mittellage und achtern. Ein separat gebauter VaultPod ist nicht automatisch der U0-Frame; Frame und sichtbare Geometrie müssen zusammengeführt und Landeraum/Öffnungsrichtung geprüft werden. |
| **10 Vermessungsstern** | `T0(0,7.272,0)`; `U0/1(∓10.6,1.08,13.8)`; `U2/3(∓10.95,1.98,12.1)` | U0/U1 an den Bug-Flanken `±X`; **`+Y`: U2/U3 am dorsalen Sensor-Querbalken** und T0 vor dem Heckantrieb. Derzeit sind alle U achtern/seitlich und `−Z` ausgerichtet. Rotierende Messkränze benötigen eigenen Rotationsraum; Sensorrichtungen und T0-Arc dürfen sich nicht überdecken. |
| **11 Schürfer** | `T0(0,8.888,0)`; `U0/1(∓11.8,1.32,15)`; `U2(-12.15,2.22,13.3)` | U0/U1 seitlich um den Bug-Einzug `±X`; **`−Y`: U2 als dritter Punkt des Bug-Dreiecks**; `+Y`: T0 auf dem Heck-Bunker. Derzeit ist T0 mittig, alle U liegen achtern und U2 ist ein zusätzlicher Backbordplatz. Mining-Laser brauchen eine explizite Ziel-/Funktionsrichtung, vollen 3D-Arc und freien Austritt für Erzstaub. |
| **12 Gassammler** | `T0(0,9.696,0)`; `U0/1(∓11.2,1.44,14.4)`; `U2(-11.55,2.34,12.7)` | U0/U1 seitlich am vorderen Scoop-Kragen `±X`; **`−Y`: U2 als ventrale Ergänzung am Kragen**; `+Y`: T0 auf der Heck-Kabine. Derzeit liegen alle U achtern. Die Sammlerfunktion bleibt bugsichtig; Mount-Normale und Gas-Funktionsrichtung getrennt definieren und Drucktanks/Turm-Arc prüfen. |
| **13 Wechselwerk** | `E0/1(∓9.66,5.046,-4.8)`; `E2/3(∓9.66,5.046,4.8)` | Je zwei Plätze pro seitlichem Holm: E0/E1 vorn, E2/E3 hinten; Lager dorsal `+Y`, Holme `±X`. Die Koordinaten sind weitgehend konsistent und werden **nicht** allein zur Unterseitennutzung verlegt. Fest `−Z`, drehbare Alternative mit Ruhelage `−Z` und freier Rotation. Geschlossene Mittenhülle, Wechsel nur im angedockten Zustand und beide Modi gemeinsam prüfen. |
| **14 Allrounder** | `F0(0,-1.5,-16.72)`; `T0(0,8.41,0)`; `U0/1(∓10.6,1.2,13.2)`; `U2(-10.95,2.1,11.5)` | F0 unter dem Bug `−Z`; `+Y`: T0 hinter der kompakten Brücke und **U2 dorsal auf `X=0`**; U0/U1 links/rechts `±X`. Derzeit ist U2 ein weiterer Backbord-Heckplatz. Kassettenwechsel nur im angedockten Zustand; externe Generator-/Capacitor-Pakete benötigen eine ausdrückliche Freigabe und dürfen T0 nicht einschränken. |

### 5.4 Fregatten, Korvetten und Kanonenboote 15–22 — sämtliche Frames **Katalog**

| Schiff | Vorhandene IDs und Ist-Positionen | Empfohlene Zielzone, Funktion und Prüfrisiko |
|---|---|---|
| **15 Dauerwache** | `F0/1(∓5.76,-1.2,-19.72)`; `T0/1(∓5.4,8.96,-4.64)`; `U0/1(∓11.8,1.2,17.4)`; `U2(-12.15,2.1,15.7)` | F0/F1 in Bug-Kasematten `−Z`; **`+Y`: T0/T1 gestuft auf `X=0`** gemäß Schiffdesign, nicht als vorderes Paar. U0/U1 seitlich mittschiffs `±X`; **`−Y`: U2 als geschützter ventraler Mittelbau-Slot** wird als konkrete Umsetzung vorgeschlagen. Derzeit liegen alle U achtern. Externe Core-Module, Servicezugang und gestufte Turm-Arcs prüfen. |
| **16 Tiefenjäger** | `F0/1(∓5.44,-1.2,-19.04)`; `T0(0,8.96,0)`; `M0/1(∓10.66,-0.5,1.12)`; `U0/1(∓11.2,1.2,16.8)` | F im scharfen Bug `−Z`; M0/M1 seitlich mittschiffs `±X`; **`+Y`: T0 hinten dorsal**. **`−Y`: U0 im Bug-Kiel**, U1 heckseitig; die genaue Heckflächennormale ist noch zu messen. Derzeit ist T0 mittig und beide U liegen achtern. Tiefensensorik und Waffenarcs vollständig in 3D sowie Kontakt am Ventral-Kiel prüfen. |
| **17 Konvoischild** | `T0/1(∓5.7,9.856,-4.8)`; `M0/1(∓11.82,-0.55,1.2)`; `U0/1(∓12.4,1.32,18)` | **`+Y`: M0/M1 als Starter auf dem breiten Vorderdeck**, T0/T1 auf erhöhten Schulter-Sponsons `±X`; U0 `+Y` am Radarsockel und U1 heckseitig. Derzeit ist M seitlich und U ein achtern liegendes Paar. Radar, Starter-Blast und beide Turm-Arcs müssen gemeinsam entflochten werden. |
| **18 Küstenschwarm** | `T0(0,5.964,0)`; `M0/1(∓7.76,-0.35,0.76)`; `M2/3(∓7.76,0.45,2.56)`; `U0(7.44,1.4,6.84)` | M0–M3 als 2×2-Flankenbatterien `±X` belassen; **`+Y`: T0 am Brücken-Heck**; **`−Y`: U0 mittig im Heck-Bauch**. Derzeit ist T0 mittig und U0 liegt auf `+X/+Y`. Raketen-Blast, Cargo-Öffnung und Turmrotation prüfen. |
| **19 Küstenspeer** | `F0/1(∓3.52,-0.84,-12.24)`; `T0(0,5.964,0)`; `U0(6.82,1.4,6.48)` | F0/F1 entlang der Speer-Nase `−Z`; **`+Y`: T0 hinter dem Cockpit `X=0`**. U0 vor dem Antrieb; als konkrete Ober-/Unterseitenempfehlung **`−Y` als geschützte Capacitor-Servicebucht**, sofern externe Core-Module freigegeben werden. Derzeit liegt U0 auf `+X/+Y`. Servicezugang und Landeraum prüfen. |
| **20 Tarnessel** | `F0(0,-0.9,-14.06)`; `T0(0,5.112,0)`; `U0/1(∓8.2,0.72,11.1)` | F0 bündig im Bug `−Z`; **`+Y`: T0 tief versenkt im Rücken**; U0/U1 in seitlichen Facetten `±X` belassen. Keine ventrale Zusatzbelegung. Versenkte Turmklappe, Signaturwirkung und Rotationsraum gemeinsam betrachten; keine abstehenden Utility-Kästen. |
| **21 Glaskanne** | `F0/1(∓4.16,-0.84,-11.56)`; `F2/3(∓4.76,-0.84,-9.76)`; `T0(0,5.733,0)`; `M0/1(∓8.34,-0.35,0.68)` | F0–F3 paarig in den vorderen Waffenholmen `−Z`; M0/M1 außen an den Wurzeln `±X`; **`+Y`: T0 hinter dem Cockpit**. Weitgehend konsistent, keine erzwungene Unterseitenwaffe. Energiezuführung, Rückstoßstrukturen, Radiatoren und Point-Defense-Arc prüfen. |
| **22 Salve** | `T0(0,4.914,0)`; `M0/1(∓7.76,-0.3,0.64)`; `M2/3(∓7.76,0.5,2.44)`; `M4/5(∓7.76,1.3,4.24)` | M0–M5 als gestaffelte 3×2-Schulterbuchten `±X` belassen; **`+Y`: T0 mittig vor dem Heck**. Die vorhandene vertikale Staffelung von tieferen zu höheren Reihen bleibt erhalten; deshalb ist kein zusätzlicher ventraler Starter nötig. Blast-Trennung und freier Turm-Arc sind entscheidend. |

### 5.5 Tanker, Träger, Zerstörer und Minenabwehr 23–30 — sämtliche Frames **Katalog**

| Schiff | Vorhandene IDs und Ist-Positionen | Empfohlene Zielzone, Funktion und Prüfrisiko |
|---|---|---|
| **23 Außenpostentank** | `T0/1(∓6.6,12.12,-5.12)`; `U0/1(∓14.2,1.8,19.2)`; `U2/3(∓14.55,2.7,17.5)`; `U4/5(∓14.9,1.8,15.8)` | U0–U5 als 3×2 massive Transfer-/Andockbuchten `±X` belassen. **`+Y`: T0 am Bug- und T1 am Heck-Schutzschild**, gemäß `design.md` jeweils `X=0`; derzeit steht ein vorderes Paar. Transferraum, Schlauch-/Armbewegung, Tankstruktur und Turm-Arcs prüfen; externe Generator-/Capacitor-Pakete bleiben freigabepflichtig. |
| **24 Tanker** | `T0/1(∓6,11.312,-4.64)`; `U0/1(∓13,1.68,17.4)`; `U2/3(∓13.35,2.58,15.7)` | U0–U3 als 2×2 seitliche Transfer-Schultern **mittschiffs** `±X`; **`+Y`: T0 vorn und T1 hinten**. Derzeit stehen beide Türme vorn und die U eher achtern. Mittellinie oder Sponsons für die großen Türme ausdrücklich nach Arc-Messung wählen; Tankröhren und Transferarme dürfen keine Kollision bilden. |
| **25 Kronenträger** | `T0/1(∓9,13.158,-6.72)`; `T2/3(∓9,14.058,-4.52)`; `U0/1(∓19,1.68,25.2)`; `U2/3(∓19.35,2.58,23.5)`; `U4/5(∓19.7,1.68,21.8)`; `U6/7(∓20.05,2.58,20.1)` | T0–T3 an vier **seitlichen Ecksponsons unter der Deckkante**, nicht auf dem freien `+Y`-Flugdeck. U0/U1 als große Heck-Hangartore mit zu prüfender Richtung `+Z`; U2–U7 als seitliche Galeriebuchten `±X`. Derzeit liegen T dorsal vorn und alle U achtern mit `−Z`. Flugbetrieb, Deckkante, Hangartorrichtung und Turm-Arcs gemeinsam prüfen. |
| **26 Landungsfalke** | `T0/1(∓8.4,13.955,-6.08)`; `U0/1(∓17.8,1.8,22.8)`; `U2/3(∓18.15,2.7,21.1)`; `U4/5(∓18.5,1.8,19.4)` | **`+Y`: T0/T1 diagonal Bug/Heck**, nicht als derzeitiges vorderes Paar. U0/U1 als Bug-/Seiten-Abwurfbuchten `−Z`/`±X`; U2–U5 an den Flanken `±X`. Derzeit liegen alle U achtern. Zweiflügelige Bug-Schleuse, geschlossene Hülle im geschlossenen Zustand sowie Start-/Bergungsraum prüfen. |
| **27 Luftschild** | `F0/1(∓7.04,-1.44,-24.48)`; `T0/1(∓6.6,10.884,-5.76)`; `M0/1(∓13.56,-0.6,1.44)`; `M2/3(∓13.56,0.2,3.24)`; `U0/1(∓14.2,1.44,21.6)` | F0/F1 an Bug-Flanken `−Z`; **`+Y`: M0–M3 als 2×2-Vorderdeck-Starter**, T0 vor und T1 hinter der Zitadelle, U0 `+Y` als Feuerleitung; U1 mittschiffs an der noch zu wählenden Servicefläche. Derzeit ist M seitlich, beide T vorn und U achtern. Dies ist der kritischste Arc-Fall: Radar, Starter-Blast, Fixed und beide Türme vollständig in 3D entflechten. |
| **28 Sturmgeleit** | `F0/1(∓6.72,-1.44,-23.8)`; `F2/3(∓7.32,-1.44,-22)`; `T0/1(∓6.3,10.884,-5.6)`; `M0/1(∓12.98,-0.6,1.4)`; `U0/1(∓13.6,1.44,21)` | F0–F3 als 2×2-Bugbatterien `−Z`; M0/M1 in Schulter-Wangen `±X`; **`+Y`: T0/T1 auf den Heck-Flanken `±X`**. U0 dorsal hinter der Gefechtsbrücke, U1 seitlich/heckseitig; genaue Flächen nach Hüllenmessung. Derzeit liegen T vorn und U achtern. Heck-Türme gegen Triebwerke und Radiatoren sowie Reparatur-/Sensorrichtungen prüfen. |
| **29 Minengeleit** | `T0/1(∓6,7.173,-4.32)`; `U0/1(∓13,1.08,16.2)`; `U2/3(∓13.35,1.98,14.5)` | U0/U1 vorn außen `±X`; U2/U3 am Heck-/Schulter-Rahmen `±X`; **`+Y`: T0 mittig vorn und T1 an der Brücke**, nicht als vorderes Paar. Derzeit liegen U0/U1 achtern. Routen-Sensoren und Räumsysteme brauchen eigene Vorwärts-/Abwärtsrichtungen und vollen 3D-Arbeitsraum; sie werden nicht als Schiffszielwaffen umgedeutet. |
| **30 Minenjäger** | `T0(0,7.173,0)`; `U0/1(∓11.8,1.08,15)`; `U2/3(∓12.15,1.98,13.3)` | **`+Y`: T0 hinten auf der Brücke**; U0 im Doppelbug `−Z`, **`−Y`: U1 in der tiefen Optik-Wanne**, U2/U3 als flankierende Neutralisationsbuchten `±X`. Derzeit ist T0 mittig und sämtliche U liegen achtern. Sensor- und Effektorrichtung getrennt definieren; Klassifikation, Neutralisation und Turm-Arc vollständig in 3D prüfen. |

## 6. Baseline-Konflikt bei Schiffen 01–06

Die folgenden Werte sind ebenfalls `catalog_proposal`. X/Y und Richtungen bleiben zwischen den beiden Ständen gleich; längenabhängige Z-Werte ändern sich. Bei 07–30 stimmen die Geometrieparameter von `data.rs` und archiviertem Job überein.

| Schiff | Länge `data.rs` → archivierter Job | Betroffene Z-Positionen `data.rs` → Job |
|---|---:|---|
| 01 Werft | 56 → 78 | U0/1 `16.8→23.4`; U2/3 `15.1→21.7`; T0 bleibt `0` |
| 02 Reparaturwerft | 52 → 72 | T0/1 `−4.16→−5.76`; U0/1 `15.6→21.6`; U2 `13.9→19.9` |
| 03 Bergungswerft | 54 → 72 | U0/1 `16.2→21.6`; U2/3 `14.5→19.9`; T0 bleibt `0` |
| 04 Sturmpfeil | 24 → 36 | F0/1 `−8.16→−12.24`; M0/1 `0.48→0.72` |
| 05 Pfeil | 22 → 36 | F0/1 `−7.48→−12.24` |
| 06 Spähpfeil | 23 → 36 | F0 `−8.74→−13.68`; U0/1 `6.9→10.8` |

**Empfehlung:** Vor einem Rebuild pro Schiff ausdrücklich festlegen, ob die aktuelle Viewer-Geometrie oder die längere archivierte Job-Geometrie die neue Baseline ist. Danach `data.rs`, Generator und Job gemeinsam angleichen. Keinen der beiden Stände stillschweigend als allein verbindlich erklären.

## 7. Empfohlene Umsetzung in kleinen Schritten

1. **Zuerst drei unterschiedliche Piloten statt 33 gleichzeitiger Rebuilds:**
   - **Kurier:** einfacher, eindeutiger Fall für dorsal T0 und ventral U0 einschließlich Frame-/VaultPod-Abgleich.
   - **Schürfer:** seitlich/ventrales Utility-Dreieck am Bug und explizite Mining-/Funktionsrichtungen.
   - **Luftschild:** dichter dorsal liegender Verbund aus Deckstartern, Türmen und Feuerleitung als strengster Arc-Test.
2. **M2 getrennt behandeln:** Standard/Scout/Hauler nur mit unveränderten Simulationsframes auf Hüllenkontakt, echte Versenkung und Rotationsfreiheit prüfen. Die Dokumentationskorrektur zu Standard F1 ist davon unabhängig.
3. **Vor dem Modellieren messen:** Hüllenoberfläche, Socket-Kontakt, Mount-Normale, Funktionsrichtung, Modulgröße, Kollision und Arc-Volumen je Pilot festhalten. Erst danach exakte neue Katalogkoordinaten eintragen.
4. **Synchron ändern und prüfen:** `data.rs`, Job-Generator, konkrete Jobs und Tests gemeinsam aktualisieren. Nur freigegebene Piloten bauen; Ober-, Unter-, Bug-/Heck-, Kollisions- und Hardpoint-Debugviews tatsächlich sichten.
5. **Erst nach visueller und technischer Abnahme ausrollen:** Die übrigen Schiffe folgen in kleinen Gruppen. Keine Massenproduktion und keine Übernahme alter `passed`-Berichte als neue Freigabe.

## 8. Abnahmekriterien für die spätere Umsetzung

- Alle 33 Schiffe und ihre IDs bleiben ausdrücklich gezählt; jede Anzahländerung wird als eigene Designentscheidung dokumentiert.
- Die sechs M2-Frames bleiben unverändert, sofern nicht ein separater Simulationsauftrag mit Headless-Tests vorliegt.
- Jeder Konzeptframe bleibt als `catalog_proposal` gekennzeichnet und wird niemals nachträglich als `simulation_definition` etikettiert.
- Socket und Hülle haben nachweisbaren Kontakt; die Hülle bleibt geschlossen; die Vertiefung verändert nachweislich die Zielgeometrie in jedem vorgesehenen LOD.
- Fixed-, Turret-, Missile- und Utility-Richtungen werden getrennt von der Montagefläche definiert; Heck- und Ventralsysteme erben nicht pauschal `−Z`.
- Feuer- und Arbeitsarcs, Turmrotation, Mündungen, Blast, Transfer- und Arbeitsraum werden im vollen 3D-Raum geprüft.
- Die 28 aktiven Waffen bleiben von der Schiffsarchivierung und dieser Konzeptdokumentation unverändert.
- Es wird kein Runtime-, Viewer- oder Android-Gerätetest behauptet, der nicht tatsächlich durchgeführt wurde.
