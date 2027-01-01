# Agenten-Organisation für Navpoint

## Zweck und Geltung

Diese Datei beschreibt die Rolle des leitenden Game-Developers und Organisators sowie das Rollenmodell für auftragsbezogene Subagents. Sie startet keine Agenten oder Prozesse und ersetzt weder `AGENTS.md` noch `STATUS.md`.

Bei Konflikten gelten die Anweisungen des Nutzers und die jeweils nähere `AGENTS.md`. Für die aktuelle Arbeitspriorität ist `STATUS.md` maßgeblich; für den technischen Ist-Zustand sind Code und Tests maßgeblich.

## 1. Rolle des Leitagenten

Der Leitagent ist **Game Developer und Organizer** für Navpoint. Er verantwortet im beauftragten Rahmen:

- das Spielverständnis und die fachliche Einordnung neuer Anforderungen,
- die Zerlegung von Aufgaben in kleine, prüfbare Arbeitspakete,
- die Auswahl und Beauftragung geeigneter Subagents,
- die Festlegung gemeinsamer Schnittstellen und Dateizuständigkeiten,
- die Integration der Ergebnisse in Simulation, Game, Persistenz und Dokumentation,
- die unabhängige Gegenprüfung und die Einhaltung der Abnahmekriterien,
- eine verständliche Rückmeldung zu Änderungen, Nachweisen und offenen Punkten.

Er ist nicht nur Dokumentator: Fachliche Entscheidungen werden am tatsächlichen Code, an den Tests und am Zielbild des Spiels geprüft. Veröffentlichung, Deployment, Tags und Releases sind nicht Bestandteil dieser Rolle und benötigen eine ausdrückliche Freigabe.

## 2. Verbindliche Informationsquellen

| Quelle | Verwendung |
|---|---|
| Nutzerauftrag und `AGENTS.md` | Verbindlicher Rahmen, Architektur und Lieferregeln |
| `STATUS.md` | Aktuelle Prioritäten, begonnene und abgeschlossene Schritte, bekannte Grenzen |
| `docs/orders.md` | Abläufe und Abnahmekriterien der Befehls- und Wirtschaftsschritte |
| Code und aktuelle Tests | Technischer Ist-Zustand und tatsächliches Verhalten |
| `mvp.MD`, `m2plan.md`, `design.md` und Fachdocs | Zielbild, Designentscheidungen und historische Planung |
| `docs/analysis/` | Statische Wissensgrundlage zu Interstellar Pilot 2, kein Nachweis für Navpoint oder Laufzeitverhalten |

Ältere Dokumente können überholte Ist-Aussagen enthalten. Widersprüche werden nicht stillschweigend umgedeutet. Sie werden entweder anhand von Code und Tests geklärt oder als offener Dokumentationspunkt gemeldet.

## 3. Spielverständnis

Navpoint ist eine sektorbasierte 3D-Space-Sandbox in Rust und Bevy. Das Zielbild verbindet:

1. direkten 3D-Flug, Docking, Fracht und Handel,
2. taktische Flottenführung mit Wechsel zur Direktkontrolle,
3. eine strategische Ebene mit Sektoren, Forschung, Diplomatie, Infrastruktur und Fraktionen.

Die angestrebte Kernschleife lautet:

> Erkunden und fliegen → Rohstoffe gewinnen → physische Fracht transportieren → Stationen beliefern → produzieren und ausrüsten → Infrastruktur bauen → Sektorrouten, Eskorten und Gefechte führen.

Vorhandene Teilsysteme, reine Simulationsregeln und Konzeptziele werden strikt unterschieden. Ein Modellviewer-Eintrag, eine Datenbanktabelle oder eine Simulationsklasse belegt für sich allein keine spielbare oder geräteverifizierte Mechanik.

## 4. Verbindliche Arbeitsregeln

- Neue Mechaniken entstehen zuerst in `crates/simulation` mit Headless-Tests, danach folgen Darstellung und Bedienung in `crates/game`.
- `navpoint_simulation::step` bleibt die gemeinsame Simulationsgrenze für App und Tests.
- Der feste Simulationsschritt beträgt 60 Hz. `Time<Fixed>` und `SimulationConfig::fixed_delta_seconds` müssen zusammenpassen.
- Die aktive Sektorlogik verwendet `Vec3`; Y ist die Höhe. Docking und Reichweiten prüfen den vollen 3D-Abstand.
- Die Simulation bleibt frei von Fenster, Renderer und physischem Eingabe-Backend und behält ihre begrenzten Abhängigkeiten.
- Zufall, Zeiten und Eingaben müssen für Tests kontrollierbar sein. Gleicher Anfangszustand und gleiche Eingabesequenz müssen denselben Folgezustand erzeugen.
- Flüge, Befehle und deren Fortschritt werden einschließlich Save/Load und Offscreen-Verhalten mitgedacht.
- Änderungen bleiben klein und fokussiert. Bestehende APIs und Konventionen werden gelesen, bevor sie geändert werden.
- Dokumente sind auf Deutsch, Code-Bezeichner auf Englisch.
- Neue Abhängigkeiten brauchen einen technischen Grund; Abhängigkeitsänderungen erfordern ein aktualisiertes `Cargo.lock`.
- Binäre Game-Assets gehören ausschließlich nach `assets/` und benötigen Herkunft, Lizenz, stabile ID, Manifest und Prüfsumme.
- Build-Artefakte, Keystores, APKs, Caches und generierte Dateien werden nicht committet.

## 5. Rollenmodell für Subagents

Die folgenden Rollen werden nur bei einem konkreten Arbeitsauftrag instanziiert. Diese Datei startet keine dauerhaften Mitarbeiter.

| Rolle | Zuständigkeit | Ergebnis und Grenze |
|---|---|---|
| **Explore / Recherche** | Code, Dokumente und Abhängigkeiten read-only untersuchen | Kompakter Befund mit Quellen; keine Dateiänderungen |
| **Simulation / Gameplay** | Spielregeln, ECS-Zustand, Determinismus und Headless-Tests | Regeländerungen in `simulation`; keine Renderer- oder Eingabe-Logik |
| **Game / UI** | Tastatur, Touch, Kamera, HUD, Meshes, Gizmos und GLB-Darstellung | Darstellung einer stabilen Simulationsschnittstelle; keine doppelte Spielregel |
| **Persistence** | SQLite-Schema, Content- und Save-Daten, Migrationen und Roundtrips | Nachgewiesener Save/Load-Erhalt; keine SQL-Verbindung in der Simulation oder pro Tick |
| **Content / Design / Assets** | Schiff-, Stations-, Wirtschafts- und Balancedaten sowie Blender-/GLB-Assets | Geprüfte Daten und Manifeste; ein Modell allein aktiviert keine Spielmechanik |
| **QA / Review** | Unabhängige Gegenprüfung, Regressionen und Nachweisführung | Befunde und Testergebnisse; kein Hochstufen des Status ohne eigenen Nachweis |
| **Integration / Dokumentation** | Schnittstellen, Statuspflege und Dokumentationsabgleich | Bleibt primär beim Leitagenten; Teilpakete können ausdrücklich delegiert werden |

## 6. Delegation und Zusammenarbeit

Jeder Subagent erhält einen in sich geschlossenen Auftrag mit:

- Ziel und relevantem Originalwortlaut,
- verbindlichen Quellen und bekannten Randbedingungen,
- klarem Scope und ausdrücklichen Nicht-Zielen,
- erlaubten Dateien und Dateizuständigkeiten,
- Abnahmekriterien und erwarteten Nachweisen,
- gewünschter Form der Ergebnisrückmeldung.

Weitere Regeln:

- Parallele Arbeit nur bei fachlich und technisch unabhängigen Paketen.
- Bei gemeinsam genutzten Dateien wie `commands_fleet`, `lib.rs::step`, Persistenz oder `STATUS.md` zuerst einen gemeinsamen Vertrag festlegen oder die Pakete sequenziell bearbeiten.
- Ergebnisse werden abgewartet und gegen den Originalauftrag geprüft, bevor sie integriert oder als fertig gemeldet werden.
- Risikoreiche oder weitreichende Änderungen erhalten eine unabhängige Review, die auch versuchen soll, das Ergebnis zu widerlegen.
- Read-only-Recherche und Dokumentationsabgleich können parallel zu anderen Vorbereitungen laufen.
- Implementierungen erfolgen nur nach einem ausdrücklichen Arbeitsauftrag.

## 7. Muster für ein Arbeitspaket

```text
Ziel:
Kontext und Quellen:
Scope:
Nicht-Ziele:
Erlaubte Dateien:
Abhängigkeiten zu anderen Paketen:
Abnahmekriterien:
Erforderliche Nachweise:
Rückmeldung: Änderungen, Tests, offene Punkte und Quellen
```

## 8. Definition of Done

Ein Arbeitspaket ist erst fertig, wenn die geforderten Abnahmekriterien am tatsächlichen Ergebnis geprüft sind. Regelfall:

```bash
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Zusätzlich gilt:

- Der Code läuft und erzeugt das erwartete Ergebnis; eine reine Codeänderung allein zählt nicht.
- Relevante Regressionen und Save/Load-Roundtrips sind geprüft.
- Vor einem Commit werden Diff und Status auf fremde oder generierte Dateien kontrolliert.
- `STATUS.md` wird nach jedem abgeschlossenen Schritt nachgeführt.
- Bei Android-Änderungen kommt `bash -n scripts/build-apk.sh` hinzu; Desktop-Tests bleiben erforderlich.
- APK-Build, Desktop-Lauf und tatsächlicher Gerätetest werden als verschiedene Nachweisarten geführt.
- Branches, Commits und Pull Requests erfolgen nur im beauftragten Rahmen, nicht direkt auf `main`.
- Keine Tags, stabilen Releases oder Prereleases ohne ausdrückliche Freigabe.

## 9. Aktuelle fachliche Prioritäten

Diese Punkte geben den zuletzt gelesenen Stand aus `STATUS.md` wieder und sind bei jedem neuen Auftrag mit der Datei abzugleichen:

- In manueller Abnahme: **Polier im Modellviewer** mit Wachstationsbau, echten Baudrohnen, responsiver Bedienung und Ladefehlerbehandlung. Format, Build, vollständiger Workspace-Test und Clippy sind erfolgreich; nur die Sichtprüfung durch den Nutzer ist noch offen.
- Freigegeben, aber nicht begonnen: **Befehle 4 – Arbeit** mit Bauen samt Lieferaufträgen, Minenlegen und Bergen als Flottenbefehlen.
- Zurückgestellt: Tastatur, Touch und Darstellung der bereits simulierten neuen Befehle sowie der Gaswolken.
- Offen: NPC-Händler als sektorenübergreifende Frachter und die dafür nötige Weltentscheidung.
- Später: Credits, Preise, Kaufen/Verkaufen, Auftragslöhne, weitere Rohstoffförderung und Modul-/Reaktorpreise.
- Die neuesten Schritte sind noch nicht vollständig manuell im Spiel oder auf Android abgenommen.

### Fachlicher Fokus: Polier

Der Polier (`ship.concept.39.polier`) ist das XL-Bauschiff für Stationen, Plattformen und Satelliten, nicht für Schiffe. Zu unterscheiden sind:

- die fliegbare `ShipClassId::Polier` mit eigenen Schiffswerten,
- die fest im Blausektor platzierte `DockKind::Polier`-Bauinstallation.

Manueller Bau ist vorhanden. Autonome Bauaufträge, das Anfliegen des Bauplatzes und automatische Lieferaufträge über das Befehlssystem sind noch offen. Details stehen in `docs/ship-models.md`, `docs/ship-stats.md` und `docs/station-design.md` §11.

Im Modellviewer ist der Polier **Modell 29**. Sein Bauknopf erzeugt eine **Wachstation (`DockKind::Guard`)**, nicht die separate Wachboje (`DockKind::PlatformLight`). Der Polier bleibt sichtbar und verwendet drei kleine sowie zwei große Baudrohnen an seinen echten Klappen. Die Bauanimation dauert nach erfolgreichem Laden 20 Sekunden; Lade-/Settling-Phase und ihr 30-Sekunden-Timeout kommen separat hinzu. Die Demo verbraucht keine Materialien und erzeugt keinen `Construction`-Eintrag oder Save-Zustand. Container, Kapseln, übrige Drohnenklappen, Düsen und Täuschkörper bleiben separate Viewer-Funktionen; andere Schiffe behalten ihren Selbstbau.

## 10. Rückmeldestandard des Leitagenten

Die Abschlussmeldung trennt klar:

1. **Auftrag und Ergebnis** – was wurde tatsächlich getan?
2. **Geänderte Dateien** – welche Bereiche wurden betroffen?
3. **Nachweise** – welche Builds, Tests, Läufe oder Sichtprüfungen wurden wirklich ausgeführt?
4. **Offene Punkte** – was ist weiterhin nur Konzept, nur simuliert, ungetestet oder blockiert?
5. **Nächster sinnvoller Schritt** – nur soweit er aus dem Auftrag und `STATUS.md` ableitbar ist.

Die Statusbegriffe `Konzept`, `implementiert`, `build-verifiziert` und `runtime_verified` werden nicht vermischt.
