# Performance-Messungen

> **Historische Messung:** Die folgende A15-Baseline gehört zu Commit `02ac3e9` und Version 13. Sie ist keine Performance- oder Geräteabnahme des aktuellen Stands.

## A15-Baseline mit Version 13

Am 25.12.2026 wurde auf einem Samsung Galaxy A15 eine reproduzierbare Baseline für spätere Render-Vergleiche gemessen. Grundlage ist der Stand `0.1.0-local-settings-track` (versionCode 13, Commit `02ac3e9`). Es wurden keine Quellcodeänderungen für die Messung vorgenommen.

### System und Messaufbau

| Eigenschaft | Wert |
| --- | --- |
| Gerät | Samsung SM-A156B, Android 16/API 36 |
| GPU | Mali-G57 MC2 |
| Display-Modi | 60 und 90 Hz |
| Screenshot-Format | 2340 × 1080 Pixel im Querformat, Dichte 450 |
| UI während des Kurses | 100 %, FPS-Anzeige aktiviert |
| Startzustand | Kaltstart bei `(-180, 0, 140)`, Kurs und Nick null, Schub null |
| Flugphase | 25 % Schub, konstanter Joystick-Wert `turn=-0.9192245602607727` |
| Gemessene Dauer | **60,003870 Sekunden** |

Der Kurs beginnt nach einer dreisekündigen Beschleunigungsphase. Danach wird der Joystick 60 Sekunden gehalten, anschließend auf neutralen Schub geschaltet und drei Sekunden gebremst. Alle 58 Positionssamples innerhalb des Messfensters haben Geschwindigkeit 160.

Das Messfenster wird anhand der exportierten Eingabeereignisse bestimmt, weil Host- und Geräteuhr nicht synchron laufen:

```text
Start:  1798221682.374543  turn=-0.9192245602607727
Ende:   1798221742.378413  turn=0.0
Dauer:  60.003870 Sekunden
```

### Ergebnisse

Die Statistik verwendet die **59 protokollierten 1-Hz-Einzelmessungen** innerhalb des Kursfensters. Sie ist keine aus einer Frame-Zählung berechnete durchschnittliche Bildrate.

| Messgröße | Mittel | Median | Minimum | Maximum | 5 % | 95 % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| FPS | 29,156 | 28,954 | 26,506 | 37,925 | 27,163 | 31,398 |
| Framezeit in ms | 34,397 | 34,538 | 26,368 | 37,727 | 31,850 | 36,815 |

- Standardabweichung der FPS-Stichproben: **1,670**.
- Abstand der Performance-Samples: mittel **1,019081 s**, Minimum **0,995267 s**, Maximum **1,038577 s**.
- `smoothed_fps` war in jedem exportierten Sample identisch mit `fps`; es wird daher nicht als unabhängige geglättete Zeitreihe interpretiert.
- Maximaler absoluter Nickwinkel im Kurs: **0,000020978 rad**.
- Crashmarker: **0**.

Positionsbereiche desselben Fensters:

| Achse | Minimum | Maximum |
| --- | ---: | ---: |
| X | -178,93536 | -41,08041 |
| Y | 0,000026993528 | 0,0992156 |
| Z | -249,61467 | -111,00937 |

Es gab keine Klemmung an einer Sektorgrenze. Nach der Bremsung stand das Schiff bei `(-228,48643, 0,105924085, -321,5083)` mit Geschwindigkeit null.

### Wiederholungsprotokoll

Die folgenden Koordinaten gelten für dieses Gerät, dieses APK und 100 % UI im Querformat. Aktionsbuttons und Track-Klicks verwenden realistische 250-ms-Touches.

| Aktion | Koordinate und Dauer |
| --- | --- |
| 25 % Schub einstellen | `(326, 660)`, 250 ms |
| Neutralen Schub einstellen | `(326, 720)`, 250 ms |
| Joystick für den Kurs halten | `(2270, 726.5)`, 60.000 ms |
| Menü öffnen | `(252, 124)`, 250 ms |
| Log exportieren | `(928, 777)`, 250 ms |
| Menü schließen | `(1497, 777)`, 250 ms |

**Wichtig:** Die halbe Pixelkorrektur bei `Y=726.5` ist Teil des Protokolls. `Y=726` erzeugte `pitch_input=0,0016155089`; ein damit begonnener Vorlauf erreichte nach etwa 44 Sekunden die Sektorgrenze bei `Y=250` und wurde verworfen. Mit `Y=726.5` betrug die Nick-Eingabe nur `1,9720567934200517e-7`.

Für einen Vorher/nachher-Vergleich müssen bis auf die zu prüfende Renderänderung Build, Gerätezustand, UI-Größe, Kurs und Auswertungsfenster übereinstimmen.

### Exportnachweis

| Eigenschaft | Wert |
| --- | --- |
| Dateiname | `navpoint-1798221771-728174-17821.log` |
| Größe | 119.465 Bytes |
| Erfasst / behalten / verworfen | 406 / 406 / 0 |
| SHA-256 | `145daa977d7015af4260692520c16e209108991c965557fd444537bd0a29fc39` |

Rohlog, Screenshots und Maschinenanalyse wurden während der Messung lokal unter `/tmp/a15-baseline-*` gesichert und sind nicht Teil dieses Repositories. Nach der Messung wurden wieder 125 % UI und die FPS-Anzeige aktiviert; ein Neustart bestätigte `Settings restored scale=1.25 show_fps=true`.
