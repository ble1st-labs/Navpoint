# Interstellar Pilot: Datenlage und Reproduzierbarkeit

## 1. Analysierte Eingabe und Adressmodell

Analysiert wurde ausschließlich:

```text
Datei:   IP2_2061-original_32bit-64bit.apk
Version: 2.0.61 / Build 2061
Paket:   com.pixelfactor.interstellarpilot2
SHA-256: 37fc995e33a160d0d1667fc9d1d7d78854cefd4c5dba0c3a53a4c6b0a9f27dc7
Binary:  lib/arm64-v8a/libil2cpp.so
```

Die Variante `IP2_2061-original_32bit-64bit_new-skins.apk` wurde nicht analysiert. Alle Aussagen sind statische Befunde; es wurden keine dynamischen Android-Laufzeittests durchgeführt.

Für die verwendete Ghidra Image Base `0x100000` gilt:

```text
Ghidra-Adresse = RVA + 0x100000
```

APK, `libil2cpp.so`, Unity-Assets, SQLite-Caches und rohe Assembly-Dumps sind nicht in diesem Repository enthalten. Die Skripte verarbeiten eine lokal bereitgestellte Analyseumgebung; das Repository enthält die abgeleiteten Inventare, Formel-Metadaten, Asset-Parameter und Dokumentationen.

## 2. Coverage: was die Zahlen bedeuten

### 2.1 Formelmethoden

Die Formel-Coverage umfasst **155 ausgewählte Methoden mit 155 eindeutigen RVAs**:

| Status | Anzahl | Bedeutung |
|---|---:|---|
| `verified` | 138 | Eigener statischer Formel-/Branchpfad ausgewertet; Abhängigkeiten können separat offen sein. |
| `partial_indirect_open` | 17 | Wesentliche Overrides, indirekte Ziele oder Zweige nicht abschließend ausgewertet. |
| `disassembled_only` | 0 | Nur disassembliert, ohne ausreichende semantische Auswertung. |
| **Summe** | **155** | Keine Vollständigkeit über alle Managed-Methoden. |

Darin sind **33 indirekte Sites in 25 Methoden** erfasst. `verified` ist daher kein Claim, dass jeder aufgerufene Override oder jeder nachgelagerte Pfad ebenfalls vollständig rekonstruiert wurde. Die 17 partiellen RVAs und ihre offenen Punkte stehen in [`formula-coverage-summary.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/formula/formula-coverage-summary.json) und [`formula-coverage.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/formula/formula-coverage.tsv).

Die Metadatenbasis enthält 8.972 Typen, 74.073 verwaltete Methodendeklarationen, 44.292 Felder, 154.433 native Methodeneinträge, 169.840 Funktionsadressen und 14.777 Stringliterale. Aus diesen Gesamtzahlen wird **keine** vollständige semantische Analyse abgeleitet.

### 2.2 Sektor- und KI-Inventare

| Inventar | Methoden | Instruktionen | Conditional Branches | Unconditional Branches | Call-Sites |
|---|---:|---:|---:|---:|---:|
| Sektor | 597 | 42.214 | 4.967 | 1.109 | 6.564 |
| KI-Kandidaten | 359 | 24.352 | 3.184 | 708 | 3.453 |

Die Sektor-Selektion besteht aus 100 `curated_core`-, 473 `type_name`- und 24 `type_name+curated_core`-Methoden. Das KI-Inventar umfasst 359 Kandidaten in 49 Typen. Die Zählungen enthalten IL2CPP-Nullchecks und Fehlerhelfer. Sie sind rohe Instruktions-/Branch-Inventare, **nicht** Tausende einzeln verstandener Spielregeln.

Sektor-Call-Kinds: 6.143 `direct`, 287 `tail`, 112 `indirect`, 22 `indirect_tail`. KI-Call-Kinds: 3.248 `direct`, 129 `tail`, 68 `indirect`, 8 `indirect_tail`.

### 2.3 VTable-Auflösung

Die verifizierte Offset-Beziehung lautet:

```text
Offset = 312 + 16 × Slot
```

[`vtable-slots-by-type.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/sector/vtable-slots-by-type.tsv) enthält 8.529 Datenzeilen in 968 Engine-Typen. Von 134 indirekten Sektor-Sites inklusive Tail Calls sind:

- 3 `resolved-from-receiver-vtable`,
- 92 `receiver-dependent-see-vtable-slots-by-type`,
- 39 ohne Eintragung/Auflösung.

Eine globale Namenszuordnung allein über die Slot-Nummer ist nicht zulässig: Derselbe Slot kann in verschiedenen Klassen unterschiedliche Methoden bezeichnen. Weitere kontextsichere Auflösungen stehen in der Formel-Coverage; nicht jede ist bereits als aufgelöster Eintrag in `sector-call-sites.tsv` gespiegelt.

### 2.4 Asset-Export

Der Asset-Cache enthält:

```text
MonoBehaviour:          30.196
GameObject:             20.769
MonoScript:              3.506
object_names:           51.264
file_externals:            219
MonoBehaviour-Rohdaten: 3.369.608 Bytes
```

Der Export umfasst **36 Klassen**, alle mit Status `exact`, **738 Instanzen**, **19.447 flache Parameterzeilen** und **0 Errors**. Dabei wurden 26 `CompatibleProjectiles`-Referenzen aufgelöst, 54 `ActiveUnitClass`-Instanzen mit sowohl `DrawDistNear` als auch `DrawDistFar` exportiert und 57 `FactionAISettings`-Instanzen mit `PreferenceToHaveAmmo = 0.5` festgestellt.

`exact` bezieht sich auf die ausgewählte Decoder-Variante und die exportierten Klassen/Instanzen. Es bedeutet nicht, dass jedes Unity-Asset des Spiels vollständig dekodiert wurde.

## 3. Repository-Inhalt und Integrität

Die maschinellen Daten liegen unter [`analysis/interstellar-pilot/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/):

```text
formula/  Formel-Coverage als TSV/JSON und Summary
sector/   Sektor-Branches, Calls, Inventar und VTable-Slots
ai/       KI-Branches, Calls und Inventar
assets/   Asset-Zusammenfassung, Instanzen, Parameter und Fehlerdatei
inputs/   Methodenauswahl für Formel- und Sektorlauf
scripts/  Generatoren und Integritätstest
```

[`SHA256SUMS`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/SHA256SUMS) enthält die aktuellen SHA-256-Werte der abgeleiteten Daten, Eingabelisten und Skripte. Die vier zentralen Asset-Dateien haben folgende Hashes:

```text
361198c84a1ffca18623abbacdbdf85e846bdab61ea383ca6ac5618686d112ce  asset-export-summary.tsv
9652a30f3e82cb8783a4849b6635dc8f411e74a8ac4f701cf2000bda31cdff04  asset-parameters.tsv
5a7fa6fe240eebf882f65515e0aa4f6ce059542fee9057e9f623c9e4d39e243a  asset-instances.json
7694c1e61c3c0eb11e6a550433c005444183ff56694e713f3b3934a4f0280426  asset-export-errors.tsv
```

Nichtfinite Floats werden im Export rekursiv als JSON-Strings `"NaN"`, `"Infinity"` oder `"-Infinity"` geschrieben; der Encoder verwendet `allow_nan=False`. Dadurch bleiben die JSON-Dateien mit strikten JSON-Parser lesbar. Diese Strings sind Sentinel-Darstellungen, keine numerischen JSON-Werte. Alle CSV-/TSV-Writer verwenden explizit `lineterminator='\n'`; die eingecheckten Textdateien und Hashes beziehen sich auf LF-Zeilenenden.

## 4. Benötigte lokale Eingaben

Die Skripte erwarten standardmäßig `/tmp/ip2-analysis`; über `--root` beziehungsweise `IP2_ANALYSIS_ROOT` ist ein anderer Pfad möglich. Das erwartete Layout ist:

```text
<root>/apk/lib/arm64-v8a/libil2cpp.so
<root>/apk/lib/arm64-v8a/dump.cs
<root>/apk/lib/arm64-v8a/il2cpp.h
<root>/apk/lib/arm64-v8a/script.json
<root>/apk/assets/bin/Data/data.unity3d
<root>/selected-sector.tsv
<root>/ip2-metadata.db                 # erzeugt durch build_metadata.py
<root>/asset-cache.sqlite              # erzeugt durch build_asset_cache.py
<root>/deep-assembly/                  # erzeugt durch Disassembler + Annotation
```

`dump.cs`, `il2cpp.h` und `script.json` sind Vorverarbeitungsergebnisse der zuvor verwendeten IL2CPP-Metadatenwerkzeuge; ihre Erzeugung ist nicht Teil der hier abgelegten Skripte. `selected-sector.tsv` wird aus [`inputs/selected-sector.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/inputs/selected-sector.tsv) bereitgestellt. Das aktuelle Inventar-Skript liest diese Datei vor der Modusverzweigung, deshalb sollte sie auch für einen KI-Lauf unter `<root>/selected-sector.tsv` liegen.

Verwendete Hauptwerkzeuge in der analysierten Umgebung: Ghidra 12.2, PyGhidra 3.2.0, JADX 1.5.7, apktool 2.7.0-dirty, UnityPy 1.25.4, `aarch64-linux-gnu-objdump`, Python 3 mit `sqlite3`. Die `sqlite3`-CLI ist nicht erforderlich.

## 5. Reproduktionslauf

Die folgenden Befehle zeigen die Reihenfolge. `<repo>` ist das Wurzelverzeichnis dieses Repositories, `<root>` die lokale Analyseumgebung. Die nicht enthaltenen APK-/Metadaten-Eingaben müssen zuvor an den unter Abschnitt 4 genannten Pfaden liegen.

```bash
repo=<repo>
root=<root>
scripts="$repo/analysis/interstellar-pilot/scripts"
inputs="$repo/analysis/interstellar-pilot/inputs"

cp "$inputs/selected-sector.tsv" "$root/selected-sector.tsv"

python3 "$scripts/build_metadata.py" --root "$root"

python3 "$scripts/build_asset_cache.py" \
  --root "$root" \
  --out "$root/asset-cache.sqlite"

python3 "$scripts/build_sector_branch_inventory.py" \
  --root "$root" \
  --out "$root/sector-inventory" \
  --mode sector \
  --jobs 8

python3 "$scripts/build_sector_branch_inventory.py" \
  --root "$root" \
  --out "$root/ai-inventory" \
  --mode ai \
  --jobs 8

IP2_ANALYSIS_ROOT="$root" \
IP2_ANALYSIS_SECTOR_OUT="$root/sector-inventory" \
python3 "$scripts/build_vtable_slot_map.py"

python3 "$scripts/disassemble_formula_methods.py" \
  --root "$root" \
  --input "$inputs/formula-methods-155.tsv" \
  --out "$root/deep-assembly"

python3 "$scripts/annotate_float_literals.py" \
  --root "$root" \
  "$root/deep-assembly"

IP2_ANALYSIS_ROOT="$root" \
IP2_ANALYSIS_FORMULA_OUT="$root/formula" \
python3 "$scripts/build_formula_coverage.py"

IP2_ANALYSIS_ROOT="$root" \
IP2_ANALYSIS_ASSET_CACHE="$root/asset-cache.sqlite" \
IP2_ANALYSIS_ASSET_OUT="$root/asset-export" \
python3 "$scripts/export_asset_parameters.py"
```

`build_vtable_slot_map.py` muss nach dem Sektor-Inventar laufen, weil es `sector-call-sites.tsv` um die VTable-Spalten ergänzt. Der Asset-Export akzeptiert alternativ den Cache und das Ausgabeverzeichnis als erste und zweite Positionsargumente; die Umgebungsvarianten oben sind eindeutiger.

Die Datei `assets/game-settings-partial-scalars.json` ist ein gesondert dokumentierter Teilauslesebefund und wird nicht vom allgemeinen 36-Klassen-Export neu erzeugt.

### Integritätstest der eingecheckten Ergebnisse

```bash
python3 "$repo/analysis/interstellar-pilot/scripts/validate_outputs.py" \
  "$repo/analysis/interstellar-pilot"
```

Der Test prüft unter anderem Zeilen- und Methodenzahlen, Statuswerte, Call-Kinds, VTable-Offsets, Asset-Anzahlen, strikte JSON-Dateien und den dokumentierten `GameSettings`-Stopppunkt.

## 6. Reproduktionsgrenzen

- Der Kontrolllauf der aktuellen Repository-Skripte reproduzierte die Sektor-, KI-, VTable- und Asset-Ausgabedateien byte-identisch. Die Formel-Coverage war aus der vorhandenen annotierten Assembly ebenfalls byte-identisch; Disassembler und Float-Annotation wurden zusätzlich mit einer Methode smoke-getestet. Der Asset-Export aus einem neu erzeugten Cache blieb byte-identisch und strict-JSON-valide.
- Beim neuen Cache-Lauf meldete UnityPy zwei Warnungen für `resources.assets`-MonoBehaviours mit PathIDs 8495 und 8628 (`m_PathID == 0`). Die Tabellenzahlen und sämtliche verglichenen Exporte blieben dennoch identisch.
- SQLite-Dateien selbst müssen nicht byte-identisch sein. Vergleichsmaßstab sind ihre logischen Tabelleninhalte und die abgeleiteten Exporte.
- `assembly_sha256` in der Formel-Coverage kann sich bei anderen `objdump`-Versionen, anderen Annotationen oder einer zusätzlichen optionalen `native_metadata`-Tabelle ändern. Die semantischen Status- und Formelbefunde sind davon getrennt zu betrachten.
- Pfad-IDs und externe Referenzen müssen dateibezogen behandelt werden. Der Cache verwendet deshalb den zusammengesetzten Schlüssel `(source_file, path_id)`; ein alleiniger `path_id`-Schlüssel überschreibt Objekte aus verschiedenen `sharedassets*`-Dateien.
- Rohassembly, APKs, Caches und Repro-Ausgaben gehören nicht in den Commit. Auch `__pycache__/` und `*.pyc` sind auszuschließen.

## 7. Offene Decoder-Fälle

### 7.1 `DefaultGameSettings`

```text
source_file:        sharedassets0.assets
path_id:            5639
asset_name:         DefaultGameSettings
raw_size:           2108 Bytes
decoded_field_count: 259
next_offset:        1796
status:             partial-not-exact
```

Der Decoder stoppt bei:

```json
{
  "field": "RandomTitles",
  "offset": 1796,
  "error": "ValueError: Ungültige Stringlänge 1634038343 bei Offset 1800"
}
```

Die Datei [`game-settings-partial-scalars.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/assets/game-settings-partial-scalars.json) enthält nur vor diesem Fehler erfolgreich gelesene Zielfelder. Sie ist ausdrücklich **keine vollständige `GameSettings`-Dekodierung**.

### 7.2 `TractorBeamSettings`

```text
source_file: sharedassets0.assets
path_id:     7214
Rohdaten:    48 Bytes
```

Beide privaten Feldlayout-Varianten scheitern mit:

```text
unpack_from requires a buffer of at least 52 bytes for unpacking 4 bytes at offset 48 (actual buffer size is 48)
```

Deshalb werden keine fünf Settings-Zahlen aus diesem Objekt zugewiesen. Die statisch ausgewertete Tractor-Logik und diese offene Asset-Dekodierung sind getrennte Befunde; siehe [Komponentenvertiefung](interstellar-pilot-komponentenvertiefung.md).

## 8. Vertiefungen

- [Grundlegender Aufbau und Sektoren](interstellar-pilot-sektorvertiefung.md)
- [Wirtschaft, Preise und Reparatur](interstellar-pilot-wirtschaftvertiefung.md)
- [Komponenten, Schaden und Offscreen-Feuer](interstellar-pilot-komponentenvertiefung.md)
- [KI-Scores, Countermeasures und Rearm](interstellar-pilot-ki-vertiefung.md)
