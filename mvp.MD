# Navpoint MVP

## Zielbild

Navpoint wird ein sektorbasierter Space-Sandbox mit drei verbundenen Ebenen:

1. **Direkter 3D-Flug:** Der Spieler steuert ein Schiff selbst, dockt manuell an und handelt mit Fracht und Passagieren.
2. **Taktische Flottenführung:** In Gefechten zoomt die Kamera heraus. Schiffe und Gruppen erhalten Kurs-, Formations- und Angriffsbefehle; der Spieler kann jederzeit die Direktkontrolle übernehmen.
3. **Strategische Ebene:** Eine Sektor- und Galaxiekarte bündelt Forschung, Diplomatie, Stationen, Handelsrouten, Flottenkapazität und langfristige Fraktionsbeziehungen.

Die Mechaniken aus Interstellar Pilot bilden die Grundlage: modulare Schiffe und Stationen, Handel, Passagiere, Docking, Fraktionen, Ruf, wirtschaftliche Unterschiede und ein weiterlaufendes Universum. Taktische Flottenbefehle und strategische Forschung, Diplomatie und Gebietsentwicklung werden als eigene Ebenen ergänzt, nicht als Kopie fremder Assets oder Inhalte.

## Verbindliche Entscheidungen

- Der aktiv gespielte Sektor verwendet echte 3D-Positionen. **Y ist die Höhe.**
- Schiffe und Stationen werden als prozedurale Low-poly-3D-Meshes ohne externe Assets dargestellt. Reichweitenkugeln und Höhenlinien bleiben Gizmos.
- Die Spielerbewegung erfolgt ausschließlich entlang der Schiffsnase. Es gibt keine Seitwärtsbewegung und keinen Rückwärtsgang.
- Die Geschwindigkeit ist ein nichtnegativer Skalar. Ohne Schub bremst das Schiff automatisch bis zum Stillstand. Ein negativer Slider-Wert aktiviert eine stärkere Bremse.
- Links/Rechts verändert den Gierwinkel, Steigen/Sinken den Nickwinkel. Dadurch sind Kurven und Höhenwechsel möglich, ohne seitlich zu driften.
- Simulation und Darstellung bleiben getrennt. Der feste Simulationsschritt beträgt 60 Hz.
- Navpoint-Ereignisse werden mit `TRACE` captured; externe Ziele verwenden standardmäßig `INFO` sowie die spezifischen Ausnahmen aus Bevys `DEFAULT_FILTER`. Ein modales Einstellungsfenster exportiert den begrenzten Log-Ringpuffer als `.log`-Datei.
- Nahe Objekte können später voll simuliert werden; entfernte Sektoren verwenden vereinfachte Bewegung, Gefechtsauflösung und statistische Wirtschaft.

## Meilensteine

| Meilenstein | Umfang | Status |
| --- | --- | --- |
| **M1 – Spielbarer 3D-Sektor** | `Vec3`-Simulation, Low-poly-Schiffe und Stationen, perspektivische Verfolgerkamera, Vorwärtsflug mit Bremsung, Gier und Nick, drei Stationen auf verschiedenen Höhen, 3D-Docking, Touch und Tastatur | **Implementiert; Nutzer-Test von Version 3 sowie Geräte-Test von Version 5 (Start, Menü und Log-Export) ohne Crash** |
| **M2 – Modulare Schiffe und Stationen** | Schiffsklassen, Hardpoints, Turrets, Energie und Frachtraum; Stationsmodule für Handel, Reparatur, Produktion und Verteidigung | Geplant |
| **M3 – Handel und Passagiere** | Stationsangebote, dynamische Preise, Frachtkauf und -verkauf, Passagieraufträge, Ruf und fraktionsabhängige Bedingungen | Geplant |
| **M4 – Taktische Flottenführung** | Gruppenauswahl, Waypoints, Formationen, Fokusfeuer, Zielmodule, Verstärkungen und Wechsel zwischen Flotten- und Direktkontrolle | Geplant |
| **M5 – Strategische Ebene** | Sektorkarte, Forschung, Diplomatie, Außenposten, Handelsrouten, Flottenkapazität und persistente Fraktionsfolgen | Geplant |
| **M6 – Persistentes Universum** | Deterministische NPC-Erzeugung, aktive und abstrakte Offscreen-Simulation, wirtschaftliche Ticks, Ereignisse und Savegames | Geplant |
| **M7 – Optimierung und Gerätefreigabe** | LOD, Unit-Caps, Android-Laufzeittests, Touch-Layout auf verschiedenen Formaten, Akku- und Performance-Messungen | Geplant |

## M1 – Konkreter Umfang

### Sektor und Darstellung

- Sektorvolumen: 1200 × 500 × 1200 Einheiten; die Halbachsen betragen 600 × 250 × 600.
- Drei Stationen auf **Y = 0, Y = +120 und Y = −100**.
- Eine perspektivische Kamera folgt hinter und über dem Spielerschiff.
- Bodenraster, Sektorwürfel, Reichweitenkugeln und vertikale Linien machen Höhe und Entfernung sichtbar.
- Spieler, aktive NPCs und inaktive NPCs erscheinen als unterschiedlich farbige Low-poly-Schiffe; Stationen verwenden eigene Low-poly-Modelle.

### Flugmodell

- Positiver Schub erhöht die Geschwindigkeit bis maximal 160 Einheiten/s.
- Bei neutralem Schub reduziert eine Verzögerung von 80 Einheiten/s² die Geschwindigkeit bis auf null.
- Negativer Slider-Wert oder `S` aktiviert eine Bremsverzögerung von 240 Einheiten/s².
- Die Geschwindigkeit wird niemals negativ. Das Schiff kann daher nicht rückwärts fahren.
- Die Bewegung wird bei jedem Schritt als `Position += Blickrichtung × Geschwindigkeit × delta` berechnet.
- Giergeschwindigkeit: 2,5 rad/s. Nickgeschwindigkeit: 1,8 rad/s. Der Nickwinkel ist auf ±1,2 rad begrenzt.
- Eine Kursänderung richtet auch die vorhandene Bewegung entlang der neuen Schiffsnase aus; es gibt kein seitliches Driften.

### Docking

- Docking prüft den vollen euklidischen 3D-Abstand gegen den Radius von 75 Einheiten.
- Liegen mehrere Stationen in Reichweite, wird die nächste ausgewählt.
- Während des Dockings werden Schub, Gier und Nick ignoriert.
- Undocken platziert das Schiff 46 Einheiten über der Station.

### Steuerung

| Eingabe | Funktion |
| --- | --- |
| Slider oben / `W` oder Pfeil hoch | Vorwärtsschub |
| Slider Mitte | Automatische Bremsung |
| Slider unten / `S` oder Pfeil runter | Verstärkte Bremsung, kein Rückwärtsgang |
| `Joystick horizontal` / `A` / `D` | Gier nach links/rechts |
| `Joystick vertikal` / `R` / `F` | Nick nach oben/unten und damit Höhenkurs |
| `DOCKEN` / `UNDOCKEN` oder `E` | Nächste Station in 3D-Reichweite anfliegen beziehungsweise verlassen |
| `MENU` | Einstellungsfenster mit Log-Export öffnen |
| `Esc` | Einstellungsfenster schließen beziehungsweise Anwendung beenden |

Android verwendet `sensorLandscape`: Porträt ist gesperrt, beide Querformate bleiben erlaubt.

## Nicht Bestandteil von M1

- Externe GLTF-Modelle, Texturen, Schatten und aufwendige Partikeleffekte.
- Modulare Schiff- und Stationskonstruktion.
- Handel, Passagiere, Preise und Fraktionswirtschaft.
- Flottenbefehle, Formationen, Fokusfeuer und Strategiekarte.
- Forschung, Diplomatie, Savegames und Multiplayer.
- Vollständige NPC-Neugenerierung und persistente Offscreen-Gefechte.

## Verifikation und Statusbegriffe

- **Implementiert:** Der Code und die Headless-Tests sind vorhanden.
- **Build-verifiziert:** Desktop- und APK-Builds sowie statische Paketprüfungen sind erfolgreich.
- **Laufzeit-verifiziert:** Das tatsächliche Verhalten wurde auf unterstützten Geräten getestet. Für Version 3 liegt erfolgreiches Nutzerfeedback zu Flug und Touch ohne Crash vor. Version 5 wurde auf einem Galaxy A15 für Start, 3D-Darstellung, Menü öffnen/schließen und Log-Export geprüft; ein vollständiger Flug- und Docking-Regressionstest dieser Version steht noch aus.

### M1-Nachweise in diesem Branch

- `cargo fmt --all -- --check`, `cargo build --workspace --locked` und Clippy mit `-D warnings` erfolgreich.
- `cargo test --workspace --locked`: **20 Tests bestanden** – zehn 3D-Integrationstests, vier Eingabe-/Joystick-Unit-Tests und sechs Logging-/Export-Unit-Tests einschließlich der Navpoint-/Extern-Filterung.
- Visueller Desktop-Laufzeittest mit Screenshot durchgeführt; Low-poly-Modelle, Materialien, Joystick-Layout und Einstellungsfenster wurden geprüft.
- Desktop-Smoke-Test des echten Export-Observers erfolgreich; eine `.log`-Datei mit Navpoint-, Simulations-, Settings- und Renderer-Ereignissen wurde erzeugt und ihr Inhalt geprüft.
- **Nutzerfeedback:** Test der installierten Joystick-/Modell-Version 3 erfolgreich und ohne Crash.
- **Geräte-Test Version 5:** `0.1.0-local-galaxy-fixes` (versionCode 5) auf einem Samsung Galaxy A15 installiert und kalt gestartet. 3D-Darstellung, nicht überlappendes `MENU` oben links, Öffnen/Schließen der Settings und Touch-Export funktionierten ohne Crash. Die 31.137 Bytes große Exportdatei mit 103 Einträgen wurde per ADB geholt und auf Lifecycle-, Simulations- und Settings-Ereignisse sowie das Fehlen externer TRACE-/DEBUG-Einträge geprüft. Details stehen im [Testsektor](docs/testsektor.md).
- `./scripts/build-apk.sh`: debug-signiertes `arm64-v8a`-APK erfolgreich gebaut; Signatur, Zipalign und SHA-256 geprüft.
- Im APK-Manifest ist `screenOrientation=6` (`sensorLandscape`) enthalten. Die native Bibliothek benötigt nur Android-Systembibliotheken.
- **Noch offen:** Vollständiger Flug-, Joystick-, Slider- und Docking-Regressionstest von Version 5; der physische Geräte-Test deckte Start, Menü und Log-Export ab.

Die aktuellen Kommando- und Testergebnisse werden nach jedem Build in den Commit- und Testnotizen festgehalten. Ein erfolgreicher APK-Bau allein ist kein Laufzeitnachweis.
