# Erster Testsektor

## Start

```bash
cargo run -p navpoint --locked
```

Unter Linux wird derzeit der X11-Pfad verwendet. Wayland ist nicht direkt aktiviert; ein X11-Desktop beziehungsweise eine entsprechende Kompatibilitätsschicht und ein funktionierender wgpu-Grafiktreiber werden benötigt.

## Steuerung

| Eingabe | Wirkung |
| --- | --- |
| `W`, `A`, `S`, `D` oder Pfeiltasten | Schub in Bildschirmrichtung |
| `E` | Innerhalb von 75 Einheiten docken; im angedockten Zustand wieder ablegen |
| `Esc` | Anwendung beenden |

## Sichtbare Elemente

- **Cyanes Dreieck:** freies Spielerschiff
- **Gelbes Dreieck:** angedocktes Spielerschiff
- **Oranger Kreis mit Kreuz:** Station
- **Großer Kreis um die Station:** Dockingreichweite
- **Grüne Raute:** aktiver NPC mit sichtbarer Wegpunktlinie
- **Violette Raute:** inaktiver NPC ohne Wegpunktsteuerung
- **Rechteck und Raster:** Sektorgrenzen und Orientierung

## Implementierte Regeln

- Fester Simulationsschritt mit 60 Hz.
- Spieler-Beschleunigung 240 Einheiten/s², Höchstgeschwindigkeit 160 Einheiten/s.
- Sektorgröße 1200 × 800 Einheiten; an den Grenzen wird die betroffene Geschwindigkeitskomponente auf null gesetzt.
- Aktivierungsradius für NPCs: 240 Einheiten.
- Aktive NPCs steuern ihren aktuellen Wegpunkt mit einer Zielgeschwindigkeit von 42 Einheiten/s an und wechseln ihn im Ankunftsradius.
- Inaktive NPCs driften mit 20 % ihrer letzten Bewegung weiter und verändern ihren Wegpunkt nicht.
- Docking setzt Position und Geschwindigkeit des Spielers auf die Station. Während des Dockings wird Schub ignoriert. Undocken platziert das Schiff 46 Einheiten über der Station.

## Bewusste Nicht-Ziele

Der Slice enthält noch keine Fraktionen, Waffen, Module, Fracht, Passagiere, Hangar-Bays, Stationsbau, NPC-Spawning, Savegames, Sound oder ein vollständiges HUD. Die vereinfachte Offscreen-Bewegung ist eine technische Demonstrationsregel und keine Übernahme der ursprünglichen Inactive-Budgetformel.

## Tests

```bash
cargo test -p navpoint-simulation --locked
```

Die fünf Integrationstests decken Beschleunigung, Sektorgrenzen, Docking/Undocking samt Reichweitenprüfung, inaktiven NPC-Drift mit Aktivitätswechsel und Reproduzierbarkeit bei identischen Eingaben ab.

## Android-Hinweis

Das APK paketiert denselben Spielstand für `arm64-v8a` ab Android 12/API 31. Die vorhandene Steuerung erwartet eine Hardware-Tastatur; Touch-Controls und ein Laufzeittest auf einem physischen Gerät oder Emulator sind noch nicht vorhanden. Bau und Installation sind unter [Android-APK](android-apk.md) beschrieben.
