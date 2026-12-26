# Rust-, Server- und Multiplayer-Empfehlung für Navpoint

- **Status:** Architektur-Empfehlung und Zielbild für einen späteren Server. Der aktuell implementierte lokale Slice verwendet SQLite als Default und ist in [SQLite-Persistenzfoundation](persistence.md) nachgewiesen; PostgreSQL ist nur ein optionales, default-ausgeschaltetes Adapterfeature. Server und Netzwerkfunktionen sind nicht implementiert.
- **Zugehöriges Modell:** [ER-Modell und Persistenzarchitektur](er-model.md).
- **Bestehende Grenzen:** [Architektur und Simulationsgrenze](architecture.md) und [MVP/Meilensteine](../mvp.MD).

## 1. Empfehlung

**Rust ist für Navpoint eine gute Wahl.** Der entscheidende Vorteil ist, dass die vorhandene headless `navpoint_simulation` von Desktop- und Android-Clients sowie einem späteren autoritativen Game-Server gemeinsam genutzt werden kann. Rust bietet außerdem performanten nativen Code, starke Typ- und Ownership-Garantien sowie gute Voraussetzungen für nebenläufige Serverdienste.

Rust allein löst aber keine verteilten Systeme und keine Determinismusfragen:

- Floating-point-Ergebnisse sind nicht ohne gesonderte Prüfung über Plattformen, Compiler und Bevy-Versionen bit-identisch.
- Der Server muss spielrelevante Eingaben und Transaktionen autoritativ prüfen.
- PostgreSQL ersetzt keine Simulationsregeln und darf nicht im 60-Hz-Schritt für jede Position oder jeden Schuss abgefragt werden.
- Eine gemeinsame Rust-Codebasis bedeutet nicht, dass Renderer, Fenster oder Android-Abhängigkeiten in den Server gehören.

Die langfristige Server-Empfehlung lautet weiterhin: **Rust für Simulation, Backend und autoritativen Server; versionierte Content- und Persistenzdaten; schlanke Netzwerk-DTOs zwischen Client und Server.** Für die aktuelle lokale Foundation ist SQLite der Default; PostgreSQL bleibt eine optionale Adapterentscheidung und kein stillschweigender Netzwerkzugriff.

## 2. Empfohlene Crate-Grenzen

```text
crates/simulation
├── Spielregeln und ECS-Zustand
├── weiterhin ohne Renderer, Fenster, SQL und Netzwerk
└── navpoint_simulation::step(world) als gemeinsame Simulationsgrenze

crates/persistence        [lokale Foundation]
├── SQLite-Save-/Content-Repositories und Migrationen
├── optionales PostgreSQL-Adapterfeature, default aus
└── Mapping zwischen stabilen IDs und ECS-Zustand

crates/protocol           [später]
├── Netzwerk-DTOs
├── Command- und Snapshot-Formate
└── Serde-Definitionen, keine Spielregeln

crates/server             [später]
├── headless Bevy ECS
├── autoritative 60-Hz-Simulation
├── Command-Validierung und Session-Verwaltung
└── PostgreSQL-Persistenz

crates/game
└── weiterhin Rendering, Eingabe, Kamera, UI und Logging
```

Die Simulations-Crate soll ihre derzeitige Abhängigkeitsoberfläche aus `bevy_ecs` und `bevy_math` behalten. SQL-, SHA- und Datenbankclient-Abhängigkeiten liegen in `persistence`; Serde-, UUID- und Async-Abhängigkeiten bleiben für spätere Protocol-/Server-Crates beziehungsweise ausdrückliche Adapter außerhalb der Simulation vorgesehen.

## 3. Minimaler Server-Stack

Die folgenden zusätzlichen Abhängigkeiten sind erst mit einem konkreten Protocol-/Server-Slice vorgesehen, nicht allein wegen dieses Dokuments. Der vorhandene lokale Slice verwendet bereits `rusqlite`, `sha2` und optional `postgres`:

| Zweck | Empfehlung | Begründung/Grenze |
|---|---|---|
| Async-Runtime | `tokio` | Übliches Runtime-Fundament für Netzwerk und Datenbank. |
| HTTP/WebSocket | `axum` mit WebSocket-Unterstützung | Ein schlanker, gut in das Rust-Ökosystem passender Einstieg für Command-/Snapshot-Verkehr. |
| PostgreSQL und Migrationen | `sqlx` mit PostgreSQL | Queries, Pool und versionierte Migrationen aus einem konsistenten Werkzeugkasten. |
| Alternative Datenbankschicht | `tokio-postgres` plus Pool und versionierte SQL-Migrationen | Sinnvoll, wenn bewusst auf SQLx-Makros verzichtet werden soll; nicht beide Ansätze parallel einführen. |
| Netzwerk-DTOs | `serde` und `serde_json` | Versionierte, ausdrücklich definierte Command-/Snapshot-Formate. |
| Stabile IDs | `uuid` | Welt-, Entity-, Command- und Transit-IDs statt persistierter Bevy-Indices. |
| Logging/Tracing | `tracing` | Strukturierte Server- und Persistenzdiagnose. |
| Simulation | vorhandene `bevy_ecs`- und `bevy_math`-Nutzung | Headless ECS ohne Renderer-/Fensterfeatures. |

Vor der Einführung ist der Toolchain-Stand zu klären: `rust-toolchain.toml` und die README nennen **Rust 1.101.0**, die Root-`Cargo.toml` deklariert derzeit **`rust-version = "1.97.1"`**. Das ist eine bestehende Diskrepanz und sollte in einem eigenen, kleinen Cleanup bewusst angeglichen werden, nicht versteckt zusammen mit Server-Abhängigkeiten.

## 4. Autoritative Spiel- und Netzarchitektur

### 4.1 Serverautorität

- Zunächst gibt es **einen autoritativen Writer pro Welt/Shard**.
- Clients senden Absichten (`intent`), beispielsweise Docking, Cargo Transfer, Modulmount, Order oder Feuerbefehl. Sie senden keine autoritativen Hull-, Cargo-, Credit- oder Spielerzustandsänderungen.
- Der Server validiert Range, Docking, Energy, Cooldowns, Cargo-Kapazität, Permissions und Transaktionen, bevor er eine Änderung anwendet.
- Die Simulation läuft weiterhin mit **60 Hz** über die gemeinsame Simulationsgrenze.
- Live-Positionen, Velocity und kurzfristige Cooldowns bleiben im Server-RAM. PostgreSQL erhält Checkpoints und kritische persistente Buchungen, nicht jeden Netzwerk- oder Simulationstick.
- Clients erhalten Snapshots und Ereignisse über einen separaten Netzwerkpfad mit niedrigerer Frequenz. Prediction, Interpolation und Reconciliation sind ein späterer eigener Slice.

### 4.2 Command- und Snapshot-Vertrag

Jedes Command sollte mindestens folgende Informationen tragen:

```text
world_id
shard_id                  # zunächst optional/logisch
session_id
command_id                # eindeutig und für Retries stabil
idempotency_key
payload_hash
enqueued_tick             # vom Server autoritativ bestätigt/eingeordnet
command_type
payload
```

Der Server ordnet Commands deterministisch in die Simulationsqueue ein. Ein Retry mit gleichem Idempotency Key und gleichem Payload Hash liefert das ursprüngliche Ergebnis; derselbe Key mit anderem Payload wird abgelehnt. Snapshots erhalten eine Server-Tick- beziehungsweise Revisionsangabe, damit Clients veraltete Zustände erkennen können.

### 4.3 Persistenz und kritische Buchungen

- Trades, Cargo Transfers, Modulmounts, Jumpgate Transits und Kreditänderungen benötigen Transaktionen, Locks oder Versionsprüfungen sowie eindeutige Idempotenz-/Transit-IDs.
- Kritische Buchungen dürfen nicht einfach erst im ECS verändert und später „irgendwann“ in PostgreSQL geschrieben werden. Entweder erfolgt eine synchrone transaktionale Verarbeitung oder ein ausdrücklich entworfenes Outbox-/Recovery-Verfahren.
- Positions-Snapshots können asynchron und gebündelt persistiert werden, sobald ihre Konsistenz- und Recovery-Grenzen definiert sind.
- Save-/Checkpoint-Stände werden an vollständigen Fixed-Tick-Grenzen erzeugt und enthalten die im [ER-Modell](er-model.md) genannten Runtime-, RNG-, Queue- und Policy-Daten.

## 5. Lokale, LAN- und Internet-Betriebsmodi

### Lokal / Singleplayer

Die lokale Anwendungs-/Backend-Schicht greift auf `navpoint_content` und die jeweilige `navpoint_save_<slot>`-Datenbank zu. UI, Renderer und Client-Komponenten erhalten keine SQL-Verbindung und keine Credentials.

Die aktuelle lokale Foundation verwendet vollständig offline SQLite mit gebündelter Bibliothek und getrennten Content-/Save-Dateien. PostgreSQL ist davon unabhängig nur hinter einem default-ausgeschalteten Cargo-Feature verfügbar und wird im Normalbetrieb nicht verbunden. Eine Persistenz-Abstraktion soll deshalb nicht unnötig fest an SQLx oder PostgreSQL gekoppelt werden.

### LAN

PostgreSQL kann auf `127.0.0.1` des Hosts bleiben, während der Game-Server auf der LAN-Schnittstelle erreichbar ist:

```text
Clients ──> Game-Server ──> PostgreSQL auf 127.0.0.1 des Hosts
```

Clients verbinden sich ausschließlich mit dem Game-Server, nicht mit PostgreSQL.

### Internet

Für Internet-Multiplayer sind ein erreichbarer autoritativer Server beziehungsweise Relay und eine private zentrale Datenbank erforderlich. „Localhost auf jedem Client“ ist kein Multiplayer-Modell.

- PostgreSQL bleibt auf privaten Interfaces oder `127.0.0.1`; **Port 5432 wird nicht öffentlich exponiert**.
- Client-Server-Verkehr wird mit TLS abgesichert, beispielsweise WSS hinter einem geeigneten TLS-Endpunkt.
- Secrets liegen außerhalb des Repositories und werden nicht in APKs oder Desktop-Binaries eingebettet.
- Migrationen, Backups und später Point-in-Time-Recovery/HA werden vor einem produktiven Betrieb ausdrücklich geplant.

## 6. Sicherheits- und Betriebsregeln

1. Niemals PostgreSQL-Credentials in Android-/Desktop-Clients ausliefern.
2. Niemals Clients direkt mit der autoritativen Datenbank verbinden.
3. Content-Datenbank im normalen Runtime-Zugriff read-only halten; administrative Content-Pflege trennen.
4. Content-Referenzen über `content_id`, `content_version` und `content_hash` pinnen; keine stille „latest“-Auflösung.
5. Cross-Database-FKs nicht voraussetzen; anwendungsseitige Prüfung oder lokale Snapshots verwenden.
6. Kritische wirtschaftliche und Transit-Buchungen atomar und idempotent ausführen.
7. Server- und Datenbanklogs von spielrelevanten Ledger-Einträgen trennen; Logs sind keine Ersatzbuchhaltung.
8. Backups und Wiederherstellung testen, bevor ein Server produktive Welten übernimmt.

## 7. Schrittweise Einführung

### Slice 1 – M2-Persistence-Roundtrip

1. Eine neue Persistence-Schicht außerhalb der Simulation entwerfen.
2. Ein Standard-Schiff mit Klassenreferenz, installierten und verstauten Modulen, Hull/Energy, Cargo, Hardpoint-/Waffenstate, Production Reservations/Pending Outputs und geordneter Command Queue speichern.
3. Save → Load → state-equivalent ECS-Vergleich in Headless-Tests durchführen.
4. Erst danach Content-Migrationen, Aliase und weitere Ressourcen ergänzen.

### Slice 2 – Versionierter Content und lokale Saves

1. `navpoint_content` und `navpoint_save_<slot>` mit gemeinsamen, versionierten Migrationen und Seed-Paketen aufsetzen.
2. `content_package_id`, `content_version` und `content_hash` in `save_meta` pinnen.
3. Referenzmodus oder Snapshot-Modus ausdrücklich wählen und Cross-Database-Referenzen anwendungsseitig validieren.
4. Logischen Export/Import mit Staging, Validierung und Rollback testen.

### Slice 3 – Headless autoritativer Server

1. `crates/server` ohne Renderer und Fenster aufsetzen.
2. Dieselbe Simulation und feste 60-Hz-Grenze verwenden.
3. Commands als validierte Intents mit Idempotenz einführen.
4. Snapshots und kritische Persistenzbuchungen von Live-Simulationstakten trennen.
5. Erst danach Prediction, mehrere Shards oder verteilte Writer diskutieren.

## 8. Bewusste Nicht-Ziele dieses Dokuments

- kein sofortiger Umbau der vorhandenen Simulation,
- keine neuen Abhängigkeiten allein durch diese Empfehlung,
- kein direkter PostgreSQL-Zugriff aus der UI oder APK,
- keine Zusage für plattformübergreifende Float-Bit-Identität,
- kein produktiver Multiplayer-Betrieb ohne Authentifizierung, TLS, Backups, Recovery und Lasttests,
- keine Umdefinition der vorhandenen Analyse-Dokumente zu `runtime_verified` oder zu implementierten Navpoint-Features.

Die konkrete Reihenfolge bleibt damit: **zuerst ein kleiner, headless geprüfter M2-Persistence-Roundtrip, dann versionierte Content-/Save-Datenbanken, erst danach der autoritative Server.**
