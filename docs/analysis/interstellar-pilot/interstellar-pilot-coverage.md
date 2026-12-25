# Interstellar Pilot: Analyse-Coverage

## 1. Führende Datenquelle

Der maschinenlesbare Stand liegt in [`analysis/interstellar-pilot/catalog/`](https://github.com/ble1st-labs/Docs-findings-projektr/tree/main/analysis/interstellar-pilot/catalog/). Die menschliche Laufhistorie steht im [Runlog](interstellar-pilot-runlog.md).

Die älteren Sektor-, KI-, Formel- und Asset-Inventare bleiben separate Nachweise. Ihre Methodenzahlen werden nicht mit der neuen Katalog-Coverage vermischt.

## 2. Statusmodell

| Status | Bedeutung |
|---|---|
| `inventory` | Signatur, Typ, RVA und Scope erfasst; Verhalten noch nicht semantisch ausgewertet |
| `partial` | Einzelne Zweige oder Abhängigkeiten sind dokumentiert, aber nicht abschließend geklärt |
| `static_verified` | Eigener statischer Pfad einschließlich dokumentierter Abhängigkeiten ausgewertet |
| `runtime_verified` | Zuvor statisch rekonstruiertes Verhalten zusätzlich dynamisch bestätigt |
| `excluded` | Begründeter Scope-Ausschluss, beispielsweise Framework-Interna |
| `blocked` | Konkreter technischer Blocker mit Reproduktion und fehlender Eingabe |

`static_verified` behauptet nicht automatisch, dass jeder nachgelagerte Aufruf ebenfalls verifiziert ist. Diese Abhängigkeiten werden in der Funktionsdokumentation gesondert geführt.

## 3. Stand nach Läufen 001–003

| Status | Funktionen |
|---|---:|
| `inventory` | 20.691 |
| `partial` | 5 |
| `static_verified` | 72 |
| `runtime_verified` | 0 |
| `excluded` | 53.305 |
| **Summe** | **74.073** |

Die 77 semantisch bearbeiteten Funktionen aus Lauf 003 gehören zum eigenen Spielcode. Damit verbleiben von ursprünglich 20.768 inventarierten Nicht-Framework-Funktionen 20.691 im Status `inventory`. Die bereits in älteren Dokumenten verifizierten Formeln bleiben separate Nachweise und sind noch nicht vollständig auf die neuen stabilen Funktions-IDs migriert; diese Migration ist ein eigener späterer Lauf.

### Docking-Vertiefung aus Lauf 003

- **77 Funktionen** dokumentiert: 72 `static_verified`, 5 `partial`.
- **187 Hangar-Instanzen**, **2.817 Bay-Instanzen**, **7 `ActiveUnitHangarBay`-Marker**, keine unaufgelösten Bay-Parents oder Unit-Roots.
- **8 Docking-Defaultwerte** sequenziell exakt exportiert; das Settings-Gesamtobjekt bleibt wegen des `RandomTitles`-Decoderstopps partiell.
- Fachbericht: [`interstellar-pilot-docking.md`](interstellar-pilot-docking.md).
- Maschinenlesbare Funktionen und offene Abhängigkeiten: [`runs/003-docking-core/functions.tsv`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/runs/003-docking-core/functions.tsv).

Dies ist ein vertiefter Docking-Kernpfad, **nicht** der Abschluss aller 537 heuristischen Docking-Kandidaten. Docking-UI, Faction-AI-Overrides, aktive Sichtbarkeit, Save-/Import-Pfade und dynamische Bestätigungen stehen weiterhin in der Restliste.

### Call-Graph-Grundlage aus Lauf 002

- 15.665 eigene Funktionen besitzen mindestens eine erfasste native Call-Site.
- 93.770 aggregierte Direct-/Tail-Kanten aus 168.202 Call-Sites sind gespeichert.
- 12.356 indirekte Sites sind inventarisiert, aber noch nicht als virtuelle Kanten aufgelöst.
- 38.847 Kanten besitzen eine verwaltete Zieldeklaration; 54.923 benötigen eine gesonderte Zielklärung.

Details und Hashes stehen im [Runlog](interstellar-pilot-runlog.md#lauf-002--002-game-call-graph) und in [`call-graph/summary.json`](https://github.com/ble1st-labs/Docs-findings-projektr/blob/main/analysis/interstellar-pilot/call-graph/summary.json).

## 4. Definition der vollständigen Analyse

Der eigene Spielcode ist vollständig bearbeitet, wenn:

1. jede relevante Funktion mindestens `static_verified` ist oder ein dynamischer beziehungsweise technischer Blocker ausdrücklich dokumentiert ist,
2. alle virtuellen Aufrufe entweder empirisch aufgelöst oder als empirisch offene Menge mit Empfängertypen geführt werden,
3. jede Spielregel eine Quelle aus Metadaten, Assembly, Assets oder Laufzeittest besitzt,
4. alle UI-Screens und wiederverwendbaren spieleigenen UI-Komponenten einen strukturellen und datenbindenden Eintrag haben,
5. Docking, Handel, Einheiten, Module, Turrets, Spawning, Bau, Identität und Savegames durch Ende-zu-Ende-Pfade statt isolierter Methodennamen abgedeckt sind,
6. die verbleibenden `inventory`- und `partial`-Einträge in einer expliziten Restliste mit Grund und nächster Aktion stehen.

Eine hohe Zahl disassemblierter Methoden allein erfüllt diese Definition nicht.

## 5. Priorisierte Restliste nach Lauf 003

1. **Docking-UI und sichtbare Abläufe:** `DockUI`, `DockFacilitiesUI`, `DockUIHeader`, `DockedShipsScreen`, `DockedShipItemList`, `DockedShipItemUI`, `DockingBayButtonController`, `HangarBayItem`, `HangarBayList`, `CurrentUnitUI`, Screen-Navigation und Prefab-Hierarchien.
2. **Gesamtes UI:** strukturelles Inventar und danach Datenbindung aller Screens/HUD-Komponenten. Das UI-Inventar umfasst 619 Typen und 5.571 Methoden unter `Pixelfactor.IP.UI%`, davon 5.439 mit RVA; Test-UI wird getrennt geführt. Diese Zahlen sind Inventar, keine Coverage.
3. **Initial-Seeding:** `WorldSeeder`-Layers, konkrete Layer-Reihenfolge und erzeugte Anfangsentitäten.
4. **FleetSpawner:** Spawn-Zeitpunkte, Zufallsverteilungen, Unit-Caps und tatsächlich erzeugte Flotten.
5. **FactionSpawner:** fraktionsabhängige Erzeugung und Bedingungen außerhalb der bereits gelesenen Enforcer-Pfade.
6. **RandomUniverseEvent:** alle konkreten Event-Subklassen, Auswahl, Timer und Auswirkungen.
7. **Schiffs- und Stationsbau:** Baupläne, Bays, Kosten, Fortschritt, Module und Turrets während Konstruktion und Dismantling.
8. **Unit-Caps/Performance/Cleanup:** vollständige Cap-Jump-Table, inaktive Units, Destroy- und Cleanup-Pfade.
9. **Identität/Tod/Respawn/Savegames:** NPC-Wiederverwendung, Person-Piloten, Docked-Unit-Export/Import und vollständige Save-Roundtrips.
10. **Alte Formel-, Override-, Settings- und Score-Lücken:** Migration der älteren Formel-Nachweise auf stabile Funktions-IDs sowie offene virtuelle Overrides.
11. **Core-Tracks:** Ende-zu-Ende-Analyse von Handel, Passagieren, Schiffen, Stationen, Modulen und Turrets statt nur isolierter Methodenstichproben.
12. **Virtuelle Aufrufe:** Die 12.356 indirekten Sites aus Lauf 002 sind Inventar; Empfängertypen und Overrides müssen schrittweise aufgelöst werden.
13. **Dynamische Bestätigung:** Für statisch auffällige Regeln wie exaktes Hangar-Füllen, Bay-Hull-Mismatch und Undock-Kollisionen fehlen weiterhin kontrollierte Laufzeittests. Bis dahin bleibt der Status ausdrücklich statisch.
