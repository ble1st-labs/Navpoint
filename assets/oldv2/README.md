# Archiv der Assets (oldv2)

## Zweck und Status

Dieses Verzeichnis archiviert den Stand aller aktiven Assets aus Commit `eb5c29f` (`devel`):

- `assets/blender/` → `assets/oldv2/blender/`
- `assets/manifest.d/` → `assets/oldv2/manifest.d/`
- `assets/manifest.json` → `assets/oldv2/manifest.json`
- `assets/previews/` → `assets/oldv2/previews/`
- `assets/runtime/` → `assets/oldv2/runtime/`

Enthalten sind sämtliche Schiffe, Rettungskapseln, Waffen, `reference` und `skyboxes`. `assets/assets-old/` und `scripts/blender/jobs/` blieben unverändert.

## Hinweis

Die archivierten Manifeste behalten ihre ursprünglichen Pfade als Zeitdokument. Solange unter `assets/runtime/` kein neuer Bestand liegt, findet die App beim Start keine Laufzeit-GLBs oder Skyboxen unter den Standardpfaden.

## Wiederherstellung

Mit `git mv assets/oldv2/{blender,manifest.d,manifest.json,previews,runtime} assets/` lässt sich dieser Stand direkt zurückverschieben.
