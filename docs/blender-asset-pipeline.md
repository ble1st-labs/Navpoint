# Navpoint Blender-Asset-Pipeline

Alle aktuellen Modelle baut `scripts/blender/v3/build_ships.py` aus Python-Modulen; Form- und Maßstabsregeln stehen in `design.md`. Die frühere Job-Pipeline ist entfernt und liegt nur noch in der Git-Historie (zuletzt in Commit `0cbcd49`).

## Konventionen

- Koordinaten: **+Y oben, −Z vorn, +X rechts**. Eine Generatoreinheit ist eine World-Einheit; der glTF-Export verwendet `export_yup=False`.
- Materialien und Grundkörper kommen aus `scripts/blender/components.py`.
- Schiffs-, Drohnen- und Teilemodule liegen in `scripts/blender/v3/ships/`, weitere Drohnen in `scripts/blender/v3/drones/` (`--ship <modul>`, gleicher Modulvertrag).
- Jedes Asset hat eine `.blend` unter `assets/blender/<gruppe>/`, Laufzeit-GLBs (LOD0–LOD2 und Kollision) unter `assets/runtime/<gruppe>/`, Vorschaubilder unter `assets/previews/<gruppe>/` und einen Eintrag unter `assets/manifest.d/v3_ships/`.

## Bauen und prüfen

```bash
# Ein Modell (Schiffsmodul, station_<name>, capsule_<modul>, …); --no-previews spart die Rechenzeit der Bilder
blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --ship kompass
# Gesamtmanifest neu schreiben
blender --background --factory-startup --python scripts/blender/v3/build_ships.py -- --merge
# Flackernde Flächen, Buchten und Drohnenwege prüfen (ohne Angabe alle Schiffe)
blender --background --factory-startup --python scripts/blender/v3/check_models.py -- station.trade
# Stationen mit "drones" im LAYOUT: auch die Wege aus den Klappen
blender --background --factory-startup --python scripts/blender/v3/check_models.py -- station.shipyard
# Erzeugte Rust-Tabellen
python3 scripts/blender/v3/export_ship_layouts.py     # Schiffe (braucht numpy)
python3 scripts/blender/export_station_layouts.py     # Stationen
python3 scripts/blender/export_container_rigs.py      # assets/container_rigs.json
```

Ein Schiffsmodul mit `IN_GAME = False` ist nur Modell: `export_ship_layouts.py` lässt es aus, bis die App das Schiff kennt (derzeit keines). Die Simulation liest dieselben Module samt den Kollisionsmodellen der GLBs: nach `export_ship_layouts.py` auch `python3 scripts/blender/v3/export_ship_sim_data.py` ausführen (`crates/simulation/src/ship_model_data.rs`), danach `cargo fmt --all`.

Eine Station mit Schlund, deren `LAYOUT` `"final": True` setzt, ist in Endmaßen geschrieben (kein Aufblähen, keine Stromlinienform; Werft).

Stationen werden beim Bau von deckungsgleichen Flächen befreit (`scripts/blender/v3/flicker.py`): Die Fläche des kleineren Teils rückt um `0,03` Einheiten nach außen.

## Waffen und Geschosse

`scripts/blender/v3/build_weapons.py` baut alle Waffen, Werfer, Geschosse, Minen und den Täuschkörper auf denselben Grundkörpern wie die Schiffe; die Formen liegen in `scripts/blender/v3/weapons/`. Aufbau und Knotennamen: `design.md` §4.3.

```bash
# Alles (Waffen, Geschosse, Manifest); --no-previews spart die Bilder
blender --background --factory-startup --python scripts/blender/v3/build_weapons.py -- --all
# Einzelne Familien, die Geschosse, das Gesamtmanifest
blender --background --factory-startup --python scripts/blender/v3/build_weapons.py -- --family railgun mine
blender --background --factory-startup --python scripts/blender/v3/build_weapons.py -- --projectiles --merge
```

Quellen liegen komprimiert unter `assets/blender/{weapons,projectiles}/`, Laufzeit-GLBs unter `assets/runtime/{weapons,projectiles}/`, die Einträge unter `assets/manifest.d/v3_weapons/`. Die Vorschaubilder sind je Familie und Größe ein Blatt mit allen Varianten nebeneinander (Spalte steht im Manifest), gerendert aus den exportierten GLBs.

Jeder Bau prüft und meldet mit `CHECK`: Mündungen vorhanden und am Modell, kein Teil unter dem Deck bei voller Turmerhöhung, keine flackernden Flächen (LOD0, LOD1) und die Dreiecksbudgets aus `design.md` §7.1.

## Bestand ohne Generator

Die Turm-GLBs unter `assets/runtime/reference/` stammen aus der entfernten Pipeline. Sie werden weiter geladen, lassen sich aber nur aus der Git-Historie neu erzeugen.
