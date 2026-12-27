# Archiv der 33 Schiffs-Assets

## Zweck und Status

Dieser Bereich enthält die bisherige Graybox-/Review-Historie aller 33 Schiffe. Sie wurde für die erneute Betrachtung der Hardpoint-Verteilung auf Ober- und Unterseite aus dem aktiven Bestand genommen. Die Archivierung ist **keine** Aufwertung oder Abwertung eines Simulations-, Runtime- oder Geräteteststatus. `runtime_verified` und `device_tested` bleiben `false`.

Die 28 Waffen bleiben unverändert im aktiven Bestand unter `assets/blender/`, `assets/runtime/`, `assets/previews/` und `assets/manifest.d/`.

## Struktur

Die verschobenen Dateien folgen ihrem bisherigen relativen Aufbau:

- `assets/blender/<gruppe>/` → `assets/assets-old/blender/<gruppe>/`
- `assets/runtime/<gruppe>/` → `assets/assets-old/runtime/<gruppe>/`
- `assets/previews/<gruppe>/` → `assets/assets-old/previews/<gruppe>/`
- `assets/manifest.d/<gruppe>/` → `assets/assets-old/manifest.d/<gruppe>/`
- `scripts/blender/jobs/<gruppe>/` → `scripts/blender/jobs-old/<gruppe>/`

Der gemischte `reference`-Bereich wurde selektiv behandelt: Nur `ship.m2.standard` und sein Job wurden archiviert. Die drei Referenzwaffen besitzen weiter eine aktive Gruppe. Unter `manifest.d/reference/group-original/` liegen unveränderte Kopien der sechs gruppenweiten Berichte vor der Aufteilung.

## Integrität und historische Pfade

`file-inventory.json` enthält für alle **483 verschobenen Dateien** Ausgangs- und Archivpfad, Byteanzahl und SHA-256 vor dem Move. Die anschließende Prüfung ergab: **0 fehlende Dateien, 0 Hashabweichungen und 0 verbleibende alte Asset-Pfade im aktiven Bestand**. Zeichenketten mit alten Pfaden innerhalb historischer JSON-Dateien bleiben davon ausdrücklich unberührt und sind keine aktiven Dateizugriffe.

Historische Manifeste und archivierte `group.json`-Dateien behalten bewusst ihre ursprünglichen Pfade als Zeitdokument. Sie sind deshalb **nicht direkt als aktive Build- oder Validierungsgruppen** zu verwenden. Die verbindliche Zuordnung lautet jeweils `original_path` → `archived_path` in `file-inventory.json`. `manifest.original.json` sichert zusätzlich den ursprünglichen Root-Index.

## Wiederherstellung

1. Zuerst die neue Hardpoint-/Asset-Version und die aktive Root-Manifestation sichern.
2. Die benötigten Dateien anhand von `file-inventory.json` auf ihre ursprünglichen Pfade zurückkopieren; nicht pauschal über neuere Assets schreiben.
3. Die zugehörigen Jobs aus `scripts/blender/jobs-old/` zurückführen und `assets/manifest.json` sowie gegebenenfalls `scripts/blender/jobs/reference/group.json` wieder angleichen.
4. Quellen erneut öffnen, Hashes, Montage, Previews und die aktive Job-/Asset-ID-Menge prüfen. Ein früherer `passed`-Eintrag allein ist keine aktuelle Freigabe.
