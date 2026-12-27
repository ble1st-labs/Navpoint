"""Single-asset catalog arithmetic for ship.concept.05.pfeil.

The f32 formulas are transcribed from crates/game/src/model_catalog/data.rs
(concept_geometry, concept_hardpoints, concept_hardpoint_position). The proposed
36-unit hull is an explicit visual catalog_proposal deviation from the 22-unit
baseline; it is not a Rust or simulation change.
"""
from __future__ import annotations

import struct
from typing import Any

ASSET_ID = "ship.concept.05.pfeil"
GROUP = "ship_05_pfeil"
SOURCE_PATH = "crates/game/src/model_catalog/data.rs"
SOURCE_SYMBOL = "concept_hardpoint_position"
REFERENCE_REVISION = "18c7e717c8bccf218556fd0eb0454be7ee34676b"
IDENTITY_XYZW = [0.0, 0.0, 0.0, 1.0]
NEG_Z = [0.0, 0.0, -1.0]

CONCEPT_INPUTS: dict[str, dict[str, Any]] = {
    ASSET_ID: {
        "role": "Fighter",
        "variant": 1,
        "source_length": 22.0,
        "length": 36.0,
        "body_width": 6.0,
        "body_height": 4.0,
        "detail_count": 1,
        "counts": {"Fixed": 2, "Turret": 0, "Missile": 0, "Utility": 0, "External": 0},
    },
}

KIND_CODES = (("Fixed", "F"), ("Turret", "T"), ("Missile", "M"), ("Utility", "U"), ("External", "E"))


def f32(value: float) -> float:
    return struct.unpack("=f", struct.pack("=f", float(value)))[0]


def add(first: float, second: float) -> float:
    return f32(f32(first) + f32(second))


def sub(first: float, second: float) -> float:
    return f32(f32(first) - f32(second))


def mul(first: float, second: float) -> float:
    return f32(f32(first) * f32(second))


def concept_geometry(asset_id: str = ASSET_ID, source_baseline: bool = False) -> dict[str, Any]:
    """Apply the unchanged Fighter concept_geometry formula to the chosen length."""
    spec = CONCEPT_INPUTS[asset_id]
    if spec["role"] != "Fighter":
        raise ValueError(f"Unsupported role for {asset_id}: {spec['role']}")
    length = f32(spec["source_length"] if source_baseline else spec["length"])
    width = f32(spec["body_width"])
    height = f32(spec["body_height"])
    return {
        "role": "Fighter",
        "variant": int(spec["variant"]),
        "length": length,
        "body_width": width,
        "body_height": height,
        "nose_length": mul(length, f32(0.48)),
        "wing_span": mul(width, f32(2.8)),
        "wing_chord": mul(length, f32(0.26)),
        "wing_sweep_radians": f32(0.35),
        "tail_height": mul(height, f32(0.65)),
        "engine_count": 2,
        "engine_radius": mul(width, f32(0.09)),
        "engine_length": mul(length, f32(0.16)),
        "detail_count": int(spec["detail_count"]),
    }


def concept_hardpoint_position(geometry: dict[str, Any], kind: str, index: int, count: int) -> list[float]:
    """Direct f32 transcription of concept_hardpoint_position()."""
    side = f32(-1.0 if index % 2 == 0 else 1.0)
    row = f32(index // 2)
    length = f32(geometry["length"])
    width = f32(geometry["body_width"])
    height = f32(geometry["body_height"])
    carrier_deck = f32(0.0)
    dorsal = add(add(mul(height, f32(0.72)), mul(f32(geometry["tail_height"]), f32(0.22))), carrier_deck)
    if kind == "Fixed":
        if count == 1:
            return [f32(0.0), mul(-height, f32(0.15)), mul(-length, f32(0.38))]
        return [
            mul(side, add(mul(width, f32(0.32)), mul(row, f32(0.6)))),
            mul(-height, f32(0.12)),
            add(mul(-length, f32(0.34)), mul(row, f32(1.8))),
        ]
    if kind == "Turret":
        if count == 1:
            return [f32(0.0), dorsal, f32(0.0)]
        return [
            mul(side, mul(width, f32(0.30))),
            add(dorsal, mul(row, f32(0.9))),
            add(mul(-length, f32(0.08)), mul(row, f32(2.2))),
        ]
    if kind == "Missile":
        return [
            mul(side, add(mul(width, f32(0.58)), f32(0.8))),
            add(mul(-height, f32(0.05)), mul(row, f32(0.8))),
            add(mul(length, f32(0.02)), mul(row, f32(1.8))),
        ]
    if kind == "Utility":
        if count == 1:
            return [mul(width, f32(0.62)), mul(height, f32(0.20)), mul(length, f32(0.18))]
        row_parity = f32((index // 2) % 2)
        return [
            mul(side, add(add(mul(width, f32(0.60)), f32(1.0)), mul(row, f32(0.35)))),
            add(mul(height, f32(0.12)), mul(row_parity, f32(0.9))),
            sub(mul(length, f32(0.30)), mul(row, f32(1.7))),
        ]
    if kind == "External":
        return [
            mul(side, mul(f32(geometry["wing_span"]), f32(0.30))),
            mul(dorsal, f32(0.75)),
            add(mul(-length, f32(0.12)), mul(mul(row, length), f32(0.24))),
        ]
    raise ValueError(f"Unknown hardpoint kind {kind}")


def concept_hardpoints(asset_id: str = ASSET_ID, source_baseline: bool = False) -> list[dict[str, Any]]:
    """Apply concept_hardpoints without changing count, order, IDs or direction."""
    spec = CONCEPT_INPUTS[asset_id]
    geometry = concept_geometry(asset_id, source_baseline=source_baseline)
    result = []
    for kind, code in KIND_CODES:
        count = int(spec["counts"][kind])
        for index in range(count):
            result.append({
                "id": f"{asset_id}.{code}.{index}",
                "kind": kind,
                "hardpoint_type": kind,
                "alternative_kinds": ["Fixed", "Turret"] if kind == "External" else [],
                "local_position": concept_hardpoint_position(geometry, kind, index, count),
                "local_direction": list(NEG_Z),
                "local_rotation_quaternion_xyzw": list(IDENTITY_XYZW),
                "transform_source": "catalog_proposal",
                "source_path": SOURCE_PATH,
                "source_symbol": SOURCE_SYMBOL,
            })
    return result


def design_geometry(asset_id: str = ASSET_ID) -> dict[str, Any]:
    """Explicit non-gameplay visual parameters for the original graybox hull."""
    proposed = concept_geometry(asset_id)
    baseline = concept_geometry(asset_id, source_baseline=True)
    return {
        "length": proposed["length"],
        "baseline_length": baseline["length"],
        "length_delta": sub(proposed["length"], baseline["length"]),
        "length_factor": f32(proposed["length"] / baseline["length"]),
        "nose_z": mul(-proposed["length"], f32(0.5)),
        "rear_z": mul(proposed["length"], f32(0.5)),
        "body_width": proposed["body_width"],
        "body_height": proposed["body_height"],
        "wing_span": proposed["wing_span"],
        "engine_visual_radius": 1.05,
        "engine_formula_radius": proposed["engine_radius"],
        "engine_centers": [
            [-1.55, -0.10, 14.70],
            [1.55, -0.10, 14.70],
        ],
        "bridge_center": [0.0, 1.25, 2.80],
        "fixed_bay_inner_depth": 2.40,
        "runtime_mesh_node_target_lod0": 40,
        "runtime_mesh_node_target_source": "user_working_hypothesis_not_game_value",
        "transform_source": "catalog_proposal_visual_graybox",
        "units": "navpoint_world_units_no_meter_mapping",
    }


def geometry_provenance(asset_id: str = ASSET_ID) -> dict[str, Any]:
    """Return explicit baseline/proposed differences for Job and Manifest notes."""
    spec = CONCEPT_INPUTS[asset_id]
    baseline = concept_geometry(asset_id, source_baseline=True)
    proposed = concept_geometry(asset_id)
    changed = {
        key: {"source": baseline[key], "proposed": proposed[key]}
        for key in baseline
        if baseline[key] != proposed[key]
    }
    baseline_hp = concept_hardpoints(asset_id, source_baseline=True)
    proposed_hp = concept_hardpoints(asset_id)
    return {
        "baseline_source_path": SOURCE_PATH,
        "baseline_symbols": ["CONCEPT_SHIPS", "concept_geometry", "concept_hardpoints", SOURCE_SYMBOL],
        "baseline_length": baseline["length"],
        "proposed_length": proposed["length"],
        "length_delta": sub(proposed["length"], baseline["length"]),
        "length_factor": f32(proposed["length"] / baseline["length"]),
        "units": "navpoint_world_units_no_meter_mapping",
        "derivation": "Die Längenabweichung ist ein ausdrücklicher visueller catalog_proposal. Alle abgeleiteten Geometriewerte und Hardpoint-Transforms werden mit den unveränderten binary32-Formeln aus data.rs neu berechnet; keine Rust- oder Simulationsänderung und keine Spielwerte.",
        "changed_parameters": changed,
        "hardpoint_transforms": [
            {
                "id": proposed_item["id"],
                "source_local_position": source_item["local_position"],
                "proposed_local_position": proposed_item["local_position"],
                "local_direction": proposed_item["local_direction"],
            }
            for source_item, proposed_item in zip(baseline_hp, proposed_hp)
        ],
        "style_reference": {
            "project": "Space Adventure (eigene freigegebene Stil-/Technikreferenz)",
            "revision": REFERENCE_REVISION,
            "images": [
                "/home/gerd/space-adventure/docs/ships/corsair.png",
                "/home/gerd/space-adventure/docs/ships/falcon.png",
                "/home/gerd/space-adventure/docs/ships/destroyer.png",
            ],
            "code": "/home/gerd/space-adventure/tools/blender/ship_models.py",
            "functions": ["corsair()", "falcon()", "destroyer()"],
            "readme": "/home/gerd/space-adventure/tools/blender/README.md",
            "usage": "Nur Form- und Integrationsideen; keine GLB-/BLEND-Binärdateien, Texturen, fremden Maßstäbe oder Spielwerte übernommen.",
        },
    }
