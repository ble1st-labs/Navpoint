#!/usr/bin/env python3
"""Generate static Rust fleet & weapon asset tables from released manifests.

Reads every `assets/manifest.d/*/manifest.json` and emits:
  - `crates/simulation/src/showroom_data.rs` (33 ships sorted by LOD0 length)
  - `crates/game/src/fleet_manifest_data.rs` (33 ships with LOD0/1/2 GLBs,
    exact hardpoint positions/quaternions, matched weapon GLBs, plus all 28
    standalone catalog weapon GLB paths)

Run from the repository root with `PYTHONDONTWRITEBYTECODE=1 python3`.
"""

from __future__ import annotations

import json
import pathlib
from typing import Any

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
MANIFEST_DIR = REPO_ROOT / "assets" / "manifest.d"
RUNTIME_DIR = REPO_ROOT / "assets" / "runtime"
SIM_OUT = REPO_ROOT / "crates" / "simulation" / "src" / "showroom_data.rs"
GAME_OUT = REPO_ROOT / "crates" / "game" / "src" / "fleet_manifest_data.rs"

# Ships whose turret role is primarily point-defense / fleet escort screen.
PD_TURRET_SHIPS = {
    "ship.concept.17.konvoischild",
    "ship.concept.25.kronentraeger",
    "ship.concept.26.landungsfalke",
    "ship.concept.27.luftschild",
    "ship.concept.29.minengeleit",
}

# Civilian/industrial/support ships whose turrets are defense-pulse mounts.
DEFENSE_TURRET_SHIPS = {
    "ship.concept.01.werft",
    "ship.concept.02.reparaturwerft",
    "ship.concept.03.bergungswerft",
    "ship.concept.07.karawane",
    "ship.concept.08.kontor",
    "ship.concept.09.kurier",
    "ship.concept.10.vermessungsstern",
    "ship.concept.12.gassammler",
    "ship.concept.23.aussenpostentank",
    "ship.concept.24.tanker",
    "ship.concept.30.minenjaeger",
}

# Ships with heavy fixed cannons (kinetic/slugger focus) vs heavy fixed energy.
HEAVY_CANNON_SHIPS = {
    "ship.concept.15.dauerwache",
    "ship.concept.28.sturmgeleit",
}

HEAVY_ENERGY_SHIPS = {
    "ship.concept.16.tiefenjaeger",
    "ship.concept.19.kuestenspeer",
    "ship.concept.21.glaskanne",
    "ship.concept.27.luftschild",
}


def size_tier(length: float) -> str:
    if length < 50.0:
        return "s"
    if length < 160.0:
        return "m"
    return "l"


def select_weapon_glb(asset_id: str, length: float, hp: dict[str, Any]) -> str:
    """Select the released weapon GLB matching ship class, size, and hardpoint."""
    hp_id = hp["id"]
    hp_type = hp.get("hardpoint_type", "")
    tier = size_tier(length)

    # Exact parity with active simulation loadouts in `crates/game/src/weapon_assets.rs`.
    if asset_id == "ship.m2.scout":
        if hp_type == "FixedForward":
            return "weapons/fixed_pulse.lod0.glb"
        return "reference/turret_pulse.lod0.glb"
    if asset_id == "ship.m2.standard":
        if hp_type in ("FixedForward", "Fixed") or hp_id == "standard_external_fixed":
            return "weapons/fixed_pulse.lod0.glb"
        return "reference/turret_pulse.lod0.glb"
    if asset_id == "ship.m2.hauler":
        return "reference/weapon.turret_pulse_1.m.lod0.glb"
    if asset_id == "ship.concept.11.schuerfer":
        if hp_type == "Utility":
            return "weapons/weapon.mining_beam_fixed_1.m.lod0.glb"
        return "reference/weapon.turret_pulse_1.m.lod0.glb"

    if hp_type in ("Turret", "RotatingTurret"):
        if asset_id in PD_TURRET_SHIPS:
            # Mix PD turrets on side/escort mounts and heavy turrets on main dorsal batteries
            # for Destroyers, while pure escort/carrier PD ships mount PD turrets cleanly.
            is_side = abs(hp.get("local_rotation_quaternion_xyzw", [0, 0, 0, 1])[2]) > 0.5
            if asset_id == "ship.concept.27.luftschild" and not is_side:
                return f"reference/weapon.turret_pulse_1.{tier}.lod0.glb"
            return f"weapons/weapon.point_defense_1.{tier}.lod0.glb"
        if asset_id in DEFENSE_TURRET_SHIPS:
            return f"weapons/weapon.defense_pulse_1.{tier}.lod0.glb"
        if tier == "s":
            return "reference/turret_pulse.lod0.glb"
        return f"reference/weapon.turret_pulse_1.{tier}.lod0.glb"

    if hp_type in ("Fixed", "FixedForward"):
        if asset_id in HEAVY_CANNON_SHIPS:
            return f"weapons/weapon.heavy_fixed_cannon_1.{tier}.lod0.glb"
        if asset_id in HEAVY_ENERGY_SHIPS:
            return f"weapons/weapon.heavy_fixed_energy_1.{tier}.lod0.glb"
        if tier == "s":
            return "weapons/fixed_pulse.lod0.glb"
        return f"weapons/weapon.fixed_pulse_1.{tier}.lod0.glb"

    if hp_type == "Missile":
        return f"weapons/weapon.missile_1.{tier}.lod0.glb"

    if hp_type == "Utility":
        return f"weapons/weapon.mining_beam_fixed_1.{tier}.lod0.glb"

    if hp_type == "External":
        # Universal external pods (e.g. 13 Wechselwerk) mount medium pulse turrets.
        if tier == "s":
            return "reference/turret_pulse.lod0.glb"
        return f"reference/weapon.turret_pulse_1.{tier}.lod0.glb"

    raise ValueError(f"Unhandled hardpoint type {hp_type!r} on {asset_id}/{hp_id}")


def fmt_f32(value: float) -> str:
    if abs(value) < 1e-6:
        value = 0.0
    text = f"{value:.4f}".rstrip("0").rstrip(".")
    if "." not in text:
        text += ".0"
    return text


def fmt_quat(q: list[float]) -> str:
    qx, qy, qz, qw = q
    if abs(qx) < 1e-5 and abs(qy) < 1e-5 and abs(qz) < 1e-5 and abs(qw - 1.0) < 1e-5:
        return "Quat::IDENTITY"
    s2 = 0.7071067811865476
    if abs(qx) < 1e-5 and abs(qy) < 1e-5 and abs(qz - s2) < 1e-4 and abs(qw - s2) < 1e-4:
        return "Quat::from_xyzw(0.0, 0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2)"
    if abs(qx) < 1e-5 and abs(qy) < 1e-5 and abs(qz + s2) < 1e-4 and abs(qw - s2) < 1e-4:
        return "Quat::from_xyzw(0.0, 0.0, -FRAC_1_SQRT_2, FRAC_1_SQRT_2)"
    return (
        f"Quat::from_xyzw({fmt_f32(qx)}, {fmt_f32(qy)}, {fmt_f32(qz)}, {fmt_f32(qw)})"
    )


def main() -> None:
    ships: list[dict[str, Any]] = []
    weapons: list[tuple[str, str]] = []

    for mpath in sorted(MANIFEST_DIR.glob("*/manifest.json")):
        data = json.loads(mpath.read_text(encoding="utf-8"))
        for asset in data.get("assets", []):
            aid = asset.get("asset_id")
            if not aid:
                continue
            b0 = asset.get("bounds", {}).get("LOD0")
            if not b0:
                continue
            outs = {
                o["lod"]: o["path"].replace("assets/runtime/", "")
                for o in asset.get("outputs", [])
                if o.get("role") == "visible" and "lod" in o
            }
            if aid.startswith("ship."):
                min_x, min_y, min_z = b0["min"]
                max_x, max_y, max_z = b0["max"]
                width = max_x - min_x
                height = max_y - min_y
                length = max_z - min_z
                for lod in ("LOD0", "LOD1", "LOD2"):
                    rel = outs[lod]
                    assert (RUNTIME_DIR / rel).is_file(), f"Missing {rel}"
                hardpoints = []
                for hp in asset.get("hardpoints", []):
                    w_glb = select_weapon_glb(aid, length, hp)
                    assert (RUNTIME_DIR / w_glb).is_file(), f"Missing weapon {w_glb}"
                    hardpoints.append(
                        {
                            "id": hp["id"],
                            "pos": hp["local_position"],
                            "quat": hp.get("local_rotation_quaternion_xyzw", [0.0, 0.0, 0.0, 1.0]),
                            "weapon_glb": w_glb,
                        }
                    )
                ships.append(
                    {
                        "asset_id": aid,
                        "length": length,
                        "width": width,
                        "height": height,
                        "min_x": min_x,
                        "max_x": max_x,
                        "min_z": min_z,
                        "max_z": max_z,
                        "lod0": outs["LOD0"],
                        "lod1": outs["LOD1"],
                        "lod2": outs["LOD2"],
                        "hardpoints": hardpoints,
                    }
                )
            elif (
                asset.get("category") == "weapon"
                or aid.startswith("weapon.")
                or aid in ("fixed_pulse", "turret_pulse")
            ):
                rel = outs["LOD0"]
                assert (RUNTIME_DIR / rel).is_file(), f"Missing weapon {rel}"
                weapons.append((aid, rel))

    ships.sort(key=lambda s: (s["length"], s["asset_id"]))
    weapons.sort(key=lambda item: item[0])

    assert len(ships) == 33, f"Expected 33 ships, found {len(ships)}"
    assert len(weapons) == 28, f"Expected 28 weapons, found {len(weapons)}"

    # 1. Emit simulation showroom ship dimensions table.
    sim_lines = [
        "// @generated by scripts/blender/export_rust_fleet_catalog.py — do not edit manually.",
        "",
        "/// Exact LOD0 hull dimensions of one released ship asset, sorted by length ascending.",
        "#[derive(Debug, Clone, Copy, PartialEq)]",
        "pub struct ShowroomShipSpec {",
        "    pub asset_id: &'static str,",
        "    pub length: f32,",
        "    pub width: f32,",
        "    pub height: f32,",
        "    pub min_x: f32,",
        "    pub max_x: f32,",
        "    pub min_z: f32,",
        "    pub max_z: f32,",
        "}",
        "",
        "pub const SHOWROOM_SHIPS: &[ShowroomShipSpec] = &[",
    ]
    for s in ships:
        sim_lines.extend(
            [
                "    ShowroomShipSpec {",
                f'        asset_id: "{s["asset_id"]}",',
                f'        length: {fmt_f32(s["length"])},',
                f'        width: {fmt_f32(s["width"])},',
                f'        height: {fmt_f32(s["height"])},',
                f'        min_x: {fmt_f32(s["min_x"])},',
                f'        max_x: {fmt_f32(s["max_x"])},',
                f'        min_z: {fmt_f32(s["min_z"])},',
                f'        max_z: {fmt_f32(s["max_z"])},',
                "    },",
            ]
        )
    sim_lines.append("];")
    sim_lines.append("")
    SIM_OUT.write_text("\n".join(sim_lines), encoding="utf-8")

    # 2. Emit game runtime GLB manifest data for all 33 ships + 28 weapons.
    game_lines = [
        "// @generated by scripts/blender/export_rust_fleet_catalog.py — do not edit manually.",
        "",
        "use bevy::prelude::{Quat, Vec3};",
        "use core::f32::consts::FRAC_1_SQRT_2;",
        "",
        "/// Exact hardpoint mount transform and released weapon GLB for a ship asset.",
        "#[derive(Debug, Clone, Copy)]",
        "pub(crate) struct FleetHardpointMount {",
        "    pub(crate) id: &'static str,",
        "    pub(crate) local_position: Vec3,",
        "    pub(crate) local_rotation: Quat,",
        "    pub(crate) weapon_glb: &'static str,",
        "}",
        "",
        "/// Released runtime GLB paths, exact LOD0 dimensions, and weapon mounts for one ship.",
        "#[derive(Debug, Clone, Copy)]",
        "pub(crate) struct FleetShipAssetSpec {",
        "    pub(crate) asset_id: &'static str,",
        "    pub(crate) lod0_glb: &'static str,",
        "    pub(crate) lod1_glb: &'static str,",
        "    pub(crate) lod2_glb: &'static str,",
        "    pub(crate) length: f32,",
        "    pub(crate) width: f32,",
        "    pub(crate) height: f32,",
        "    pub(crate) hardpoints: &'static [FleetHardpointMount],",
        "}",
        "",
        "pub(crate) const FLEET_SHIP_ASSETS: &[FleetShipAssetSpec] = &[",
    ]
    for s in ships:
        game_lines.extend(
            [
                "    FleetShipAssetSpec {",
                f'        asset_id: "{s["asset_id"]}",',
                f'        lod0_glb: "{s["lod0"]}",',
                f'        lod1_glb: "{s["lod1"]}",',
                f'        lod2_glb: "{s["lod2"]}",',
                f'        length: {fmt_f32(s["length"])},',
                f'        width: {fmt_f32(s["width"])},',
                f'        height: {fmt_f32(s["height"])},',
                "        hardpoints: &[",
            ]
        )
        for hp in s["hardpoints"]:
            px, py, pz = hp["pos"]
            game_lines.extend(
                [
                    "            FleetHardpointMount {",
                    f'                id: "{hp["id"]}",',
                    f"                local_position: Vec3::new({fmt_f32(px)}, {fmt_f32(py)}, {fmt_f32(pz)}),",
                    f'                local_rotation: {fmt_quat(hp["quat"])},',
                    f'                weapon_glb: "{hp["weapon_glb"]}",',
                    "            },",
                ]
            )
        game_lines.extend(
            [
                "        ],",
                "    },",
            ]
        )
    game_lines.extend(
        [
            "];",
            "",
            "pub(crate) const WEAPON_ASSET_GLBS: &[(&str, &str)] = &[",
        ]
    )
    for aid, rel in weapons:
        game_lines.append(f'    ("{aid}", "{rel}"),')
    game_lines.append("];")
    game_lines.append("")
    GAME_OUT.write_text("\n".join(game_lines), encoding="utf-8")

    print(
        f"Generated {SIM_OUT.relative_to(REPO_ROOT)} ({len(ships)} ships) and "
        f"{GAME_OUT.relative_to(REPO_ROOT)} ({len(ships)} ships, {len(weapons)} weapons)."
    )


if __name__ == "__main__":
    main()
