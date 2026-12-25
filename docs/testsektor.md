# Erster 3D-Testsektor

Der Gesamtplan und die späteren Ausbaustufen stehen in [mvp.MD](../mvp.MD). Dieser Sektor entspricht M1 und verwendet echte 3D-Positionen statt einer flachen 2D-Simulation.

## Start

```bash
cargo run -p navpoint --locked
```

Unter Linux wird derzeit der X11-Pfad verwendet. Wayland ist nicht direkt aktiviert; ein X11-Desktop beziehungsweise eine entsprechende Kompatibilitätsschicht und ein funktionierender wgpu-Grafiktreiber werden benötigt.

## Sichtbare Elemente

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
- **Taste `MENU`:** modales Einstellungsfenster mit Pufferstatus und Log-Export

## Steuerung

| Eingabe | Wirkung |
| --- | --- |
| Slider oben / `W` oder Pfeil hoch | Vorwärtsschub |
| Slider Mitte | Automatische Bremsung |
| Slider unten / `S` oder Pfeil runter | Verstärkte Bremsung, kein Rückwärtsgang |
| `Joystick horizontal` oder `A`/`D` | Gier nach links/rechts |
| `Joystick vertikal` oder `R`/`F` | Nick nach oben/unten und damit Höhenkurs |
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

Die zehn Integrationstests decken Beschleunigung, automatisches Bremsen, Bremsen ohne Rückwärtsfahrt, Gier und Nick, Sektorgrenzen, 3D-Docking und Undocking, unterschiedliche Stationshöhen, inaktiven NPC-Drift und Reproduzierbarkeit ab. Fünf weitere Unit-Tests prüfen die Eingabemischung, Joystick-Achsen, Deadzone und Radialbegrenzung, Press/Drag/Release mit Pointer-Capture sowie Click-Aktivierung und das Aufheben des `Pressed`-Zustands der Docking-Taste. Sechs Logging-Tests decken strukturierte Ereignisse, die Navpoint-/Extern-Filterung, Ringpuffer-Verdrängung, Byte-Limit, UTF-8-Grenzen und den tatsächlichen Datei-Export ab: **21 Tests insgesamt**.

## Logging und Export

`MENU` oben links öffnet das Einstellungsfenster. Der Export enthält Navpoint-Ereignisse mit `TRACE`; externe Ziele verwenden standardmäßig `INFO` sowie die spezifischen Ausnahmen aus Bevys `DEFAULT_FILTER`. Die Konsole bleibt auf `INFO` begrenzt. Der Ringpuffer fasst 50.000 Einträge oder 16 MiB und dokumentierte Verdrängung im Exportkopf. Unter Android wird nach `Android/data/dev.navpoint.prototype/files/logs` exportiert, auf Linux in das Benutzer-Datenverzeichnis. Desktop-Smoke-Test und physischer Android-Test haben Fenster, Export-Observer und echte Exportdateien geprüft.

## Android-Hinweis

Das APK paketiert denselben Spielstand für `arm64-v8a` ab Android 12/API 31. Slider, Joystick, Docking-Taste und Einstellungsfenster unterstützen Touch und Maus; `sensorLandscape` lässt beide Querformate zu und sperrt Porträt. Der Nutzer-Test der Joystick-/Modell-Version 3 war erfolgreich und ohne Crash. Bau und Installation sind unter [Android-APK](android-apk.md) beschrieben.

**Geräte-Nachweis Version 6:** `0.1.0-local-button-fix` (versionCode 6, targetSdk 37) wurde am 25.12.2026 als Update auf einem Samsung Galaxy A15 (SM-A156B, Android 16/API 36) installiert und kalt gestartet. Der Regressionstest der Version 5 hatte hängende `Pressed`-Zustände durch `ActivateOnPress` aufgedeckt; Version 6 verwendet den Standard-Click beim Loslassen.

- **Menü und Export:** Zwei vollständige Öffnen-/Schließen-Zyklen mit Export dazwischen wurden mit realistischen 250-ms-Touches durchgeführt. `Settings opened` und `Settings closed` wurden je zweimal protokolliert; `MENU` kehrte nach jedem Schließen zur Basisfarbe statt zum `Pressed`-Zustand zurück. Ein null millisekunden langer `adb input tap` erzeugt keinen vollständigen Click und ist für diese Aktionsbuttons kein gültiger Test.
- **Docking:** In zwei Docking-/Undocking-Zyklen wurden insgesamt zwei `Docked at`- und zwei `Undocked from`-Ereignisse protokolliert. Die Positionen wechselten zwischen `(-180, 0, 0)` mit `docked=true` und `(-180, 46, 0)` mit `docked=false`; die Taste blieb danach jeweils nicht `Pressed`.
- **Flug und Joystick:** Der Slider erreichte exakt `1.0`, `-1.0` und `0.0`. Der Anflug stoppte bei `Z=9.333354` in Dockingreichweite. Der Joystick veränderte Yaw auf `0.5779935` und Pitch auf `0.4078645`; beim Loslassen gingen beide Eingaben auf `0.0` zurück. Der anschließende Kursflug veränderte die Position und wurde bei `(-223.16183, 80.270584, -66.5398)` mit Geschwindigkeit null und neutralem Slider gestoppt.
- **Exportdatei:** `navpoint-1798215944-198509-13661.log` wurde per ADB geholt und geprüft: 57.299 Bytes, `captured=192`, `retained=192`, `dropped=0`, Navpoint-Targets für Lifecycle, Simulation und Settings vorhanden sowie keine externen TRACE-/DEBUG-Einträge.
- **Stabilität:** Beim Kontrollpunkt nach über zwei Minuten lief derselbe App-Prozess weiter im Vordergrund mit sekündlichen Simulations-Snapshots und ohne Crashmarker.
