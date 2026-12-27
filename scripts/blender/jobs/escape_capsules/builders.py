"""Shared standardized escape capsule review assets (Medium & Large ship classes)."""
from __future__ import annotations

import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parents[1]
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps

BUILDERS = {
    "escape_capsule": caps.build_standalone_capsule,
}
