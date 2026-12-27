#!/usr/bin/env python3
"""Generate deterministic catalog_proposal job JSONs for concept ships 07..30.

Directly ports CONCEPT_SHIPS, concept_geometry() and concept_hardpoint_position()
from crates/game/src/model_catalog/data.rs using exact IEEE-754 binary32 math.
All generated entries remain graybox/catalog_proposal only.
"""
from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

sys.dont_write_bytecode = True
SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parents[1]
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from job_schema import load_expectations

DATA_PATH = "crates/game/src/model_catalog/data.rs"
SOURCE_SYMBOL = "concept_hardpoint_position"
IDENTITY_XYZW = [0.0, 0.0, 0.0, 1.0]
NEG_Z = [0.0, 0.0, -1.0]


def f32(v: float) -> float:
    return struct.unpack("f", struct.pack("f", v))[0]


def add(a: float, b: float) -> float:
    return f32(f32(a) + f32(b))


def sub(a: float, b: float) -> float:
    return f32(f32(a) - f32(b))


def mul(a: float, b: float) -> float:
    return f32(f32(a) * f32(b))


ROLE_PARAMS = {
    "Trader": (1.8, 0.36, 0.08, 0.22, 0.55, 2),
    "Survey": (2.0, 0.30, 0.0, 0.28, 0.40, 2),
    "Multirole": (2.3, 0.32, 0.15, 0.32, 0.55, 2),
    "Frigate": (2.4, 0.34, 0.18, 0.36, 0.80, 3),
    "Corvette": (2.5, 0.28, 0.28, 0.42, 0.60, 2),
    "Gunboat": (2.2, 0.38, 0.10, 0.25, 0.45, 2),
    "Tanker": (1.7, 0.42, 0.0, 0.18, 0.40, 2),
    "Carrier": (3.0, 0.72, 0.0, 0.16, 0.35, 4),
    "Destroyer": (2.5, 0.42, 0.12, 0.34, 0.85, 3),
    "MineCountermeasure": (3.2, 0.40, 0.0, 0.25, 0.35, 2),
}


def concept_geometry(role: str, variant: int, length: float, width: float, height: float, detail_count: int) -> dict:
    wf, cf, sw, nf, tf, engines = ROLE_PARAMS[role]
    return {
        "role": role,
        "variant": variant,
        "length": f32(length),
        "body_width": f32(width),
        "body_height": f32(height),
        "nose_length": mul(length, nf),
        "wing_span": mul(width, wf),
        "wing_chord": mul(length, cf),
        "wing_sweep_radians": f32(sw),
        "tail_height": mul(height, tf),
        "engine_count": engines,
        "engine_radius": mul(width, 0.09),
        "engine_length": mul(length, 0.16),
        "detail_count": detail_count,
    }


def concept_hardpoint_position(g: dict, kind: str, index: int, count: int) -> list[float]:
    side = f32(-1.0 if index % 2 == 0 else 1.0)
    row = f32(index // 2)
    length = g["length"]
    width = g["body_width"]
    height = g["body_height"]
    carrier_deck = f32(2.0 if g["role"] == "Carrier" else 0.0)
    dorsal = add(add(mul(height, 0.72), mul(g["tail_height"], 0.22)), carrier_deck)
    if kind == "Fixed":
        if count == 1:
            return [f32(0.0), mul(-height, 0.15), mul(-length, 0.38)]
        return [
            mul(side, add(mul(width, 0.32), mul(row, 0.6))),
            mul(-height, 0.12),
            add(mul(-length, 0.34), mul(row, 1.8)),
        ]
    if kind == "Turret":
        if count == 1:
            return [f32(0.0), dorsal, f32(0.0)]
        return [
            mul(mul(side, width), 0.30),
            add(dorsal, mul(row, 0.9)),
            add(mul(-length, 0.08), mul(row, 2.2)),
        ]
    if kind == "Missile":
        return [
            mul(side, add(mul(width, 0.58), f32(0.8))),
            add(mul(-height, 0.05), mul(row, 0.8)),
            add(mul(length, 0.02), mul(row, 1.8)),
        ]
    if kind == "Utility":
        if count == 1:
            return [mul(width, 0.62), mul(height, 0.20), mul(length, 0.18)]
        return [
            mul(side, add(add(mul(width, 0.60), f32(1.0)), mul(row, 0.35))),
            add(mul(height, 0.12), mul(f32(row % f32(2.0)), 0.9)),
            sub(mul(length, 0.30), mul(row, 1.7)),
        ]
    if kind == "External":
        return [
            mul(mul(side, g["wing_span"]), 0.30),
            mul(dorsal, 0.75),
            add(mul(-length, 0.12), mul(mul(row, length), 0.24)),
        ]
    raise ValueError(f"Unsupported kind: {kind}")


KIND_META = {
    "Fixed": ("F", "debug_fixed", "FIXED", ["__Backplate", "__Rail_-1"]),
    "Turret": ("T", "debug_turret", "SLEW", ["__DorsalPanel", "__LowerRace"]),
    "Missile": ("M", "debug_missile", "MISSILE", ["__BlastBack", "__Wall_-1"]),
    "Utility": ("U", "debug_utility", "BAY", ["__Backplate", "__QuickConnect"]),
    "External": ("E", "debug_external", "EXTERNAL", ["__SlewPlate", "__LowerRace"]),
}

GROUPS = [
    ("ship_haendler", "haendler", "Händler", 3, [
        ("ship.concept.07.karawane", "Karawane", 7, "Trader", 0, 60.0, 20.0, 14.0, 6, (0, 2, 0, 6, 0), [800, 7500], "karawane"),
        ("ship.concept.08.kontor", "Kontor", 8, "Trader", 1, 44.0, 15.0, 10.0, 3, (0, 1, 0, 2, 0), [600, 5500], "kontor"),
        ("ship.concept.09.kurier", "Kurier", 9, "Trader", 2, 28.0, 9.0, 6.0, 1, (0, 1, 0, 1, 0), [500, 3500], "kurier"),
    ]),
    ("ship_schuerfer", "schuerfschiff", "Schürfschiff", 4, [
        ("ship.concept.10.vermessungsstern", "Vermessungsstern", 10, "Survey", 0, 46.0, 16.0, 9.0, 4, (0, 1, 0, 4, 0), [600, 5500], "vermessungsstern"),
        ("ship.concept.11.schuerfer", "Schürfer", 11, "Survey", 1, 50.0, 18.0, 11.0, 3, (0, 1, 0, 3, 0), [600, 5800], "schuerfer"),
        ("ship.concept.12.gassammler", "Gassammler", 12, "Survey", 2, 48.0, 17.0, 12.0, 3, (0, 1, 0, 3, 0), [600, 5800], "gassammler"),
    ]),
    ("ship_multiklass", "multiklass", "Multiklass", 5, [
        ("ship.concept.13.wechselwerk", "Wechselwerk", 13, "Multirole", 0, 40.0, 14.0, 8.0, 4, (0, 0, 0, 0, 4), [600, 5500], "wechselwerk"),
        ("ship.concept.14.allrounder", "Allrounder", 14, "Multirole", 1, 44.0, 16.0, 10.0, 3, (1, 1, 0, 3, 0), [600, 5500], "allrounder"),
    ]),
    ("ship_fregatte", "fregatte", "Fregatte", 6, [
        ("ship.concept.15.dauerwache", "Dauerwache", 15, "Frigate", 0, 58.0, 18.0, 10.0, 3, (2, 2, 0, 3, 0), [800, 7500], "dauerwache"),
        ("ship.concept.16.tiefenjaeger", "Tiefenjäger", 16, "Frigate", 1, 56.0, 17.0, 10.0, 4, (2, 1, 2, 2, 0), [800, 7500], "tiefenjaeger"),
        ("ship.concept.17.konvoischild", "Konvoischild", 17, "Frigate", 2, 60.0, 19.0, 11.0, 4, (0, 2, 2, 2, 0), [800, 7500], "konvoischild"),
    ]),
    ("ship_korvette", "korvette", "Korvette", 7, [
        ("ship.concept.18.kuestenschwarm", "Küstenschwarm", 18, "Corvette", 0, 38.0, 12.0, 7.0, 4, (0, 1, 4, 1, 0), [600, 5200], "kuestenschwarm"),
        ("ship.concept.19.kuestenspeer", "Küstenspeer", 19, "Corvette", 1, 36.0, 11.0, 7.0, 2, (2, 1, 0, 1, 0), [600, 4800], "kuestenspeer"),
        ("ship.concept.20.tarnessel", "Tarnessel", 20, "Corvette", 2, 37.0, 12.0, 6.0, 3, (1, 1, 0, 2, 0), [600, 4800], "tarnessel"),
    ]),
    ("ship_kanonenboot", "kanonenboot", "Kanonenboot", 8, [
        ("ship.concept.21.glaskanne", "Glaskanne", 21, "Gunboat", 0, 34.0, 13.0, 7.0, 4, (4, 1, 2, 0, 0), [600, 5200], "glaskanne"),
        ("ship.concept.22.salve", "Salve", 22, "Gunboat", 1, 32.0, 12.0, 6.0, 6, (0, 1, 6, 0, 0), [600, 5200], "salve"),
    ]),
    ("ship_tanker", "tankschiff", "Tankschiff", 9, [
        ("ship.concept.23.aussenpostentank", "Außenpostentank", 23, "Tanker", 0, 64.0, 22.0, 15.0, 6, (0, 2, 0, 6, 0), [800, 8000], "aussenpostentank"),
        ("ship.concept.24.tanker", "Tanker", 24, "Tanker", 1, 58.0, 20.0, 14.0, 4, (0, 2, 0, 4, 0), [800, 7500], "tanker"),
    ]),
    ("ship_traeger", "traeger", "Träger", 10, [
        ("ship.concept.25.kronentraeger", "Kronenträger", 25, "Carrier", 0, 84.0, 30.0, 14.0, 8, (0, 4, 0, 8, 0), [1000, 11000], "kronentraeger"),
        ("ship.concept.26.landungsfalke", "Landungsfalke", 26, "Carrier", 1, 76.0, 28.0, 15.0, 6, (0, 2, 0, 6, 0), [1000, 10000], "landungsfalke"),
    ]),
    ("ship_zerstoerer", "zerstoerer", "Zerstörer", 11, [
        ("ship.concept.27.luftschild", "Luftschild", 27, "Destroyer", 0, 72.0, 22.0, 12.0, 4, (2, 2, 4, 2, 0), [1000, 10500], "luftschild"),
        ("ship.concept.28.sturmgeleit", "Sturmgeleit", 28, "Destroyer", 1, 70.0, 21.0, 12.0, 4, (4, 2, 2, 2, 0), [1000, 10500], "sturmgeleit"),
    ]),
    ("ship_minenabwehr", "minenabwehr", "Minenabwehr", 12, [
        ("ship.concept.29.minengeleit", "Minengeleit", 29, "MineCountermeasure", 0, 54.0, 20.0, 9.0, 4, (0, 2, 0, 4, 0), [600, 5800], "minengeleit"),
        ("ship.concept.30.minenjaeger", "Minenjäger", 30, "MineCountermeasure", 1, 50.0, 18.0, 9.0, 4, (0, 1, 0, 4, 0), [600, 5800], "minenjaeger"),
    ]),
]


def build_job(group: str, class_id: str, class_name: str, section: int, spec: tuple) -> dict:
    asset_id, display_name, number, role, variant, length, width, height, detail_count, counts, budget, builder = spec
    f_n, t_n, m_n, u_n, e_n = counts
    geometry = concept_geometry(role, variant, length, width, height, detail_count)

    hardpoints = []
    assembly_rules = []
    required_scopes = set()
    for kind, count in (("Fixed", f_n), ("Turret", t_n), ("Missile", m_n), ("Utility", u_n), ("External", e_n)):
        if count == 0:
            continue
        code, debug_mat, scope_prefix, req_parts = KIND_META[kind]
        required_scopes.add(f"{scope_prefix}__")
        assembly_rules.append({
            "type": "part_count",
            "lod": "LOD0",
            "prefix": f"{scope_prefix}__",
            "suffix": req_parts[0],
            "count": count,
        })
        for index in range(count):
            hp_id = f"{asset_id}.{code}.{index}"
            hardpoints.append({
                "id": hp_id,
                "kind": kind,
                "alternative_kinds": ["Fixed", "Turret"] if kind == "External" else [],
                "hardpoint_type": kind,
                "local_position": concept_hardpoint_position(geometry, kind, index, count),
                "local_direction": NEG_Z.copy(),
                "local_rotation_quaternion_xyzw": IDENTITY_XYZW.copy(),
                "transform_source": "catalog_proposal",
                "source_path": DATA_PATH,
                "source_symbol": SOURCE_SYMBOL,
                "catalog_proposal": f"{hp_id}@{SOURCE_SYMBOL}",
                "socket": {
                    "required": True,
                    "scope": f"{scope_prefix}__{hp_id}",
                    "source_lod": "LOD0",
                    "runtime_lods": ["LOD0", "LOD1", "LOD2"],
                    "required_parts": req_parts,
                    "forbidden_parts": ["__Muzzle", "__Barrel", "__Weapon", "__Projectile"],
                },
                "required_extras": [
                    "transform_source", "source_path", "source_symbol", "catalog_proposal",
                    "hardpoint_type", "local_direction", "local_rotation_quaternion_xyzw",
                ],
                "debug": {"label": f"{code}{index}", "material": debug_mat},
            })

    hp_counts = {"fixed": f_n, "turret": t_n, "missile": m_n, "utility": u_n, "external": e_n}
    for key, val in (
        ("geometry.role", role),
        ("geometry.variant", variant),
        ("geometry.length", f32(length)),
        ("hardpoint_counts.fixed", f_n),
        ("hardpoint_counts.turret", t_n),
        ("hardpoint_counts.missile", m_n),
        ("hardpoint_counts.utility", u_n),
        ("hardpoint_counts.external", e_n),
    ):
        assembly_rules.append({"type": "job_value", "path": key, "value": val})

    common_parts = ["HULL__MainBody", "BRIDGE__ArmoredCab", "BRIDGE__ViewportSlit"] + sorted(required_scopes)
    return {
        "aliases": [],
        "asset_id": asset_id,
        "builder": builder,
        "category": "ship",
        "class_id": class_id,
        "class_name": class_name,
        "display_name": display_name,
        "status": "graybox",
        "geometry": geometry,
        "hardpoint_counts": hp_counts,
        "hardpoints": hardpoints,
        "catalog_source": {
            "path": DATA_PATH,
            "geometry_symbol": "concept_geometry",
            "hardpoint_symbol": SOURCE_SYMBOL,
            "role": f"ShipRole::{role}",
            "variant": variant,
            "concept_ship_note": "Exact data.rs concept geometry and hardpoint catalog_proposal transforms; never simulation_definition.",
        },
        "design_notes": [
            f"{number:02d} {display_name} ({class_name}): finished closed-hull mobile-first graybox built from shared ship_kit.py modules per design.md §3.1 and §7.1.",
            "All hardpoints remain empty flush physical sockets at exact data.rs concept_hardpoint_position coordinates; no mounted weapons, muzzles, pivots or gameplay values.",
        ],
        "license": {
            "external_license": None,
            "note": "Originale prozedurale Navpoint-Geometrie nach design.md, docs/ship-concepts.md und docs/universal-loadouts.md; keine externen Binärimporte.",
            "status": "project_internal_original_procedural",
            "third_party_assets": [],
        },
        "previews": [
            {"view": view, "path": f"assets/previews/{group}/{asset_id}.{view}.png"}
            for view in ("three_quarter", "side", "debug_collision", "debug_hardpoints")
        ],
        "runtime_prefix": f"assets/runtime/{group}/{asset_id}",
        "simulation_note": "Konzept-Graybox (catalog_proposal); keine Simulationsdefinition, Modulfreigabe oder Laufzeitintegration.",
        "simulation_refs": [
            asset_id,
            class_id,
            f"docs/ship-concepts.md §{section}",
            f"docs/universal-loadouts.md §6.{section}",
            f"{DATA_PATH}:{SOURCE_SYMBOL}",
        ],
        "source_path": f"assets/blender/{group}/{asset_id}.blend",
        "validation": {
            "schema_version": 1,
            "hardpoint_mode": "catalog_proposal",
            "hardpoint_rules": [],
            "mounts": [],
            "pivots": [],
            "muzzles": [],
            "anchors": [],
            "forbidden_roles": ["mount", "muzzle", "pivot_*", "debug", "anchor"],
            "required_parts": {
                "LOD0": common_parts,
                "LOD1": common_parts,
                "LOD2": common_parts,
            },
            "assembly_rules": assembly_rules,
            "budget": {
                "lod0_triangles": budget,
                "source": "design.md §7.1 mobile-first budget (Core-M6 / Adreno 613, Galaxy A15 / Mali-G57 MC2)",
            },
            "required_views": ["three_quarter", "side", "debug_collision", "debug_hardpoints"],
            "debug_hardpoints": {"direction": "-Z"},
        },
    }


def main() -> None:
    generated = []
    archived_groups = []
    for group, class_id, class_name, section, specs in GROUPS:
        if (SCRIPT_DIR / "jobs-old" / group).exists():
            archived_groups.append(group)
            continue
        group_dir = SCRIPT_DIR / "jobs" / group
        group_dir.mkdir(parents=True, exist_ok=True)
        job_paths = []
        for spec in specs:
            job = build_job(group, class_id, class_name, section, spec)
            load_expectations(job)
            filename = f"{job['asset_id']}.json"
            path = group_dir / filename
            path.write_text(json.dumps(job, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
            job_paths.append(f"scripts/blender/jobs/{group}/{filename}")
            generated.append(job["asset_id"])
        group_json = {
            "group": group,
            "builder_module": f"scripts/blender/jobs/{group}/builders.py",
            "jobs": job_paths,
        }
        (group_dir / "group.json").write_text(
            json.dumps(group_json, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8"
        )
    print(json.dumps({
        "status": "ok",
        "groups": len(GROUPS) - len(archived_groups),
        "ships": len(generated),
        "ids": generated,
        "archived_groups_skipped": archived_groups,
    }, indent=2))


if __name__ == "__main__":
    main()
