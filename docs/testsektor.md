# Erster Testsektor

## Start

```bash
cargo run -p navpoint --locked
```

Unter Linux wird derzeit der X11-Pfad verwendet. Wayland ist nicht direkt aktiviert; ein X11-Desktop beziehungsweise eine entsprechende Kompatibilitätsschicht und ein funktionierender wgpu-Grafiktreiber werden benötigt.

## Steuerung

| Eingabe | Wirkung |
| --- | --- |
| Touch-Schieberegler links | Schub von -100 % bis +100 %; die Mitte ist Neutral |
| Touch-Tasten `LINKS` und `RECHTS` | Schiff gegen oder im Uhrzeigersinn drehen |
| Touch-Taste `DOCKEN`/`UNDOCKEN` | Docking-Anfrage auslösen; die Beschriftung folgt dem Zustand |
| `W`/`S` oder Auf/Ab | Vorwärts- beziehungsweise Rückwärtsschub |
| `A`/`D` oder Links/Rechts | Schiff gegen oder im Uhrzeigersinn drehen |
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
- **Schieberegler mit Prozentanzeige:** eingestellter Vorwärts- oder Rückwärtsschub
- **Tasten `LINKS` und `RECHTS`:** Touch-Steuerung der Schiffsdrehung
- **Taste `DOCKEN`/`UNDOCKEN`:** Touch-Steuerung des Docking-Wechsels

## Implementierte Regeln

- Fester Simulationsschritt mit 60 Hz.
- Spieler-Beschleunigung 240 Einheiten/s², Höchstgeschwindigkeit 160 Einheiten/s.
- Schiffsdrehung mit 2,5 rad/s; die Darstellung folgt der Ausrichtung auch ohne Bewegung.
- Rückwärtsschub und rückwärtige Höchstgeschwindigkeit sind auf 35 % der Vorwärtswerte begrenzt.
- Sektorgröße 1200 × 800 Einheiten; an den Grenzen wird die betroffene Geschwindigkeitskomponente auf null gesetzt.
- Aktivierungsradius für NPCs: 240 Einheiten.
- Aktive NPCs steuern ihren aktuellen Wegpunkt mit einer Zielgeschwindigkeit von 42 Einheiten/s an und wechseln ihn im Ankunftsradius.
- Inaktive NPCs driften mit 20 % ihrer letzten Bewegung weiter und verändern ihren Wegpunkt nicht.
- Docking setzt Position und Geschwindigkeit des Spielers auf die Station. Während des Dockings werden Schub und Drehung ignoriert. Undocken platziert das Schiff 46 Einheiten über der Station.

## Bewusste Nicht-Ziele

Der Slice enthält noch keine Fraktionen, Waffen, Module, Fracht, Passagiere, Hangar-Bays, Stationsbau, NPC-Spawning, Savegames, Sound oder ein vollständiges HUD. Die vereinfachte Offscreen-Bewegung ist eine technische Demonstrationsregel und keine Übernahme der ursprünglichen Inactive-Budgetformel.

## Tests

```bash
cargo test -p navpoint-simulation --locked
```

Die sieben Integrationstests decken Beschleunigung, Drehung, reduziertes Rückwärtstempo, Sektorgrenzen, Docking/Undocking samt Reichweitenprüfung, inaktiven NPC-Drift mit Aktivitätswechsel und Reproduzierbarkeit bei identischen Eingaben ab.

## Android-Hinweis

Das APK paketiert denselben Spielstand für `arm64-v8a` ab Android 12/API 31. Schubregler, Drehtasten und Docking-Taste unterstützen Touch und Maus; `sensorLandscape` lässt beide Querformate zu und sperrt Porträt. Docking ist alternativ über die Hardware-Taste `E` möglich. Ein Laufzeittest auf einem physischen Gerät oder Emulator ist noch nicht erfolgt. Bau und Installation sind unter [Android-APK](android-apk.md) beschrieben.
