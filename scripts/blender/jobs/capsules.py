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

try:
    import components
    import fleet_common as fc
except ModuleNotFoundError:
    components = None
    fc = None

LODS = ("LOD0", "LOD1", "LOD2")

SHIP_SCALE: dict[str, float] = {
    # Small (1.0x): 22-33u
    "ship.m2.standard": 1.0,
    "ship.concept.04.sturmpfeil": 1.0,
    "ship.concept.05.pfeil": 1.0,
    "ship.concept.06.spaehpfeil": 1.0,
    "ship.concept.09.kurier": 1.0,
    # Corvettes / Gunboats / Multirole frame (1.6x): 51-64u
    "ship.concept.13.wechselwerk": 1.6,
    "ship.concept.18.kuestenschwarm": 1.6,
    "ship.concept.19.kuestenspeer": 1.6,
    "ship.concept.20.tarnessel": 1.6,
    "ship.concept.21.glaskanne": 1.6,
    "ship.concept.22.salve": 1.6,
    # Medium work / survey / miner / MCM / construction ships (2.2x): 97-123u
    "ship.concept.01.werft": 2.2,
    "ship.concept.02.reparaturwerft": 2.2,
    "ship.concept.03.bergungswerft": 2.2,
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
    "ship.concept.23.aussenpostentank": 2.7,
    "ship.concept.24.tanker": 2.7,
    # Capital Destroyers & Carriers (3.0x): 210-264u
    "ship.concept.25.kronentraeger": 3.0,
    "ship.concept.26.landungsfalke": 3.0,
    "ship.concept.27.luftschild": 3.0,
    "ship.concept.28.sturmgeleit": 3.0,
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


def _shared_entry(aid: str, tier: str, max_crew: int, unscaled_bays: list[tuple]) -> dict:
    """Create a multi-pod shared capsule entry verifying total seats >= max_crew."""
    base = SHARED_CAPSULES[tier]
    bays = []
    for item in unscaled_bays:
        if len(item) == 3:
            ux, uy, uz = item
            target = "HULL__MainBody"
        else:
            ux, uy, uz, target = item
        bays.append({"origin": _sc_pos(aid, ux, uy, uz), "recess_target": target})
    total_seats = len(bays) * base["seats"]
    assert total_seats >= max_crew, f"{aid}: pod capacity {total_seats} < max_crew {max_crew}"
    return {
        "short": base["short"],
        "shared": tier,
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
        "body_mat": base["body_mat"],
        "trim_mat": base["trim_mat"],
        "collar_mat": base["collar_mat"],
        "travel": base["travel"],
    }


def _small_entry(aid: str, short: str, iface: str, style: str, origin, scale, body_mat, trim_mat, collar_mat, max_crew=2) -> dict:
    return {
        "short": short,
        "shared": None,
        "standalone_asset_id": f"utility.escape_capsule.{short}",
        "interface_id": iface,
        "style": style,
        "seats_per_pod": 2,
        "pod_count": 1,
        "total_seats": 2,
        "max_crew": max_crew,
        "bays": [{"origin": origin, "recess_target": "HULL__MainBody"}],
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
    # --- SMALL (1.0x, max_crew 1-2): 1x individual cockpit pod (2 seats) ---
    "ship.m2.standard": _small_entry("ship.m2.standard", "standard", "StandardBridgeCapsule.Interface.V1", "armor", (0.0, 2.38, -1.6), (0.88, 0.85, 0.88), "steel", "olive", "red", max_crew=2),
    "ship.concept.04.sturmpfeil": _small_entry("ship.concept.04.sturmpfeil", "sturmpfeil", "SturmpfeilCockpit.Interface.V1", "cockpit", (0.0, 1.38, -2.2), (0.95, 0.95, 1.05), "olive", "steel", "red", max_crew=2),
    "ship.concept.05.pfeil": _small_entry("ship.concept.05.pfeil", "pfeil", "PfeilCockpit.Interface.V1", "cockpit", (0.0, 1.12, -2.1), (0.84, 0.88, 1.00), "pearl", "utility", "hazard", max_crew=1),
    "ship.concept.06.spaehpfeil": _small_entry("ship.concept.06.spaehpfeil", "spaehpfeil", "SpaehpfeilCockpit.Interface.V1", "cockpit", (0.0, 1.50, -2.0), (0.92, 0.90, 1.06), "pearl", "violet", "emerald", max_crew=1),
    "ship.concept.09.kurier": _small_entry("ship.concept.09.kurier", "kurier", "KurierCockpit.Interface.V1", "cockpit", (0.0, 1.38, -3.4), (0.92, 0.88, 1.12), "pearl", "violet", "emerald", max_crew=2),

    # --- CORVETTES / GUNBOATS / 13 (1.6x, max_crew 8): 1x medium Star-Wars pod (8 seats) ---
    "ship.concept.13.wechselwerk": _shared_entry("ship.concept.13.wechselwerk", "medium", 8, [(0.0, 3.12, -2.5)]),
    "ship.concept.18.kuestenschwarm": _shared_entry("ship.concept.18.kuestenschwarm", "medium", 8, [(0.0, 3.82, 5.0)]),
    "ship.concept.19.kuestenspeer": _shared_entry("ship.concept.19.kuestenspeer", "medium", 8, [(0.0, 1.76, -0.6)]),
    "ship.concept.20.tarnessel": _shared_entry("ship.concept.20.tarnessel", "medium", 8, [(0.0, 1.60, 8.6)]),
    "ship.concept.21.glaskanne": _shared_entry("ship.concept.21.glaskanne", "medium", 8, [(0.0, 1.56, 0.8)]),
    "ship.concept.22.salve": _shared_entry("ship.concept.22.salve", "medium", 8, [(0.0, 2.98, 0.2)]),

    # --- MEDIUM WORK / SURVEY / MINER / MCM (2.2x, max_crew 16): 2x medium pods (16 seats) ---
    "ship.concept.08.kontor": _shared_entry("ship.concept.08.kontor", "medium", 16, [(-2.03, 6.86, 12.16), (2.03, 6.86, 12.34)]),
    "ship.concept.10.vermessungsstern": _shared_entry("ship.concept.10.vermessungsstern", "medium", 16, [(-1.85, 3.38, -7.2), (1.85, 3.38, -7.2)]),
    "ship.concept.11.schuerfer": _shared_entry("ship.concept.11.schuerfer", "medium", 16, [(-1.65, 3.74, 3.0), (1.65, 3.74, 3.0)]),
    "ship.concept.12.gassammler": _shared_entry("ship.concept.12.gassammler", "medium", 16, [(-1.8, 5.25, 17.2), (1.8, 5.25, 17.2)]),
    "ship.concept.14.allrounder": _shared_entry("ship.concept.14.allrounder", "medium", 16, [(-1.9, 4.52, -9.0), (1.9, 4.52, -9.0)]),
    "ship.concept.29.minengeleit": _shared_entry("ship.concept.29.minengeleit", "medium", 16, [(-2.23, 4.86, 3.92), (2.23, 4.86, 4.14)]),
    "ship.concept.30.minenjaeger": _shared_entry("ship.concept.30.minenjaeger", "medium", 16, [(-1.95, 4.30, 11.6), (1.95, 4.30, 11.6)]),

    # --- MEDIUM SHIPYARD / CONSTRUCTION / SALVAGE (2.2x, max_crew 24): 3x medium pods (24 seats) ---
    "ship.concept.01.werft": _shared_entry("ship.concept.01.werft", "medium", 24, [(-2.7, 6.75, 14.2), (0.0, 6.75, 14.2), (2.7, 6.75, 14.2)]),
    "ship.concept.02.reparaturwerft": _shared_entry("ship.concept.02.reparaturwerft", "medium", 24, [(-2.6, 5.97, 2.2), (0.0, 5.97, 2.2), (2.6, 5.97, 2.2)]),
    "ship.concept.03.bergungswerft": _shared_entry("ship.concept.03.bergungswerft", "medium", 24, [(-2.7, 6.20, 1.8), (0.0, 6.20, 1.8), (2.7, 6.20, 1.8)]),

    # --- LARGE FRIGATES / FREIGHTERS / TANKERS / HAULER (2.6x-2.7x, max_crew 16-32): 2x large pods (32 seats) ---
    "ship.m2.hauler": _shared_entry("ship.m2.hauler", "large", 24, [(-2.2, 5.72, -17.4), (2.2, 5.72, -17.4)]),
    "ship.concept.07.karawane": _shared_entry("ship.concept.07.karawane", "large", 24, [
        (-2.0, 3.90, -13.0, ["HULL__CargoCar_0", "HULL__MainBody"]),
        (2.0, 3.90, -13.0, ["HULL__CargoCar_0", "HULL__MainBody"]),
    ]),
    "ship.concept.15.dauerwache": _shared_entry("ship.concept.15.dauerwache", "large", 32, [(-2.3, 5.12, -1.2), (2.3, 5.12, -1.2)]),
    "ship.concept.16.tiefenjaeger": _shared_entry("ship.concept.16.tiefenjaeger", "large", 32, [(-1.85, 3.60, -8.2), (1.85, 3.60, -8.2)]),
    "ship.concept.17.konvoischild": _shared_entry("ship.concept.17.konvoischild", "large", 32, [(-2.4, 3.16, 17.6), (2.4, 3.16, 17.6)]),
    "ship.concept.23.aussenpostentank": _shared_entry("ship.concept.23.aussenpostentank", "large", 24, [(-2.4, 5.65, -26.0), (2.4, 5.65, -26.0)]),
    "ship.concept.24.tanker": _shared_entry("ship.concept.24.tanker", "large", 24, [(-1.8, 2.65, -4.8), (1.8, 2.65, -4.8)]),

    # --- CAPITAL DESTROYERS (3.0x, max_crew 64): 4x large pods (64 seats) ---
    "ship.concept.27.luftschild": _shared_entry("ship.concept.27.luftschild", "large", 64, [
        (-2.5, 3.46, 18.6), (2.5, 3.46, 18.6),
        (-3.8, 3.46, 24.5), (3.8, 3.46, 24.5),
    ]),
    "ship.concept.28.sturmgeleit": _shared_entry("ship.concept.28.sturmgeleit", "large", 64, [
        (-2.63, 6.36, -0.48), (2.63, 6.36, -0.24),
        (-4.23, 6.36, 4.30), (4.23, 6.36, 4.58),
    ]),

    # --- CAPITAL CARRIERS (3.0x, max_crew 80): 5x-6x large pods (80-96 seats) ---
    "ship.concept.25.kronentraeger": _shared_entry("ship.concept.25.kronentraeger", "large", 80, [
        (9.42, 12.19, 13.84, "HULL__StarboardIsland"),
        (9.42, 12.19, 18.04, "HULL__StarboardIsland"),
        (8.23, 4.90, -12.96, "HULL__FlightDeckStbd"),
        (8.23, 4.90, -6.96, "HULL__FlightDeckStbd"),
        (8.23, 4.90, 26.54, "HULL__FlightDeckStbd"),
        (8.23, 4.90, 32.54, "HULL__FlightDeckStbd"),
    ]),
    "ship.concept.26.landungsfalke": _shared_entry("ship.concept.26.landungsfalke", "large", 80, [
        (-5.0, 9.82, 20.6), (0.0, 9.82, 20.6), (5.0, 9.82, 20.6),
        (-4.2, 5.96, -10.0), (4.2, 5.96, -10.0),
    ]),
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
            "local_rotation_quaternion_xyzw": [0.0, 0.0, 0.0, 1.0],
            "properties": {
                "anchor_type": "escape_capsule",
                "catalog_proposal": spec["interface_id"],
                "debug_label": debug_label_for(asset_id, idx),
                "debug_material": "debug_fixed",
                "separation_direction": [0.0, 1.0, 0.0],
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
        # Iconic Star-Wars-style conical-octagonal pressure capsule (blunt heatshield nose -> ribbed barrel -> stern thrust ring)!
        full = [
            {"z": -2.18 * sz, "cy": 0.10 * sy, "hx": 0.48 * sx, "hy": 0.32 * sy, "chamfer": 0.18 * sx},
            {"z": -1.48 * sz, "cy": 0.22 * sy, "hx": 0.96 * sx, "hy": 0.58 * sy, "chamfer": 0.36 * sx},
            {"z": -0.95 * sz, "cy": 0.26 * sy, "hx": 1.22 * sx, "hy": 0.72 * sy, "chamfer": 0.46 * sx},
            {"z": 1.15 * sz, "cy": 0.26 * sy, "hx": 1.22 * sx, "hy": 0.72 * sy, "chamfer": 0.46 * sx},
            {"z": 1.85 * sz, "cy": 0.20 * sy, "hx": 1.02 * sx, "hy": 0.60 * sy, "chamfer": 0.38 * sx},
            {"z": 2.15 * sz, "cy": 0.14 * sy, "hx": 0.80 * sx, "hy": 0.48 * sy, "chamfer": 0.28 * sx},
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

    fc.loft(ctx, lod, f"{prefix}__Body", _body_sections(style, sx, sy, sz, lod), mat=body_mat, parent=parent, bevel=0.04, unscaled=True, capsule_state=state)

    # Flush separation collar wrapping lower pressure hull (slightly wider than recess so LOD0-2 keep crisp contact!).
    hx_c = (1.16 if is_cockpit else (1.26 if is_sw else 1.44)) * sx
    z_c = (1.80 if is_cockpit else (1.58 if is_sw else 1.66)) * sz
    collar = [
        {"z": -z_c, "cy": -0.26 * sy, "hx": hx_c * 0.78, "hy": 0.15 * sy, "chamfer": 0.12 * sx},
        {"z": -z_c * 0.45, "cy": -0.26 * sy, "hx": hx_c, "hy": 0.17 * sy, "chamfer": 0.14 * sx},
        {"z": z_c * 0.45, "cy": -0.26 * sy, "hx": hx_c, "hy": 0.17 * sy, "chamfer": 0.14 * sx},
        {"z": z_c, "cy": -0.26 * sy, "hx": hx_c * 0.80, "hy": 0.15 * sy, "chamfer": 0.12 * sx},
    ]
    fc.loft(ctx, lod, f"{prefix}__Collar", collar, mat=collar_mat, parent=parent, bevel=0.02, unscaled=True, capsule_state=state)

    if is_sw:
        # --- Star-Wars-style conical-octagonal escape pod detailing ---
        # 1. Blunt dark armored nose heatshield cap!
        fc.cyl(ctx, lod, f"{prefix}__NoseShield", (0.0, 0.10 * sy, -2.22 * sz), 0.44 * sx, 0.24 * sz, mat="dark_steel", axis="Z", segments=8, radius_top=0.36 * sx, parent=parent, unscaled=True, capsule_state=state)
        # 2. Iconic flush structural rib rings hugging the octagonal barrel cleanly!
        rib_zs = (-0.75, 0.95) if style == "sw_large" else (-0.65, 0.95)
        if lod != "LOD2":
            for ridx, zr in enumerate(rib_zs):
                z0 = (zr - 0.14) * sz
                z1 = (zr + 0.14) * sz
                rib_sec = [
                    {"z": z0, "cy": 0.26 * sy, "hx": 1.26 * sx, "hy": 0.76 * sy, "chamfer": 0.48 * sx},
                    {"z": z1, "cy": 0.26 * sy, "hx": 1.26 * sx, "hy": 0.76 * sy, "chamfer": 0.48 * sx},
                ]
                fc.loft(ctx, lod, f"{prefix}__RibRing_{ridx}", rib_sec, mat="dark_steel", parent=parent, bevel=0.015, unscaled=True, capsule_state=state)
        # 3. Signature top circular/octagonal docking & boarding hatch with recessed inner door!
        fc.cyl(ctx, lod, f"{prefix}__HatchRing", (0.0, 0.96 * sy, 0.15 * sz), 0.62 * sx, 0.22 * sy, mat=trim_mat, axis="Y", segments=8, parent=parent, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__HatchDoor", (0.0, 1.04 * sy, 0.15 * sz), 0.42 * sx, 0.14 * sy, mat="dark_steel", axis="Y", segments=8, parent=parent, unscaled=True, capsule_state=state)
        # 4. Small armored conical nose viewport slit (straddles body surface Y~0.84*sy -> visible + guaranteed surface_intersection!).
        fc.box(ctx, lod, f"{prefix}__Viewport", (0.0, 0.72 * sy, -1.32 * sz), (0.88 * sx, 0.44 * sy, 0.58 * sz), mat="sensor", parent=parent, bevel=0.015, unscaled=True, capsule_state=state)
        # 5. Rescue beacon perched aft of the boarding hatch!
        fc.cyl(ctx, lod, f"{prefix}__Beacon", (0.0, 0.96 * sy, 1.38 * sz), 0.18 * sx, 0.34 * sy, mat=collar_mat, axis="Y", segments=8, radius_top=0.11 * sx, parent=parent, unscaled=True, capsule_state=state)
        # 6. Heavy stern ejection drive ring & glowing thruster cluster!
        fc.cyl(ctx, lod, f"{prefix}__DriveCollar", (0.0, 0.18 * sy, 2.08 * sz), 0.78 * sx, 0.38 * sz, mat="dark_steel", axis="Z", segments=8, radius_top=0.66 * sx, parent=parent, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__DriveGlow", (0.0, 0.18 * sy, 2.24 * sz), 0.48 * sx, 0.16 * sz, mat="engine", axis="Z", segments=8, parent=parent, unscaled=True, capsule_state=state)
        if lod == "LOD0":
            # Lateral RCS attitude thruster blocks + crisp hazard rescue stripes along upper shoulders!
            for side, stag in ((-1.0, "Port"), (1.0, "Stbd")):
                fc.box(ctx, lod, f"{prefix}__RCS_{stag}", (side * 1.18 * sx, 0.24 * sy, 0.15 * sz), (0.34 * sx, 0.34 * sy, 0.62 * sz), mat="dark_steel", parent=parent, bevel=0.015, unscaled=True, capsule_state=state)
                fc.box(ctx, lod, f"{prefix}__RescueStripe_{stag}", (side * 0.94 * sx, 0.78 * sy, 0.15 * sz), (0.24 * sx, 0.22 * sy, 1.32 * sz), mat=collar_mat, parent=parent, bevel=0.01, unscaled=True, capsule_state=state)
    elif is_cockpit:
        fc.dome(ctx, lod, f"{prefix}__Canopy", (0.0, 0.44 * sy, -0.15 * sz), (0.98 * sx, 0.72 * sy, 1.92 * sz), mat="sensor", parent=parent, segments=12, rings=6, unscaled=True, capsule_state=state)
        fc.cyl(ctx, lod, f"{prefix}__Beacon", (0.0, 0.54 * sy, 1.82 * sz), 0.16 * sx, 0.34 * sy, mat=collar_mat, axis="Y", segments=8, radius_top=0.10 * sx, parent=parent, unscaled=True, capsule_state=state)
    else:  # small armor (standard)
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


def _add_capsule_anchor(ctx, parent, location, interface_id: str, aid: str = "escape_capsule", label: str = "E0"):
    anchor = ctx.add_anchor(
        aid,
        parent=parent,
        location=location,
        rotation_xyzw=(0.0, 0.0, 0.0, 1.0),
        local_direction=[0.0, 0.0, -1.0],
        anchor_type="escape_capsule",
        transform_source="catalog_proposal",
        source_path="docs/escape-capsules.md",
        catalog_proposal=interface_id,
        separation_direction=[0.0, 1.0, 0.0],
        separation_status="preliminary_graybox_review_not_simulation",
        debug_label=label,
        debug_material="debug_fixed",
    )
    fc.debug_frame(ctx, anchor, label, "debug_fixed")
    return anchor


def attach_ship_capsule(ctx):
    """Attach ALL escape capsules (sized for max crew!), anchors, bulkheads & collision boxes."""
    spec = CAPSULE_SPECS[ctx.asset_id]
    sx, sy, sz = spec["scale"]
    is_sw = spec["style"] in ("sw_medium", "sw_large")
    is_cockpit = spec["style"] == "cockpit"
    hx_b = (1.16 if is_cockpit else (1.24 if is_sw else 1.42)) * sx
    lz_b = (4.35 if is_cockpit else (3.85 if is_sw else 3.90)) * sz

    for idx, bay in enumerate(spec["bays"]):
        ox, oy, oz = bay["origin"]
        root_name = "CAPSULE" if idx == 0 else f"CAPSULE_{idx}"
        prefix = "CAPSULE" if idx == 0 else f"CAPSULE_{idx}"
        capsule_root = ctx.empty(
            root_name,
            "capsule_assembly",
            parent=ctx.root,
            location=(ox, oy, oz),
            capsule_state="attached",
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
        )

        bh_suffix = "" if idx == 0 else f"_{idx}"
        for lod in LODS:
            build_capsule_geometry(ctx, lod, capsule_root, spec, state="attached", prefix=prefix)
            sep_col = ctx.state_collection("separated", lod)
            components.box(
                ctx.part_name(lod, f"SEPARATED__Bulkhead{bh_suffix}"),
                (ox, oy - 0.34 * sy, oz),
                (hx_b * 2.04, 0.34 * sy, lz_b),
                ctx.materials["dark_steel"],
                sep_col,
                ctx.root,
                ctx.asset_id,
                lod,
                role="visible",
                bevel=0.025 if lod == "LOD0" else 0.0,
                capsule_state="separated",
                closure_role="armored_capsule_bulkhead",
            )
            if lod != "LOD2":
                for side, tag in ((-1.0, "L"), (1.0, "R")):
                    components.box(
                        ctx.part_name(lod, f"SEPARATED__BulkheadRib{bh_suffix}_{tag}"),
                        (ox + side * (hx_b * 0.65), oy - 0.20 * sy, oz),
                        (0.20 * sx, 0.22 * sy, lz_b * 0.84),
                        ctx.materials[spec["trim_mat"]],
                        sep_col,
                        ctx.root,
                        ctx.asset_id,
                        lod,
                        role="visible",
                        capsule_state="separated",
                    )

        col_name = "Capsule" if idx == 0 else f"Capsule_{idx}"
        fc.col_box(
            ctx,
            col_name,
            (ox, oy + 0.42 * sy, oz),
            (hx_b * 2.25, 2.05 * sy, lz_b * 1.18),
            parent=ctx.root,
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
