# Navpoint Blender-Asset-Pipeline

Alle aktuellen Modelle baut `scripts/blender/v3/build_ships.py` aus Python-Modulen; Form- und Maßstabsregeln stehen in `design.md`. Die frühere Job-Pipeline ist entfernt und liegt nur noch in der Git-Historie (zuletzt in Commit `0cbcd49`).

## Konventionen

- Koordinaten: **+Y oben, −Z vorn, +X rechts**. Eine Generatoreinheit ist eine World-Einheit; der glTF-Export verwendet `export_yup=False`.
- Materialien und Grundkörper kommen aus `scripts/blender/components.py`.
- Jedes Asset hat eine `.blend` unter `assets/blender/<gruppe>/`, Laufzeit-GLBs (LOD0–LOD2 und Kollision) unter `assets/runtime/<gruppe>/`, Vorschaubilder unter `assets/previews/<gruppe>/` und einen Eintrag unter `assets/manifest.d/v3_ships/`.

## Bauen und prüfen

```bash
# Ein Modell (Schiffsmodul, station_<name>, capsule_<modul>, …); --no-previews spart die Rechenzeit der Bilder
blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --ship kompass
# Gesamtmanifest neu schreiben
blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --merge
# Flackernde Flächen, Buchten und Drohnenwege prüfen (ohne Angabe alle Schiffe)
blender --background --factory-startup --python scripts/blender/v3/check_models.py -- station.trade
# Erzeugte Rust-Tabellen
python3 scripts/blender/v3/export_ship_layouts.py     # Schiffe (braucht numpy)
python3 scripts/blender/export_station_layouts.py     # Stationen
python3 scripts/blender/export_container_rigs.py      # assets/container_rigs.json
```

Stationen werden beim Bau von deckungsgleichen Flächen befreit (`scripts/blender/v3/flicker.py`): Die Fläche des kleineren Teils rückt um `0,03` Einheiten nach außen.

## Bestand ohne Generator

Die Turm-GLBs unter `assets/runtime/reference/` stammen aus der entfernten Pipeline. Sie werden weiter geladen, lassen sich aber nur aus der Git-Historie neu erzeugen.
