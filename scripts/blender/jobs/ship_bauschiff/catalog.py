"""Generate and verify the single ship.concept.01.werft graybox job.

The baseline values come from data.rs. The explicitly documented graybox stretch
uses the same f32 concept_geometry/concept_hardpoint_position arithmetic; it never
changes Rust, simulation definitions, IDs, counts, aliases or loadout assignments.
"""
from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

sys.dont_write_bytecode = True

GROUP = "ship_bauschiff"
REPO_ROOT = Path(__file__).resolve().parents[4]
JOB_DIR = Path(__file__).resolve().parent
DATA_PATH = "crates/game/src/model_catalog/data.rs"
SOURCE_SYMBOL = "concept_hardpoint_position"
STRETCH_TAG = "stretched_graybox_v1"
REFERENCE_COMMIT = "18c7e717c8bccf218556fd0eb0454be7ee34676b"
IDENTITY_XYZW = [0.0, 0.0, 0.0, 1.0]
NEG_Z = [0.0, 0.0, -1.0]

SPECS = [
    {
        "asset_id": "ship.concept.01.werft",
        "filename": "ship_concept_01_werft.json",
        "variant": 0,
        "length": 56.0,
        "design_length": 78.0,
        "body_width": 18.0,
        "body_height": 12.0,
        "detail_count": 4,
        "turret_count": 1,
        "utility_count": 4,
        "loadout_hp": "0F·1T·0M·4U",
        "internal_text": "ENG-L; 2×GEN-L; 2×CAP-L; CRG-L; PRD-L; REP-M",
        "turret_text": "1×TP-S (SD)",
        "utility_text": "2×CON-M + 2×TRF-M",
        "internal_modules": [("ENG-L", 1), ("GEN-L", 2), ("CAP-L", 2), ("CRG-L", 1), ("PRD-L", 1), ("REP-M", 1)],
        "utility_modules": [("CON-M", "construction", "Construction"), ("CON-M", "construction", "Construction"), ("TRF-M", "transfer", "Transfer"), ("TRF-M", "transfer", "Transfer")],
        "role_token": "CONSTRUCTION__GantryBeam",
    },
]

REFERENCE_SOURCES = [
    "/home/gerd/space-adventure/docs/stations/shipyard.png",
    "/home/gerd/space-adventure/docs/stations/systems_works.png",
    "/home/gerd/space-adventure/docs/ships/foreman.png",
    "/home/gerd/space-adventure/docs/ships/excavator.png",
    "/home/gerd/space-adventure/tools/blender/ship_models.py: foreman, excavator, arm, jaw, cargo_bay, plate, visor, stripe, hp_turret, hp_shafts",
    "/home/gerd/space-adventure/tools/blender/station_models.py: shipyard, systems_works",
    "/home/gerd/space-adventure/tools/blender/README.md",
]


def f32(value: float) -> float:
    return struct.unpack("f", struct.pack("f", value))[0]


def add(a: float, b: float) -> float:
    return f32(f32(a) + f32(b))


def sub(a: float, b: float) -> float:
    return f32(f32(a) - f32(b))


def mul(a: float, b: float) -> float:
    return f32(f32(a) * f32(b))


def derive_geometry(spec: dict, baseline: bool = False) -> dict:
    """Port concept_geometry() for ShipRole::Shipyard (2.0/0.30/0/0.18/0.50/2)."""
    length = f32(spec["length"] if baseline else spec["design_length"])
    width = f32(spec["body_width"])
    height = f32(spec["body_height"])
    return {
        "role": "Shipyard",
        "variant": spec["variant"],
        "length": length,
        "body_width": width,
        "body_height": height,
        "nose_length": mul(length, 0.18),
        "wing_span": mul(width, 2.0),
        "wing_chord": mul(length, 0.30),
        "wing_sweep_radians": f32(0.0),
        "tail_height": mul(height, 0.50),
        "engine_count": 2,
        "engine_radius": mul(width, 0.09),
        "engine_length": mul(length, 0.16),
        "detail_count": spec["detail_count"],
    }


def concept_hardpoint_position(geometry: dict, kind: str, index: int, count: int) -> list[float]:
    """Direct f32 port of data.rs::concept_hardpoint_position for this catalog role."""
    side = f32(-1.0 if index % 2 == 0 else 1.0)
    row = f32(index // 2)
    length = geometry["length"]
    width = geometry["body_width"]
    height = geometry["body_height"]
    dorsal = add(mul(height, 0.72), mul(geometry["tail_height"], 0.22))
    if kind == "T":
        if count == 1:
            return [f32(0.0), dorsal, f32(0.0)]
        return [
            mul(mul(side, width), 0.30),
            add(dorsal, mul(row, 0.9)),
            add(mul(-length, 0.08), mul(row, 2.2)),
        ]
    if kind == "U":
        if count == 1:
            return [mul(width, 0.62), mul(height, 0.20), mul(length, 0.18)]
        return [
            mul(side, add(add(mul(width, 0.60), f32(1.0)), mul(row, 0.35))),
            add(mul(height, 0.12), mul(f32(row % f32(2.0)), 0.9)),
            sub(mul(length, 0.30), mul(row, 1.7)),
        ]
    raise ValueError(f"Kind outside the assigned 0F/1T/0M/4U scope: {kind}")


def derive_transforms(spec: dict) -> list[dict]:
    geometry = derive_geometry(spec)
    result = []
    for code, kind, count in (("T", "Turret", spec["turret_count"]), ("U", "Utility", spec["utility_count"])):
        for index in range(count):
            result.append({
                "id": f"{spec['asset_id']}.{code}.{index}",
                "code": code,
                "kind": kind,
                "index": index,
                "count": count,
                "local_position": concept_hardpoint_position(geometry, code, index, count),
                "local_direction": NEG_Z.copy(),
            })
    return result


def _socket(hardpoint_id: str, kind: str) -> dict:
    if kind == "Turret":
        return {
            "required": True,
            "scope": f"SLEW__{hardpoint_id}",
            "source_lod": "LOD0",
            "runtime_lods": ["LOD0", "LOD1", "LOD2"],
            "required_parts": ["__DorsalPanel", "__RecessLiner", "__LowerRace", "__UpperRace", "__SlewTooth", "__BearingCage", "__EnergyDataConnector", "__AlignmentMark"],
            "forbidden_parts": ["__SupportLeg", "__OuterRing", "__Pedestal", "__Muzzle", "__Barrel", "__Weapon"],
        }
    return {
        "required": True,
        "scope": f"BAY__{hardpoint_id}",
        "source_lod": "LOD0",
        "runtime_lods": ["LOD0", "LOD1", "LOD2"],
        "required_parts": ["__Panel", "__RecessWall", "__ClampLeft", "__ClampRight", "__GuideRail", "__EnergyDataConnector", "__QuickConnect", "__RoleInterface", "__RoleKey"],
        "forbidden_parts": ["__OuterRing", "__SupportLeg", "__SupportStrut", "__Muzzle", "__Barrel", "__WeaponMount", "__Nozzle"],
    }


def _debug_label(kind: str, index: int) -> str:
    if kind == "Turret":
        return f"T{index}"
    # Short unique tags avoid overlapping labels in the central fixed-size pixel font.
    # Full hardpoint IDs remain authoritative in the job and manifest.
    return ("S", "L", "0", "1")[index]


def _hardpoint_job_definition(derived: dict) -> dict:
    hardpoint_id = derived["id"]
    kind = derived["kind"]
    return {
        "id": hardpoint_id,
        "kind": kind,
        "alternative_kinds": [],
        "hardpoint_type": kind,
        "local_position": derived["local_position"],
        "local_direction": NEG_Z.copy(),
        "local_rotation_quaternion_xyzw": IDENTITY_XYZW.copy(),
        "transform_source": "catalog_proposal",
        "source_path": DATA_PATH,
        "source_symbol": SOURCE_SYMBOL,
        "catalog_proposal": f"{hardpoint_id}@{SOURCE_SYMBOL}+{STRETCH_TAG}",
        "socket": _socket(hardpoint_id, kind),
        "required_extras": [
            "transform_source", "source_path", "source_symbol", "catalog_proposal",
            "hardpoint_type", "local_direction", "local_rotation_quaternion_xyzw",
        ],
        "debug": {
            "label": _debug_label(kind, derived["index"]),
            "material": "debug_turret" if kind == "Turret" else "debug_utility",
        },
    }


def build_job(spec: dict) -> dict:
    asset_id = spec["asset_id"]
    geometry = derive_geometry(spec)
    baseline = derive_geometry(spec, baseline=True)
    derived = derive_transforms(spec)
    hardpoints = [_hardpoint_job_definition(item) for item in derived]
    utility_assignments = []
    utility_index = 0
    for item in derived:
        if item["kind"] != "Utility":
            continue
        module, role_key, function = spec["utility_modules"][utility_index]
        utility_assignments.append({"hardpoint_id": item["id"], "module": module, "role_key": role_key, "function": function})
        utility_index += 1
    delta = spec["design_length"] - spec["length"]
    percent = delta / spec["length"] * 100.0
    length_deviation = {
        "baseline_length": spec["length"],
        "design_length": spec["design_length"],
        "absolute_delta": delta,
        "percent_delta": round(percent, 6),
        "reason": "Explicit user direction: a substantially stretched open industrial shipyard frame, not a compact block.",
        "changed_derived_fields": ["length", "nose_length", "wing_chord", "engine_length", "hardpoint local_position values that depend on length"],
        "unchanged_fields": ["body_width", "body_height", "wing_span", "wing_sweep_radians", "tail_height", "engine_count", "engine_radius", "variant", "detail_count", "hardpoint IDs/counts/directions", "aliases", "loadout"],
        "hardpoint_derivation": "concept_hardpoint_position() re-evaluated with the documented graybox geometry; catalog_proposal only, never simulation_definition.",
    }
    counts = {"fixed": 0, "turret": 1, "missile": 0, "utility": 4, "external": 0}
    assembly_rules = [
        {"type": "part_count", "lod": "LOD0", "prefix": "SLEW__", "suffix": "__LowerRace", "count": 1},
        {"type": "part_count", "lod": "LOD0", "prefix": "SLEW__", "suffix": "__DorsalPanel", "count": 1},
        {"type": "part_count", "lod": "LOD0", "prefix": "BAY__", "suffix": "__Panel", "count": 4},
        {"type": "part_count", "lod": "LOD0", "prefix": "BAY__", "suffix": "__QuickConnect", "count": 4},
        {"type": "part_count", "lod": "LOD0", "prefix": "WORKARM__", "suffix": "__UpperArm", "count": 4},
    ]
    for module, count in spec["internal_modules"]:
        assembly_rules.append({
            "type": "part_count", "lod": "LOD0",
            "prefix": f"INTERNAL__{module.replace('-', '_')}_",
            "suffix": "__Housing", "count": count,
        })
    for path, value in (
        ("geometry.role", "Shipyard"),
        ("geometry.variant", 0),
        ("geometry.length", spec["design_length"]),
        ("geometry.detail_count", 4),
        ("geometry.engine_count", 2),
        ("geometry.wing_sweep_radians", 0.0),
        ("baseline_geometry.length", spec["length"]),
        ("length_deviation.design_length", spec["design_length"]),
        ("hardpoint_counts.fixed", 0),
        ("hardpoint_counts.turret", 1),
        ("hardpoint_counts.missile", 0),
        ("hardpoint_counts.utility", 4),
        ("hardpoint_counts.external", 0),
    ):
        assembly_rules.append({"type": "job_value", "path": path, "value": value})
    common_parts = ["FRAME_MID__KeelSpineLoft", "FRAME_FWD__OpenCradle", "BRIDGE__ArmoredCab", "BRIDGE__ViewportSlit", "SLEW__", "BAY__", spec["role_token"]]
    previews = [
        {"view": view, "path": f"assets/previews/{GROUP}/{asset_id}.{view}.png"}
        for view in ("three_quarter", "side", "debug_collision", "debug_hardpoints")
    ]
    reference_note = (
        "Nur Form-/Technikideen, keine Binärimporte und keine Spielwerte: "
        + "; ".join(REFERENCE_SOURCES)
        + f"; Quellstand {REFERENCE_COMMIT}. foreman/systems_works liefern helle Panelsegmente, orange Funktionskanten, gefaltete Arme und Portale; excavator liefert keine Schneidrad-/Drill-Geometrie."
    )
    return {
        "aliases": [],
        "asset_id": asset_id,
        "builder": "shipyard_ship",
        "category": "ship",
        "module_role": "bauschiff",
        "status": "graybox",
        "geometry": geometry,
        "baseline_geometry": baseline,
        "length_deviation": length_deviation,
        "reference_sources": REFERENCE_SOURCES,
        "reference_commit": REFERENCE_COMMIT,
        "hardpoint_counts": counts,
        "hardpoints": hardpoints,
        "internal_modules": [{"module": module, "count": count} for module, count in spec["internal_modules"]],
        "utility_assignments": utility_assignments,
        "loadout": {
            "source": "docs/universal-loadouts.md §6.1",
            "hardpoints": spec["loadout_hp"],
            "internal": spec["internal_text"],
            "turret": spec["turret_text"],
            "utility": spec["utility_text"],
        },
        "catalog_source": {
            "path": DATA_PATH,
            "geometry_symbol": "concept_geometry",
            "hardpoint_symbol": SOURCE_SYMBOL,
            "role": "ShipRole::Shipyard",
            "geometry_override": STRETCH_TAG,
            "concept_ship_note": "Baseline IDs/counts come from data.rs. Length and dependent geometry/transforms are explicit graybox catalog_proposal values, never simulation_definition.",
        },
        "design_notes": [
            f"Gestreckter offener Werftrahmen: Graybox-Länge {spec['design_length']:g} statt data.rs-Baseline {spec['length']:g} World-Einheiten ({delta:+g}, {percent:.6f} %). nose_length/wing_chord/engine_length und längenabhängige Hardpoint-Positionen werden mit denselben f32-Formeln neu abgeleitet; übrige Geometrie-, ID-, Anzahl- und Loadout-Werte bleiben unverändert.",
            "Vertiefte Hardpoint-Integration: editierbare Ringpaneele mit Außen-/Innenloops um die unveränderten Frames; dorsal eingelassener Slew-Kranz und vier rechteckige Utility-Bays mit Innenklemmen, Führungsschienen sowie Energie-/Data-Anschlüssen. Keine Außenringe, SupportLegs, Booleans, destruktiven Joins oder Modifier-Applies.",
            "Erhöhte helle BRIDGE mit Viewport, Sensorik und Zugang; gestreckte offene Fachwerk-/Prismenstruktur, zwei Portalkräne, vier separat gefaltete Arbeitsarme und Ersatzteilmodule. Keine geschlossene Klotzhülle und keine Bohrer-/Drill-/Schneidrad-Geometrie.",
            "Turret und Utilities bleiben leere physische Aufnahmen: keine montierten Waffen, Weapon-Mounts, Pivots, Muzzles oder Projektile. Debug-Marker und -Z-Pfeile bleiben ausschließlich in DEBUG; kurze eindeutige Preview-Kürzel T0/S/L/0/1 vermeiden Überlappungen, die vollen Hardpoint-IDs im Job/Manifest bleiben maßgeblich.",
            "Interne Modul- und Utility-Zuordnungen stammen aus docs/universal-loadouts.md §6.1; sichtbare Kassetten sind Graybox-Stauraum und beweisen keine Kapazität oder Kompatibilität. Alle Transforms sind catalog_proposal, keine Simulationsdefinition und keine aus Optik abgeleiteten Spielwerte.",
            reference_note,
        ],
        "license": {
            "external_license": None,
            "note": "Originale prozedurale Navpoint-Geometrie nach den zitierten Projektdokumenten und ausdrücklicher Stilreferenz; keine importierten Meshes, Texturen, Schriften oder Spielwerte und keine externe Nutzungslizenz behauptet.",
            "status": "project_internal_original_procedural",
            "third_party_assets": [],
        },
        "previews": previews,
        "runtime_prefix": f"assets/runtime/{GROUP}/{asset_id}",
        "simulation_note": f"Nur Einzelasset-Graybox. Länge {spec['design_length']:g} statt Baseline {spec['length']:g} und alle abhängigen Transforms sind dokumentiertes catalog_proposal ({STRETCH_TAG}), keine Simulationsdefinition, Modulfreigabe oder Laufzeitintegration.",
        "simulation_refs": [asset_id, "bauschiff", "docs/ship-concepts.md §1", "docs/universal-loadouts.md §6.1", f"{DATA_PATH}:{SOURCE_SYMBOL}"],
        "source_path": f"assets/blender/{GROUP}/{asset_id}.blend",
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
                "LOD0": common_parts + ["BRIDGE__AccessRung", "SENSOR__Head", "WING_L__ForeSparPrism", "WING_R__ForeSparPrism", "INTERNAL__CRG", "SPARES__Cassette", "DORSAL_HULL__SideFairing", "HULL_UTILITY_L__OuterPanel"],
                "LOD1": common_parts + ["DORSAL_HULL__SideFairing", "HULL_UTILITY_L__OuterPanel"],
                "LOD2": common_parts + ["DORSAL_HULL__SideFairing", "HULL_UTILITY_L__OuterPanel"],
            },
            "assembly_rules": assembly_rules,
            "budget": {
                "lod0_triangles": [8000, 20000],
                "source": "design.md §7.1 Arbeitshypothese für Standard und vergleichbare mittlere Schiffe; keine Klassen- oder Spielwertfestlegung",
            },
            "required_views": ["three_quarter", "side", "debug_collision", "debug_hardpoints"],
            "debug_hardpoints": {"direction": "-Z"},
        },
    }


def validate_job_against_catalog(job: dict) -> None:
    if len(SPECS) != 1:
        raise ValueError("The active wave must contain exactly one asset spec")
    spec = SPECS[0]
    if job.get("asset_id") != spec["asset_id"] or job.get("aliases") != []:
        raise ValueError("Active job ID/aliases differ from the single assigned concept")
    if job.get("geometry") != derive_geometry(spec):
        raise ValueError("Geometry differs from the documented stretched f32 derivation")
    if job.get("baseline_geometry") != derive_geometry(spec, baseline=True):
        raise ValueError("Baseline geometry differs from data.rs concept_geometry")
    deviation = job.get("length_deviation", {})
    if deviation.get("baseline_length") != spec["length"] or deviation.get("design_length") != spec["design_length"]:
        raise ValueError("Length deviation is not explicit")
    expected_counts = {"fixed": 0, "turret": 1, "missile": 0, "utility": 4, "external": 0}
    if job.get("hardpoint_counts") != expected_counts:
        raise ValueError("Hardpoint counts differ from data.rs/docs")
    expected = derive_transforms(spec)
    actual = job.get("hardpoints", [])
    if len(actual) != 5 or len(actual) != len(expected):
        raise ValueError("The assigned asset requires exactly one Turret and four Utility hardpoints")
    for got, want in zip(actual, expected):
        for key in ("id", "kind", "local_position", "local_direction"):
            if got.get(key) != want[key]:
                raise ValueError(f"{want['id']}: field {key} differs from the documented f32 derivation")
        if got.get("transform_source") != "catalog_proposal" or got.get("source_path") != DATA_PATH or got.get("source_symbol") != SOURCE_SYMBOL:
            raise ValueError(f"{want['id']}: invalid concept provenance")
        if not got.get("catalog_proposal", "").endswith("+" + STRETCH_TAG) or "simulation_definition" in got:
            raise ValueError(f"{want['id']}: stretch provenance/simulation separation failed")
    if job.get("internal_modules") != [{"module": module, "count": count} for module, count in spec["internal_modules"]]:
        raise ValueError("Internal loadout differs from docs/universal-loadouts.md §6.1")
    if len(job.get("utility_assignments", [])) != 4 or job.get("reference_commit") != REFERENCE_COMMIT:
        raise ValueError("Utility assignments or reference source commit are incomplete")


def main() -> None:
    spec = SPECS[0]
    job = build_job(spec)
    validate_job_against_catalog(job)
    path = JOB_DIR / spec["filename"]
    path.write_text(json.dumps(job, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    relative = f"scripts/blender/jobs/{GROUP}/{spec['filename']}"
    group = {"group": GROUP, "builder_module": f"scripts/blender/jobs/{GROUP}/builders.py", "jobs": [relative]}
    (JOB_DIR / "group.json").write_text(json.dumps(group, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"status": "ok", "group": GROUP, "jobs": [relative], "length_deviation": job["length_deviation"]}, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
