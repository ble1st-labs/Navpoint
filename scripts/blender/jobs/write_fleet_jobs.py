#!/usr/bin/env python3
"""Write group.json and individual concept-ship job JSONs for all 29 remaining concept ships.

Rules enforced across every ship:
- NO ship kit (`skip_legacy_proposals: true`).
- Landing-safe flat underside: ZERO ventral (-Y) hardpoints anywhere!
- Turrets strictly on +Y with ZERO turret pedestals/mounds and REAL non-destructive
  Boolean cylinder recesses cutting directly into their target deck/sponson.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

_JOBS_DIR = Path(__file__).resolve().parent
if str(_JOBS_DIR) not in sys.path:
    sys.path.insert(0, str(_JOBS_DIR))

import capsules as caps

ROOT = Path(__file__).resolve().parents[3]
JOBS_ROOT = ROOT / "scripts" / "blender" / "jobs"

Q_NEG_Z = [0.0, 0.0, 0.0, 1.0]
Q_POS_Z = [0.0, 1.0, 0.0, 0.0]
Q_PORT_WALL = [0.0, 0.0, 0.70710678, 0.70710678]
Q_STBD_WALL = [0.0, 0.0, -0.70710678, 0.70710678]

SOCKET_PARTS = {
    "Fixed": ["__Backplate", "__Rail"],
    "Turret": ["__SlewBearing", "__BayFloor"],
    "Missile": ["__LauncherBay", "__BlastFrame"],
    "Utility": ["__Backplate", "__QuickConnect"],
    "External": ["__UniversalBay", "__LockRing"],
}

DEBUG_MAT = {
    "Fixed": "debug_fixed",
    "Turret": "debug_turret",
    "Missile": "debug_fixed",
    "Utility": "debug_fixed",
    "External": "debug_turret",
}


def hp(asset_id: str, kind: str, idx: int, pos, direction=None, alt=None, note="catalog_proposal", mount="dorsal"):
    d = direction or [0.0, 0.0, -1.0]
    if mount == "port":
        if d != [0.0, 0.0, -1.0]:
            raise ValueError(f"Port wall mount expects canonical -Z rest direction, got {d}")
        q = Q_PORT_WALL
    elif mount == "stbd":
        if d != [0.0, 0.0, -1.0]:
            raise ValueError(f"Starboard wall mount expects canonical -Z rest direction, got {d}")
        q = Q_STBD_WALL
    elif d == [0.0, 0.0, -1.0]:
        q = Q_NEG_Z
    elif d == [0.0, 0.0, 1.0]:
        q = Q_POS_Z
    else:
        raise ValueError(f"Unsupported direction {d} (ventral -Y hardpoints are disallowed for landing clearance)")
    short = {"Fixed": "F", "Turret": "T", "Missile": "M", "Utility": "U", "External": "E"}[kind]
    hid = f"{asset_id}.{short}.{idx}"
    return {
        "id": hid,
        "kind": kind,
        "alternative_kinds": alt or [],
        "local_position": [float(v) for v in pos],
        "local_direction": d,
        "local_rotation_quaternion_xyzw": q,
        "transform_source": "catalog_proposal",
        "source_path": "docs/ship-concepts.md",
        "catalog_proposal": note,
        "required_extras": ["transform_source", "catalog_proposal", "source_path"],
        "debug": {"label": f"{short}{idx}", "material": DEBUG_MAT[kind]},
        "socket": {
            "required": True,
            "scope": f"BAY__{hid}",
            "source_lod": "LOD0",
            "runtime_lods": ["LOD0", "LOD1", "LOD2"],
            "required_parts": SOCKET_PARTS[kind],
            "forbidden_parts": ["__Muzzle", "__Barrel", "__Weapon", "__Projectile"],
        },
    }


def t_recess(rid: str, hardpoint_id: str, radius: float, target: str = "HULL__MainBody", depth: float = 0.68):
    return {
        "id": rid,
        "hardpoint_id": hardpoint_id,
        "shape": "cylinder",
        "center": [0.0, -0.10, 0.0],
        "radius": float(radius),
        "depth": float(depth),
        "axis": "Y",
        "segments": 12,
        "targets": [target],
        "lods": ["LOD0", "LOD1", "LOD2"],
    }


def capsule_anchor(interface_id: str, parent, pos, label: str = "E0") -> dict:
    return {
        "id": "escape_capsule",
        "role": "anchor",
        "parent": parent,
        "local_direction": [0.0, 0.0, -1.0],
        "local_position": [float(v) for v in pos],
        "local_rotation_quaternion_xyzw": [0.0, 0.0, 0.0, 1.0],
        "properties": {
            "anchor_type": "escape_capsule",
            "catalog_proposal": interface_id,
            "debug_label": label,
            "debug_material": "debug_fixed",
            "separation_direction": [0.0, 1.0, 0.0],
            "separation_status": "preliminary_graybox_review_not_simulation",
            "source_path": "docs/escape-capsules.md",
            "transform_source": "catalog_proposal",
        },
    }


def make_standalone_capsule_job(group: str, ship_aid: str, display_name: str) -> dict:
    cspec = caps.CAPSULE_SPECS[ship_aid]
    short = cspec["short"]
    cid = f"utility.escape_capsule.{short}"
    kind_label = "Cockpit-Rettungskapsel" if cspec["style"] == "cockpit" else "Brücken-Rettungskapsel"
    return {
        "asset_id": cid,
        "aliases": [f"escape_capsule_{short}", f"{short}_escape_capsule"],
        "builder": "escape_capsule",
        "category": "utility",
        "module_role": "escape_capsule",
        "status": "graybox",
        "closed_assembly_review": True,
        "skip_legacy_proposals": True,
        "geometry": {
            "interface_id": cspec["interface_id"],
            "shared_builder": "build_capsule_geometry",
            "integrated_asset_id": ship_aid,
            "style": cspec["style"],
            "mount_release": False,
        },
        "simulation_refs": [],
        "simulation_note": f"Kein ModuleDefinition-, Hardpoint-, Mount- oder Runtime-Eintrag. Eigenständiges Review-/Schnittstellenasset derselben Rettungskapsel wie in {ship_aid}.",
        "design_notes": [
            f"Eigenständiges Review-/Schnittstellenasset derselben {kind_label} für {display_name} (keine zweite extern montierte Kapsel).",
            f"Gemeinsame Builderfunktion build_capsule_geometry und identische Schnittstellen-ID {cspec['interface_id']}.",
            "Geschlossene Zweimannigfaltigkeits-Geometrie, getönte opake Canopy-Optik, eigene LOD0-LOD2 und Kollisionshülle.",
            "Anker bleibt kanonisch -Z; +Y ist nur die vorläufige schiffseitige Trennrichtungsannahme (landefähige Unterseite bleibt frei).",
        ],
        "license": {
            "external_license": None,
            "status": "project_internal_original_procedural",
            "third_party_assets": [],
            "note": "Originale prozedurale Navpoint-Geometrie nach design.md und docs/escape-capsules.md.",
        },
        "previews": [
            {"path": f"assets/previews/{group}/{cid}.three_quarter.png", "view": "three_quarter"},
            {"path": f"assets/previews/{group}/{cid}.side.png", "view": "side"},
            {"path": f"assets/previews/{group}/{cid}.debug_collision.png", "view": "debug_collision"},
        ],
        "runtime_prefix": f"assets/runtime/{group}/{cid}",
        "source_path": f"assets/blender/{group}/{cid}.blend",
        "validation": {
            "schema_version": 1,
            "hardpoint_mode": "none",
            "hardpoint_rules": [],
            "mounts": [],
            "pivots": [],
            "muzzles": [],
            "anchors": [capsule_anchor(cspec["interface_id"], "CAPSULE", [0.0, 0.0, 0.0], label=caps.debug_label_for(ship_aid))],
            "forbidden_roles": ["mount", "muzzle", "pivot_*"],
            "required_parts": {
                "LOD0": ["CAPSULE__Body", "CAPSULE__Beacon"],
                "LOD1": ["CAPSULE__Body"],
                "LOD2": ["CAPSULE__Body"],
            },
            "assembly_rules": [],
            "budget": {
                "lod0_triangles": [60, 1400],
                "source": "docs/escape-capsules.md §7 pilot capsule budget",
            },
            "required_views": ["three_quarter", "side", "debug_collision"],
        },
        "_filename": f"utility_escape_capsule_{short}.json",
    }


def ship_orbit_previews(group: str, aid: str) -> list[dict]:
    """All-around far overview and tight near close-up preview set for every ship."""
    return [
        # Far / full-ship overview (360° + top + bottom)
        {"path": f"assets/previews/{group}/{aid}.three_quarter.png", "view": "three_quarter"},
        {"path": f"assets/previews/{group}/{aid}.side.png", "view": "side"},
        {"path": f"assets/previews/{group}/{aid}.front.png", "view": "front"},
        {"path": f"assets/previews/{group}/{aid}.rear.png", "view": "rear"},
        {"path": f"assets/previews/{group}/{aid}.side_port.png", "view": "side_port"},
        {"path": f"assets/previews/{group}/{aid}.rear_three_quarter.png", "view": "rear_three_quarter"},
        {"path": f"assets/previews/{group}/{aid}.top.png", "view": "top"},
        {"path": f"assets/previews/{group}/{aid}.bottom.png", "view": "bottom"},
        # Near / tight close-ups (all sides + dorsal deck + capsule)
        {"path": f"assets/previews/{group}/{aid}.close_front_starboard.png", "view": "close_front_starboard", "width": 768, "height": 512, "options": {"zoom": 0.48, "target_bias": [0.0, 0.08, -0.18]}},
        {"path": f"assets/previews/{group}/{aid}.close_rear_port.png", "view": "close_rear_port", "width": 768, "height": 512, "options": {"zoom": 0.48, "target_bias": [0.0, 0.08, 0.18]}},
        {"path": f"assets/previews/{group}/{aid}.close_starboard.png", "view": "close_starboard", "width": 768, "height": 512, "options": {"zoom": 0.48}},
        {"path": f"assets/previews/{group}/{aid}.close_port.png", "view": "close_port", "width": 768, "height": 512, "options": {"zoom": 0.48}},
        {"path": f"assets/previews/{group}/{aid}.close_top.png", "view": "close_top", "width": 768, "height": 512, "options": {"zoom": 0.50}},
        {"path": f"assets/previews/{group}/{aid}.capsule_closeup.png", "view": "capsule_closeup", "width": 768, "height": 512, "options": {"focus_contains": "CAPSULE__"}},
        # Capsule separation & debug proofs
        {"path": f"assets/previews/{group}/{aid}.capsule_separated.png", "view": "capsule_separated", "width": 768, "height": 512},
        {"path": f"assets/previews/{group}/{aid}.debug_collision.png", "view": "debug_collision"},
        {"path": f"assets/previews/{group}/{aid}.debug_collision_separated.png", "view": "debug_collision_separated"},
        {"path": f"assets/previews/{group}/{aid}.debug_hardpoints.png", "view": "debug_hardpoints"},
    ]


SHIP_REQUIRED_VIEWS = [
    "three_quarter",
    "side",
    "front",
    "rear",
    "side_port",
    "rear_three_quarter",
    "top",
    "bottom",
    "close_front_starboard",
    "close_rear_port",
    "close_starboard",
    "close_port",
    "close_top",
    "capsule_closeup",
    "capsule_separated",
    "debug_collision",
    "debug_collision_separated",
    "debug_hardpoints",
]


def make_job(group: str, spec: dict) -> dict:
    aid = spec["asset_id"]
    stem = aid.replace(".", "_")
    cspec = caps.CAPSULE_SPECS[aid]
    s = caps.ship_scale(aid)
    sm = caps.socket_mult_for(aid)
    standalone_id = cspec["standalone_asset_id"]
    if cspec["shared"] is None:
        cap_note = f"Integrierte Cockpit-Rettungskapsel ({cspec['interface_id']}, gepaart mit {standalone_id}); Trennung vorläufig entlang +Y."
    else:
        tier_de = "Mittel" if cspec["shared"] == "medium" else "Groß"
        cap_note = (
            f"Vergrößerte, mehrstufige feste Kommandobrücke (kein Escape Pod!); separate standardisierte "
            f"{tier_de}-Rettungskapsel ({cspec['interface_id']} / {standalone_id}) bündig im Rumpf mit Boolean-Bucht und SEPARATED__Bulkhead."
        )
    notes = [
        f"Individuelles Design ({spec['family']}, Maßstab {s:.1f}x -> {round(spec['length'] * s, 1)}u): {spec['summary']}",
        "Kein Schiffskit; landefähige flache Unterseite (unten frei); Turrets nur auf +Y mit echten Boolean-Vertiefungen ohne Turrethügel.",
        cap_note,
    ]
    if spec.get("role_note"):
        notes.append(spec["role_note"])
    if spec.get("uses_data_rs_baseline"):
        notes.append("Gestaffelte Maßstabskurve abgeleitet aus crates/game/src/model_catalog/data.rs.")
    lo, hi = spec["budget"]
    scaled_hps = []
    for h in spec["hardpoints"]:
        nh = dict(h)
        nh["local_position"] = [round(v * s, 3) for v in h["local_position"]]
        scaled_hps.append(nh)
    scaled_recesses = []
    for r in spec.get("recesses", []):
        nr = dict(r)
        if nr.get("shape") == "cylinder":
            nr["radius"] = round(float(nr["radius"]) * sm, 3)
            nr["depth"] = round(float(nr["depth"]) * sm, 3)
            nr["center"] = [round(float(c) * sm, 3) for c in nr["center"]]
        scaled_recesses.append(nr)
    recesses = scaled_recesses + caps.recess_specs_for(aid)
    scaled_len = round(float(spec["length"]) * s, 1)
    budget_pad = (
        1800
        + max(0, cspec["pod_count"] - 1) * 900
        + max(0, spec["counts"].get("turret", 0) - 2) * 400
    )
    return {
        "asset_id": aid,
        "aliases": [spec["alias"]],
        "builder": spec["builder"],
        "category": "ship",
        "class_id": spec["class_id"],
        "class_name": spec["class_name"],
        "display_name": spec["display_name"],
        "module_role": spec["class_id"],
        "status": "graybox",
        "skip_legacy_proposals": True,
        "geometry": {
            "role": spec["role_enum"],
            "variant": spec["variant"],
            "length": scaled_len,
            "body_width": round(float(spec["width"]) * s, 1),
            "body_height": round(float(spec["height"]) * s, 1),
            "hull_scale": s,
        },
        "capsule_interface": {
            "interface_id": cspec["interface_id"],
            "standalone_asset_id": standalone_id,
            "pod_count": cspec["pod_count"],
            "seats_per_pod": cspec["seats_per_pod"],
            "total_escape_seats": cspec["total_seats"],
            "max_crew": cspec["max_crew"],
            "origin": [float(v) for v in cspec["origin"]],
            "origins": [[float(v) for v in b["origin"]] for b in cspec["bays"]],
            "anchor_direction": [0.0, 0.0, -1.0],
            "preliminary_separation_direction": list(cspec["bays"][0]["separation_direction"]),
        },
        "capsule_review": {
            "anchor_id": "escape_capsule",
            "separation_direction": list(cspec["bays"][0]["separation_direction"]),
            "travel": float(cspec["travel"]),
            "sample_fractions": [0.25, 0.5, 0.75, 1.0],
            "required_separated_parts": ["SEPARATED__Bulkhead"],
        },
        "hardpoint_counts": spec["counts"],
        "hardpoints": scaled_hps,
        "design_notes": notes,
        "simulation_refs": [aid, spec["class_id"], "docs/ship-concepts.md", "docs/escape-capsules.md"],
        "simulation_note": "Reines Konzeptmodell (catalog_proposal); keine Simulationsdefinition oder Runtime-Freigabe.",
        "license": {
            "external_license": None,
            "status": "project_internal_original_procedural",
            "third_party_assets": [],
            "note": "Originale prozedurale Navpoint-Geometrie nach design.md, docs/ship-design-proposals.md, docs/escape-capsules.md und docs/ship-concepts.md.",
        },
        "previews": ship_orbit_previews(group, aid),
        "runtime_prefix": f"assets/runtime/{group}/{aid}",
        "source_path": f"assets/blender/{group}/{aid}.blend",
        "validation": {
            "schema_version": 1,
            "hardpoint_mode": "catalog_proposal",
            "hardpoint_rules": [],
            "mounts": [],
            "pivots": [],
            "muzzles": [],
            "anchors": caps.anchors_for(aid),
            "recesses": recesses,
            "forbidden_roles": ["mount", "muzzle", "pivot_*"],
            "required_parts": {
                "LOD0": ["HULL__MainBody", "CAPSULE__", "BAY__"],
                "LOD1": ["HULL__MainBody", "CAPSULE__", "BAY__"],
                "LOD2": ["HULL__MainBody", "CAPSULE__", "BAY__"],
            },
            "assembly_rules": [
                {"type": "job_value", "path": "geometry.length", "value": scaled_len}
            ],
            "budget": {
                "lod0_triangles": [lo, hi + budget_pad],
                "source": "design.md §3.1 and §7.1 mobile-first graybox target (incl. larger command bridge + multi-pod escape capsules for max crew)",
            },
            "required_views": list(SHIP_REQUIRED_VIEWS),
            "debug_hardpoints": {"direction": spec.get("debug_direction", "-Z")},
        },
        "_filename": f"{stem}.json",
    }


GROUPS: dict[str, list[dict]] = {
    "construction_ships": [
        {
            "asset_id": "ship.concept.01.werft", "alias": "werft", "builder": "werft_01",
            "class_id": "bauschiff", "class_name": "Bauschiff", "display_name": "Bauschiff (Werft)",
            "role_enum": "Shipyard", "variant": 0, "length": 56.0, "width": 18.0, "height": 12.0,
            "family": "B - Bogenpanzer", "uses_data_rs_baseline": True,
            "summary": "56u schweres Bauschiff mit geschlossenem Portalkran-Bogen, Fertigungsdeck und integrierter Heckbrücke.",
            "role_note": "Konzeptrolle: wird benötigt, um Stationen zu bauen, und kann mobil kleinere Schiffe bauen.",
            "counts": {"fixed": 0, "turret": 2, "missile": 0, "utility": 4, "external": 0},
            "budget": [800, 7500],
            "hardpoints": [
                hp("ship.concept.01.werft", "Turret", 0, (0.0, 6.75, 18.8)),
                hp("ship.concept.01.werft", "Turret", 1, (0.0, 4.10, -21.0)),
                hp("ship.concept.01.werft", "Utility", 0, (-6.2, 3.65, -10.5)),
                hp("ship.concept.01.werft", "Utility", 1, (6.2, 3.65, -10.5)),
                hp("ship.concept.01.werft", "Utility", 2, (-10.0, 2.95, -3.5)),
                hp("ship.concept.01.werft", "Utility", 3, (10.0, 2.95, -3.5)),
            ],
            "recesses": [
                t_recess("werft_t0_deck", "ship.concept.01.werft.T.0", 1.72),
                t_recess("werft_t1_bow", "ship.concept.01.werft.T.1", 1.72),
            ],
        },
        {
            "asset_id": "ship.concept.02.reparaturwerft", "alias": "reparaturwerft", "builder": "reparaturwerft_02",
            "class_id": "bauschiff", "class_name": "Bauschiff", "display_name": "Reparaturwerft",
            "role_enum": "Shipyard", "variant": 1, "length": 52.0, "width": 17.0, "height": 11.0,
            "family": "U - Used Universe", "uses_data_rs_baseline": True,
            "summary": "52u mobiles Reparaturschiff mit breiten Seiten-Bolstern, 90°-Seitenturrets und integrierter Rückenbrücke.",
            "role_note": "Konzeptrolle: mobiles Reparieren beschädigter Schiffe (Rümpfe und Module).",
            "counts": {"fixed": 0, "turret": 3, "missile": 0, "utility": 3, "external": 0},
            "budget": [800, 8400],
            "hardpoints": [
                hp("ship.concept.02.reparaturwerft", "Turret", 0, (0.0, 5.95, 2.0)),
                hp("ship.concept.02.reparaturwerft", "Turret", 1, (-11.45, 0.25, 1.5), mount="port"),
                hp("ship.concept.02.reparaturwerft", "Turret", 2, (11.45, 0.25, 1.5), mount="stbd"),
                hp("ship.concept.02.reparaturwerft", "Utility", 0, (0.0, 1.42, -24.5)),
                hp("ship.concept.02.reparaturwerft", "Utility", 1, (-9.2, 3.05, -2.5)),
                hp("ship.concept.02.reparaturwerft", "Utility", 2, (9.2, 3.05, -2.5)),
            ],
            "recesses": [
                t_recess("rep_t0_deck", "ship.concept.02.reparaturwerft.T.0", 1.58),
                t_recess("rep_t1_port", "ship.concept.02.reparaturwerft.T.1", 1.48, target="HULL__ToolBolsterPort"),
                t_recess("rep_t2_stbd", "ship.concept.02.reparaturwerft.T.2", 1.48, target="HULL__ToolBolsterStbd"),
            ],
        },
        {
            "asset_id": "ship.concept.03.bergungswerft", "alias": "bergungsschiff", "builder": "bergungswerft_03",
            "class_id": "bauschiff", "class_name": "Bauschiff", "display_name": "Bergungsschiff (Bergungswerft)",
            "role_enum": "Shipyard", "variant": 2, "length": 54.0, "width": 19.0, "height": 12.0,
            "family": "U - Used Universe", "uses_data_rs_baseline": True,
            "summary": "54u Bergungsschiff mit massiven Bug-Zangen, Bug-/Heck-Türmen, Schrottbunkern und integrierter Brücke.",
            "role_note": "Konzeptrolle: ausschließlich Bergungsschiff (Wrackbergung/-zerlegung; keine Bau- oder Reparaturwerft).",
            "counts": {"fixed": 0, "turret": 2, "missile": 0, "utility": 4, "external": 0},
            "budget": [800, 7500],
            "hardpoints": [
                hp("ship.concept.03.bergungswerft", "Turret", 0, (0.0, 4.62, -10.65)),
                hp("ship.concept.03.bergungswerft", "Turret", 1, (0.0, 4.80, 20.5)),
                hp("ship.concept.03.bergungswerft", "Utility", 0, (-4.5, 0.2, -23.0)),
                hp("ship.concept.03.bergungswerft", "Utility", 1, (4.5, 0.2, -23.0)),
                hp("ship.concept.03.bergungswerft", "Utility", 2, (-7.6, 2.75, -12.0)),
                hp("ship.concept.03.bergungswerft", "Utility", 3, (7.6, 2.75, -12.0)),
            ],
            "recesses": [
                t_recess("berg_t0_bow", "ship.concept.03.bergungswerft.T.0", 1.62),
                t_recess("berg_t1_stern", "ship.concept.03.bergungswerft.T.1", 1.66),
            ],
        },
    ],
    "fighters": [
        {
            "asset_id": "ship.concept.04.sturmpfeil", "alias": "sturmpfeil", "builder": "sturmpfeil_04",
            "class_id": "jaeger", "class_name": "Jäger", "display_name": "Sturmpfeil",
            "role_enum": "Fighter", "variant": 0, "length": 24.0, "width": 7.0, "height": 5.0,
            "family": "B - Bogenpanzer", "uses_data_rs_baseline": True,
            "summary": "24u Jagdbomber-Keil mit negativ gepfeilten Stummelflügeln, Bubble-Canopy und Bombenschultern.",
            "counts": {"fixed": 2, "turret": 0, "missile": 2, "utility": 0, "external": 0},
            "budget": [500, 3600],
            "hardpoints": [
                hp("ship.concept.04.sturmpfeil", "Fixed", 0, (-2.35, -0.25, -8.8)),
                hp("ship.concept.04.sturmpfeil", "Fixed", 1, (2.35, -0.25, -8.8)),
                hp("ship.concept.04.sturmpfeil", "Missile", 0, (-4.8, 0.32, 0.2)),
                hp("ship.concept.04.sturmpfeil", "Missile", 1, (4.8, 0.32, 0.2)),
            ],
        },
        {
            "asset_id": "ship.concept.05.pfeil", "alias": "pfeil", "builder": "pfeil_05",
            "class_id": "jaeger", "class_name": "Jäger", "display_name": "Pfeil",
            "role_enum": "Fighter", "variant": 1, "length": 22.0, "width": 6.0, "height": 4.0,
            "family": "U - Used Universe", "uses_data_rs_baseline": True,
            "summary": "22u Röhrenjäger mit weiten Außenholm-Triebwerken, Leitungen und V-Leitwerk.",
            "counts": {"fixed": 2, "turret": 0, "missile": 0, "utility": 0, "external": 0},
            "budget": [500, 3200],
            "hardpoints": [
                hp("ship.concept.05.pfeil", "Fixed", 0, (-1.1, 0.05, -8.2)),
                hp("ship.concept.05.pfeil", "Fixed", 1, (1.1, 0.05, -8.2)),
            ],
        },
        {
            "asset_id": "ship.concept.06.spaehpfeil", "alias": "spaehpfeil", "builder": "spaehpfeil_06",
            "class_id": "jaeger", "class_name": "Jäger", "display_name": "Spähpfeil",
            "role_enum": "Fighter", "variant": 2, "length": 23.0, "width": 7.0, "height": 4.0,
            "family": "G - Gleitform", "uses_data_rs_baseline": True,
            "summary": "23u Langstrecken-Aufklärer mit großem Einzelantrieb, Sichel-Winglets und Sensor-Auge.",
            "counts": {"fixed": 1, "turret": 0, "missile": 0, "utility": 2, "external": 0},
            "budget": [500, 3500],
            "hardpoints": [
                hp("ship.concept.06.spaehpfeil", "Fixed", 0, (0.0, -0.25, -10.2)),
                hp("ship.concept.06.spaehpfeil", "Utility", 0, (-4.8, 0.88, 2.8)),
                hp("ship.concept.06.spaehpfeil", "Utility", 1, (4.8, 0.88, 2.8)),
            ],
        },
    ],
    "traders": [
        {
            "asset_id": "ship.concept.07.karawane", "alias": "karawane", "builder": "karawane_07",
            "class_id": "haendler", "class_name": "Händler", "display_name": "Karawane",
            "role_enum": "Trader", "variant": 0, "length": 60.0, "width": 20.0, "height": 14.0,
            "family": "U - Used Universe",
            "summary": "60u gegliederter Schwerlast-Zug aus drei Frachtsektionen mit roten Kupplungsringen.",
            "counts": {"fixed": 0, "turret": 4, "missile": 0, "utility": 6, "external": 0},
            "budget": [900, 8000],
            "hardpoints": [
                hp("ship.concept.07.karawane", "Turret", 0, (0.0, 4.95, -22.2)),
                hp("ship.concept.07.karawane", "Turret", 1, (0.0, 5.55, 24.4)),
                hp("ship.concept.07.karawane", "Turret", 2, (-9.0, 0.45, 0.5), mount="port"),
                hp("ship.concept.07.karawane", "Turret", 3, (9.0, 0.45, 0.5), mount="stbd"),
                hp("ship.concept.07.karawane", "Utility", 0, (-8.5, 0.65, -13.0)),
                hp("ship.concept.07.karawane", "Utility", 1, (8.5, 0.65, -13.0)),
                hp("ship.concept.07.karawane", "Utility", 2, (-8.5, 0.65, 0.5)),
                hp("ship.concept.07.karawane", "Utility", 3, (8.5, 0.65, 0.5)),
                hp("ship.concept.07.karawane", "Utility", 4, (-8.5, 0.65, 14.0)),
                hp("ship.concept.07.karawane", "Utility", 5, (8.5, 0.65, 14.0)),
            ],
            "recesses": [
                t_recess("kar_t0_deck", "ship.concept.07.karawane.T.0", 1.72),
                t_recess("kar_t1_deck", "ship.concept.07.karawane.T.1", 1.72),
                t_recess("kar_t2_port", "ship.concept.07.karawane.T.2", 1.62, target="HULL__CargoPodPort_1"),
                t_recess("kar_t3_stbd", "ship.concept.07.karawane.T.3", 1.62, target="HULL__CargoPodStbd_1"),
            ],
        },
        {
            "asset_id": "ship.concept.08.kontor", "alias": "kontor", "builder": "kontor_08",
            "class_id": "haendler", "class_name": "Händler", "display_name": "Kontor",
            "role_enum": "Trader", "variant": 1, "length": 44.0, "width": 15.0, "height": 10.0,
            "family": "U - Used Universe",
            "summary": "44u Küstenfrachter mit tiefem Arbeitsdeck, schlankem Kranbogen und fließend integrierter Heckbrücke.",
            "counts": {"fixed": 0, "turret": 2, "missile": 0, "utility": 2, "external": 0},
            "budget": [700, 5200],
            "hardpoints": [
                hp("ship.concept.08.kontor", "Turret", 0, (0.0, 6.85, 16.4)),
                hp("ship.concept.08.kontor", "Turret", 1, (0.0, 3.25, -13.5)),
                hp("ship.concept.08.kontor", "Utility", 0, (-5.0, 3.05, -8.5)),
                hp("ship.concept.08.kontor", "Utility", 1, (5.0, 3.05, -8.5)),
            ],
            "recesses": [
                t_recess("kon_t0_deck", "ship.concept.08.kontor.T.0", 1.50),
                t_recess("kon_t1_bow", "ship.concept.08.kontor.T.1", 1.50),
            ],
        },
        {
            "asset_id": "ship.concept.09.kurier", "alias": "kurier", "builder": "kurier_09",
            "class_id": "haendler", "class_name": "Händler", "display_name": "Kurier",
            "role_enum": "Trader", "variant": 2, "length": 28.0, "width": 9.0, "height": 6.0,
            "family": "G - Gleitform",
            "summary": "28u Hochgeschwindigkeits-Kuriergleiter mit großen Gondeln, flachem Landebauch und dorsalem Tresor-Fach.",
            "counts": {"fixed": 0, "turret": 1, "missile": 0, "utility": 1, "external": 0},
            "budget": [500, 3500],
            "hardpoints": [
                hp("ship.concept.09.kurier", "Turret", 0, (0.0, 1.40, 4.2)),
                hp("ship.concept.09.kurier", "Utility", 0, (0.0, 1.72, 9.2), note="dorsal_aft_vault_bay_landing_safe"),
            ],
            "recesses": [
                t_recess("kur_t0_deck", "ship.concept.09.kurier.T.0", 1.08, depth=0.52),
            ],
        },
    ],
    "survey_ships": [
        {
            "asset_id": "ship.concept.10.vermessungsstern", "alias": "vermessungsstern", "builder": "vermessungsstern_10",
            "class_id": "schuerfschiff", "class_name": "Schürfschiff", "display_name": "Vermessungsstern",
            "role_enum": "Survey", "variant": 0, "length": 46.0, "width": 16.0, "height": 9.0,
            "family": "G - Gleitform",
            "summary": "46u asymmetrisches Kartografieschiff mit dorsalem Sensor-Querbalken und Messringen.",
            "counts": {"fixed": 0, "turret": 2, "missile": 0, "utility": 4, "external": 0},
            "budget": [700, 5600],
            "hardpoints": [
                hp("ship.concept.10.vermessungsstern", "Turret", 0, (0.0, 2.72, 14.5)),
                hp("ship.concept.10.vermessungsstern", "Turret", 1, (0.0, 2.35, -17.4)),
                hp("ship.concept.10.vermessungsstern", "Utility", 0, (-5.3, 1.40, -12.5)),
                hp("ship.concept.10.vermessungsstern", "Utility", 1, (5.3, 1.40, -12.5)),
                hp("ship.concept.10.vermessungsstern", "Utility", 2, (-5.0, 5.15, 4.3)),
                hp("ship.concept.10.vermessungsstern", "Utility", 3, (5.0, 5.15, 4.3)),
            ],
            "recesses": [
                t_recess("verm_t0_deck", "ship.concept.10.vermessungsstern.T.0", 1.44),
                t_recess("verm_t1_bow", "ship.concept.10.vermessungsstern.T.1", 1.44),
            ],
        },
        {
            "asset_id": "ship.concept.12.gassammler", "alias": "gassammler", "builder": "gassammler_12",
            "class_id": "schuerfschiff", "class_name": "Schürfschiff", "display_name": "Gassammler",
            "role_enum": "Survey", "variant": 2, "length": 48.0, "width": 17.0, "height": 12.0,
            "family": "G - Gleitform",
            "summary": "48u Ram-Scoop-Schlepper mit Verdichterringen, drei Drucktanks und flacher Lande-Unterseite.",
            "counts": {"fixed": 0, "turret": 2, "missile": 0, "utility": 3, "external": 0},
            "budget": [700, 6000],
            "hardpoints": [
                hp("ship.concept.12.gassammler", "Turret", 0, (0.0, 5.25, 21.0)),
                hp("ship.concept.12.gassammler", "Turret", 1, (0.0, 4.38, -16.4)),
                hp("ship.concept.12.gassammler", "Utility", 0, (-6.2, 1.1, -21.5)),
                hp("ship.concept.12.gassammler", "Utility", 1, (6.2, 1.1, -21.5)),
                hp("ship.concept.12.gassammler", "Utility", 2, (0.0, 4.15, -21.0), note="dorsal_scoop_collar_landing_safe"),
            ],
            "recesses": [
                t_recess("gas_t0_deck", "ship.concept.12.gassammler.T.0", 1.58),
                t_recess("gas_t1_bow", "ship.concept.12.gassammler.T.1", 1.58),
            ],
        },
    ],
    "multirole_ships": [
        {
            "asset_id": "ship.concept.13.wechselwerk", "alias": "wechselwerk", "builder": "wechselwerk_13",
            "class_id": "multiklass", "class_name": "Multiklass", "display_name": "Wechselwerk",
            "role_enum": "Multirole", "variant": 0, "length": 40.0, "width": 14.0, "height": 8.0,
            "family": "B - Bogenpanzer",
            "summary": "40u Doppel-Holm-Kampfrahmen mit integrierter Brücke und vier versenkten Wechselbuchsen.",
            "counts": {"fixed": 0, "turret": 0, "missile": 0, "utility": 0, "external": 4},
            "budget": [600, 5400],
            "hardpoints": [
                hp("ship.concept.13.wechselwerk", "External", 0, (-8.5, 2.76, -7.5), alt=["Fixed", "Turret"]),
                hp("ship.concept.13.wechselwerk", "External", 1, (8.5, 2.76, -7.5), alt=["Fixed", "Turret"]),
                hp("ship.concept.13.wechselwerk", "External", 2, (-8.5, 2.76, 8.5), alt=["Fixed", "Turret"]),
                hp("ship.concept.13.wechselwerk", "External", 3, (8.5, 2.76, 8.5), alt=["Fixed", "Turret"]),
            ],
            "recesses": [
                t_recess("wech_e0", "ship.concept.13.wechselwerk.E.0", 1.45, target="HULL__SponsonPort"),
                t_recess("wech_e1", "ship.concept.13.wechselwerk.E.1", 1.45, target="HULL__SponsonStbd"),
                t_recess("wech_e2", "ship.concept.13.wechselwerk.E.2", 1.45, target="HULL__SponsonPort"),
                t_recess("wech_e3", "ship.concept.13.wechselwerk.E.3", 1.45, target="HULL__SponsonStbd"),
            ],
        },
        {
            "asset_id": "ship.concept.14.allrounder", "alias": "allrounder", "builder": "allrounder_14",
            "class_id": "multiklass", "class_name": "Multiklass", "display_name": "Allrounder",
            "role_enum": "Multirole", "variant": 1, "length": 44.0, "width": 16.0, "height": 10.0,
            "family": "U - Used Universe",
            "summary": "44u Modul-Frachter mit integrierter Bugbrücke und drei verschiedenfarbigen Kassetten.",
            "counts": {"fixed": 1, "turret": 2, "missile": 0, "utility": 3, "external": 0},
            "budget": [600, 5400],
            "hardpoints": [
                hp("ship.concept.14.allrounder", "Fixed", 0, (0.0, -0.45, -19.2)),
                hp("ship.concept.14.allrounder", "Turret", 0, (0.0, 3.05, 13.5)),
                hp("ship.concept.14.allrounder", "Turret", 1, (0.0, 2.82, -18.0)),
                hp("ship.concept.14.allrounder", "Utility", 0, (-6.9, 2.15, 1.5)),
                hp("ship.concept.14.allrounder", "Utility", 1, (6.9, 2.15, 1.5)),
                hp("ship.concept.14.allrounder", "Utility", 2, (0.0, 4.18, 1.5)),
            ],
            "recesses": [
                t_recess("all_t0_deck", "ship.concept.14.allrounder.T.0", 1.42),
                t_recess("all_t1_bow", "ship.concept.14.allrounder.T.1", 1.42),
            ],
        },
    ],
    "frigates": [
        {
            "asset_id": "ship.concept.15.dauerwache", "alias": "dauerwache", "builder": "dauerwache_15",
            "class_id": "fregatte", "class_name": "Fregatte", "display_name": "Dauerwache",
            "role_enum": "Frigate", "variant": 0, "length": 58.0, "width": 18.0, "height": 10.0,
            "family": "B - Bogenpanzer",
            "summary": "58u Langstrecken-Pfeilfregatte mit integrierter Rückenbrücke, gestuften +Y-Türmen und 3er-Heckantrieb.",
            "counts": {"fixed": 2, "turret": 5, "missile": 0, "utility": 3, "external": 0},
            "budget": [800, 7500],
            "hardpoints": [
                hp("ship.concept.15.dauerwache", "Fixed", 0, (-4.2, -0.35, -19.5)),
                hp("ship.concept.15.dauerwache", "Fixed", 1, (4.2, -0.35, -19.5)),
                hp("ship.concept.15.dauerwache", "Turret", 0, (0.0, 5.32, 4.0)),
                hp("ship.concept.15.dauerwache", "Turret", 1, (0.0, 3.02, 16.5)),
                hp("ship.concept.15.dauerwache", "Turret", 2, (0.0, 3.02, -13.4)),
                hp("ship.concept.15.dauerwache", "Turret", 3, (-10.05, 0.10, -1.5), mount="port"),
                hp("ship.concept.15.dauerwache", "Turret", 4, (10.05, 0.10, -1.5), mount="stbd"),
                hp("ship.concept.15.dauerwache", "Utility", 0, (-7.7, 2.02, 8.2)),
                hp("ship.concept.15.dauerwache", "Utility", 1, (7.7, 2.02, 8.2)),
                hp("ship.concept.15.dauerwache", "Utility", 2, (0.0, 3.05, 22.0), note="dorsal_aft_supply_bay_landing_safe"),
            ],
            "recesses": [
                t_recess("dau_t0_deck", "ship.concept.15.dauerwache.T.0", 1.58),
                t_recess("dau_t1_deck", "ship.concept.15.dauerwache.T.1", 1.58),
                t_recess("dau_t2_bow", "ship.concept.15.dauerwache.T.2", 1.58),
                t_recess("dau_t3_port", "ship.concept.15.dauerwache.T.3", 1.48, target="HULL__SupplySponsonPort"),
                t_recess("dau_t4_stbd", "ship.concept.15.dauerwache.T.4", 1.48, target="HULL__SupplySponsonStbd"),
            ],
        },
        {
            "asset_id": "ship.concept.16.tiefenjaeger", "alias": "tiefenjaeger", "builder": "tiefenjaeger_16",
            "class_id": "fregatte", "class_name": "Fregatte", "display_name": "Tiefenjäger",
            "role_enum": "Frigate", "variant": 1, "length": 56.0, "width": 17.0, "height": 10.0,
            "family": "G - Gleitform",
            "summary": "56u schlanke Jäger-Spindel mit flacher Lande-Unterseite, 90°-Seitenturrets und flachem Sonargrat.",
            "counts": {"fixed": 2, "turret": 4, "missile": 2, "utility": 2, "external": 0},
            "budget": [800, 7200],
            "hardpoints": [
                hp("ship.concept.16.tiefenjaeger", "Fixed", 0, (-2.6, 0.15, -19.5)),
                hp("ship.concept.16.tiefenjaeger", "Fixed", 1, (2.6, 0.15, -19.5)),
                hp("ship.concept.16.tiefenjaeger", "Turret", 0, (0.0, 2.70, 16.5)),
                hp("ship.concept.16.tiefenjaeger", "Turret", 1, (0.0, 2.32, -17.0)),
                hp("ship.concept.16.tiefenjaeger", "Turret", 2, (-8.05, 0.95, 11.0), mount="port"),
                hp("ship.concept.16.tiefenjaeger", "Turret", 3, (8.05, 0.95, 11.0), mount="stbd"),
                hp("ship.concept.16.tiefenjaeger", "Missile", 0, (-5.4, 1.45, 2.5)),
                hp("ship.concept.16.tiefenjaeger", "Missile", 1, (5.4, 1.45, 2.5)),
                hp("ship.concept.16.tiefenjaeger", "Utility", 0, (0.0, 3.58, -2.0), note="dorsal_fwd_sonar_landing_safe"),
                hp("ship.concept.16.tiefenjaeger", "Utility", 1, (0.0, 2.72, 11.2), note="dorsal_aft_sonar_landing_safe"),
            ],
            "recesses": [
                t_recess("tief_t0_deck", "ship.concept.16.tiefenjaeger.T.0", 1.50),
                t_recess("tief_t1_bow", "ship.concept.16.tiefenjaeger.T.1", 1.50),
                t_recess("tief_t2_port", "ship.concept.16.tiefenjaeger.T.2", 1.38, target="HULL__TurretSponsonPort"),
                t_recess("tief_t3_stbd", "ship.concept.16.tiefenjaeger.T.3", 1.38, target="HULL__TurretSponsonStbd"),
            ],
        },
        {
            "asset_id": "ship.concept.17.konvoischild", "alias": "konvoischild", "builder": "konvoischild_17",
            "class_id": "fregatte", "class_name": "Fregatte", "display_name": "Konvoischild",
            "role_enum": "Frigate", "variant": 2, "length": 60.0, "width": 19.0, "height": 11.0,
            "family": "B - Bogenpanzer",
            "summary": "60u Aegis-Eskortfregatte mit Radarpyramide, Vorderdeck-Startern und 90°-Seitensponson-Punktverteidigung.",
            "counts": {"fixed": 0, "turret": 6, "missile": 2, "utility": 2, "external": 0},
            "budget": [800, 7600],
            "hardpoints": [
                hp("ship.concept.17.konvoischild", "Turret", 0, (-9.85, 0.90, 11.2), mount="port"),
                hp("ship.concept.17.konvoischild", "Turret", 1, (9.85, 0.90, 11.2), mount="stbd"),
                hp("ship.concept.17.konvoischild", "Turret", 2, (-9.85, 0.90, 2.4), mount="port"),
                hp("ship.concept.17.konvoischild", "Turret", 3, (9.85, 0.90, 2.4), mount="stbd"),
                hp("ship.concept.17.konvoischild", "Turret", 4, (0.0, 2.75, -20.8)),
                hp("ship.concept.17.konvoischild", "Turret", 5, (0.0, 3.05, 25.4)),
                hp("ship.concept.17.konvoischild", "Missile", 0, (-1.8, 3.45, -12.5)),
                hp("ship.concept.17.konvoischild", "Missile", 1, (1.8, 3.45, -12.5)),
                hp("ship.concept.17.konvoischild", "Utility", 0, (0.0, 9.2, 5.5)),
                hp("ship.concept.17.konvoischild", "Utility", 1, (0.0, 3.08, 21.0)),
            ],
            "recesses": [
                t_recess("konv_t0_port", "ship.concept.17.konvoischild.T.0", 1.56, target="HULL__ShoulderSponsonPort"),
                t_recess("konv_t1_stbd", "ship.concept.17.konvoischild.T.1", 1.56, target="HULL__ShoulderSponsonStbd"),
                t_recess("konv_t2_fwd_port", "ship.concept.17.konvoischild.T.2", 1.56, target="HULL__ShoulderSponsonPort"),
                t_recess("konv_t3_fwd_stbd", "ship.concept.17.konvoischild.T.3", 1.56, target="HULL__ShoulderSponsonStbd"),
                t_recess("konv_t4_bow", "ship.concept.17.konvoischild.T.4", 1.58),
                t_recess("konv_t5_stern", "ship.concept.17.konvoischild.T.5", 1.58),
            ],
        },
    ],
    "corvettes": [
        {
            "asset_id": "ship.concept.18.kuestenschwarm", "alias": "kuestenschwarm", "builder": "kuestenschwarm_18",
            "class_id": "korvette", "class_name": "Korvette", "display_name": "Küstenschwarm",
            "role_enum": "Corvette", "variant": 0, "length": 38.0, "width": 12.0, "height": 7.0,
            "family": "U - Used Universe",
            "summary": "38u Schnellboot-Keil mit integrierter Brücke, 2x2-Raketenkästen und flachem Landebauch.",
            "counts": {"fixed": 0, "turret": 2, "missile": 4, "utility": 1, "external": 0},
            "budget": [600, 4800],
            "hardpoints": [
                hp("ship.concept.18.kuestenschwarm", "Turret", 0, (0.0, 3.82, 9.0)),
                hp("ship.concept.18.kuestenschwarm", "Turret", 1, (0.0, 2.25, -7.8)),
                hp("ship.concept.18.kuestenschwarm", "Missile", 0, (-7.0, 0.72, 0.5)),
                hp("ship.concept.18.kuestenschwarm", "Missile", 1, (7.0, 0.72, 0.5)),
                hp("ship.concept.18.kuestenschwarm", "Missile", 2, (-6.5, 2.28, 4.5)),
                hp("ship.concept.18.kuestenschwarm", "Missile", 3, (6.5, 2.28, 4.5)),
                hp("ship.concept.18.kuestenschwarm", "Utility", 0, (0.0, 2.55, 16.0), note="dorsal_aft_bay_landing_safe"),
            ],
            "recesses": [
                t_recess("ksch_t0_deck", "ship.concept.18.kuestenschwarm.T.0", 1.32),
                t_recess("ksch_t1_bow", "ship.concept.18.kuestenschwarm.T.1", 1.32),
            ],
        },
        {
            "asset_id": "ship.concept.19.kuestenspeer", "alias": "kuestenspeer", "builder": "kuestenspeer_19",
            "class_id": "korvette", "class_name": "Korvette", "display_name": "Küstenspeer",
            "role_enum": "Corvette", "variant": 1, "length": 36.0, "width": 11.0, "height": 7.0,
            "family": "U - Used Universe",
            "summary": "36u schlanker Speer-Keil mit langer Zweisitzer-Canopy, Canards und flachem Landebauch.",
            "counts": {"fixed": 2, "turret": 2, "missile": 0, "utility": 1, "external": 0},
            "budget": [600, 4400],
            "hardpoints": [
                hp("ship.concept.19.kuestenspeer", "Fixed", 0, (-1.7, 0.15, -12.5)),
                hp("ship.concept.19.kuestenspeer", "Fixed", 1, (1.7, 0.15, -12.5)),
                hp("ship.concept.19.kuestenspeer", "Turret", 0, (0.0, 1.75, 4.4)),
                hp("ship.concept.19.kuestenspeer", "Turret", 1, (0.0, 1.75, 13.8)),
                hp("ship.concept.19.kuestenspeer", "Utility", 0, (0.0, 1.75, 9.2), note="dorsal_capacitor_bay_landing_safe"),
            ],
            "recesses": [
                t_recess("kspr_t0_deck", "ship.concept.19.kuestenspeer.T.0", 1.22, depth=0.58),
                t_recess("kspr_t1_aft", "ship.concept.19.kuestenspeer.T.1", 1.22, depth=0.58),
            ],
        },
        {
            "asset_id": "ship.concept.20.tarnessel", "alias": "tarnessel", "builder": "tarnessel_20",
            "class_id": "korvette", "class_name": "Korvette", "display_name": "Tarnessel",
            "role_enum": "Corvette", "variant": 2, "length": 37.0, "width": 12.0, "height": 6.0,
            "family": "G - Gleitform",
            "summary": "37u facettiertes Stealth-Dreieck mit geschichteten Panzerplatten und versenktem Turm.",
            "counts": {"fixed": 1, "turret": 2, "missile": 0, "utility": 2, "external": 0},
            "budget": [500, 4200],
            "hardpoints": [
                hp("ship.concept.20.tarnessel", "Fixed", 0, (0.0, 0.05, -16.0)),
                hp("ship.concept.20.tarnessel", "Turret", 0, (0.0, 1.62, 4.0)),
                hp("ship.concept.20.tarnessel", "Turret", 1, (0.0, 1.60, 13.0)),
                hp("ship.concept.20.tarnessel", "Utility", 0, (-6.8, 1.58, 8.2)),
                hp("ship.concept.20.tarnessel", "Utility", 1, (6.8, 1.58, 8.2)),
            ],
            "recesses": [
                t_recess("tarn_t0_deck", "ship.concept.20.tarnessel.T.0", 1.22, depth=0.58),
                t_recess("tarn_t1_aft", "ship.concept.20.tarnessel.T.1", 1.22, depth=0.58),
            ],
        },
    ],
    "gunboats": [
        {
            "asset_id": "ship.concept.21.glaskanne", "alias": "glaskanne", "builder": "glaskanne_21",
            "class_id": "kanonenboot", "class_name": "Kanonenboot", "display_name": "Glaskanne",
            "role_enum": "Gunboat", "variant": 0, "length": 34.0, "width": 13.0, "height": 7.0,
            "family": "B - Bogenpanzer",
            "summary": "34u Doppel-Holm-Waffenrahmen um minimalen Kern mit großen Lamellen-Radiatorflügeln.",
            "counts": {"fixed": 4, "turret": 1, "missile": 2, "utility": 0, "external": 0},
            "budget": [600, 5200],
            "hardpoints": [
                hp("ship.concept.21.glaskanne", "Fixed", 0, (-4.4, -0.1, -16.2)),
                hp("ship.concept.21.glaskanne", "Fixed", 1, (4.4, -0.1, -16.2)),
                hp("ship.concept.21.glaskanne", "Fixed", 2, (-4.8, 1.38, -10.5)),
                hp("ship.concept.21.glaskanne", "Fixed", 3, (4.8, 1.38, -10.5)),
                hp("ship.concept.21.glaskanne", "Turret", 0, (0.0, 1.55, 6.2)),
                hp("ship.concept.21.glaskanne", "Missile", 0, (-6.8, 0.38, 3.5)),
                hp("ship.concept.21.glaskanne", "Missile", 1, (6.8, 0.38, 3.5)),
            ],
            "recesses": [
                t_recess("glas_t0_deck", "ship.concept.21.glaskanne.T.0", 1.24, depth=0.58),
            ],
        },
        {
            "asset_id": "ship.concept.22.salve", "alias": "salve", "builder": "salve_22",
            "class_id": "kanonenboot", "class_name": "Kanonenboot", "display_name": "Salve",
            "role_enum": "Gunboat", "variant": 1, "length": 32.0, "width": 12.0, "height": 6.0,
            "family": "B - Bogenpanzer",
            "summary": "32u fächerförmige Raketenbatterie mit integrierter Brücke und 3x2 gestaffelten Schulterbuchten.",
            "counts": {"fixed": 0, "turret": 1, "missile": 6, "utility": 0, "external": 0},
            "budget": [600, 5000],
            "hardpoints": [
                hp("ship.concept.22.salve", "Turret", 0, (0.0, 1.92, 10.2)),
                hp("ship.concept.22.salve", "Missile", 0, (-7.85, 0.95, -0.5)),
                hp("ship.concept.22.salve", "Missile", 1, (7.85, 0.95, -0.5)),
                hp("ship.concept.22.salve", "Missile", 2, (-8.85, 1.58, 3.2)),
                hp("ship.concept.22.salve", "Missile", 3, (8.85, 1.58, 3.2)),
                hp("ship.concept.22.salve", "Missile", 4, (-9.35, 2.18, 6.9)),
                hp("ship.concept.22.salve", "Missile", 5, (9.35, 2.18, 6.9)),
            ],
            "recesses": [
                t_recess("salv_t0_deck", "ship.concept.22.salve.T.0", 1.22, depth=0.58),
            ],
        },
    ],
    "tankers": [
        {
            "asset_id": "ship.concept.23.aussenpostentank", "alias": "aussenpostentank", "builder": "aussenpostentank_23",
            "class_id": "tankschiff", "class_name": "Tankschiff", "display_name": "Außenpostentank",
            "role_enum": "Tanker", "variant": 0, "length": 64.0, "width": 22.0, "height": 15.0,
            "family": "U - Used Universe",
            "summary": "64u Depot-Tanker mit Tri-Barrel-Großtank-Cluster, Querspanten und integrierten Schutzschilden.",
            "counts": {"fixed": 0, "turret": 3, "missile": 0, "utility": 6, "external": 0},
            "budget": [900, 8000],
            "hardpoints": [
                hp("ship.concept.23.aussenpostentank", "Turret", 0, (-12.20, 2.15, 0.5), mount="port"),
                hp("ship.concept.23.aussenpostentank", "Turret", 1, (12.20, 2.15, 0.5), mount="stbd"),
                hp("ship.concept.23.aussenpostentank", "Turret", 2, (0.0, 9.22, 0.5)),
                hp("ship.concept.23.aussenpostentank", "Utility", 0, (-10.1, 1.2, -11.0)),
                hp("ship.concept.23.aussenpostentank", "Utility", 1, (10.1, 1.2, -11.0)),
                hp("ship.concept.23.aussenpostentank", "Utility", 2, (-10.1, 1.2, 0.0)),
                hp("ship.concept.23.aussenpostentank", "Utility", 3, (10.1, 1.2, 0.0)),
                hp("ship.concept.23.aussenpostentank", "Utility", 4, (-10.1, 1.2, 11.0)),
                hp("ship.concept.23.aussenpostentank", "Utility", 5, (10.1, 1.2, 11.0)),
            ],
            "recesses": [
                t_recess("auss_t0_port", "ship.concept.23.aussenpostentank.T.0", 1.56, target="HULL__ArmoredPipeCasingPort"),
                t_recess("auss_t1_stbd", "ship.concept.23.aussenpostentank.T.1", 1.56, target="HULL__ArmoredPipeCasingStbd"),
                t_recess("auss_t2_shroud", "ship.concept.23.aussenpostentank.T.2", 1.68, target="HULL__TopTankShroud"),
            ],
        },
        {
            "asset_id": "ship.concept.24.tanker", "alias": "tanker", "builder": "tanker_24",
            "class_id": "tankschiff", "class_name": "Tankschiff", "display_name": "Tanker",
            "role_enum": "Tanker", "variant": 1, "length": 58.0, "width": 20.0, "height": 14.0,
            "family": "B - Bogenpanzer",
            "summary": "58u Flotten-Versorger mit integrierter Bugbrücke, Pfeil-Wirbelsäule, zwei Tankröhren und 90°-Seitenturrets.",
            "counts": {"fixed": 0, "turret": 4, "missile": 0, "utility": 4, "external": 0},
            "budget": [800, 7400],
            "hardpoints": [
                hp("ship.concept.24.tanker", "Turret", 0, (0.0, 4.40, -15.8)),
                hp("ship.concept.24.tanker", "Turret", 1, (0.0, 4.25, 22.8)),
                hp("ship.concept.24.tanker", "Turret", 2, (-9.95, 0.12, 0.5), mount="port"),
                hp("ship.concept.24.tanker", "Turret", 3, (9.95, 0.12, 0.5), mount="stbd"),
                hp("ship.concept.24.tanker", "Utility", 0, (-8.6, 1.88, -3.5)),
                hp("ship.concept.24.tanker", "Utility", 1, (8.6, 1.88, -3.5)),
                hp("ship.concept.24.tanker", "Utility", 2, (-8.6, 1.88, 4.5)),
                hp("ship.concept.24.tanker", "Utility", 3, (8.6, 1.88, 4.5)),
            ],
            "recesses": [
                t_recess("tank_t0_deck", "ship.concept.24.tanker.T.0", 1.65),
                t_recess("tank_t1_deck", "ship.concept.24.tanker.T.1", 1.65),
                t_recess("tank_t2_port", "ship.concept.24.tanker.T.2", 1.48, target="HULL__TransferShoulderPort"),
                t_recess("tank_t3_stbd", "ship.concept.24.tanker.T.3", 1.48, target="HULL__TransferShoulderStbd"),
            ],
        },
    ],
    "carriers": [
        {
            "asset_id": "ship.concept.25.kronentraeger", "alias": "kronentraeger", "builder": "kronentraeger_25",
            "class_id": "traeger", "class_name": "Träger", "display_name": "Kronenträger",
            "role_enum": "Carrier", "variant": 0, "length": 84.0, "width": 30.0, "height": 14.0,
            "family": "B - Bogenpanzer", "debug_direction": "mixed(-Z/+Z)",
            "summary": "84u Flugdeck-Träger mit komplett freiem Pfeil-Oberdeck, 8x 90°-Seitenturrets, seitlichen Rettungskapseln und Heck-Hangars.",
            "counts": {"fixed": 0, "turret": 8, "missile": 0, "utility": 8, "external": 0},
            "budget": [1000, 11800],
            "hardpoints": [
                hp("ship.concept.25.kronentraeger", "Turret", 0, (-14.75, 1.75, -20.0), mount="port"),
                hp("ship.concept.25.kronentraeger", "Turret", 1, (14.75, 1.75, -20.0), mount="stbd"),
                hp("ship.concept.25.kronentraeger", "Turret", 2, (-15.75, 1.75, 27.5), mount="port"),
                hp("ship.concept.25.kronentraeger", "Turret", 3, (15.75, 1.75, 27.5), mount="stbd"),
                hp("ship.concept.25.kronentraeger", "Turret", 4, (-16.55, 1.75, -5.0), mount="port"),
                hp("ship.concept.25.kronentraeger", "Turret", 5, (16.55, 1.75, -5.0), mount="stbd"),
                hp("ship.concept.25.kronentraeger", "Turret", 6, (-16.55, 1.75, 11.5), mount="port"),
                hp("ship.concept.25.kronentraeger", "Turret", 7, (16.55, 1.75, 11.5), mount="stbd"),
                hp("ship.concept.25.kronentraeger", "Utility", 0, (-5.2, 0.8, 41.8), direction=[0.0, 0.0, 1.0], note="stern_hangar_port"),
                hp("ship.concept.25.kronentraeger", "Utility", 1, (5.2, 0.8, 41.8), direction=[0.0, 0.0, 1.0], note="stern_hangar_stbd"),
                hp("ship.concept.25.kronentraeger", "Utility", 2, (-14.0, 1.4, -10.0)),
                hp("ship.concept.25.kronentraeger", "Utility", 3, (14.0, 1.4, -10.0)),
                hp("ship.concept.25.kronentraeger", "Utility", 4, (-14.0, 1.4, 4.0)),
                hp("ship.concept.25.kronentraeger", "Utility", 5, (14.0, 1.4, 4.0)),
                hp("ship.concept.25.kronentraeger", "Utility", 6, (-14.0, 1.4, 18.0)),
                hp("ship.concept.25.kronentraeger", "Utility", 7, (14.0, 1.4, 18.0)),
            ],
            "recesses": [
                t_recess("kron_t0", "ship.concept.25.kronentraeger.T.0", 1.56, target="HULL__SponsonFwdPort"),
                t_recess("kron_t1", "ship.concept.25.kronentraeger.T.1", 1.56, target="HULL__SponsonFwdStbd"),
                t_recess("kron_t2", "ship.concept.25.kronentraeger.T.2", 1.56, target="HULL__SponsonAftPort"),
                t_recess("kron_t3", "ship.concept.25.kronentraeger.T.3", 1.56, target="HULL__SponsonAftStbd"),
                t_recess("kron_t4", "ship.concept.25.kronentraeger.T.4", 1.56, target="HULL__SponsonMidFwdPort"),
                t_recess("kron_t5", "ship.concept.25.kronentraeger.T.5", 1.56, target="HULL__SponsonMidFwdStbd"),
                t_recess("kron_t6", "ship.concept.25.kronentraeger.T.6", 1.56, target="HULL__SponsonMidAftPort"),
                t_recess("kron_t7", "ship.concept.25.kronentraeger.T.7", 1.56, target="HULL__SponsonMidAftStbd"),
            ],
        },
        {
            "asset_id": "ship.concept.26.landungsfalke", "alias": "landungsfalke", "builder": "landungsfalke_26",
            "class_id": "traeger", "class_name": "Träger", "display_name": "Landungsfalke",
            "role_enum": "Carrier", "variant": 1, "length": 76.0, "width": 28.0, "height": 15.0,
            "family": "B - Bogenpanzer",
            "summary": "76u Sturm-Dockträger mit Bug-Sturmschleuse, 4x 90°-Seitenturrets für Landeschutz und 6x seitlichen Rettungskapseln.",
            "counts": {"fixed": 0, "turret": 6, "missile": 0, "utility": 6, "external": 0},
            "budget": [900, 11200],
            "hardpoints": [
                hp("ship.concept.26.landungsfalke", "Turret", 0, (0.0, 6.18, -24.0)),
                hp("ship.concept.26.landungsfalke", "Turret", 1, (0.0, 6.32, 31.8)),
                hp("ship.concept.26.landungsfalke", "Turret", 2, (-14.45, -0.15, -12.0), mount="port"),
                hp("ship.concept.26.landungsfalke", "Turret", 3, (14.45, -0.15, -12.0), mount="stbd"),
                hp("ship.concept.26.landungsfalke", "Turret", 4, (-14.45, -0.15, 10.0), mount="port"),
                hp("ship.concept.26.landungsfalke", "Turret", 5, (14.45, -0.15, 10.0), mount="stbd"),
                hp("ship.concept.26.landungsfalke", "Utility", 0, (-3.5, 0.8, -38.5)),
                hp("ship.concept.26.landungsfalke", "Utility", 1, (3.5, 0.8, -38.5)),
                hp("ship.concept.26.landungsfalke", "Utility", 2, (-12.8, 2.98, -8.0)),
                hp("ship.concept.26.landungsfalke", "Utility", 3, (12.8, 2.98, -8.0)),
                hp("ship.concept.26.landungsfalke", "Utility", 4, (-12.8, 2.98, 10.0)),
                hp("ship.concept.26.landungsfalke", "Utility", 5, (12.8, 2.98, 10.0)),
            ],
            "recesses": [
                t_recess("land_t0_deck", "ship.concept.26.landungsfalke.T.0", 1.85),
                t_recess("land_t1_deck", "ship.concept.26.landungsfalke.T.1", 1.85),
                t_recess("land_t2_port", "ship.concept.26.landungsfalke.T.2", 1.65, target="HULL__DropSponsonPort"),
                t_recess("land_t3_stbd", "ship.concept.26.landungsfalke.T.3", 1.65, target="HULL__DropSponsonStbd"),
                t_recess("land_t4_port", "ship.concept.26.landungsfalke.T.4", 1.65, target="HULL__DropSponsonPort"),
                t_recess("land_t5_stbd", "ship.concept.26.landungsfalke.T.5", 1.65, target="HULL__DropSponsonStbd"),
            ],
        },
    ],
    "destroyers": [
        {
            "asset_id": "ship.concept.27.luftschild", "alias": "luftschild", "builder": "luftschild_27",
            "class_id": "zerstoerer", "class_name": "Zerstörer", "display_name": "Luftschild",
            "role_enum": "Destroyer", "variant": 0, "length": 72.0, "width": 22.0, "height": 12.0,
            "family": "G - Gleitform",
            "summary": "72u Flächen-Luftabwehr-Zerstörer mit flachem Phased-Array-Radar, 4x +Y + 4x 90°-Seitenturrets und seitlichen Rettungskapseln.",
            "counts": {"fixed": 2, "turret": 8, "missile": 4, "utility": 2, "external": 0},
            "budget": [900, 10600],
            "hardpoints": [
                hp("ship.concept.27.luftschild", "Fixed", 0, (-5.2, 0.35, -26.5)),
                hp("ship.concept.27.luftschild", "Fixed", 1, (5.2, 0.35, -26.5)),
                hp("ship.concept.27.luftschild", "Turret", 0, (0.0, 3.70, -4.8)),
                hp("ship.concept.27.luftschild", "Turret", 1, (0.0, 3.45, 23.5)),
                hp("ship.concept.27.luftschild", "Turret", 2, (-5.4, 3.70, -12.5)),
                hp("ship.concept.27.luftschild", "Turret", 3, (5.4, 3.70, -12.5)),
                hp("ship.concept.27.luftschild", "Turret", 4, (-11.15, 0.15, 4.0), mount="port"),
                hp("ship.concept.27.luftschild", "Turret", 5, (11.15, 0.15, 4.0), mount="stbd"),
                hp("ship.concept.27.luftschild", "Turret", 6, (-11.15, 0.15, 16.0), mount="port"),
                hp("ship.concept.27.luftschild", "Turret", 7, (11.15, 0.15, 16.0), mount="stbd"),
                hp("ship.concept.27.luftschild", "Missile", 0, (-2.2, 3.85, -19.5)),
                hp("ship.concept.27.luftschild", "Missile", 1, (2.2, 3.85, -19.5)),
                hp("ship.concept.27.luftschild", "Missile", 2, (-2.2, 3.85, -12.5)),
                hp("ship.concept.27.luftschild", "Missile", 3, (2.2, 3.85, -12.5)),
                hp("ship.concept.27.luftschild", "Utility", 0, (0.0, 8.65, 7.0)),
                hp("ship.concept.27.luftschild", "Utility", 1, (0.0, 3.48, 29.0)),
            ],
            "recesses": [
                t_recess("luft_t0_deck", "ship.concept.27.luftschild.T.0", 1.76),
                t_recess("luft_t1_deck", "ship.concept.27.luftschild.T.1", 1.76),
                t_recess("luft_t2_fwd_port", "ship.concept.27.luftschild.T.2", 1.68),
                t_recess("luft_t3_fwd_stbd", "ship.concept.27.luftschild.T.3", 1.68),
                t_recess("luft_t4_mid_port", "ship.concept.27.luftschild.T.4", 1.56, target="HULL__FlankStrakePort"),
                t_recess("luft_t5_mid_stbd", "ship.concept.27.luftschild.T.5", 1.56, target="HULL__FlankStrakeStbd"),
                t_recess("luft_t6_aft_port", "ship.concept.27.luftschild.T.6", 1.56, target="HULL__FlankStrakePort"),
                t_recess("luft_t7_aft_stbd", "ship.concept.27.luftschild.T.7", 1.56, target="HULL__FlankStrakeStbd"),
            ],
        },
        {
            "asset_id": "ship.concept.28.sturmgeleit", "alias": "sturmgeleit", "builder": "sturmgeleit_28",
            "class_id": "zerstoerer", "class_name": "Zerstörer", "display_name": "Sturmgeleit",
            "role_enum": "Destroyer", "variant": 1, "length": 70.0, "width": 21.0, "height": 12.0,
            "family": "B - Bogenpanzer",
            "summary": "70u schwerer Breitkeil-Angreifer mit terrassierten Bug-Batterien, 90°-Mittschiff-Kasematten und seitlichen Rettungskapseln.",
            "counts": {"fixed": 4, "turret": 6, "missile": 2, "utility": 2, "external": 0},
            "budget": [900, 10800],
            "hardpoints": [
                hp("ship.concept.28.sturmgeleit", "Fixed", 0, (-3.4, 2.25, -27.5)),
                hp("ship.concept.28.sturmgeleit", "Fixed", 1, (3.4, 2.25, -27.5)),
                hp("ship.concept.28.sturmgeleit", "Fixed", 2, (-3.4, 3.85, -19.5)),
                hp("ship.concept.28.sturmgeleit", "Fixed", 3, (3.4, 3.85, -19.5)),
                hp("ship.concept.28.sturmgeleit", "Turret", 0, (-7.2, 4.35, 21.8)),
                hp("ship.concept.28.sturmgeleit", "Turret", 1, (7.2, 4.35, 21.8)),
                hp("ship.concept.28.sturmgeleit", "Turret", 2, (-12.05, 0.45, 6.8), mount="port"),
                hp("ship.concept.28.sturmgeleit", "Turret", 3, (12.05, 0.45, 6.8), mount="stbd"),
                hp("ship.concept.28.sturmgeleit", "Turret", 4, (-5.5, 3.75, -14.5)),
                hp("ship.concept.28.sturmgeleit", "Turret", 5, (5.5, 3.75, -14.5)),
                hp("ship.concept.28.sturmgeleit", "Missile", 0, (-10.0, 1.98, -4.0)),
                hp("ship.concept.28.sturmgeleit", "Missile", 1, (10.0, 1.98, -4.0)),
                hp("ship.concept.28.sturmgeleit", "Utility", 0, (0.0, 6.58, 5.2)),
                hp("ship.concept.28.sturmgeleit", "Utility", 1, (0.0, 3.55, 28.0)),
            ],
            "recesses": [
                t_recess("sturm_t0_port", "ship.concept.28.sturmgeleit.T.0", 1.75, target="HULL__AftDeckPort"),
                t_recess("sturm_t1_stbd", "ship.concept.28.sturmgeleit.T.1", 1.75, target="HULL__AftDeckStbd"),
                t_recess("sturm_t2_mid_port", "ship.concept.28.sturmgeleit.T.2", 1.60, target="HULL__MidDeckPort"),
                t_recess("sturm_t3_mid_stbd", "ship.concept.28.sturmgeleit.T.3", 1.60, target="HULL__MidDeckStbd"),
                t_recess("sturm_t4_bow_port", "ship.concept.28.sturmgeleit.T.4", 1.65),
                t_recess("sturm_t5_bow_stbd", "ship.concept.28.sturmgeleit.T.5", 1.65),
            ],
        },
    ],
    "mine_countermeasures": [
        {
            "asset_id": "ship.concept.29.minengeleit", "alias": "minengeleit", "builder": "minengeleit_29",
            "class_id": "minenabwehr", "class_name": "Minenabwehr", "display_name": "Minengeleit",
            "role_enum": "MineCountermeasure", "variant": 0, "length": 54.0, "width": 20.0, "height": 9.0,
            "family": "B - Bogenpanzer",
            "summary": "54u Routen-Räumer mit breitem Bug-Abweiserpflug, 90°-Seitenturrets gegen Unterwasser-/Unterrumpfminen und Rückenbrücke.",
            "counts": {"fixed": 0, "turret": 4, "missile": 0, "utility": 4, "external": 0},
            "budget": [700, 5800],
            "hardpoints": [
                hp("ship.concept.29.minengeleit", "Turret", 0, (0.0, 3.00, -10.0)),
                hp("ship.concept.29.minengeleit", "Turret", 1, (0.0, 4.85, 8.6)),
                hp("ship.concept.29.minengeleit", "Turret", 2, (-10.35, 0.0, 15.5), mount="port"),
                hp("ship.concept.29.minengeleit", "Turret", 3, (10.35, 0.0, 15.5), mount="stbd"),
                hp("ship.concept.29.minengeleit", "Utility", 0, (-9.4, 1.98, -19.5)),
                hp("ship.concept.29.minengeleit", "Utility", 1, (9.4, 1.98, -19.5)),
                hp("ship.concept.29.minengeleit", "Utility", 2, (-8.6, 1.90, 14.5)),
                hp("ship.concept.29.minengeleit", "Utility", 3, (8.6, 1.90, 14.5)),
            ],
            "recesses": [
                t_recess("mgel_t0_deck", "ship.concept.29.minengeleit.T.0", 1.56),
                t_recess("mgel_t1_deck", "ship.concept.29.minengeleit.T.1", 1.56),
                t_recess("mgel_t2_port", "ship.concept.29.minengeleit.T.2", 1.40, target="HULL__SweepShoulderPort"),
                t_recess("mgel_t3_stbd", "ship.concept.29.minengeleit.T.3", 1.40, target="HULL__SweepShoulderStbd"),
            ],
        },
        {
            "asset_id": "ship.concept.30.minenjaeger", "alias": "minenjaeger", "builder": "minenjaeger_30",
            "class_id": "minenabwehr", "class_name": "Minenabwehr", "display_name": "Minenjäger",
            "role_enum": "MineCountermeasure", "variant": 1, "length": 50.0, "width": 18.0, "height": 9.0,
            "family": "G - Gleitform",
            "summary": "50u Präzisions-Katamaran mit Doppelbug-Optik, flacher Lande-Unterseite und integrierter Heckbrücke.",
            "counts": {"fixed": 0, "turret": 2, "missile": 0, "utility": 4, "external": 0},
            "budget": [700, 5400],
            "hardpoints": [
                hp("ship.concept.30.minenjaeger", "Turret", 0, (0.0, 4.30, 15.6)),
                hp("ship.concept.30.minenjaeger", "Turret", 1, (0.0, 2.95, 1.6)),
                hp("ship.concept.30.minenjaeger", "Utility", 0, (0.0, 2.28, -13.5), note="bow_channel_optics_primary"),
                hp("ship.concept.30.minenjaeger", "Utility", 1, (0.0, 2.95, -6.2), note="dorsal_classification_array_landing_safe"),
                hp("ship.concept.30.minenjaeger", "Utility", 2, (-7.4, 1.60, 8.5)),
                hp("ship.concept.30.minenjaeger", "Utility", 3, (7.4, 1.60, 8.5)),
            ],
            "recesses": [
                t_recess("mjag_t0_deck", "ship.concept.30.minenjaeger.T.0", 1.44),
                t_recess("mjag_t1_mid", "ship.concept.30.minenjaeger.T.1", 1.44),
            ],
        },
    ],
}


def main():
    total_jobs = 0
    for group, specs in GROUPS.items():
        gdir = JOBS_ROOT / group
        gdir.mkdir(parents=True, exist_ok=True)
        job_paths = []
        for spec in specs:
            job = make_job(group, spec)
            filename = job.pop("_filename")
            jpath = gdir / filename
            jpath.write_text(json.dumps(job, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
            job_paths.append(jpath.relative_to(ROOT).as_posix())
            total_jobs += 1

            # Emit standalone capsule JSON ONLY for individual Small ships (shared medium/large live in escape_capsules/).
            if caps.CAPSULE_SPECS[spec["asset_id"]]["shared"] is None:
                cjob = make_standalone_capsule_job(group, spec["asset_id"], spec["display_name"])
                cfilename = cjob.pop("_filename")
                cjpath = gdir / cfilename
                cjpath.write_text(json.dumps(cjob, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
                job_paths.append(cjpath.relative_to(ROOT).as_posix())
                total_jobs += 1
        gjson = {
            "group": group,
            "builder_module": f"scripts/blender/jobs/{group}/builders.py",
            "jobs": job_paths,
        }
        (gdir / "group.json").write_text(json.dumps(gjson, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Wrote {len(GROUPS)} group manifests and {total_jobs} job JSONs.")


if __name__ == "__main__":
    main()
