"""Read-only extraction of Navpoint simulation definitions for asset tooling.

The Rust files are never modified. The parser intentionally supports the small,
stable subset used by explicitly named static hardpoint arrays instead of
duplicating transform values in JSON job files. Path and symbol are mandatory;
no asset-class default is assumed.
"""
from __future__ import annotations

import math
import re
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
_NUMBER = r"[-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?"
_FLOAT_CONSTANTS = {
    "core::f32::consts::PI": math.pi,
    "std::f32::consts::PI": math.pi,
    "core::f32::consts::FRAC_PI_2": math.pi * 0.5,
    "std::f32::consts::FRAC_PI_2": math.pi * 0.5,
    "core::f32::consts::TAU": math.tau,
    "std::f32::consts::TAU": math.tau,
}


def _matching(text: str, start: int, opening: str, closing: str) -> int:
    depth = 0
    for index in range(start, len(text)):
        char = text[index]
        if char == opening:
            depth += 1
        elif char == closing:
            depth -= 1
            if depth == 0:
                return index
    raise ValueError(f"Unclosed {opening}{closing} block at byte {start}")


def _static_array(text: str, symbol: str) -> str:
    match = re.search(rf"pub\s+static\s+{re.escape(symbol)}\s*:[^=]+?=\s*&\[", text)
    if not match:
        raise ValueError(f"Static array {symbol} not found")
    opening = text.rfind("[", match.start(), match.end())
    closing = _matching(text, opening, "[", "]")
    return text[opening + 1 : closing]


def _named_braces(text: str, name: str) -> list[str]:
    blocks: list[str] = []
    for match in re.finditer(rf"\b{re.escape(name)}\s*\{{", text):
        opening = text.find("{", match.start(), match.end())
        closing = _matching(text, opening, "{", "}")
        blocks.append(text[opening + 1 : closing])
    return blocks


def parse_vec3(expression: str) -> list[float]:
    expression = expression.strip()
    constants = {
        "Vec3::ZERO": [0.0, 0.0, 0.0],
        "Vec3::X": [1.0, 0.0, 0.0],
        "Vec3::Y": [0.0, 1.0, 0.0],
        "Vec3::Z": [0.0, 0.0, 1.0],
        "Vec3::NEG_X": [-1.0, 0.0, 0.0],
        "Vec3::NEG_Y": [0.0, -1.0, 0.0],
        "Vec3::NEG_Z": [0.0, 0.0, -1.0],
    }
    if expression in constants:
        return constants[expression].copy()
    match = re.fullmatch(
        rf"Vec3::new\(\s*({_NUMBER})\s*,\s*({_NUMBER})\s*,\s*({_NUMBER})\s*\)",
        expression,
    )
    if not match:
        raise ValueError(f"Unsupported Vec3 expression: {expression}")
    return [float(value) for value in match.groups()]


def _vec_field(block: str, field: str) -> list[float]:
    match = re.search(
        rf"\b{re.escape(field)}\s*:\s*(Vec3::new\([^)]*\)|Vec3::[A-Z_]+)",
        block,
        re.S,
    )
    if not match:
        raise ValueError(f"Missing {field}")
    return parse_vec3(match.group(1))


def _float_field(block: str, field: str) -> float:
    match = re.search(rf"\b{re.escape(field)}\s*:\s*({_NUMBER}|(?:core|std)::f32::consts::[A-Z0-9_]+)", block)
    if not match:
        raise ValueError(f"Missing numeric field {field}")
    token = match.group(1)
    if token in _FLOAT_CONSTANTS:
        return _FLOAT_CONSTANTS[token]
    return float(token)


def load_hardpoints(
    relative_path: str,
    symbol: str,
) -> list[dict[str, Any]]:
    """Return IDs, types, exact local transforms and arcs from a Rust static."""
    path = REPO_ROOT / relative_path
    text = path.read_text(encoding="utf-8")
    array = _static_array(text, symbol)
    result: list[dict[str, Any]] = []
    for block in _named_braces(array, "HardpointDefinition"):
        id_match = re.search(r'\bid\s*:\s*"([^"]+)"', block)
        type_match = re.search(r"\bhardpoint_type\s*:\s*HardpointType::(\w+)", block)
        if not id_match or not type_match:
            raise ValueError(f"Incomplete HardpointDefinition in {symbol}")
        arc_blocks = _named_braces(block, "FiringArc")
        if len(arc_blocks) != 1:
            raise ValueError(f"Expected one FiringArc for {id_match.group(1)}")
        arc = arc_blocks[0]
        result.append(
            {
                "id": id_match.group(1),
                "hardpoint_type": type_match.group(1),
                "local_position": _vec_field(block, "local_position"),
                "local_direction": _vec_field(block, "local_direction"),
                "rotation_speed": _float_field(block, "rotation_speed"),
                "firing_arc": {
                    key: _float_field(arc, key)
                    for key in (
                        "min_range",
                        "max_range",
                        "yaw_half_angle",
                        "pitch_half_angle",
                    )
                },
                "transform_source": "simulation_definition",
                "simulation_definition": f"{symbol}.{id_match.group(1)}",
                "source_path": relative_path,
                "source_symbol": symbol,
            }
        )
    if not result:
        raise ValueError(f"No hardpoints parsed from {symbol}")
    ids = [item["id"] for item in result]
    if len(ids) != len(set(ids)):
        raise ValueError(f"Duplicate hardpoint IDs in {symbol}")
    return result
