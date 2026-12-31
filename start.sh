#!/usr/bin/env bash
# Startet Navpoint auf dem Desktop. Weitere Argumente gehen an cargo, z. B. ./start.sh --release
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
exec cargo run -p navpoint --locked "$@"
