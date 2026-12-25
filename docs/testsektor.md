# Erster 3D-Testsektor

Der Gesamtplan und die späteren Ausbaustufen stehen in [mvp.MD](../mvp.MD). Dieser Sektor entspricht M1 und verwendet echte 3D-Positionen statt einer flachen 2D-Simulation.

## Start

```bash
cargo run -p navpoint --locked
```

Unter Linux wird derzeit der X11-Pfad verwendet. Wayland ist nicht direkt aktiviert; ein X11-Desktop beziehungsweise eine entsprechende Kompatibilitätsschicht und ein funktionierender wgpu-Grafiktreiber werden benötigt.

## Sichtbare Elemente

- **Cyanes Dreieck:** freies Spielerschiff
- **Gelbes Dreieck:** angedocktes Spielerschiff
- **Grüne Dreiecke:** aktive NPCs mit sichtbarer Wegpunktlinie
- **Violette Dreiecke:** inaktive NPCs ohne Wegpunktsteuerung
- **Oranger Stationswürfel auf Y = 0**, **pinker Würfel auf Y = +120**, **blauer Würfel auf Y = −100**
- **Reichweitenkugeln und Höhenlinien:** Dockingradius und räumliche Position der Stationen
- **Bodenraster und Sektorwürfel:** Orientierung im 1200 × 500 × 1200 Einheiten großen Volumen
- **Schieberegler:** Schub, Neutral oder Bremse
- **Tasten `STEIGEN`, `SINKEN`, `LINKS`, `RECHTS` und `DOCKEN`/`UNDOCKEN`:** Touch-Steuerung

## Steuerung

| Eingabe | Wirkung |
| --- | --- |
| Slider oben / `W` oder Pfeil hoch | Vorwärtsschub |
| Slider Mitte | Automatische Bremsung |
| Slider unten / `S` oder Pfeil runter | Verstärkte Bremsung, kein Rückwärtsgang |
| `LINKS`/`RECHTS` oder `A`/`D` | Gier nach links/rechts |
| `STEIGEN`/`SINKEN` oder `R`/`F` | Nick nach oben/unten und damit Höhenkurs |
| `DOCKEN`/`UNDOCKEN` oder `E` | Nächste Station im vollen 3D-Radius anfliegen beziehungsweise verlassen |
| `Esc` | Anwendung beenden |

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

M1 enthält noch keine PBR-Modelle, Fraktionen, Waffen, Module, Fracht, Passagiere, Stationsbau, Flottenbefehle, Strategiekarte, NPC-Neugenerierung, Savegames, Sound oder ein vollständiges HUD. Die spätere Reihenfolge ist in [mvp.MD](../mvp.MD) festgelegt.

## Tests

```bash
cargo test --workspace --locked
```

Die zehn Integrationstests decken Beschleunigung, automatisches Bremsen, Bremsen ohne Rückwärtsfahrt, Gier und Nick, Sektorgrenzen, 3D-Docking und Undocking, unterschiedliche Stationshöhen, inaktiven NPC-Drift und Reproduzierbarkeit ab. Ein zusätzlicher Unit-Test prüft die Mischung aus Tastatur- und Touch-Eingaben.

## Android-Hinweis

Das APK paketiert denselben Spielstand für `arm64-v8a` ab Android 12/API 31. Alle Flug- und Docking-Tasten unterstützen Touch und Maus; `sensorLandscape` lässt beide Querformate zu und sperrt Porträt. Ein Laufzeittest auf einem physischen Gerät oder Emulator ist noch nicht erfolgt. Bau und Installation sind unter [Android-APK](android-apk.md) beschrieben.
