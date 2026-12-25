# Analysegrundlage: Interstellar Pilot 2

Die neun Markdown-Dateien in `interstellar-pilot/` wurden aus [Docs-findings-projektr](https://github.com/ble1st-labs/Docs-findings-projektr) übernommen. Sie beschreiben das Originalspiel und **nicht** den aktuellen Navpoint-Implementierungsstand.

## Beweisrahmen

- Analysierte APK: Version 2.0.61, Build 2061, Paket `com.pixelfactor.interstellarpilot2`.
- APK-SHA-256: `37fc995e33a160d0d1667fc9d1d7d78854cefd4c5dba0c3a53a4c6b0a9f27dc7`.
- Die bisherige Analyse ist statisch. `runtime_verified` ist nicht durch das Kopieren der Dokumente entstanden.
- Bei der verwendeten Ghidra Image Base 0x100000 gilt: `Ghidra-Adresse = RVA + 0x100000`.
- `inventory`, `partial`, `static_verified`, `runtime_verified`, `excluded` und `blocked` sind unterschiedliche Beweis- und Bearbeitungszustände.

Die maschinenlesbaren Kataloge, Skripte, Run-Dateien und übrigen Nachweise bleiben im [Quellrepository](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/). Relative Nachweislinks in den Kopien wurden auf dieses Repository umgeschrieben; Links zwischen den neun Dokumenten funktionieren weiterhin lokal.

## Einstieg

1. [Gesamtanalyse](interstellar-pilot/interstellar-pilot-apk-analyse.md)
2. [Sektor- und Offscreen-Vertiefung](interstellar-pilot/interstellar-pilot-sektorvertiefung.md)
3. [Wirtschaftsvertiefung](interstellar-pilot/interstellar-pilot-wirtschaftvertiefung.md)
4. [Komponenten, Turrets und Schaden](interstellar-pilot/interstellar-pilot-komponentenvertiefung.md)
5. [Docking und Hangars](interstellar-pilot/interstellar-pilot-docking.md)
6. [Coverage und priorisierte Restliste](interstellar-pilot/interstellar-pilot-coverage.md)
7. [Runlog](interstellar-pilot/interstellar-pilot-runlog.md)

Für Navpoint gelten diese Dokumente als Hypothesen und Implementierungsgrundlage. Eine Formel oder ein Ablauf gilt erst dann als übernommene Navpoint-Regel, wenn er bewusst spezifiziert, implementiert und durch einen eigenen Test abgesichert wurde.
