# Erster 3D-Testsektor

> **Historische Sektorbaseline:** Dieses Dokument beschreibt die M1-/frühen M2-Stände einschließlich ihrer damaligen Scout- und Stationskonfiguration, nicht die aktuelle Sektorbelegung. Der aktuelle Stand steht in [`STATUS.md`](../STATUS.md) und [`README.md`](../README.md).

Der Gesamtplan und die späteren Ausbaustufen stehen in [mvp.MD](../mvp.MD). Der beschriebene Sektor entspricht M1 und verwendet echte 3D-Positionen statt einer flachen 2D-Simulation.

**Historischer M1-Abschnitt:** Die folgenden M1-Regeln, 30 Tests und Geräte-Nachweise bleiben als Baseline erhalten. Der aktuelle modulare Stand mit Waffen, Energie, Fracht und Stationen ist in [M2](m2.md) dokumentiert; dessen finale A15-Abnahme ist separat und noch offen.

## Start

```bash
cargo run -p navpoint --locked
```

Unter Linux wird derzeit der X11-Pfad verwendet. Wayland ist nicht direkt aktiviert; ein X11-Desktop beziehungsweise eine entsprechende Kompatibilitätsschicht und ein funktionierender wgpu-Grafiktreiber werden benötigt.

## Sichtbare Elemente

- **Scout-Runtime-GLB:** alle Schiffe (Spieler und NPCs) verwenden das freigegebene `ship.m2.scout.lod0.glb`; ohne Asset bleibt das Schiff unsichtbar (kein Platzhalter mehr)
- **Lila Raute (Jumpgate):** je Sektor ein Gate-Platzhalter; das Beispiel verbindet Startsektor und Blausektor
- **Zweiter Sektor:** Blausektor mit genau einer blauen Station; beim Sprung wird der alte Sektor entladen und der neue geladen und simuliert
- **Cyanes Low-poly-Schiff:** freies Spielerschiff
- **Gelbes Low-poly-Schiff:** angedocktes Spielerschiff
- **Grüne Low-poly-Schiffe:** aktive NPCs mit sichtbarer Wegpunktlinie
- **Violette Low-poly-Schiffe:** inaktive NPCs ohne Wegpunktsteuerung
- **Low-poly-Stationen auf Y = 0, Y = +120 und Y = −100** in Orange, Pink und Blau
- **Reichweitenkugeln und Höhenlinien:** Dockingradius und räumliche Position der Stationen
- **Bodenraster und Sektorwürfel:** Orientierung im 1200 × 500 × 1200 Einheiten großen Volumen
- **Schieberegler:** Schub, Neutral oder Bremse
- **Virtueller Joystick:** Gier und Nick per Touch oder Maus
- **Taste `DOCKEN`/`UNDOCKEN`:** Docking-Manöver
- **Taste `MENU`:** modales Einstellungsfenster mit Pufferstatus, dynamischer UI-Größe, optionaler FPS-Anzeige und Log-Export

## Steuerung

| Eingabe | Wirkung |
| --- | --- |
| Slider oben / `W` | Vorwärtsschub |
| Slider Mitte | Automatische Bremsung |
| Slider unten / `S` | Verstärkte Bremsung, kein Rückwärtsgang |
| `Joystick horizontal` oder `A`/`D` | Gier nach links/rechts |
| `Joystick vertikal` oder `R`/`F` | Nick nach oben/unten und damit Höhenkurs |
| `,` / `.` | Rollen nach links/rechts |
| Pfeil links/rechts | Kamera um das Schiff schwenken |
| Pfeil hoch/runter | Kamera heben/senken (auch unter das Schiff) |
| `Pos1` | Kamera zurück hinter das Schiff |
| `Tab` | Zwischen Holk (Start) und Scout wechseln; Amboss- und Stationsbuchten sind nur für den Scout, der Dockarm nur für den Holk |
| `E` nahe am Amboss oder an der Bergungsstation (links vom Start) | Andocken anfragen, abbrechen, ablegen (Leitführung, `design.md` §4.14 und §4.15) |
| `DOCKEN`/`UNDOCKEN` oder `E` | Nächste Station im vollen 3D-Radius anfliegen beziehungsweise verlassen |
| `MENU` | Einstellungsfenster und Log-Export öffnen |
| `Esc` | Einstellungsfenster schließen beziehungsweise Anwendung beenden |

## Implementierte Regeln

- Fester Simulationsschritt mit 60 Hz und `Vec3`-Positionen und -Geschwindigkeiten.
- Spieler-Beschleunigung 240 Einheiten/s², Höchstgeschwindigkeit 160 Einheiten/s.
- Ohne Schub bremst das Schiff mit 80 Einheiten/s² bis zum Stillstand.
- Negativer Schubwert bremst mit 240 Einheiten/s²; die Geschwindigkeit wird niemals negativ.
- Giergeschwindigkeit 2,5 rad/s, Nickgeschwindigkeit 1,8 rad/s und Nickbegrenzung auf ±1,2 rad.
- Die Bewegung folgt immer der Schiffsnase; Kursänderungen richten auch die vorhandene Bewegung neu aus.
- Drei Stationen auf Y = 0, +120 und −100; Docking nutzt den vollen euklidischen 3D-Abstand bis 75 Einheiten.
- Bei mehreren erreichbaren Stationen wird die nächste ausgewählt.
- Aktivierungsradius für NPCs: 240 Einheiten im 3D-Raum.
- Aktive NPCs steuern ihre 3D-Wegpunkte mit 42 Einheiten/s an; inaktive NPCs driften mit 20 % ihrer letzten Bewegung weiter.
- Während des Dockings werden Schub, Gier und Nick ignoriert. Undocken platziert das Schiff 46 Einheiten über der Station.

## Bewusste Nicht-Ziele

M1 enthält noch keine externen GLTF-Modelle, Texturen, Schatten, Fraktionen, Waffen, Module, Fracht, Passagiere, Stationsbau, Flottenbefehle, Strategiekarte, NPC-Neugenerierung, Savegames, Sound oder ein vollständiges HUD. Die spätere Reihenfolge ist in [mvp.MD](../mvp.MD) festgelegt.

## Tests

```bash
cargo test --workspace --locked
```

Die zehn Integrationstests decken Beschleunigung, automatisches Bremsen, Bremsen ohne Rückwärtsfahrt, Gier und Nick, Sektorgrenzen, 3D-Docking und Undocking, unterschiedliche Stationshöhen, inaktiven NPC-Drift und Reproduzierbarkeit ab. Sechs weitere Unit-Tests prüfen die Eingabemischung, Joystick-Achsen, Deadzone und Radialbegrenzung, Press/Drag/Release mit Pointer-Capture, Click-Aktivierung und das Aufheben des `Pressed`-Zustands der Docking-Taste sowie die Control-Skalierung bei unverändertem globalem `UiScale`. Sieben Logging-Tests decken strukturierte Ereignisse, die Navpoint-/Extern-Filterung, Ringpuffer-Verdrängung, Byte-Limit, UTF-8-Grenzen, den tatsächlichen Datei-Export und das FPS-Logintervall ab. Vier Settings-Tests prüfen die Skalierung an beiden Grenzen, den FPS-Schalter, die FPS-Anzeige und das adaptive Topbar-Layout. Drei weitere Speichertests decken Standardwerte bei fehlender Datei, Roundtrip mit Ersetzen sowie ungültige Dateien und Skalierungsgrenzen ab: **30 Tests insgesamt**.

## Logging und Export

`MENU` öffnet das Einstellungsfenster über eine adaptive obere Leiste, die bei vergrößerten Controls in die Mitte rückt. **UI GROESSE** skaliert Joystick, Gas/Bremse und Docking-Button einschließlich Schrift und Abständen zur Laufzeit zwischen 75 % und 125 %; das Einstellungsfenster selbst bleibt unskaliert. **FPS: AUS/AN** schaltet die Einblendung oben rechts um; aktuelle FPS, geglättete FPS und Framezeit werden unabhängig davon höchstens einmal pro Sekunde unter `navpoint::performance` captured. Beide Einstellungen werden nach einer kurzen Schreibverzögerung und beim regulären Beenden in `settings.cfg` gespeichert und beim nächsten Start geladen. Der Export enthält Navpoint-Ereignisse mit `TRACE`; externe Ziele verwenden standardmäßig `INFO` sowie die spezifischen Ausnahmen aus Bevys `DEFAULT_FILTER`. Die Konsole bleibt auf `INFO` begrenzt. Der Ringpuffer fasst 50.000 Einträge oder 16 MiB und dokumentierte Verdrängung im Exportkopf. Unter Android wird nach `Android/data/dev.navpoint.prototype/files/logs` exportiert, auf Linux in das Benutzer-Datenverzeichnis. Desktop-Smoke-Test und physischer Android-Test haben Fenster, Export-Observer und echte Exportdateien geprüft. Die kontrollierte Control-Skalierung ist Headless und mit Version 13 auf dem Galaxy A15 laufzeit-verifiziert; die Geräte-Nachweise stehen unten.

## Android-Hinweis

Das APK paketiert denselben Spielstand für `arm64-v8a` ab Android 12/API 31. Slider, Joystick, Docking-Taste und Einstellungsfenster unterstützen Touch und Maus; `sensorLandscape` lässt beide Querformate zu und sperrt Porträt. Der Nutzer-Test der Joystick-/Modell-Version 3 war erfolgreich und ohne Crash. Bau und Installation sind unter [Android-APK](android-apk.md) beschrieben.

**Geräte-Nachweis Version 6:** `0.1.0-local-button-fix` (versionCode 6, targetSdk 37) wurde am 25.12.2026 als Update auf einem Samsung Galaxy A15 (SM-A156B, Android 16/API 36) installiert und kalt gestartet. Der Regressionstest der Version 5 hatte hängende `Pressed`-Zustände durch `ActivateOnPress` aufgedeckt; Version 6 verwendet den Standard-Click beim Loslassen.

- **Menü und Export:** Zwei vollständige Öffnen-/Schließen-Zyklen mit Export dazwischen wurden mit realistischen 250-ms-Touches durchgeführt. `Settings opened` und `Settings closed` wurden je zweimal protokolliert; `MENU` kehrte nach jedem Schließen zur Basisfarbe statt zum `Pressed`-Zustand zurück. Ein null millisekunden langer `adb input tap` erzeugt keinen vollständigen Click und ist für diese Aktionsbuttons kein gültiger Test.
- **Docking:** In zwei Docking-/Undocking-Zyklen wurden insgesamt zwei `Docked at`- und zwei `Undocked from`-Ereignisse protokolliert. Die Positionen wechselten zwischen `(-180, 0, 0)` mit `docked=true` und `(-180, 46, 0)` mit `docked=false`; die Taste blieb danach jeweils nicht `Pressed`.
- **Flug und Joystick:** Der Slider erreichte exakt `1.0`, `-1.0` und `0.0`. Der Anflug stoppte bei `Z=9.333354` in Dockingreichweite. Der Joystick veränderte Yaw auf `0.5779935` und Pitch auf `0.4078645`; beim Loslassen gingen beide Eingaben auf `0.0` zurück. Der anschließende Kursflug veränderte die Position und wurde bei `(-223.16183, 80.270584, -66.5398)` mit Geschwindigkeit null und neutralem Slider gestoppt.
- **Exportdatei:** `navpoint-1798215944-198509-13661.log` wurde per ADB geholt und geprüft: 57.299 Bytes, `captured=192`, `retained=192`, `dropped=0`, Navpoint-Targets für Lifecycle, Simulation und Settings vorhanden sowie keine externen TRACE-/DEBUG-Einträge.
- **Stabilität:** Beim Kontrollpunkt nach über zwei Minuten lief derselbe App-Prozess weiter im Vordergrund mit sekündlichen Simulations-Snapshots und ohne Crashmarker.

**Geräte-Nachweis Version 13:** `0.1.0-local-settings-track` (versionCode 13, targetSdk 37) wurde am 25.12.2026 mit dem vorhandenen Debug-Schlüssel als Update ohne Deinstallation auf demselben Galaxy A15 installiert. APK-SHA-256: `288415e632ee76f48824b6cdb8c9295383d463ebee1ee05e6093e0371baced6d`.

- **Persistente Settings:** Die PIDs 16482, 16881 und 17021 protokollierten nach getrennten Kaltstarts jeweils `Settings restored scale=1.25 show_fps=true`. Der Slider setzte exakt `1.0` und anschließend wieder `1.25`; FPS aus/ein wurde ebenfalls gespeichert. Die Schreibvorgänge erfolgten jeweils etwa 0,5 Sekunden nach der Änderung. Die 125-%-Ansicht hielt alle interaktiven Controls sichtbar und das Einstellungsfenster bedienbar.
- **Schub und Joystick:** Der Schubregler erreichte exakt `1.0` und `-1.0`. Der neutrale Mittelpunkt lag wieder bei `(407, 671.5)` und meldete `-0.0`; das ist IEEE-754-gleich `0.0` und wird als `NEUTRAL` angezeigt, der frühere Offset `-0.07000000029802322` trat nicht mehr auf. Horizontale und vertikale Joystick-Bewegung wurden per Held-Screenshot und Log geprüft; beim Loslassen gingen `turn` und `pitch` jeweils exakt auf `0.0` zurück.
- **Menü:** Sowohl der erste als auch der abschließende Schließen-Vorgang protokollierte `Settings closed` mit anschließendem `control_input_count=0`; es gab also keinen unbeabsichtigten Flugimpuls.
- **Docking:** Der kontrollierte Anflug stoppte bei `(-180, 0, 46.666668)` mit Geschwindigkeit null innerhalb des 75-m-Radius. Docking setzte die Position auf `(-180, 0, 0)` mit `docked=true`, Undocking auf `(-180, 46, 0)` mit `docked=false`.
- **Exporte:** Der Settings-Export umfasste 347.504 Bytes und 1.274 Einträge; der finale Export `navpoint-1798220012-717881-17021.log` umfasste 171.889 Bytes und 616 Einträge, jeweils `dropped=0`. Beide wurden per ADB geholt und auf Settings-, FPS- und Simulations-Ereignisse geprüft; der finale enthielt zusätzlich `Docked at` und `Undocked from`. Bei beiden stammten TRACE/DEBUG-Einträge ausschließlich von Navpoint-Targets; Crashmarker fehlten. SHA-256 des finalen Exports: `84b5876e76997a232204c87b378366a0beda4a4c9c8bc9a48c1331ca18a3fc23`.
- **Stabilität:** Version 13 lief in zwei Sitzungen über fünf beziehungsweise über drei Minuten mit unveränderter PID, sichtbarer 3D-Simulation und fortlaufenden sekündlichen Snapshots. Der separate 150-Sekunden-Stabilitätstest endete am 25.12.2026 um 17:34:11 UTC (18:34:11 lokaler Logcat-Zeit) mit PID 17021 in `topResumedActivity`; Snapshots liefen bis 17:34:21 UTC weiter. Es fehlten `AndroidRuntime`, `FATAL EXCEPTION`, `panicked`, `ERROR_FRAGMENTED_POOL`, `RecreationAttempt` und `Segmentation fault`.
