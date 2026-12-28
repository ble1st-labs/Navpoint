"""Stepped ship scale table, Crew capacity & Star-Wars-style multi-pod escape capsule system.

Design rules (design.md §4.7 & docs/escape-capsules.md):
- Every ship always carries enough escape capsule seats for its full MAX CREW!
- Small ships (1.0x, max crew 1-2): 1x individual cockpit escape capsule (`utility.escape_capsule.<ship>`).
- Medium ships (1.6x corvettes/gunboats/13: max crew 8 -> 1x medium pod; 2.2x mid-tier: max crew 16 -> 2x medium pods;
  2.2x shipyards 01-03: max crew 24 -> 3x medium pods):
  Fixed larger multi-tier command bridges (NOT escape pods!) + standardized Star-Wars-style
  conical-octagonal 8-seat escape pods (`utility.escape_capsule.medium`).
- Large & Capital ships (2.6x-2.7x frigates/freighters/tankers/hauler: max crew 16-32 -> 2x large pods = 32 seats;
  3.0x destroyers: max crew 64 -> 4x large pods = 64 seats;
  3.0x carriers: max crew 80 -> 5x-6x large pods = 80-96 seats):
  Fixed larger command bridges / carrier islands + standardized Star-Wars-style heavy 16-seat
  escape lifeboats (`utility.escape_capsule.large`).
"""
from __future__ import annotations

import math

try:
    import components
    import fleet_common as fc
except ModuleNotFoundError:
    components = None
    fc = None

LODS = ("LOD0", "LOD1", "LOD2")

# Mount-orientation presets for escape capsule bays (all keep canonical -Z forward!):
# - dorsal: +Y outward (identity)
# - port:   -X outward (+90° around Z)
# - stbd:   +X outward (-90° around Z)
_S45 = round(math.sin(math.pi * 0.25), 8)
BAY_ORIENTATIONS: dict[str, dict] = {
    "dorsal": {
        "rotation_xyzw": [0.0, 0.0, 0.0, 1.0],
        "separation_direction": [0.0, 1.0, 0.0],
        "z_angle": 0.0,
    },
    "port": {
        "rotation_xyzw": [0.0, 0.0, _S45, _S45],
        "separation_direction": [-1.0, 0.0, 0.0],
        "z_angle": math.pi * 0.5,
    },
    "stbd": {
        "rotation_xyzw": [0.0, 0.0, -_S45, _S45],
        "separation_direction": [1.0, 0.0, 0.0],
        "z_angle": -math.pi * 0.5,
    },
}

SHIP_SCALE: dict[str, float] = {
    # Small (1.0x): 22-33u
    "ship.m2.standard": 1.0,
    "ship.concept.04.sturmpfeil": 1.0,
    "ship.concept.05.pfeil": 1.0,
    "ship.concept.06.spaehpfeil": 1.0,
    "ship.concept.09.kurier": 1.0,
    # Corvettes / Gunboats / Multirole frame (1.46x-1.8x): 58-68u
    "ship.concept.13.wechselwerk": 1.46,
    "ship.concept.18.kuestenschwarm": 1.6,
    "ship.concept.19.kuestenspeer": 1.6,
    "ship.concept.20.tarnessel": 1.6,
    "ship.concept.21.glaskanne": 1.8,
    "ship.concept.22.salve": 1.6,
    # Medium work / survey / miner / MCM / construction ships (2.2x): 97-123u
    "ship.concept.01.werft": 2.125,
    "ship.concept.02.reparaturwerft": 2.2,
    "ship.concept.03.bergungswerft": 2.19,
    "ship.concept.08.kontor": 2.2,
    "ship.concept.10.vermessungsstern": 2.2,
    "ship.concept.11.schuerfer": 2.2,
    "ship.concept.12.gassammler": 2.2,
    "ship.concept.14.allrounder": 2.2,
    "ship.concept.29.minengeleit": 2.2,
    "ship.concept.30.minenjaeger": 2.2,
    # Large Frigates / Heavy Freighters / Tankers / Hauler (2.6x-2.7x): 151-178u
    "ship.m2.hauler": 2.6,
    "ship.concept.07.karawane": 2.7,
    "ship.concept.15.dauerwache": 2.7,
    "ship.concept.16.tiefenjaeger": 2.7,
    "ship.concept.17.konvoischild": 2.7,
    "ship.concept.23.aussenpostentank": 2.62,
    "ship.concept.24.tanker": 2.7,
    # Capital Destroyers & Carriers (2.94x-3.3x): 254-264u (destroyers/carriers are clearly longer than 166-191u frigates)
    "ship.concept.25.kronentraeger": 2.94,
    "ship.concept.26.landungsfalke": 3.19,
    "ship.concept.27.luftschild": 3.3,
    "ship.concept.28.sturmgeleit": 3.3,
}

# Two standardized Star-Wars-style conical-octagonal escape pod assets (1:1 world size!).
SHARED_CAPSULES: dict[str, dict] = {
    "medium": {
        "short": "medium",
        "asset_id": "utility.escape_capsule.medium",
        "interface_id": "EscapeCapsuleMedium.Interface.V1",
        "style": "sw_medium",
        "seats": 8,
        "scale": (1.42, 1.38, 1.48),  # ~6.2u L x 3.6u W x 2.3u H
        "body_mat": "pearl",
        "trim_mat": "steel",
        "collar_mat": "hazard",
        "travel": 12.0,
    },
    "large": {
        "short": "large",
        "asset_id": "utility.escape_capsule.large",
        "interface_id": "EscapeCapsuleLarge.Interface.V1",
        "style": "sw_large",
        "seats": 16,
        "scale": (2.05, 1.92, 2.15),  # ~9.1u L x 5.2u W x 3.2u H
        "body_mat": "pearl",
        "trim_mat": "dark_steel",
        "collar_mat": "hazard",
        "travel": 16.0,
    },
}


def ship_scale(asset_id: str) -> float:
    return float(SHIP_SCALE.get(asset_id, 1.0))


def socket_mult_for(asset_id: str) -> float:
    s = ship_scale(asset_id)
    return round(1.0 + 0.40 * max(0.0, s - 1.0), 3)


def _sc_pos(aid: str, x: float, y: float, z: float) -> tuple[float, float, float]:
    s = ship_scale(aid)
    return (round(x * s, 3), round(y * s, 3), round(z * s, 3))


def _shared_entry(aid: str, tier: str, max_crew: int, unscaled_bays: list[tuple], military: bool = False) -> dict:
    """Create a multi-pod shared capsule entry verifying total seats >= max_crew.

    Each item in `unscaled_bays` is `(ux, uy, uz)` (dorsal on HULL__MainBody),
    `(ux, uy, uz, target)` (dorsal on explicit target), or
    `(ux, uy, uz, target, orientation)` with `orientation` in `("dorsal", "port", "stbd")`.
    When `military=True`, integrated warship pods use a darker armored finish (`dark_steel`).
    """
    base = SHARED_CAPSULES[tier]
    bays = []
    for item in unscaled_bays:
        if len(item) == 3:
            ux, uy, uz = item
            target = "HULL__MainBody"
            orient_key = "dorsal"
        elif len(item) == 4:
            ux, uy, uz, target = item
            orient_key = "dorsal"
        else:
            ux, uy, uz, target, orient_key = item
        orient = BAY_ORIENTATIONS[orient_key]
        bays.append({
            "origin": _sc_pos(aid, ux, uy, uz),
            "recess_target": target,
            "orientation": orient_key,
            "rotation_xyzw": list(orient["rotation_xyzw"]),
            "separation_direction": list(orient["separation_direction"]),
            "z_angle": float(orient["z_angle"]),
        })
    total_seats = len(bays) * base["seats"]
    assert total_seats >= max_crew, f"{aid}: pod capacity {total_seats} < max_crew {max_crew}"
    body_mat = "dark_steel" if military else base["body_mat"]
    trim_mat = "steel" if military else base["trim_mat"]
    return {
        "short": base["short"],
        "shared": tier,
        "military": military,
        "standalone_asset_id": base["asset_id"],
        "interface_id": base["interface_id"],
        "style": base["style"],
        "seats_per_pod": base["seats"],
        "pod_count": len(bays),
        "total_seats": total_seats,
        "max_crew": max_crew,
        "bays": bays,
        "origin": bays[0]["origin"],
        "scale": base["scale"],
        "body_mat": body_mat,
        "trim_mat": trim_mat,
        "collar_mat": base["collar_mat"],
        "travel": base["travel"],
    }


def _small_entry(aid: str, short: str, iface: str, style: str, origin, scale, body_mat, trim_mat, collar_mat, max_crew=2) -> dict:
    orient = BAY_ORIENTATIONS["dorsal"]
    return {
        "short": short,
        "shared": None,
        "military": False,
        "standalone_asset_id": f"utility.escape_capsule.{short}",
        "interface_id": iface,
        "style": style,
        "seats_per_pod": 2,
        "pod_count": 1,
        "total_seats": 2,
        "max_crew": max_crew,
        "bays": [{
            "origin": origin,
            "recess_target": "HULL__MainBody",
            "orientation": "dorsal",
            "rotation_xyzw": list(orient["rotation_xyzw"]),
            "separation_direction": list(orient["separation_direction"]),
            "z_angle": 0.0,
        }],
        "origin": origin,
        "scale": scale,
        "body_mat": body_mat,
        "trim_mat": trim_mat,
        "collar_mat": collar_mat,
        "travel": 6.0,
    }


# Per-ship capsule attachment table (all 32 ships outside scout_capsule):
# Always pod_count * seats_per_pod >= max_crew!
CAPSULE_SPECS: dict[str, dict] = {
    # --- SMALL (1.0x, max_crew 1-2): 1x individual cockpit/pressure pod (2 seats) ---
    "ship.m2.standard": _small_entry("ship.m2.standard", "standard", "StandardBridgeCapsule.Interface.V1", "armor_hatch", (0.0, 2.38, -1.6), (0.88, 0.85, 0.88), "dark_steel", "olive", "red", max_crew=2),
    "ship.concept.04.sturmpfeil": _small_entry("ship.concept.04.sturmpfeil", "sturmpfeil", "SturmpfeilCockpit.Interface.V1", "cockpit", (0.0, 1.38, -2.2), (0.95, 0.95, 1.05), "olive", "steel", "red", max_crew=2),
    "ship.concept.05.pfeil": _small_entry("ship.concept.05.pfeil", "pfeil", "PfeilCockpit.Interface.V1", "cockpit", (0.0, 1.12, -2.1), (0.84, 0.88, 1.00), "pearl", "utility", "hazard", max_crew=1),
    "ship.concept.06.spaehpfeil": _small_entry("ship.concept.06.spaehpfeil", "spaehpfeil", "SpaehpfeilCockpit.Interface.V1", "cockpit", (0.0, 1.50, -2.0), (0.92, 0.90, 1.06), "pearl", "violet", "emerald", max_crew=1),
    "ship.concept.09.kurier": _small_entry("ship.concept.09.kurier", "kurier", "KurierCockpit.Interface.V1", "cockpit", (0.0, 1.38, -3.4), (0.92, 0.88, 1.12), "pearl", "violet", "emerald", max_crew=2),

    # --- CORVETTES / GUNBOATS / 13 (1.6x, max_crew 8): 1x dark military medium pod (8 seats) ---
    "ship.concept.13.wechselwerk": _shared_entry("ship.concept.13.wechselwerk", "medium", 8, [(0.0, 3.12, -2.5)], military=True),
    "ship.concept.18.kuestenschwarm": _shared_entry("ship.concept.18.kuestenschwarm", "medium", 8, [(0.0, 3.82, 5.0)], military=True),
    "ship.concept.19.kuestenspeer": _shared_entry("ship.concept.19.kuestenspeer", "medium", 8, [(0.0, 1.76, -0.6)], military=True),
    "ship.concept.20.tarnessel": _shared_entry("ship.concept.20.tarnessel", "medium", 8, [(0.0, 1.60, 8.6)], military=True),
    "ship.concept.21.glaskanne": _shared_entry("ship.concept.21.glaskanne", "medium", 8, [(0.0, 1.56, 2.2)], military=True),
    "ship.concept.22.salve": _shared_entry("ship.concept.22.salve", "medium", 8, [(0.0, 2.98, 0.2)], military=True),

    # --- MEDIUM WORK / SURVEY / MINER / MCM (2.2x, max_crew 16): 2x medium pods (16 seats) ---
    "ship.concept.08.kontor": _shared_entry("ship.concept.08.kontor", "medium", 16, [(-2.03, 6.86, 12.16), (2.03, 6.86, 12.34)]),
    "ship.concept.10.vermessungsstern": _shared_entry("ship.concept.10.vermessungsstern", "medium", 16, [(-2.10, 3.38, -7.8), (2.10, 3.38, -7.8)]),
    "ship.concept.11.schuerfer": _shared_entry("ship.concept.11.schuerfer", "medium", 16, [(-1.65, 3.74, 3.0), (1.65, 3.74, 3.0)]),
    "ship.concept.12.gassammler": _shared_entry("ship.concept.12.gassammler", "medium", 16, [(-1.8, 5.25, 17.2), (1.8, 5.25, 17.2)]),
    "ship.concept.14.allrounder": _shared_entry("ship.concept.14.allrounder", "medium", 16, [(-2.15, 4.52, -9.2), (2.15, 4.52, -9.2)]),
    "ship.concept.29.minengeleit": _shared_entry("ship.concept.29.minengeleit", "medium", 16, [(-2.23, 4.86, 3.92), (2.23, 4.86, 4.14)], military=True),
    "ship.concept.30.minenjaeger": _shared_entry("ship.concept.30.minenjaeger", "medium", 16, [(-1.95, 4.30, 11.6), (1.95, 4.30, 11.6)], military=True),

    # --- MEDIUM SHIPYARD / CONSTRUCTION / SALVAGE (2.2x, max_crew 24): 3x-4x medium pods ---
    "ship.concept.01.werft": _shared_entry("ship.concept.01.werft", "medium", 24, [(-2.7, 6.75, 14.2), (0.0, 6.75, 14.2), (2.7, 6.75, 14.2)]),
    "ship.concept.02.reparaturwerft": _shared_entry("ship.concept.02.reparaturwerft", "medium", 24, [
        (-6.18, 4.05, -3.2, "HULL__MainBody", "port"),
        (6.18, 4.05, -3.2, "HULL__MainBody", "stbd"),
        (-6.18, 4.05, 3.8, "HULL__MainBody", "port"),
        (6.18, 4.05, 3.8, "HULL__MainBody", "stbd"),
    ]),
    "ship.concept.03.bergungswerft": _shared_entry("ship.concept.03.bergungswerft", "medium", 24, [(-2.7, 6.20, 2.0), (0.0, 6.20, 2.25), (2.7, 6.20, 2.0)]),

    # --- LARGE FRIGATES / FREIGHTERS / TANKERS / HAULER (2.6x-2.7x, max_crew 24-32): 2x large pods (32 seats) ---
    "ship.m2.hauler": _shared_entry("ship.m2.hauler", "large", 24, [
        (-6.28, 2.20, -18.2, "HULL__MainBody", "port"),
        (6.28, 2.20, -18.2, "HULL__MainBody", "stbd"),
    ]),
    "ship.concept.07.karawane": _shared_entry("ship.concept.07.karawane", "large", 24, [
        (-5.98, 1.80, -22.2, "HULL__MainBody", "port"),
        (5.98, 1.80, -22.2, "HULL__MainBody", "stbd"),
    ]),
    "ship.concept.15.dauerwache": _shared_entry("ship.concept.15.dauerwache", "large", 32, [
        (-6.60, 3.30, 1.0, "HULL__MainBody", "port"),
        (6.60, 3.30, 1.0, "HULL__MainBody", "stbd"),
    ], military=True),
    "ship.concept.16.tiefenjaeger": _shared_entry("ship.concept.16.tiefenjaeger", "large", 32, [(-1.85, 3.55, -6.2), (1.85, 3.55, -6.2)], military=True),
    "ship.concept.17.konvoischild": _shared_entry("ship.concept.17.konvoischild", "large", 32, [
        (-4.58, 4.85, 5.5, "HULL__AegisBase", "port"),
        (4.58, 4.85, 5.5, "HULL__AegisBase", "stbd"),
    ], military=True),
    "ship.concept.23.aussenpostentank": _shared_entry("ship.concept.23.aussenpostentank", "large", 24, [
        (-7.38, 2.20, -24.5, "HULL__MainBody", "port"),
        (7.38, 2.20, -24.5, "HULL__MainBody", "stbd"),
    ]),
    "ship.concept.24.tanker": _shared_entry("ship.concept.24.tanker", "large", 24, [(-1.8, 2.65, -4.8), (1.8, 2.65, -4.8)]),

    # --- CAPITAL DESTROYERS (3.0x, max_crew 64): 4x dark military large pods on side flanks (64 seats) ---
    "ship.concept.27.luftschild": _shared_entry("ship.concept.27.luftschild", "large", 64, [
        (-5.18, 4.85, 5.2, "HULL__AesaCitadel", "port"),
        (5.18, 4.85, 5.2, "HULL__AesaCitadel", "stbd"),
        (-5.18, 4.85, 10.6, "HULL__AesaCitadel", "port"),
        (5.18, 4.85, 10.6, "HULL__AesaCitadel", "stbd"),
    ], military=True),
    "ship.concept.28.sturmgeleit": _shared_entry("ship.concept.28.sturmgeleit", "large", 64, [
        (-9.12, 4.60, -0.5, "HULL__MainBody", "port"),
        (9.12, 4.60, -0.5, "HULL__MainBody", "stbd"),
        (-9.12, 4.60, 5.5, "HULL__MainBody", "port"),
        (9.12, 4.60, 5.5, "HULL__MainBody", "stbd"),
    ], military=True),

    # --- CAPITAL CARRIERS (3.0x, max_crew 80): 6x dark military large pods on side flanks (96 seats = 1 reserve pod!) ---
    "ship.concept.25.kronentraeger": _shared_entry("ship.concept.25.kronentraeger", "large", 80, [
        (-15.08, 1.55, -12.5, "HULL__GalleryWalkPort", "port"),
        (15.08, 1.55, -12.5, "HULL__GalleryWalkStbd", "stbd"),
        (-15.08, 1.55, 3.2, "HULL__GalleryWalkPort", "port"),
        (15.08, 1.55, 3.2, "HULL__GalleryWalkStbd", "stbd"),
        (-15.08, 1.55, 19.5, "HULL__GalleryWalkPort", "port"),
        (15.08, 1.55, 19.5, "HULL__GalleryWalkStbd", "stbd"),
    ], military=True),
    "ship.concept.26.landungsfalke": _shared_entry("ship.concept.26.landungsfalke", "large", 80, [
        (-12.18, 4.15, -16.0, "HULL__MainBody", "port"),
        (12.18, 4.15, -16.0, "HULL__MainBody", "stbd"),
        (-12.18, 4.15, -4.0, "HULL__MainBody", "port"),
        (12.18, 4.15, -4.0, "HULL__MainBody", "stbd"),
        (-12.18, 4.15, 6.0, "HULL__MainBody", "port"),
        (12.18, 4.15, 6.0, "HULL__MainBody", "stbd"),
    ], military=True),
}

STANDALONE_SPECS: dict[str, dict] = {
    "utility.escape_capsule.medium": SHARED_CAPSULES["medium"],
    "utility.escape_capsule.large": SHARED_CAPSULES["large"],
}
for _aid, _sp in CAPSULE_SPECS.items():
    if _sp["shared"] is None:
        STANDALONE_SPECS[_sp["standalone_asset_id"]] = _sp


def anchor_id_for(idx: int) -> str:
    return "escape_capsule" if idx == 0 else f"escape_capsule_{idx}"


def debug_label_for(asset_id: str, idx: int = 0) -> str:
    if asset_id == "ship.concept.13.wechselwerk":
        return f"E{4 + idx}"
    return f"E{idx}"


def anchors_for(asset_id: str) -> list[dict]:
    """Return all validation anchor dicts for this ship's escape capsule bays."""
    spec = CAPSULE_SPECS[asset_id]
    out = []
    for idx, bay in enumerate(spec["bays"]):
        out.append({
            "id": anchor_id_for(idx),
            "role": "anchor",
            "parent": None,
            "local_direction": [0.0, 0.0, -1.0],
            "local_position": [float(v) for v in bay["origin"]],
            "local_rotation_quaternion_xyzw": list(bay["rotation_xyzw"]),
            "properties": {
                "anchor_type": "escape_capsule",
                "catalog_proposal": spec["interface_id"],
                "debug_label": debug_label_for(asset_id, idx),
                "debug_material": "debug_fixed",
                "separation_direction": list(bay["separation_direction"]),
                "separation_status": "preliminary_graybox_review_not_simulation",
                "source_path": "docs/escape-capsules.md",
                "transform_source": "catalog_proposal",
            },
        })
    return out


def recess_specs_for(asset_id: str) -> list[dict]:
    """Return non-destructive loft_z recess specs for ALL escape capsule bays on this ship."""
    spec = CAPSULE_SPECS[asset_id]
    sx, sy, sz = spec["scale"]
    style = spec["style"]
    is_sw = style in ("sw_medium", "sw_large")
    is_cockpit = style == "cockpit"
    if is_sw:
        hx_m = 1.22 * sx
        hx_e = 0.72 * sx
        z_f, z_m1, z_m2, z_a = -2.02 * sz, -1.10 * sz, 1.05 * sz, 1.98 * sz
    elif is_cockpit:
        hx_m = 1.20 * sx
        hx_e = 0.72 * sx
        z_f, z_m1, z_m2, z_a = -2.38 * sz, -1.25 * sz, 1.25 * sz, 2.30 * sz
    else:
        hx_m = 1.42 * sx
        hx_e = 0.92 * sx
        z_f, z_m1, z_m2, z_a = -2.06 * sz, -1.14 * sz, 0.94 * sz, 1.98 * sz

    short_tag = asset_id.split(".")[-1]
    out = []
    for idx, bay in enumerate(spec["bays"]):
        raw_target = bay["recess_target"]
        targets = list(raw_target) if isinstance(raw_target, (list, tuple)) else [raw_target]
        suffix = "" if idx == 0 else f"_{idx}"
        out.append({
            "id": f"{short_tag}_capsule_bay{suffix}",
            "anchor_id": anchor_id_for(idx),
            "shape": "loft_z",
            "sections": [
                {"z": round(z_f, 3), "hx": round(hx_e, 3), "hy": round(0.42 * sy, 3), "cy": round(-0.24 * sy, 3), "chamfer": round(0.20 * sx, 3)},
                {"z": round(z_m1, 3), "hx": round(hx_m, 3), "hy": round(0.42 * sy, 3), "cy": round(-0.24 * sy, 3), "chamfer": round(0.32 * sx, 3)},
                {"z": round(z_m2, 3), "hx": round(hx_m, 3), "hy": round(0.42 * sy, 3), "cy": round(-0.24 * sy, 3), "chamfer": round(0.32 * sx, 3)},
                {"z": round(z_a, 3), "hx": round(hx_e * 1.08, 3), "hy": round(0.42 * sy, 3), "cy": round(-0.24 * sy, 3), "chamfer": round(0.22 * sx, 3)},
            ],
            "targets": targets,
            "lods": ["LOD0", "LOD1", "LOD2"],
        })
    return out


def _body_sections(style: str, sx: float, sy: float, sz: float, lod: str) -> list[dict]:
    if style == "cockpit":
        full = [
            {"z": -2.45 * sz, "cy": -0.04 * sy, "hx": 0.56 * sx, "hy": 0.28 * sy, "chamfer": 0.16 * sx},
            {"z": -1.45 * sz, "cy": 0.10 * sy, "hx": 1.02 * sx, "hy": 0.44 * sy, "chamfer": 0.28 * sx},
            {"z": 0.00 * sz, "cy": 0.14 * sy, "hx": 1.16 * sx, "hy": 0.48 * sy, "chamfer": 0.32 * sx},
            {"z": 1.45 * sz, "cy": 0.12 * sy, "hx": 1.06 * sx, "hy": 0.44 * sy, "chamfer": 0.28 * sx},
            {"z": 2.35 * sz, "cy": -0.02 * sy, "hx": 0.68 * sx, "hy": 0.30 * sy, "chamfer": 0.18 * sx},
        ]
    elif style in ("sw_medium", "sw_large"):
        # True Star-Wars-style sharply faceted conical-octagonal escape pod (NOT a soft pillow!):
        # Blunt narrow heatshield nose -> steep octagonal cone -> stout octagonal stern thrust ring.
        full = [
            {"z": -2.24 * sz, "cy": 0.04 * sy, "hx": 0.42 * sx, "hy": 0.28 * sy, "chamfer": 0.16 * sx},
            {"z": -1.52 * sz, "cy": 0.12 * sy, "hx": 0.80 * sx, "hy": 0.50 * sy, "chamfer": 0.31 * sx},
            {"z": -0.60 * sz, "cy": 0.18 * sy, "hx": 1.14 * sx, "hy": 0.70 * sy, "chamfer": 0.44 * sx},
            {"z": 1.05 * sz, "cy": 0.20 * sy, "hx": 1.24 * sx, "hy": 0.76 * sy, "chamfer": 0.48 * sx},
            {"z": 1.78 * sz, "cy": 0.16 * sy, "hx": 1.08 * sx, "hy": 0.66 * sy, "chamfer": 0.42 * sx},
            {"z": 2.16 * sz, "cy": 0.10 * sy, "hx": 0.84 * sx, "hy": 0.52 * sy, "chamfer": 0.32 * sx},
        ]
    else:  # small armor (standard)
        full = [
            {"z": -2.10 * sz, "cy": -0.02 * sy, "hx": 0.82 * sx, "hy": 0.36 * sy, "chamfer": 0.16 * sx},
            {"z": -1.25 * sz, "cy": 0.18 * sy, "hx": 1.38 * sx, "hy": 0.56 * sy, "chamfer": 0.26 * sx},
            {"z": 0.85 * sz, "cy": 0.20 * sy, "hx": 1.42 * sx, "hy": 0.58 * sy, "chamfer": 0.28 * sx},
            {"z": 1.95 * sz, "cy": 0.04 * sy, "hx": 1.02 * sx, "hy": 0.42 * sy, "chamfer": 0.20 * sx},
        ]
    if lod == "LOD2" and len(full) >= 4:
        return [full[0], full[len(full) // 2], full[-1]]
    return full


def build_capsule_geometry(ctx, lod: str, parent, spec: dict, state: str = "attached", prefix: str = "CAPSULE"):
    """Shared sculpted escape capsule geometry (ALWAYS exact 1:1 world units, unscaled=True!)."""
    sx, sy, sz = spec["scale"]
    style = spec["style"]
    body_mat = spec["body_mat"]
    trim_mat = spec["trim_mat"]
    collar_mat = spec["collar_mat"]
    is_sw = style in ("sw_medium", "sw_large")
    is_cockpit = style == "cockpit"

    fc.loft(ctx, lod, f"{prefix}__Body", _body_sections(style, sx, sy, sz, lod), mat=body_mat, parent=parent, bevel=(0.0 if is_sw else 0.03), unscaled=True, capsule_state=state)

    # Flush recessed armored bay-socket coaming collar wrapping lower pressure hull.
    hx_c = (1.16 if is_cockpit else (1.28 if is_sw else 1.44)) * sx
    z_c = (1.80 if is_cockpit else (1.62 if is_sw else 1.66)) * sz
    collar = [
        {"z": -z_c, "cy": -0.26 * sy, "hx": hx_c * 0.74, "hy": 0.15 * sy, "chamfer": 0.14 * sx},
        {"z": -z_c * 0.45, "cy": -0.26 * sy, "hx": hx_c, "hy": 0.17 * sy, "chamfer": 0.18 * sx},
        {"z": z_c * 0.45, "cy": -0.26 * sy, "hx": hx_c, "hy": 0.17 * sy, "chamfer": 0.18 * sx},
        {"z": z_c, "cy": -0.26 * sy, "hx": hx_c * 0.82, "hy": 0.15 * sy, "chamfer": 0.14 * sx},
    ]
    fc.loft(ctx, lod, f"{prefix}__Collar", collar, mat=("dark_steel" if is_sw else collar_mat), parent=parent, bevel=0.015, unscaled=True, capsule_state=state)

    if is_sw:
        # --- Crisp conical-octagonal Star-Wars-style escape pod detailing ---
        # 1. Blunt dark armored conical nose heatshield cap!
        fc.cyl(ctx, lod, f"{prefix}__NoseShield", (0.0, 0.04 * sy, -2.28 * sz), 0.42 * sx, 0.28 * sz, mat="dark_steel", axis="Z", segments=8, radius_top=0.30 * sx, parent=parent, unscaled=True, capsule_state=state)
        # 2. Faceted octagonal structural rib rings matching the tapered cone!
        if lod != "LOD2":
            for ridx, (z0, z1, hx_r, hy_r, cy_r) in enumerate((
                (-0.74, -0.46, 1.18, 0.74, 0.18),
                (0.90, 1.18, 1.28, 0.80, 0.20),
            )):
                rib_sec = [
                    {"z": z0 * sz, "cy": cy_r * sy, "hx": hx_r * sx, "hy": hy_r * sy, "chamfer": hx_r * 0.39 * sx},
                    {"z": z1 * sz, "cy": cy_r * sy, "hx": hx_r * sx, "hy": hy_r * sy, "chamfer": hx_r * 0.39 * sx},
                ]
                fc.loft(ctx, lod, f"{prefix}__RibRing_{ridx}", rib_sec, mat="dark_steel", parent=parent, bevel=0.0, unscaled=True, capsule_state=state)
        # 3. Signature top octagonal docking & boarding hatch with recessed inner door!
        fc.cyl(ctx, lod, f"{prefix}__HatchRing", (0.0, 0.90 * sy, 0.22 * sz), 0.60 * sx, 0.20 * sy, mat=trim_mat, axis="Y", segments=8, parent=parent, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__HatchDoor", (0.0, 0.98 * sy, 0.22 * sz), 0.40 * sx, 0.14 * sy, mat="dark_steel", axis="Y", segments=8, parent=parent, unscaled=True, capsule_state=state)
        # 4. Small recessed conical nose viewport slit!
        fc.box(ctx, lod, f"{prefix}__Viewport", (0.0, 0.62 * sy, -1.28 * sz), (0.76 * sx, 0.36 * sy, 0.48 * sz), mat="sensor", parent=parent, bevel=0.01, unscaled=True, capsule_state=state)
        # 5. Rescue beacon perched aft of the boarding hatch!
        fc.cyl(ctx, lod, f"{prefix}__Beacon", (0.0, 0.90 * sy, 1.38 * sz), 0.17 * sx, 0.32 * sy, mat=collar_mat, axis="Y", segments=8, radius_top=0.10 * sx, parent=parent, unscaled=True, capsule_state=state)
        # 6. Heavy octagonal stern ejection drive ring & restrained thruster core!
        fc.cyl(ctx, lod, f"{prefix}__DriveCollar", (0.0, 0.12 * sy, 2.08 * sz), 0.80 * sx, 0.38 * sz, mat="dark_steel", axis="Z", segments=8, radius_top=0.66 * sx, parent=parent, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__DriveGlow", (0.0, 0.12 * sy, 2.24 * sz), 0.42 * sx, 0.14 * sz, mat="engine", axis="Z", segments=8, parent=parent, unscaled=True, capsule_state=state)
        if lod == "LOD0":
            # Lateral RCS attitude thruster blocks + slim hazard rescue stripes along upper shoulders!
            for side, stag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"{prefix}__RCS_{stag}", (side * 1.18 * sx, 0.18 * sy, 0.25 * sz), (0.30 * sx, 0.30 * sy, 0.56 * sz), mat="dark_steel", parent=parent, bevel=0.01, unscaled=True, capsule_state=state)
                fc.box(ctx, lod, f"{prefix}__RescueStripe_{stag}", (side * 0.90 * sx, 0.72 * sy, 0.20 * sz), (0.18 * sx, 0.18 * sy, 1.18 * sz), mat=collar_mat, parent=parent, bevel=0.0, unscaled=True, capsule_state=state)
    elif is_cockpit:
        fc.dome(ctx, lod, f"{prefix}__Canopy", (0.0, 0.44 * sy, -0.15 * sz), (0.98 * sx, 0.72 * sy, 1.92 * sz), mat="sensor", parent=parent, segments=12, rings=6, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__Beacon", (0.0, 0.54 * sy, 1.82 * sz), 0.16 * sx, 0.34 * sy, mat=collar_mat, axis="Y", segments=8, radius_top=0.10 * sx, parent=parent, unscaled=True, capsule_state=state)
    elif style == "armor_hatch":
        # Armored windowless military pressure-hatch capsule (avoids double-cockpit look on ship.m2.standard!).
        fc.cyl(ctx, lod, f"{prefix}__HatchRing", (0.0, 0.68 * sy, -0.05 * sz), 0.76 * sx, 0.24 * sy, mat=trim_mat, axis="Y", segments=8, parent=parent, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__HatchDoor", (0.0, 0.78 * sy, -0.05 * sz), 0.50 * sx, 0.14 * sy, mat="steel", axis="Y", segments=8, parent=parent, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__Beacon", (0.0, 0.74 * sy, 1.22 * sz), 0.20 * sx, 0.36 * sy, mat=collar_mat, axis="Y", segments=8, radius_top=0.13 * sx, parent=parent, unscaled=True, capsule_state=state)
        if lod == "LOD0":
            fc.box(ctx, lod, f"{prefix}__ArmorBrow", (0.0, 0.70 * sy, -1.10 * sz), (1.42 * sx, 0.22 * sy, 0.55 * sz), mat=trim_mat, parent=parent, bevel=0.015, unscaled=True, capsule_state=state)
    else:  # small armor (legacy)
        canopy = [
            {"z": -1.35 * sz, "cy": 0.58 * sy, "hx": 0.72 * sx, "hy": 0.16 * sy, "chamfer": 0.12 * sx},
            {"z": -0.65 * sz, "cy": 0.70 * sy, "hx": 1.00 * sx, "hy": 0.24 * sy, "chamfer": 0.18 * sx},
            {"z": 0.35 * sz, "cy": 0.72 * sy, "hx": 0.98 * sx, "hy": 0.22 * sy, "chamfer": 0.18 * sx},
            {"z": 0.85 * sz, "cy": 0.66 * sy, "hx": 0.80 * sx, "hy": 0.16 * sy, "chamfer": 0.14 * sx},
        ]
        fc.loft(ctx, lod, f"{prefix}__Canopy", canopy, mat="sensor", parent=parent, bevel=0.025, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__Beacon", (0.0, 0.74 * sy, 1.22 * sz), 0.20 * sx, 0.36 * sy, mat=collar_mat, axis="Y", segments=8, radius_top=0.13 * sx, parent=parent, unscaled=True, capsule_state=state)
        if lod == "LOD0":
            fc.box(ctx, lod, f"{prefix}__ArmorBrow", (0.0, 0.80 * sy, 0.52 * sz), (1.82 * sx, 0.18 * sy, 0.52 * sz), mat=trim_mat, parent=parent, bevel=0.015, unscaled=True, capsule_state=state)

    if lod != "LOD2":
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.box(
                ctx, lod, f"{prefix}__GuideRail_{tag}",
                (side * (hx_c * 0.76), -0.32 * sy, 0.0),
                (0.18 * sx, 0.20 * sy, z_c * 1.40),
                mat="dark_steel", parent=parent, bevel=0.015, unscaled=True, capsule_state=state,
            )
    if lod == "LOD0" and not is_sw:
        for side, tag in ((-1.0, "Port"), (1.0, "Stbd")):
            fc.cyl(
                ctx, lod, f"{prefix}__Thruster{tag}",
                (side * 0.54 * sx, -0.02 * sy, (2.25 if is_cockpit else 1.98) * sz),
                0.22 * sx, 0.26 * sz, mat="dark_steel", axis="Z", segments=6, radius_top=0.14 * sx,
                parent=parent, unscaled=True, capsule_state=state,
            )


def _add_capsule_anchor(
    ctx,
    parent,
    location,
    interface_id: str,
    aid: str = "escape_capsule",
    label: str = "E0",
    rotation_xyzw=(0.0, 0.0, 0.0, 1.0),
    separation_direction=(0.0, 1.0, 0.0),
):
    anchor = ctx.add_anchor(
        aid,
        parent=parent,
        location=location,
        rotation_xyzw=tuple(rotation_xyzw),
        local_direction=[0.0, 0.0, -1.0],
        anchor_type="escape_capsule",
        transform_source="catalog_proposal",
        source_path="docs/escape-capsules.md",
        catalog_proposal=interface_id,
        separation_direction=[float(v) for v in separation_direction],
        separation_status="preliminary_graybox_review_not_simulation",
        debug_label=label,
        debug_material="debug_fixed",
    )
    fc.debug_frame(ctx, anchor, label, "debug_fixed")
    return anchor


def attach_ship_capsule(ctx):
    """Attach ALL escape capsules (sized for max crew!), anchors, bulkheads & collision boxes."""
    from mathutils import Matrix, Vector

    spec = CAPSULE_SPECS[ctx.asset_id]
    sx, sy, sz = spec["scale"]
    is_sw = spec["style"] in ("sw_medium", "sw_large")
    is_cockpit = spec["style"] == "cockpit"
    hx_b = (1.16 if is_cockpit else (1.24 if is_sw else 1.42)) * sx
    lz_b = (4.35 if is_cockpit else (3.85 if is_sw else 3.90)) * sz

    for idx, bay in enumerate(spec["bays"]):
        ox, oy, oz = bay["origin"]
        rot_xyzw = bay["rotation_xyzw"]
        sep_dir = bay["separation_direction"]
        z_angle = float(bay.get("z_angle", 0.0))
        rot_mat = Matrix.Rotation(z_angle, 4, "Z") if abs(z_angle) > 1e-6 else None

        def _world_pt(lx: float, ly: float, lz: float) -> tuple[float, float, float]:
            v = Vector((lx, ly, lz))
            if rot_mat is not None:
                v = rot_mat @ v
            return (ox + v.x, oy + v.y, oz + v.z)

        root_name = "CAPSULE" if idx == 0 else f"CAPSULE_{idx}"
        prefix = "CAPSULE" if idx == 0 else f"CAPSULE_{idx}"
        capsule_root = ctx.empty(
            root_name,
            "capsule_assembly",
            parent=ctx.root,
            location=(ox, oy, oz),
            rotation_xyzw=rot_xyzw,
            capsule_state="attached",
            separation_direction=list(sep_dir),
            interface_asset_id=spec["standalone_asset_id"],
            interface_id=spec["interface_id"],
        )
        ctx.register_collision_parent(capsule_root)
        _add_capsule_anchor(
            ctx,
            ctx.root,
            (ox, oy, oz),
            spec["interface_id"],
            aid=anchor_id_for(idx),
            label=debug_label_for(ctx.asset_id, idx),
            rotation_xyzw=rot_xyzw,
            separation_direction=sep_dir,
        )

        bh_suffix = "" if idx == 0 else f"_{idx}"
        for lod in LODS:
            build_capsule_geometry(ctx, lod, capsule_root, spec, state="attached", prefix=prefix)
            sep_col = ctx.state_collection("separated", lod)
            components.box(
                ctx.part_name(lod, f"SEPARATED__Bulkhead{bh_suffix}"),
                _world_pt(0.0, -0.34 * sy, 0.0),
                (hx_b * 2.04, 0.34 * sy, lz_b),
                ctx.materials["dark_steel"],
                sep_col,
                ctx.root,
                ctx.asset_id,
                lod,
                role="visible",
                bevel=0.025 if lod == "LOD0" else 0.0,
                rotation=rot_mat,
                capsule_state="separated",
                closure_role="armored_capsule_bulkhead",
            )
            if lod != "LOD2":
                for side, tag in ((-1.0, "L"), (1.0, "R")):
                    components.box(
                        ctx.part_name(lod, f"SEPARATED__BulkheadRib{bh_suffix}_{tag}"),
                        _world_pt(side * (hx_b * 0.65), -0.20 * sy, 0.0),
                        (0.20 * sx, 0.22 * sy, lz_b * 0.84),
                        ctx.materials[spec["trim_mat"]],
                        sep_col,
                        ctx.root,
                        ctx.asset_id,
                        lod,
                        role="visible",
                        rotation=rot_mat,
                        capsule_state="separated",
                    )

        col_name = "Capsule" if idx == 0 else f"Capsule_{idx}"
        fc.col_box(
            ctx,
            col_name,
            (0.0, 0.42 * sy, 0.0),
            (hx_b * 2.25, 2.05 * sy, lz_b * 1.18),
            parent=capsule_root,
            state="attached",
            unscaled=True,
        )


def build_standalone_capsule(ctx):
    """Build standalone escape capsule review/interface asset (individual small OR shared medium/large)."""
    spec = STANDALONE_SPECS[ctx.asset_id]
    sx, sy, sz = spec["scale"]
    is_sw = spec["style"] in ("sw_medium", "sw_large")
    is_cockpit = spec["style"] == "cockpit"
    capsule_root = ctx.empty(
        "CAPSULE",
        "capsule_assembly",
        parent=ctx.root,
        location=(0.0, 0.0, 0.0),
        capsule_state="both",
        interface_id=spec["interface_id"],
        review_role="standalone_interface_and_geometry_review_not_mount_release",
    )
    ctx.register_collision_parent(capsule_root)
    _add_capsule_anchor(ctx, capsule_root, (0.0, 0.0, 0.0), spec["interface_id"], aid="escape_capsule", label="E0")
    for lod in LODS:
        build_capsule_geometry(ctx, lod, capsule_root, spec, state="both", prefix="CAPSULE")
    hx_b = (1.22 if is_cockpit else (1.30 if is_sw else 1.50)) * sx
    lz_b = (4.95 if is_cockpit else (4.65 if is_sw else 4.55)) * sz
    fc.col_box(ctx, "Capsule", (0.0, 0.42 * sy, 0.0), (hx_b * 2.20, 2.08 * sy, lz_b * 1.12), parent=capsule_root, state="both", unscaled=True)
    fc.ensure_col_bounds(ctx)
