"""Deterministic PNG metadata normalization; pixel/IDAT payloads are untouched."""
from __future__ import annotations

import hashlib
import struct
from pathlib import Path

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
# Color/spatial information and compressed pixels are deterministic.  Text,
# EXIF and time chunks contain absolute paths, dates and measured render times.
KEEP_CHUNKS = {b"IHDR", b"sRGB", b"gAMA", b"cHRM", b"pHYs", b"IDAT", b"IEND"}


def normalize_png(path: str | Path) -> dict[str, int | str]:
    path = Path(path)
    data = path.read_bytes()
    if data[:8] != PNG_SIGNATURE:
        raise ValueError(f"Not a PNG: {path}")
    output = bytearray(PNG_SIGNATURE)
    offset = 8
    seen_iend = False
    while offset < len(data):
        if offset + 12 > len(data):
            raise ValueError(f"Truncated PNG chunk: {path}")
        length = struct.unpack_from(">I", data, offset)[0]
        end = offset + 12 + length
        if end > len(data):
            raise ValueError(f"PNG chunk exceeds file: {path}")
        chunk_type = data[offset + 4 : offset + 8]
        if chunk_type in KEEP_CHUNKS:
            output.extend(data[offset:end])
        if chunk_type == b"IEND":
            seen_iend = True
            if end != len(data):
                raise ValueError(f"Data after IEND: {path}")
        offset = end
    if not seen_iend:
        raise ValueError(f"PNG has no IEND: {path}")
    normalized = bytes(output)
    if normalized != data:
        path.write_bytes(normalized)
    return {"sha256": hashlib.sha256(normalized).hexdigest(), "bytes": len(normalized)}
