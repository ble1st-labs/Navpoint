"""Generate and verify the single ship.concept.02.reparaturwerft graybox job.

Baseline IDs, counts and formula inputs come from data.rs. The explicitly
documented 72-unit graybox stretch is a catalog_proposal only; Rust, simulation
definitions, aliases and loadout assignments are never changed.
"""
from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

sys.dont_write_bytecode = True

GROUP = "ship_02_reparaturwerft"
REPO_ROOT = Path(__file__).resolve().parents[4]
JOB_DIR = Path(__file__).resolve().parent
DATA_PATH = "crates/game/src/model_catalog/data.rs"
SOURCE_SYMBOL = "concept_hardpoint_position"
STRETCH_TAG = "repair_stretched_graybox_v1"
REFERENCE_COMMIT = "18c7e717c8bccf218556fd0eb0454be7ee34676b"
IDENTITY_XYZW = [0.0, 0.0, 0.0, 1.0]
NEG_Z = [0.0, 0.0, -1.0]

SPECS = [
    {
        "asset_id": "ship.concept.02.reparaturwerft",
        "filename": "ship_concept_02_reparaturwerft.json",
        "variant": 1,
        "length": 52.0,
        "design_length": 72.0,
        "body_width": 17.0,
        "body_height": 11.0,
        "detail_count": 3,
        "turret_count": 2,
        "utility_count": 3,
        "loadout_hp": "0F·2T·0M·3U",
        "internal_text": "ENG-L; 2×GEN-L; CAP-L; CRG-M; REP-M",
        "turret_text": "2×TP-S (SD)",
        "utility_text": "3×REP-M",
        "internal_modules": [("ENG-L", 1), ("GEN-L", 2), ("CAP-L", 1), ("CRG-M", 1), ("REP-M", 1)],
    },
]

REFERENCE_SOURCES = [
    "/home/gerd/space-adventure/docs/stations/shipyard.png",
    "/home/gerd/space-adventure/docs/stations/systems_works.png",
    "/home/gerd/space-adventure/docs/ships/foreman.png",
    "/home/gerd/space-adventure/tools/blender/ship_models.py: hp_turret, hp_shafts, plate, visor, cargo_bay, stripe, arm, jaw, foreman",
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
    """Direct binary32 port of data.rs::concept_hardpoint_position."""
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
    raise ValueError(f"Kind outside the assigned 0F/2T/0M/3U scope: {kind}")


def derive_transforms(spec: dict, baseline: bool = False) -> list[dict]:
    geometry = derive_geometry(spec, baseline=baseline)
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
            "required_parts": [
                "__DorsalPanel", "__RecessLiner", "__LowerRace", "__UpperRace",
                "__SlewTooth", "__BearingCage", "__EnergyDataConnector", "__AlignmentMark",
            ],
            "forbidden_parts": [
                "__SupportLeg", "__OuterRing", "__Pedestal", "__Muzzle", "__Barrel",
                "__Weapon", "__Drill", "__Nozzle",
            ],
        }
    return {
        "required": True,
        "scope": f"BAY__{hardpoint_id}",
        "source_lod": "LOD0",
        "runtime_lods": ["LOD0", "LOD1", "LOD2"],
        "required_parts": [
            "__Panel", "__RecessWall", "__ClampLeft", "__ClampRight", "__GuideRail",
            "__EnergyDataConnector", "__QuickConnect", "__RoleInterface", "__RoleKey",
        ],
        "forbidden_parts": [
            "__OuterRing", "__SupportLeg", "__SupportStrut", "__Muzzle", "__Barrel",
            "__WeaponMount", "__Nozzle", "__Drill", "__CuttingWheel",
        ],
    }


def _hardpoint_job_definition(derived: dict) -> dict:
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
        "catalog_proposal": f"{hardpoint_id}@{SOURCE_SYMBOL}+{STRETCH_TAG}",
        "socket": _socket(hardpoint_id, kind),
        "required_extras": [
            "transform_source", "source_path", "source_symbol", "catalog_proposal",
            "hardpoint_type", "local_direction", "local_rotation_quaternion_xyzw",
        ],
        "debug": {
            "label": f"{derived['code']}{index}",
            "material": "debug_turret" if kind == "Turret" else "debug_utility",
        },
    }


def build_job(spec: dict) -> dict:
    asset_id = spec["asset_id"]
    geometry = derive_geometry(spec)
    baseline = derive_geometry(spec, baseline=True)
    derived = derive_transforms(spec)
    baseline_derived = derive_transforms(spec, baseline=True)
    hardpoints = [_hardpoint_job_definition(item) for item in derived]
    utility_assignments = [
        {
            "hardpoint_id": item["id"],
            "module": "REP-M",
            "role_key": "repair",
            "function": "Repair",
            "rig_status": "stowed_static_graybox_no_pivot_no_simulation_mount",
        }
        for item in derived
        if item["kind"] == "Utility"
    ]
    delta = spec["design_length"] - spec["length"]
    percent = delta / spec["length"] * 100.0
    length_deviation = {
        "baseline_length": spec["length"],
        "design_length": spec["design_length"],
        "absolute_delta": delta,
        "percent_delta": round(percent, 6),
        "reason": "Explicit user direction: a substantially stretched open repair frame, not a compact block.",
        "changed_derived_fields": [
            "length", "nose_length", "wing_chord", "engine_length",
            "hardpoint local_position values that depend on length",
        ],
        "unchanged_fields": [
            "body_width", "body_height", "wing_span", "wing_sweep_radians", "tail_height",
            "engine_count", "engine_radius", "variant", "detail_count",
            "hardpoint IDs/counts/directions", "aliases", "loadout",
        ],
        "hardpoint_derivation": "concept_hardpoint_position() re-evaluated with the documented graybox geometry; catalog_proposal only, never simulation_definition.",
        "baseline_hardpoint_positions": [
            {"id": item["id"], "local_position": item["local_position"]}
            for item in baseline_derived
        ],
        "proposed_hardpoint_positions": [
            {"id": item["id"], "local_position": item["local_position"]}
            for item in derived
        ],
        "bounds_note": "The final evaluated LOD bounds, including nozzles and stowed equipment, are reported separately in the asset manifest; design_length is the concept_geometry parameter, not a fabricated game dimension.",
    }
    counts = {"fixed": 0, "turret": 2, "missile": 0, "utility": 3, "external": 0}
    assembly_rules = [
        {"type": "part_count", "lod": "LOD0", "prefix": "SLEW__", "suffix": "__DorsalPanel", "count": 2},
        {"type": "part_count", "lod": "LOD0", "prefix": "SLEW__", "suffix": "__LowerRace", "count": 2},
        {"type": "part_count", "lod": "LOD0", "prefix": "BAY__", "suffix": "__Panel", "count": 3},
        {"type": "part_count", "lod": "LOD0", "prefix": "BAY__", "suffix": "__QuickConnect", "count": 3},
        {"type": "part_count", "lod": "LOD0", "prefix": "REPAIR_ARM__", "suffix": "__UpperArm", "count": 3},
        {"type": "part_count", "lod": "LOD0", "prefix": "REPAIR__ServicePortal_", "suffix": "__Beam", "count": 2},
        {"type": "part_count", "lod": "LOD0", "prefix": "SPARES__Cassette_", "suffix": "__Module", "count": 3},
    ]
    for module, count in spec["internal_modules"]:
        assembly_rules.append({
            "type": "part_count", "lod": "LOD0",
            "prefix": f"INTERNAL__{module.replace('-', '_')}_",
            "suffix": "__Housing", "count": count,
        })
    for path, value in (
        ("geometry.role", "Shipyard"),
        ("geometry.variant", 1),
        ("geometry.length", spec["design_length"]),
        ("geometry.detail_count", 3),
        ("geometry.engine_count", 2),
        ("geometry.wing_sweep_radians", 0.0),
        ("baseline_geometry.length", spec["length"]),
        ("length_deviation.design_length", spec["design_length"]),
        ("hardpoint_counts.fixed", 0),
        ("hardpoint_counts.turret", 2),
        ("hardpoint_counts.missile", 0),
        ("hardpoint_counts.utility", 3),
        ("hardpoint_counts.external", 0),
        ("performance_target.lod0_runtime_mesh_nodes", 64),
    ):
        assembly_rules.append({"type": "job_value", "path": path, "value": value})
    common_parts = [
        "FRAME_MID__KeelSpineLoft", "FRAME_FWD__OpenCradle", "BRIDGE__ArmoredCab",
        "BRIDGE__ViewportSlit", "SLEW__", "BAY__", "REPAIR__ServicePortal",
        "REPAIR_ARM__", "SPARES__Cassette", "INTERNAL__CRG_M", "DORSAL_HULL__",
        "HULL_UTILITY__", "WING_L__ForeSparPrism", "WING_R__ForeSparPrism",
    ]
    previews = [
        {"view": view, "path": f"assets/previews/{GROUP}/{asset_id}.{view}.png"}
        for view in ("three_quarter", "side", "debug_collision", "debug_hardpoints")
    ]
    reference_note = (
        "Nur Form-/Technikideen, keine Binärimporte und keine Spielwerte: "
        + "; ".join(REFERENCE_SOURCES)
        + f"; Quellstand {REFERENCE_COMMIT}. shipyard/systems_works liefern offene Arbeitsbetten, Portale, Modulregale und Leitstände; foreman/arm liefern helle Panelsegmente, orange Funktionskanten und gefaltete Manipulatorglieder. hp_turret/hp_shafts werden nur als Technikreferenz für leere Aufnahmen gelesen; keine Waffen- oder Schachtgeometrie übernommen."
    )
    return {
        "aliases": [],
        "asset_id": asset_id,
        "builder": "repair_shipyard_ship",
        "category": "ship",
        "module_role": "bauschiff",
        "status": "graybox",
        "geometry": geometry,
        "baseline_geometry": baseline,
        "length_deviation": length_deviation,
        "performance_target": {
            "lod0_runtime_mesh_nodes": 64,
            "kind": "working_hypothesis_not_game_value",
            "method": "static parent+material grouping in the existing exporter; report actual nodes for every LOD",
        },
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
            f"Gestreckter offener Reparaturrahmen: Graybox-Länge {spec['design_length']:g} statt data.rs-Baseline {spec['length']:g} World-Einheiten ({delta:+g}, {percent:.6f} %). nose_length/wing_chord/engine_length und längenabhängige Hardpoint-Positionen werden mit denselben binary32-Formeln neu abgeleitet; IDs, Anzahlen, Richtungen, übrige Geometrie und Loadout bleiben unverändert. Finale evaluierte Bounds stehen separat im Manifest.",
            "Exakt 0F/2T/0M/3U als catalog_proposal: zwei dorsal vertiefte Slew-Aufnahmen und drei nach −Z öffnende, vertiefte Utility-Bays. Editierbare Außen-/Innenloop-Paneele umschließen die Öffnungen; eingelassene Rahmen, Schienen, Klemmbacken, Slew-Lager und Energie-/Data-Anschlüsse liegen in oder unter der Hüllenebene. Keine Außenringe, SupportLegs, Pedeste oder Klotz-Anbauten.",
            "Drei separat benannte, auswärts verstagte Reparaturarme mit orangefarbenen Gliedern, Gelenken, Serviceköpfen und flachen Kontaktbacken; drei Ersatzteilkassetten, zwei offene Serviceportale und interne ENG/GEN/CAP/CRG/REP-Baugruppen. Die Arme sind statische Graybox-Verstauung ohne Pivot, Animation oder Simulations-Montage und halten die drei Bay-Öffnungen optisch frei. Keine Bohrer, Drill-, Fräs- oder Schneidrad-Geometrie und keine Mining-Werkzeuge.",
            "Erhöhte stromlinienförmige BRIDGE mit Viewport, Sensorik, Wartungszugang und Trittstufen; langer offener Fachwerkrahmen, zulaufende Bugwiege, Ausleger und zwei Hecktriebwerke. Turret- und Utility-Aufnahmen bleiben ohne montierte Waffen; keine Weapon-Mounts, Pivots, Muzzles, Anker oder Projektile.",
            "Interne Modul- und Utility-Zuordnungen stammen aus docs/universal-loadouts.md §6.1; sichtbare Kassetten und Arme sind Graybox-Stauraum/Werkzeugoptik und beweisen keine Kapazität, Kompatibilität oder Reparaturmechanik. Alle Hardpoint-Transforms sind catalog_proposal, keine Simulationsdefinition und keine aus Optik abgeleiteten Spielwerte.",
            "Performance-Arbeitsziel höchstens etwa 64 Runtime-Mesh-Nodes in LOD0: statische Einzelteile bleiben in der Quelle getrennt, werden aber unter FRAME, DORSAL_HULL, BRIDGE, PROPULSION, REPAIR_SYSTEM und INTERNAL_SYSTEMS sowie den fünf Hardpoint-Frames gruppiert. Der vorhandene Export fasst temporäre Duplikate nach Parent+Material zusammen; tatsächliche Nodes aller LODs werden berichtet.",
            "Debug-Labels T0/T1/U0/U1/U2 kommen aus diesem Job. Gruppenlokale, ausschließlich temporäre Preview-Anpassungen ergänzen die fehlenden U-/2-Glyphen, entzerren Labels und legen sie als kamera-only Overlay in den Vordergrund, erhöhen den Three-Quarter-Blickwinkel und ergänzen Fill-Light für Three-Quarter/Side; Shared-Pipeline-Dateien, Quelle, Frames und Runtime-GLBs bleiben unverändert. Es ist keine zentrale Detailkamera erforderlich; falls die Standardviews Details nicht ausreichend zeigen, wird das als offener Punkt gemeldet.",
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
        "simulation_refs": [
            asset_id, "bauschiff", "docs/ship-concepts.md §1",
            "docs/universal-loadouts.md §6.1", f"{DATA_PATH}:{SOURCE_SYMBOL}",
        ],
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
                "LOD0": common_parts + ["BRIDGE__AccessRung", "SENSOR__Head"],
                "LOD1": common_parts + ["SENSOR__Head"],
                "LOD2": common_parts,
            },
            "assembly_rules": assembly_rules,
            "budget": {
                "lod0_triangles": [8000, 20000],
                "source": "design.md §7.1 Arbeitshypothese für Standard und vergleichbare mittlere Schiffe; keine Bauschiff-Klassen- oder Spielwertfestlegung",
            },
            "required_views": ["three_quarter", "side", "debug_collision", "debug_hardpoints"],
            "debug_hardpoints": {"direction": "-Z"},
        },
    }


def validate_job_against_catalog(job: dict) -> None:
    if len(SPECS) != 1:
        raise ValueError("The active group must contain exactly one asset spec")
    spec = SPECS[0]
    if job.get("asset_id") != spec["asset_id"] or job.get("aliases") != []:
        raise ValueError("Active job ID/aliases differ from the single assigned concept")
    if job.get("geometry") != derive_geometry(spec):
        raise ValueError("Geometry differs from the documented stretched binary32 derivation")
    if job.get("baseline_geometry") != derive_geometry(spec, baseline=True):
        raise ValueError("Baseline geometry differs from data.rs concept_geometry")
    deviation = job.get("length_deviation", {})
    if deviation.get("baseline_length") != spec["length"] or deviation.get("design_length") != spec["design_length"]:
        raise ValueError("Length deviation is not explicit")
    expected_counts = {"fixed": 0, "turret": 2, "missile": 0, "utility": 3, "external": 0}
    if job.get("hardpoint_counts") != expected_counts:
        raise ValueError("Hardpoint counts differ from data.rs/docs")
    expected = derive_transforms(spec)
    actual = job.get("hardpoints", [])
    if len(actual) != 5 or len(actual) != len(expected):
        raise ValueError("The assigned asset requires exactly two Turret and three Utility hardpoints")
    for got, want in zip(actual, expected):
        for key in ("id", "kind", "local_position", "local_direction"):
            if got.get(key) != want[key]:
                raise ValueError(f"{want['id']}: field {key} differs from the documented binary32 derivation")
        if got.get("transform_source") != "catalog_proposal" or got.get("source_path") != DATA_PATH or got.get("source_symbol") != SOURCE_SYMBOL:
            raise ValueError(f"{want['id']}: invalid concept provenance")
        if not got.get("catalog_proposal", "").endswith("+" + STRETCH_TAG) or "simulation_definition" in got:
            raise ValueError(f"{want['id']}: stretch provenance/simulation separation failed")
        if got.get("debug", {}).get("label") != f"{want['code']}{want['index']}":
            raise ValueError(f"{want['id']}: debug label is not job-derived")
    if job.get("internal_modules") != [{"module": module, "count": count} for module, count in spec["internal_modules"]]:
        raise ValueError("Internal loadout differs from docs/universal-loadouts.md §6.1")
    assignments = job.get("utility_assignments", [])
    if len(assignments) != 3 or any(item.get("module") != "REP-M" or item.get("role_key") != "repair" for item in assignments):
        raise ValueError("Three REP-M repair assignments are required")
    if job.get("reference_commit") != REFERENCE_COMMIT:
        raise ValueError("Reference source commit is incomplete")
    if job.get("performance_target", {}).get("lod0_runtime_mesh_nodes") != 64:
        raise ValueError("The LOD0 runtime-node working target must remain explicit")
    validation = job.get("validation", {})
    if any(validation.get(family) for family in ("mounts", "pivots", "muzzles", "anchors")):
        raise ValueError("Ship basis must not declare mounts, pivots, muzzles or anchors")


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
