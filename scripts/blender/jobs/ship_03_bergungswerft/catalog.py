"""Generate and verify the single ship.concept.03.bergungswerft graybox job.

Baseline IDs, variant, dimensions and counts come from data.rs and
 docs/ship-concepts.md section 1. The stretched 72-unit frame is an explicit
catalog_proposal; dependent values use the unchanged binary32 formulas.
"""
from __future__ import annotations

import json
import struct
import sys
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True

GROUP = "ship_03_bergungswerft"
ASSET_ID = "ship.concept.03.bergungswerft"
FILENAME = "ship.concept.03.bergungswerft.json"
JOB_DIR = Path(__file__).resolve().parent
DATA_PATH = "crates/game/src/model_catalog/data.rs"
SOURCE_SYMBOL = "concept_hardpoint_position"
PROPOSAL_TAG = "stretched_open_recovery_frame_v1"
REFERENCE_COMMIT = "18c7e717c8bccf218556fd0eb0454be7ee34676b"
IDENTITY_XYZW = [0.0, 0.0, 0.0, 1.0]
NEG_Z = [0.0, 0.0, -1.0]

SPEC: dict[str, Any] = {
    "asset_id": ASSET_ID,
    "role": "Shipyard",
    "variant": 2,
    "baseline_length": 54.0,
    "design_length": 72.0,
    "body_width": 19.0,
    "body_height": 12.0,
    "detail_count": 4,
    "counts": {"Fixed": 0, "Turret": 1, "Missile": 0, "Utility": 4, "External": 0},
}

REFERENCE_SOURCES = [
    "/home/gerd/space-adventure/docs/ships/foreman.png",
    "/home/gerd/space-adventure/docs/ships/excavator.png",
    "/home/gerd/space-adventure/docs/stations/shipyard.png",
    "/home/gerd/space-adventure/tools/blender/ship_models.py: foreman, excavator, arm, jaw, cargo_bay, plate, visor, stripe, hp_turret, hp_shafts",
    "/home/gerd/space-adventure/tools/blender/station_models.py: shipyard",
    "/home/gerd/space-adventure/tools/blender/README.md",
]


def f32(value: float) -> float:
    return struct.unpack("=f", struct.pack("=f", float(value)))[0]


def add(first: float, second: float) -> float:
    return f32(f32(first) + f32(second))


def sub(first: float, second: float) -> float:
    return f32(f32(first) - f32(second))


def mul(first: float, second: float) -> float:
    return f32(f32(first) * f32(second))


def derive_geometry(baseline: bool = False) -> dict[str, Any]:
    """Port concept_geometry() for ShipRole::Shipyard, including variant 2."""
    length = f32(SPEC["baseline_length"] if baseline else SPEC["design_length"])
    width = f32(SPEC["body_width"])
    height = f32(SPEC["body_height"])
    return {
        "role": "Shipyard",
        "variant": 2,
        "length": length,
        "body_width": width,
        "body_height": height,
        "nose_length": mul(length, f32(0.18)),
        "wing_span": mul(width, f32(2.0)),
        "wing_chord": mul(length, f32(0.30)),
        "wing_sweep_radians": f32(0.0),
        "tail_height": mul(height, f32(0.50)),
        "engine_count": 2,
        "engine_radius": mul(width, f32(0.09)),
        "engine_length": mul(length, f32(0.16)),
        "detail_count": 4,
    }


def concept_hardpoint_position(geometry: dict[str, Any], kind: str, index: int, count: int) -> list[float]:
    """Direct binary32 port of data.rs::concept_hardpoint_position()."""
    side = f32(-1.0 if index % 2 == 0 else 1.0)
    row = f32(index // 2)
    length = f32(geometry["length"])
    width = f32(geometry["body_width"])
    height = f32(geometry["body_height"])
    dorsal = add(mul(height, f32(0.72)), mul(f32(geometry["tail_height"]), f32(0.22)))
    if kind == "Turret":
        if count == 1:
            return [f32(0.0), dorsal, f32(0.0)]
        return [
            mul(side, mul(width, f32(0.30))),
            add(dorsal, mul(row, f32(0.9))),
            add(mul(-length, f32(0.08)), mul(row, f32(2.2))),
        ]
    if kind == "Utility":
        if count == 1:
            return [mul(width, f32(0.62)), mul(height, f32(0.20)), mul(length, f32(0.18))]
        row_parity = f32(row % f32(2.0))
        return [
            mul(side, add(add(mul(width, f32(0.60)), f32(1.0)), mul(row, f32(0.35)))),
            add(mul(height, f32(0.12)), mul(row_parity, f32(0.9))),
            sub(mul(length, f32(0.30)), mul(row, f32(1.7))),
        ]
    raise ValueError(f"Kind outside assigned 0F/1T/0M/4U scope: {kind}")


def derive_hardpoints(baseline: bool = False) -> list[dict[str, Any]]:
    geometry = derive_geometry(baseline=baseline)
    result = []
    for kind, code in (("Turret", "T"), ("Utility", "U")):
        count = SPEC["counts"][kind]
        for index in range(count):
            result.append({
                "id": f"{ASSET_ID}.{code}.{index}",
                "kind": kind,
                "hardpoint_type": kind,
                "index": index,
                "count": count,
                "local_position": concept_hardpoint_position(geometry, kind, index, count),
                "local_direction": NEG_Z.copy(),
            })
    return result


def _socket(hardpoint_id: str, kind: str) -> dict[str, Any]:
    if kind == "Turret":
        return {
            "required": True,
            "scope": f"SLEW__{hardpoint_id}",
            "source_lod": "LOD0",
            "runtime_lods": ["LOD0", "LOD1", "LOD2"],
            "required_parts": [
                "__DorsalPanel", "__RecessLiner", "__LowerRace", "__UpperRace",
                "__SlewTooth", "__BearingCage", "__EnergyDataConnector", "__AlignmentMark",
            ],
            "forbidden_parts": [
                "__SupportLeg", "__OuterRing", "__Pedestal", "__Muzzle",
                "__Barrel", "__Weapon", "__Drill", "__CuttingWheel",
            ],
        }
    return {
        "required": True,
        "scope": f"BAY__{hardpoint_id}",
        "source_lod": "LOD0",
        "runtime_lods": ["LOD0", "LOD1", "LOD2"],
        "required_parts": [
            "__Panel", "__RecessWall", "__Backplate", "__ClampLeft", "__ClampRight",
            "__GuideRail", "__EnergyDataConnector", "__QuickConnect",
            "__RoleInterface", "__RoleKey",
        ],
        "forbidden_parts": [
            "__OuterRing", "__SupportLeg", "__SupportStrut", "__Muzzle", "__Barrel",
            "__WeaponMount", "__Nozzle", "__Drill", "__CuttingWheel",
        ],
    }


def _hardpoint_definition(derived: dict[str, Any]) -> dict[str, Any]:
    hardpoint_id = derived["id"]
    kind = derived["kind"]
    index = derived["index"]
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
        "catalog_proposal": f"{hardpoint_id}@{SOURCE_SYMBOL}+{PROPOSAL_TAG}",
        "socket": _socket(hardpoint_id, kind),
        "required_extras": [
            "transform_source", "source_path", "source_symbol", "catalog_proposal",
            "hardpoint_type", "local_direction", "local_rotation_quaternion_xyzw",
        ],
        "debug": {
            "label": f"T{index}" if kind == "Turret" else f"U{index}",
            "material": "debug_turret" if kind == "Turret" else "debug_utility",
        },
    }


def geometry_provenance() -> dict[str, Any]:
    baseline = derive_geometry(baseline=True)
    proposed = derive_geometry()
    baseline_hp = derive_hardpoints(baseline=True)
    proposed_hp = derive_hardpoints()
    return {
        "baseline_source_path": DATA_PATH,
        "baseline_symbols": ["CONCEPT_SHIPS", "concept_geometry", "concept_hardpoints", SOURCE_SYMBOL],
        "baseline_length": baseline["length"],
        "proposed_length": proposed["length"],
        "length_delta": sub(proposed["length"], baseline["length"]),
        "length_factor": f32(proposed["length"] / baseline["length"]),
        "percent_delta": round((proposed["length"] - baseline["length"]) / baseline["length"] * 100.0, 6),
        "units": "navpoint_world_units_no_meter_mapping",
        "derivation": "Die 72-Unit-Form ist ein ausdrücklicher visueller catalog_proposal gegen die 54-Unit-data.rs-Baseline. Alle abhängigen Geometriewerte und Hardpoint-Transforms werden mit den unveränderten binary32-Formeln neu berechnet; keine Rust-/Simulationsänderung und keine Spielwerte.",
        "changed_parameters": {
            key: {"source": baseline[key], "proposed": proposed[key]}
            for key in baseline
            if baseline[key] != proposed[key]
        },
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
            "revision": REFERENCE_COMMIT,
            "images": REFERENCE_SOURCES[:3],
            "code": REFERENCE_SOURCES[3:],
            "usage": "Nur Form-, Funktions- und Technikideen; keine GLB-/BLEND-Binärdateien, Texturen, Maßstäbe oder Spielwerte übernommen. Die Excavator-Schneidradgeometrie wird ausdrücklich nicht übernommen.",
        },
    }


def build_job() -> dict[str, Any]:
    geometry = derive_geometry()
    baseline = derive_geometry(baseline=True)
    provenance = geometry_provenance()
    hardpoints = [_hardpoint_definition(item) for item in derive_hardpoints()]
    utility_assignments = [
        {"hardpoint_id": f"{ASSET_ID}.U.0", "module": "UTL-L", "role_key": "grip_security", "function": "GripSecurity"},
        {"hardpoint_id": f"{ASSET_ID}.U.1", "module": "UTL-L", "role_key": "grip_security", "function": "GripSecurity"},
        {"hardpoint_id": f"{ASSET_ID}.U.2", "module": "MIN-M", "role_key": "laser_collection", "function": "LaserCollection"},
        {"hardpoint_id": f"{ASSET_ID}.U.3", "module": "MIN-M", "role_key": "laser_collection", "function": "LaserCollection"},
    ]
    internal_modules = [
        {"module": "ENG-L", "count": 1},
        {"module": "GEN-L", "count": 2},
        {"module": "CAP-L", "count": 1},
        {"module": "CRG-L", "count": 1},
        {"module": "MIN-M", "count": 1},
    ]
    delta = provenance["length_delta"]
    percent = provenance["percent_delta"]
    common_parts = [
        "FRAME_MID__KeelSpineLoft", "FRAME_FWD__OpenCradle", "DORSAL_HULL__FrontDeck",
        "BRIDGE__ArmoredCab", "BRIDGE__ViewportSlit", "BRIDGE__AccessDoor", "SENSOR__Head",
        "SLEW__", "BAY__", "WORKARM__", "ROLE_LASER_L__EmitterHousing",
        "ROLE_LASER_R__EmitterHousing", "CARGO__MaterialContainer",
        "INTERNAL__MIN_M_0__Housing", "ENGINE_L__Housing", "ENGINE_R__Housing", "TAIL__Crossbar",
    ]
    assembly_rules = [
        {"type": "part_count", "lod": "LOD0", "prefix": "SLEW__", "suffix": "__LowerRace", "count": 1},
        {"type": "part_count", "lod": "LOD0", "prefix": "SLEW__", "suffix": "__DorsalPanel", "count": 1},
        {"type": "part_count", "lod": "LOD0", "prefix": "BAY__", "suffix": "__Panel", "count": 4},
        {"type": "part_count", "lod": "LOD0", "prefix": "BAY__", "suffix": "__QuickConnect", "count": 4},
        {"type": "part_count", "lod": "LOD0", "prefix": "BAY__", "suffix": "__Backplate", "count": 4},
        {"type": "part_count", "lod": "LOD0", "prefix": "WORKARM__", "suffix": "__UpperArm", "count": 2},
        {"type": "part_count", "lod": "LOD0", "prefix": "WORKARM__", "include": "__ClawFinger", "count": 4},
        {"type": "part_count", "lod": "LOD0", "prefix": "ROLE_LASER_", "suffix": "__EmitterHousing", "count": 2},
        {"type": "part_count", "lod": "LOD0", "prefix": "CARGO__MaterialContainer_", "suffix": "__Shell", "count": 4},
        {"type": "part_count", "lod": "LOD0", "include": "DRILL", "count": 0},
        {"type": "part_count", "lod": "LOD0", "include": "CUTTING", "count": 0},
    ]
    for module in internal_modules:
        assembly_rules.append({
            "type": "part_count", "lod": "LOD0",
            "prefix": f"INTERNAL__{module['module'].replace('-', '_')}_",
            "suffix": "__Housing", "count": module["count"],
        })
    for path, value in (
        ("geometry.role", "Shipyard"),
        ("geometry.variant", 2),
        ("geometry.length", 72.0),
        ("geometry.detail_count", 4),
        ("geometry.engine_count", 2),
        ("geometry.wing_sweep_radians", 0.0),
        ("baseline_geometry.length", 54.0),
        ("geometry_provenance.proposed_length", 72.0),
        ("geometry_provenance.length_delta", 18.0),
        ("hardpoint_counts", SPEC["counts"]),
        ("reference_commit", REFERENCE_COMMIT),
        ("performance_working_target.lod0_runtime_mesh_nodes", 64),
    ):
        assembly_rules.append({"type": "job_value", "path": path, "value": value})
    reference_note = (
        "Stil-/Technikreferenz Space Adventure, Quellstand 18c7e717c8bccf218556fd0eb0454be7ee34676b: "
        + "; ".join(REFERENCE_SOURCES)
        + ". foreman() liefert die Idee gefalteter Manipulatoren und Materialtore, shipyard() offene Werftportale und Leitstand, excavator() nur die grundsätzliche Laser-/Sammel-Funktionsabgrenzung. Dessen Schneidrad, Bohrer, Fräsköpfe, Binärdateien, Maßstäbe und Spielwerte werden nicht übernommen."
    )
    return {
        "aliases": [],
        "asset_id": ASSET_ID,
        "builder": "recovery_shipyard",
        "category": "ship",
        "module_role": "bauschiff",
        "concept_role": "Bergung und Zerlegung von Wracks – gestreckter offener Bergungsrahmen",
        "status": "graybox",
        "geometry": geometry,
        "baseline_geometry": baseline,
        "geometry_provenance": provenance,
        "length_deviation": {
            "baseline_length": 54.0,
            "design_length": 72.0,
            "absolute_delta": delta,
            "percent_delta": percent,
            "changed_derived_fields": ["length", "nose_length", "wing_chord", "engine_length", "length-dependent hardpoint local_position values"],
            "unchanged_fields": ["body_width", "body_height", "wing_span", "wing_sweep_radians", "tail_height", "engine_count", "engine_radius", "variant", "detail_count", "hardpoint IDs/counts/directions", "aliases", "loadout"],
            "reason": "Explicit user direction and design.md: a substantially stretched open recovery frame, not a compact block.",
        },
        "catalog_source": {
            "path": DATA_PATH,
            "geometry_symbol": "concept_geometry",
            "hardpoint_symbol": SOURCE_SYMBOL,
            "role": "ShipRole::Shipyard",
            "variant": 2,
            "geometry_override": PROPOSAL_TAG,
            "concept_ship_note": "IDs, variant, baseline dimensions and counts come from data.rs/docs. The 72-unit length and dependent geometry/transforms are explicit catalog_proposal values, never simulation_definition.",
        },
        "reference_sources": REFERENCE_SOURCES,
        "reference_commit": REFERENCE_COMMIT,
        "hardpoint_counts": SPEC["counts"].copy(),
        "hardpoints": hardpoints,
        "internal_modules": internal_modules,
        "utility_assignments": utility_assignments,
        "loadout": {
            "source": "docs/universal-loadouts.md §6.1",
            "hardpoints": "0F·1T·0M·4U",
            "internal": "ENG-L; 2×GEN-L; CAP-L; CRG-L; MIN-M",
            "turret": "1×TP-S (SD), nur leere Aufnahme am Basismodell",
            "utility": "2×UTL-L (Greif/Sicherung) + 2×MIN-M (Laser-Zerlegung/Sammlung)",
        },
        "performance_working_target": {
            "lod0_runtime_mesh_nodes": 64,
            "note": "Arbeitsziel für statische Parent+Material-Zusammenfassung, keine erfundene Spielwert- oder Abnahmegrenze; Überschreitung müsste offen begründet werden.",
        },
        "design_features": [
            "Gestreckter offener Bergungsrahmen mit langen Bugprismen, Fachwerk longerons und ausladenden, aber offenen Sicherungsauslegern.",
            "Eine dorsal versenkte Turret-Aufnahme und vier getrennte, frontseitig vertiefte Utility-Bays mit Hüllenpaneelen, Innenrahmen, Klemmbacken, Schienen und Anschlüssen.",
            "Zwei statisch gefaltete Greif-/Sicherungsarme, feste Bugklemmen, zwei Laser-/Sammelsysteme mit sichtbarer Materialzuführung und vier Materialcontainern; keine Bohrer oder Schneidräder.",
            "Erkennbare erhöhte BRIDGE mit Viewport, Sensorik und Zugang; leere Hardpoint-Aufnahmen ohne montierte Waffen, Mounts, Pivots, Muzzles oder Anker.",
        ],
        "design_notes": [
            f"Längenabweichung ausdrücklich: data.rs-Baseline 54.0 World-Einheiten, Graybox-Proposal 72.0 (+18.0, {percent:.6f} %, Faktor 1.333333). nose_length, wing_chord, engine_length und die längenabhängigen U-Z-Positionen werden mit denselben binary32-Formeln neu abgeleitet; Shipyard-Variante 2, Breite 19, Höhe 12, detail_count 4, IDs, Anzahlen, Richtungen und Loadout bleiben unverändert. Alle Werte sind catalog_proposal, keine simulation_definition.",
            "Exakt 0F/1T/0M/4U gemäß data.rs und docs/ship-concepts.md Abschnitt 1. T0 ist eine leere Selbstverteidigungsaufnahme; U0/U1 sind als UTL-L-Greif-/Sicherungsrollen und U2/U3 als MIN-M-Laser-/Sammelrollen aus docs/universal-loadouts.md §6.1 abgeleitet. Sichtbare Funktionsgeometrie ist eine statische Graybox-Studie und belegt keine Modulfreigabe, Kapazität oder Kompatibilität.",
            "Die Turret-Öffnung besitzt ein editierbares radiales Hüllenpaneel mit Außen-/Innenloops; Slew-Laufflächen, Zähne, Lagerkäfige und Energie-/Data-Anschluss liegen unter der Deckkante. Die vier Utility-Bays besitzen eigene editierbare Ringpaneele und 0,80 World-Einheiten nach +Z vertiefte Innenräume mit Backplate, Klemmbacken, Führungsschienen, Quick-Connect und Rolleninterface. Keine aufgeschraubten Außenringe, SupportLegs, Pedeste oder Klotz-Anbauten; keine Booleans, destruktiven Joins oder Modifier-Applies.",
            "Zerlegung/Mining ausschließlich als fest integrierte Laseroptik mit offenem Sammler und sichtbarer Materialzuführung zum MIN-M-Prozessor und zu Materialcontainern. Ausdrücklich keine Drill-/Bohrer-, Fräs- oder Schneidrad-Geometrie und keine rotierenden Werkzeug-Pivots. Die beiden gefalteten Arbeitsarme sind oberhalb der Bay-Öffnungen auf der oberen Schiene geführt; sie und die Bugklemmen sind statische Ruhelage ohne Rig-/Animationszusage.",
            "Keine montierten Waffen, Weapon-Mounts, Pivots, Muzzles, Projektile oder Anker am Schiff. Debug-Marker und -Z-Pfeile bleiben in der separaten DEBUG-Collection und werden nicht in sichtbare Runtime-GLBs exportiert. Die Labels T0/U0/U1/U2/U3 stammen direkt aus dem Job.",
            "Statische Einzelteile liegen unter FRAME, BRIDGE, PROPULSION, CARGO, ROLE_SYSTEMS und WORKARMS; nur die fünf deklarierten Hardpoint-Frames tragen Socket-Geometrie. Der Export darf temporäre Duplikate nach Parent+Material zusammenfassen. Arbeitsziel höchstens etwa 64 Runtime-Mesh-Nodes in LOD0, keine Spielwertableitung.",
            reference_note,
            "World-Einheiten ohne Meterzuordnung. Aus der Optik werden keine Schaden-, Masse-, Energie-, Cargo-, Ballistik-, Munitions- oder Kompatibilitätswerte abgeleitet. Status graybox; kein Viewer-, Bevy-, Geräte- oder Performance-Laufzeitnachweis.",
        ],
        "license": {
            "external_license": None,
            "note": "Neue originale prozedurale Navpoint-Geometrie nach den zitierten Projektdokumenten und ausdrücklicher Stilreferenz; keine importierten Meshes, Texturen, Schriften oder Spielwerte und keine externe Nutzungslizenz behauptet.",
            "status": "project_internal_original_procedural",
            "third_party_assets": [],
        },
        "previews": [
            {"view": view, "path": f"assets/previews/{GROUP}/{ASSET_ID}.{view}.png"}
            for view in ("three_quarter", "side", "debug_collision", "debug_hardpoints")
        ],
        "runtime_prefix": f"assets/runtime/{GROUP}/{ASSET_ID}",
        "simulation_note": "Nur Einzelasset-Graybox. Länge 72 statt Baseline 54 und alle abhängigen Transforms sind dokumentiertes catalog_proposal (stretched_open_recovery_frame_v1), keine Simulationsdefinition, Modulfreigabe oder Laufzeitintegration.",
        "simulation_refs": [
            ASSET_ID,
            "bauschiff",
            "docs/ship-concepts.md §1",
            "docs/universal-loadouts.md §6.1",
            f"{DATA_PATH}:{SOURCE_SYMBOL}",
        ],
        "source_path": f"assets/blender/{GROUP}/{ASSET_ID}.blend",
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
                "LOD0": common_parts + ["WING_L__ForeSpar", "WING_R__ForeSpar", "BRIDGE__AccessRung", "ROLE_LASER_L__CollectorLip", "ROLE_LASER_R__CollectorLip", "INTERNAL__CRG_L_0__Housing"],
                "LOD1": common_parts + ["WING_L__ForeSpar", "WING_R__ForeSpar", "ROLE_LASER_L__CollectorLip", "ROLE_LASER_R__CollectorLip", "INTERNAL__CRG_L_0__Housing"],
                "LOD2": common_parts + ["WING_L__ForeSpar", "WING_R__ForeSpar", "ROLE_LASER_L__CollectorLip", "ROLE_LASER_R__CollectorLip", "INTERNAL__CRG_L_0__Housing"],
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


def validate_job_against_catalog(job: dict[str, Any]) -> None:
    if job.get("asset_id") != ASSET_ID or job.get("aliases") != []:
        raise ValueError("Active job ID/aliases differ from the single assigned concept")
    if job.get("geometry") != derive_geometry() or job.get("baseline_geometry") != derive_geometry(baseline=True):
        raise ValueError("Geometry differs from the documented binary32 derivation")
    if job.get("geometry_provenance") != geometry_provenance():
        raise ValueError("Geometry provenance/deviation metadata is stale")
    if job.get("hardpoint_counts") != SPEC["counts"]:
        raise ValueError("Hardpoint counts differ from exact 0F/1T/0M/4U")
    expected = derive_hardpoints()
    actual = job.get("hardpoints", [])
    if len(actual) != 5 or len(actual) != len(expected):
        raise ValueError("The assigned asset requires exactly one Turret and four Utility hardpoints")
    for got, want in zip(actual, expected):
        for key in ("id", "kind", "hardpoint_type", "local_position", "local_direction"):
            if got.get(key) != want[key]:
                raise ValueError(f"{want['id']}: field {key} differs from the documented binary32 derivation")
        if got.get("transform_source") != "catalog_proposal" or got.get("source_path") != DATA_PATH or got.get("source_symbol") != SOURCE_SYMBOL:
            raise ValueError(f"{want['id']}: invalid concept provenance")
        if not got.get("catalog_proposal", "").endswith("+" + PROPOSAL_TAG) or "simulation_definition" in got:
            raise ValueError(f"{want['id']}: proposal provenance/simulation separation failed")
    if job.get("reference_commit") != REFERENCE_COMMIT or len(job.get("utility_assignments", [])) != 4:
        raise ValueError("Reference revision or four utility assignments are incomplete")
    if job.get("performance_working_target", {}).get("lod0_runtime_mesh_nodes") != 64:
        raise ValueError("The LOD0 runtime-node working target must remain explicit")


def main() -> None:
    job = build_job()
    validate_job_against_catalog(job)
    path = JOB_DIR / FILENAME
    path.write_text(json.dumps(job, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    relative = f"scripts/blender/jobs/{GROUP}/{FILENAME}"
    group = {
        "group": GROUP,
        "builder_module": f"scripts/blender/jobs/{GROUP}/builders.py",
        "jobs": [relative],
    }
    (JOB_DIR / "group.json").write_text(json.dumps(group, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"status": "ok", "group": GROUP, "jobs": [relative], "length_deviation": job["length_deviation"]}, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
