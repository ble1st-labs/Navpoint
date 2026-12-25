# Roadmap

Die produktnahe MVP-Reihenfolge steht in [mvp.MD](../mvp.MD). Diese Liste bleibt eine technische Vertiefungsroadmap auf Basis der vorhandenen statischen Analyse und keine Zusage zur Vollständigkeit des Originalwissens.

## 1. Datengetriebene Schiffe, Stationen, Module und Turrets

- Schiff- und Stationsdefinitionen von zur Laufzeit veränderlichem Zustand trennen.
- Module als Komponenten mit Energie, Masse, Hull und Aktivierungsregeln modellieren.
- Turrets mit Arc, Reichweite, Munition, Charge und Zielzuweisung zuerst in der Simulation testen.
- Grundlagen: [Komponentenvertiefung](analysis/interstellar-pilot/interstellar-pilot-komponentenvertiefung.md) und [Docking-Kern](analysis/interstellar-pilot/interstellar-pilot-docking.md).

## 2. Handel, Passagiere und Fraktionen

- Warenbestände, Preise, Cargo-Kapazität und Transaktionen deterministisch modellieren.
- Passagieraufträge mit Start, Ziel, Zustand und Auszahlung ergänzen.
- Fraktionsbeziehungen als eigene Regeln von einzelnen Handels- und Dockingentscheidungen trennen.
- Grundlagen: [Wirtschaftsvertiefung](analysis/interstellar-pilot/interstellar-pilot-wirtschaftvertiefung.md) und [APK-Analyse](analysis/interstellar-pilot/interstellar-pilot-apk-analyse.md).

## 3. Sektorbetrieb und NPC-Lebenszyklus

- Initial-Seeding, FleetSpawner, FactionSpawner und RandomUniverseEvent als separate Prozesse untersuchen.
- Aktiv-/Offscreen-Budgets, Cleanup, Unit-Caps und Neubesetzung messbar machen.
- Identität, Tod, Respawn und Savegames nicht mit dem bestehenden Aktivitätsflag vermischen.
- Grundlagen: [Sektorvertiefung](analysis/interstellar-pilot/interstellar-pilot-sektorvertiefung.md) und [Coverage-Restliste](analysis/interstellar-pilot/interstellar-pilot-coverage.md).

## 4. Hangars und Docking-UI

- Bay-Kapazität, Hull-Grenzen, Docking-Permission und Undock-Kollisionsprüfung einzeln testen.
- Danach `DockUI`, angedockte Schiffe, Bay-Listen und Stations-/Schiffshangars als UI-Slice umsetzen.
- Den bekannten Unterschied zwischen einzelner Bay-Nutzung und Gruppenprüfung nicht ungeprüft verallgemeinern.

## 5. Vollständiges UI und dynamische Verifikation

- HUD, Screens und Komponenten als Inventar mit Screen-Zuordnung erfassen.
- Offene virtuelle Aufrufe und indirekte Call-Sites auflösen.
- Statische Formeln durch kontrollierte Laufzeittests bestätigen, bevor sie als verbindliche Spielregeln übernommen werden.
