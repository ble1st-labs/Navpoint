# CI und Prereleases

## CI

`.github/workflows/ci.yml` läuft bei Pull Requests, Pushes auf `main` und manueller Auslösung. Ein Job führt nacheinander aus:

```bash
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Die Workflow-Berechtigung ist auf `contents: read` begrenzt. Rust 1.100.1 ist über `rust-toolchain.toml` gepinnt; `Cargo.lock` macht die Abhängigkeitsauflösung reproduzierbar.

## Manuelles Prerelease

`.github/workflows/prerelease.yml` hat ausschließlich `workflow_dispatch` als Auslöser. Ein Push oder Tag allein veröffentlicht daher nichts.

Bedienung:

1. In GitHub **Actions → Prerelease → Run workflow** öffnen.
2. Den gewünschten Branch beziehungsweise Commit als Ref auswählen.
3. Den Lauf starten und Version, Tests, Build und Release-Protokoll kontrollieren.

Der Workflow führt zuerst die Workspace-Tests aus, baut danach `navpoint` im Release-Profil und veröffentlicht erst bei Erfolg ein Prerelease. Die Berechtigung `contents: write` wird nur für diesen manuellen Workflow benötigt.

## Autoversionierung

Die Version wird im Workflow aus dem Commit und den vorhandenen stabilen Basistags berechnet:

- Maßgeblich sind nur Tags der Form `vX.Y.Z`; vorhandene Prerelease-Tags werden nicht als Basis verwendet.
- Ohne stabilen Basistag lautet das Präfix `0.1.0`.
- Liegt der stabile Basistag genau auf HEAD, wird dessen Version mit Prerelease-Zähler 0 verwendet.
- Bei weiteren Commits nach dem Basistag wird die Patch-Version um 1 erhöht.
- Angehängt werden Commit-Abstand, GitHub-Run-Nummer, Attempt-Nummer und der kurze Commit-Hash.

Schema:

```text
X.Y.Z-pre.<commit-abstand>.<run>.<attempt>+<short-sha>
```

Beispiel: `0.1.1-pre.3.12.1+a1b2c3d4e5f6`. Die Run- und Attempt-Bestandteile verhindern Kollisionen bei wiederholten manuellen Läufen. Die Version wird über `NAVPOINT_BUILD_VERSION` auch in den Fenstertitel des gebauten Binaries übernommen.

## Artefakte

Aktuell wird nur `x86_64-unknown-linux-gnu` gebaut. Das Prerelease enthält:

- `navpoint-<version>-x86_64-unknown-linux-gnu.tar.gz` mit Binary, README und Testsektor-Doku
- die zugehörige `.tar.gz.sha256`-Datei

Der Release-Tag zeigt auf den geprüften Workflow-Commit. Release-Notes werden von GitHub generiert. Windows, macOS, Codesigning, Notarisierung und automatische stabile Releases sind noch nicht eingerichtet.

## Lokale Kontrolle ohne Veröffentlichung

```bash
cargo test --workspace --locked
cargo build --release -p navpoint --locked
```

Diese Kommandos erzeugen kein Git-Tag und kein GitHub-Release.
