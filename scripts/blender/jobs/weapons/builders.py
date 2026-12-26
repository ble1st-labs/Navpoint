"""Mobile-first modular Blender builders for all 25 weapon-group assets.

Every family has a distinct functional silhouette, AND S/M/L sizes switch
structural architecture (housing, cooling, mount, feed, optics) rather than
scaling or multiplying barrels. Built from shared weapon_kit modules with
strict LOD0 (250-950 tris) -> LOD1 (~45%) -> LOD2 (~20%) budgets for weak
Android GPUs (Core-M6 / Adreno 613, Galaxy A15 / Mali-G57 MC2).
"""
from __future__ import annotations

import math

from mathutils import Matrix, Vector

import bpy
import weapon_kit as wk

LODS = wk.LODS


def _setup_frames(ctx):
    job = ctx.job
    mount_def = job["validation"]["mounts"][0]
    mount = ctx.add_mount(mount_def["id"], location=mount_def["local_position"], **mount_def["properties"])
    parent = mount
    pivots = {}
    for pdef in job["validation"]["pivots"]:
        rig = {
            "axis": pdef["axis"], "min": pdef["min"], "max": pdef["max"],
            "rest": pdef["rest"], "source": pdef["source"], "convention": pdef["convention"],
        }
        pobj = ctx.add_pivot(pdef["id"], pdef["role"], parent, pdef["local_position"], rig)
        pivots[pdef["id"]] = pobj
        parent = pobj
    for mdef in job["validation"]["muzzles"]:
        m_parent = pivots.get(mdef["parent"], mount)
        ctx.add_muzzle(
            mdef["id"], m_parent, mdef["local_position"],
            role=mdef["role"], direction=mdef["local_direction"],
            transform_source=mdef["transform_source"],
        )
    return mount, pivots.get("PIVOT_YAW"), pivots.get("PIVOT_PITCH"), parent


def _pitch_y(ctx, default=0.9):
    for pdef in ctx.job["validation"].get("pivots", []):
        if pdef["id"] == "PIVOT_PITCH":
            return float(pdef["local_position"][1])
    return default


# ---------------------------------------------------------------------------
# 1. Fixed Pulse 1: H40 cassette | H50 armored block | M split-cheek | L yoke rail
# ---------------------------------------------------------------------------

def _build_fixed_pulse(ctx, lod, mount, body):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    is_h40 = ctx.asset_id.endswith(".h40")
    mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]
    wk.w_base_fixed(ctx, lod, mount, w, h, l, "utility")

    if size == "S" and is_h40:
        # S/H40: Ultra-flat flush interceptor insert cassette (no protruding barrel!).
        sections = [
            {"z": mz + 0.08, "hx": w * 0.34, "hy": h * 0.22, "cy": 0.02, "chamfer": 0.10},
            {"z": -l * 0.08, "hx": w * 0.48, "hy": h * 0.30, "cy": 0.04, "chamfer": 0.14},
            {"z": l * 0.44, "hx": w * 0.44, "hy": h * 0.26, "cy": 0.02, "chamfer": 0.12},
        ]
        if lod == "LOD2":
            sections = [sections[0], sections[-1]]
        wk.loft(ctx, lod, "BODY__ArmoredHousing", sections, "gunmetal", body)
        wk.box(ctx, lod, "EMITTER_0__Aperture", (mx, my, mz + 0.12), (w * 0.46, h * 0.26, 0.18), "warm_grey", body)
        wk.box(ctx, lod, "EMITTER_0__PulseCore", (mx, my, mz + 0.03), (w * 0.28, h * 0.14, 0.06), "engine", body)
        if lod != "LOD2":
            for side in (-1, 1):
                wk.box(ctx, lod, f"BODY__FlushFairing_{side}", (side * w * 0.46, 0.02, 0.05),
                       (0.10, h * 0.30, l * 0.62), "olive", body)
    elif size == "S":
        # S/H50 (`fixed_pulse`): Rugged armored pulse block with dorsal radiator shroud.
        sections = [
            {"z": mz + 0.26, "hx": w * 0.38, "hy": h * 0.34, "cy": 0.05, "chamfer": 0.12},
            {"z": -l * 0.05, "hx": w * 0.48, "hy": h * 0.42, "cy": 0.06, "chamfer": 0.15},
            {"z": l * 0.46, "hx": w * 0.42, "hy": h * 0.36, "cy": 0.05, "chamfer": 0.12},
        ]
        if lod == "LOD2":
            sections = [sections[0], sections[-1]]
        wk.loft(ctx, lod, "BODY__ArmoredHousing", sections, "gunmetal", body)
        wk.box(ctx, lod, "EMITTER_0__Frame", (mx, my, mz + 0.16), (w * 0.56, h * 0.46, 0.26), "warm_grey", body)
        wk.box(ctx, lod, "EMITTER_0__PulseCore", (mx, my, mz + 0.03), (w * 0.32, h * 0.24, 0.08), "engine", body)
        if lod != "LOD2":
            wk.w_radiator_bank(ctx, lod, body, "BODY__DorsalRad", (0.0, h * 0.48, l * 0.08),
                               (w * 0.54, 0.24, l * 0.44), fin_count=3)
        if lod == "LOD0":
            for side in (-1, 1):
                wk.box(ctx, lod, f"BODY__ArmorPlate_{side}", (side * w * 0.50, 0.06, l * 0.10),
                       (0.10, h * 0.50, l * 0.46), "dark_steel", body)
    elif size == "M":
        # M: Split-cheek open-channel capacitor emitter (twin sloped armor jaws around glowing energy track).
        wk.box(ctx, lod, "BODY__ArmoredHousing", (0.0, 0.06, l * 0.20),
               (w * 0.78, h * 0.68, l * 0.48), "gunmetal", body)
        for side in (-1, 1):
            # Angled magnetic jaw cheeks flanking the central energy channel.
            wk.loft(ctx, lod, f"BODY__MagnetJaw_{side}", [
                {"z": mz + 0.08, "hx": w * 0.16, "hy": h * 0.24, "cx": side * w * 0.30, "cy": 0.06, "chamfer": 0.06},
                {"z": -l * 0.02, "hx": w * 0.22, "hy": h * 0.34, "cx": side * w * 0.34, "cy": 0.06, "chamfer": 0.08},
            ], "dark_steel", body)
            if lod != "LOD2":
                wk.w_capacitor_pack(ctx, lod, body, f"BODY__SideCap_{side}",
                                    (side * w * 0.50, 0.08, l * 0.24), h * 0.26, l * 0.34, axis="Z", mat="utility")
        # Open central channel + glowing core at muzzle.
        wk.box(ctx, lod, "EMITTER_0__ChannelFloor", (0.0, -h * 0.14, -l * 0.22),
               (w * 0.36, 0.16, l * 0.48), "warm_grey", body)
        wk.box(ctx, lod, "EMITTER_0__PulseCore", (mx, my, mz + 0.10), (w * 0.28, h * 0.24, 0.16), "engine", body)
        if lod == "LOD0":
            wk.box(ctx, lod, "EMITTER_0__ChannelGlow", (0.0, 0.02, -l * 0.22),
                   (w * 0.16, 0.10, l * 0.42), "engine", body)
            wk.w_radiator_bank(ctx, lod, body, "BODY__RearRad", (0.0, h * 0.44, l * 0.22),
                               (w * 0.58, 0.26, l * 0.36), fin_count=3)
    else:
        # L: Heavy linear magnetic-yoke accelerator rail (3 stepped arches over central rail + dual cap drums).
        wk.loft(ctx, lod, "BODY__ArmoredHousing", [
            {"z": -l * 0.02, "hx": w * 0.46, "hy": h * 0.38, "cy": 0.08, "chamfer": 0.18},
            {"z": l * 0.28, "hx": w * 0.52, "hy": h * 0.44, "cy": 0.10, "chamfer": 0.20},
            {"z": l * 0.48, "hx": w * 0.40, "hy": h * 0.34, "cy": 0.06, "chamfer": 0.16},
        ], "gunmetal", body)
        # Long lower rail spine extending to the front muzzle.
        wk.box(ctx, lod, "BODY__RailBed", (0.0, -h * 0.16, -l * 0.22),
               (w * 0.56, h * 0.30, l * 0.54), "dark_steel", body)
        wk.box(ctx, lod, "EMITTER_0__PulseCore", (mx, my, mz + 0.14),
               (w * 0.34, h * 0.26, 0.24), "engine", body)
        # 3 stepped magnetic yoke bridges over the open accelerator track.
        yoke_z = (-l * 0.42, -l * 0.26, -l * 0.10) if lod != "LOD2" else (-l * 0.38, -l * 0.14)
        for idx, z in enumerate(yoke_z):
            wk.box(ctx, lod, f"YOKE_{idx}__TopArch", (0.0, h * 0.34, z),
                   (w * 0.68, 0.18, 0.30), "warm_grey", body)
            for side in (-1, 1):
                wk.box(ctx, lod, f"YOKE_{idx}__Post_{side}", (side * w * 0.32, 0.08, z),
                       (0.18, h * 0.56, 0.28), "gunmetal", body)
        for side in (-1, 1):
            wk.w_capacitor_pack(ctx, lod, body, f"BODY__CapDrum_{side}",
                                (side * w * 0.52, 0.10, l * 0.22), h * 0.28, l * 0.36, axis="Z", mat="utility")
            if lod == "LOD0":
                wk.box(ctx, lod, f"BODY__RadWing_{side}", (side * w * 0.68, 0.12, l * 0.26),
                       (0.14, h * 0.58, l * 0.30), "warm_grey", body)
        if lod == "LOD0":
            wk.box(ctx, lod, "EMITTER_0__TrackGlow", (0.0, 0.04, -l * 0.24),
                   (w * 0.22, 0.10, l * 0.44), "engine", body)


# ---------------------------------------------------------------------------
# 2. Defense Pulse 1: S mushroom capsule | M V-shield turret | L citadel + sensor bridge
# ---------------------------------------------------------------------------

def _build_defense_pulse(ctx, lod, mount, yaw, pitch):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    base = ctx.job["base"]
    py = _pitch_y(ctx, 0.9)
    style = "low" if size == "S" else ("yoke" if size == "M" else "casemate")
    wk.w_base_turret(ctx, lod, mount, yaw, base["radius"], base["height"], py, "warm_grey", style=style)

    if size == "S":
        # S: Closed 360° mushroom/dome defense capsule with wrap sensor band.
        sections = [
            {"z": -l * 0.48, "hx": w * 0.34, "hy": h * 0.24, "cy": 0.04, "chamfer": 0.12},
            {"z": -l * 0.12, "hx": w * 0.54, "hy": h * 0.42, "cy": 0.10, "chamfer": 0.24},
            {"z": l * 0.24, "hx": w * 0.52, "hy": h * 0.40, "cy": 0.10, "chamfer": 0.24},
            {"z": l * 0.48, "hx": w * 0.34, "hy": h * 0.28, "cy": 0.06, "chamfer": 0.14},
        ]
        if lod == "LOD2":
            sections = [sections[0], sections[1], sections[-1]]
        wk.loft(ctx, lod, "BODY__DomeHousing", sections, "gunmetal", pitch)
        if lod != "LOD2":
            wk.ring(ctx, lod, "BODY__SensorBand", (0.0, h * 0.44, 0.04),
                    w * 0.42, w * 0.30, 0.16, "sensor", pitch, axis="Y", segments=10)
            wk.box(ctx, lod, "BODY__TopCap", (0.0, h * 0.56, 0.04), (w * 0.52, 0.14, l * 0.36), "olive", pitch)
        mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]
        wk.box(ctx, lod, "EMITTER_0__SlotFrame", (mx, my, mz + 0.16), (w * 0.44, h * 0.34, 0.24), "warm_grey", pitch)
        wk.box(ctx, lod, "EMITTER_0__Core", (mx, my, mz + 0.04), (w * 0.24, h * 0.18, 0.08), "engine", pitch)
    elif size == "M":
        # M: Armored V-shield defense turret with twin side heat exchangers.
        wk.loft(ctx, lod, "BODY__DomeHousing", [
            {"z": -l * 0.40, "hx": w * 0.42, "hy": h * 0.36, "cy": 0.06, "chamfer": 0.14},
            {"z": 0.05, "hx": w * 0.48, "hy": h * 0.44, "cy": 0.08, "chamfer": 0.16},
            {"z": l * 0.44, "hx": w * 0.40, "hy": h * 0.36, "cy": 0.06, "chamfer": 0.14},
        ], "gunmetal", pitch)
        # Bold angled V-shaped front armor shields.
        for side in (-1, 1):
            wk.box(ctx, lod, f"BODY__VShield_{side}", (side * w * 0.36, 0.10, -l * 0.36),
                   (w * 0.46, h * 0.88, 0.22), "olive", pitch, rotation=Matrix.Rotation(side * 0.30, 4, "Y"))
            wk.w_radiator_bank(ctx, lod, pitch, f"BODY__SideHeatEx_{side}",
                               (side * w * 0.54, 0.06, l * 0.14), (0.34, h * 0.56, l * 0.42), fin_count=3)
        if lod != "LOD2":
            wk.w_optic_unit(ctx, lod, pitch, "BODY__Optic", (0.0, h * 0.58, -0.10), (0.48, 0.24, 0.56), style="pod")
        for i, mdef in enumerate(ctx.job["validation"]["muzzles"]):
            mx, my, mz = mdef["local_position"]
            wk.box(ctx, lod, f"EMITTER_{i}__Hood", (mx, my, mz + 0.26), (0.44, 0.40, 0.48), "dark_steel", pitch)
            wk.box(ctx, lod, f"EMITTER_{i}__Core", (mx, my, mz + 0.04), (0.24, 0.20, 0.08), "engine", pitch)
    else:
        # L: Citadel bastion turret with octagonal armored head + elevated overhead radar bridge.
        wk.loft(ctx, lod, "BODY__DomeHousing", [
            {"z": -l * 0.44, "hx": w * 0.46, "hy": h * 0.40, "cy": 0.06, "chamfer": 0.22},
            {"z": 0.05, "hx": w * 0.54, "hy": h * 0.48, "cy": 0.08, "chamfer": 0.26},
            {"z": l * 0.46, "hx": w * 0.46, "hy": h * 0.40, "cy": 0.06, "chamfer": 0.22},
        ], "gunmetal", pitch)
        # Elevated overhead radar bridge spanning across the bastion roof.
        for side in (-1, 1):
            wk.box(ctx, lod, f"BRIDGE__Pylon_{side}", (side * w * 0.42, h * 0.62, 0.18),
                   (0.24, h * 0.52, 0.54), "dark_steel", pitch)
            if lod != "LOD2":
                wk.w_radiator_bank(ctx, lod, pitch, f"BODY__BastionRad_{side}",
                                   (side * w * 0.58, 0.08, l * 0.10), (0.36, h * 0.64, l * 0.44), fin_count=3)
        wk.w_optic_unit(ctx, lod, pitch, "BRIDGE__OverheadRadar",
                        (0.0, h * 0.88, 0.18), (w * 0.82, 0.34, 0.44), style="aesa")
        for i, mdef in enumerate(ctx.job["validation"]["muzzles"]):
            mx, my, mz = mdef["local_position"]
            wk.box(ctx, lod, f"EMITTER_{i}__Casemate", (mx, my, mz + 0.34), (0.64, 0.56, 0.64), "dark_steel", pitch)
            wk.box(ctx, lod, f"EMITTER_{i}__Rim", (mx, my, mz + 0.08), (0.58, 0.48, 0.16), "warm_grey", pitch)
            wk.box(ctx, lod, f"EMITTER_{i}__Core", (mx, my, mz + 0.02), (0.34, 0.26, 0.08), "engine", pitch)


# ---------------------------------------------------------------------------
# 3. Point Defense 1: S optic-ball CIWS | M Phalanx radome CIWS | L AESA battery
# ---------------------------------------------------------------------------

def _build_point_defense(ctx, lod, mount, yaw, pitch):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    base = ctx.job["base"]
    py = _pitch_y(ctx, 0.9)
    wk.w_base_turret(ctx, lod, mount, yaw, base["radius"], base["height"], py,
                     "warm_grey", style="low" if size == "S" else "yoke")

    if size == "S":
        # S: Optic-Ball CIWS — dominant spherical tracking ball right beside compact rapid emitter.
        wk.box(ctx, lod, "BODY__CompactGimbal", (0.0, 0.04, 0.10), (w * 0.88, h * 0.56, l * 0.42), "gunmetal", pitch)
        wk.w_optic_unit(ctx, lod, pitch, "RADAR", (w * 0.28, 0.12, -0.10), (0.36, 0.36, 0.36), style="sphere")
        mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]
        wk.cyl(ctx, lod, "EMITTER_0__StubBarrel", (mx, my, mz * 0.58), 0.16, abs(mz) * 0.78, "dark_steel", pitch, axis="Z", segments=8)
        wk.box(ctx, lod, "EMITTER_0__FlashCollar", (mx, my, mz + 0.10), (0.28, 0.28, 0.18), "hazard", pitch)
        if lod == "LOD0":
            wk.cyl(ctx, lod, "EMITTER_0__Core", (mx, my, mz + 0.02), 0.10, 0.06, "engine", pitch, axis="Z", segments=6)
    elif size == "M":
        # M: Phalanx-style Radome CIWS — tall upright white/warm-grey radome cylinder dominates silhouette!
        wk.box(ctx, lod, "BODY__CompactGimbal", (0.0, -0.06, 0.08), (w * 0.76, h * 0.56, l * 0.46), "gunmetal", pitch)
        wk.w_optic_unit(ctx, lod, pitch, "RADAR", (0.0, h * 0.68, 0.06), (0.44, 0.96, 0.44), style="radome")
        mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]
        wk.cyl(ctx, lod, "EMITTER_0__Barrel", (mx, my, mz * 0.56), 0.18, abs(mz) * 0.80, "dark_steel", pitch, axis="Z", segments=8)
        wk.ring(ctx, lod, "EMITTER_0__CoolCollar", (mx, my, mz + 0.16), 0.28, 0.16, 0.22, "hazard", pitch, axis="Z", segments=8)
        if lod != "LOD2":
            wk.cyl(ctx, lod, "AMMO__Drum", (0.0, -h * 0.38, 0.12), 0.30, 0.68, "olive", pitch, axis="X", segments=8)
    else:
        # L: AESA Flat-Panel Phased-Array Battery — wide angled radar cheeks flanking twin rapid emitters.
        wk.box(ctx, lod, "BODY__CompactGimbal", (0.0, 0.08, 0.22), (w * 0.78, h * 0.68, l * 0.52), "gunmetal", pitch)
        for side in (-1, 1):
            # Angled flat AESA phased-array panels!
            wk.box(ctx, lod, f"RADAR__CheekFrame_{side}", (side * w * 0.48, 0.16, -0.10),
                   (0.24, h * 0.84, l * 0.36), "dark_steel", pitch, rotation=Matrix.Rotation(side * 0.45, 4, "Y"))
            wk.box(ctx, lod, f"RADAR__Array_{side}" if side > 0 else "RADAR__Array",
                   (side * w * 0.56, 0.16, -0.22),
                   (0.10, h * 0.66, l * 0.28), "warm_grey", pitch, rotation=Matrix.Rotation(side * 0.45, 4, "Y"))
        if lod != "LOD2":
            wk.w_radiator_bank(ctx, lod, pitch, "BODY__RearCooler", (0.0, 0.18, l * 0.44),
                               (w * 0.64, h * 0.54, 0.46), fin_count=3)
            wk.w_optic_unit(ctx, lod, pitch, "RADAR__TopSensor", (0.0, h * 0.58, 0.08), (0.46, 0.26, 0.52), style="pod")
        for i, mdef in enumerate(ctx.job["validation"]["muzzles"]):
            mx, my, mz = mdef["local_position"]
            wk.cyl(ctx, lod, f"EMITTER_{i}__Barrel", (mx, my, mz * 0.56), 0.16, abs(mz) * 0.82, "dark_steel", pitch, axis="Z", segments=8)
            wk.box(ctx, lod, f"EMITTER_{i}__Muzzle", (mx, my, mz + 0.12), (0.28, 0.28, 0.20), "hazard", pitch)


# ---------------------------------------------------------------------------
# 4. Missile 1 (Rotating!): S clip-pod pylon | M box-launcher doors | L twin-pod mast
# ---------------------------------------------------------------------------

def _build_missile(ctx, lod, mount, yaw, pitch):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    base = ctx.job["base"]
    py = _pitch_y(ctx, 0.8)
    style = "pylon" if size == "S" else ("box_yoke" if size == "M" else "twin_mast")
    wk.w_base_missile(ctx, lod, mount, yaw, base["radius"], base["height"], py, style=style)

    if size == "S":
        # S: Sleek aerodynamic snap-on clip-pod with conical exhaust tail.
        sections = [
            {"z": -l * 0.40, "hx": w * 0.44, "hy": h * 0.38, "cy": 0.02, "chamfer": 0.14},
            {"z": l * 0.18, "hx": w * 0.48, "hy": h * 0.42, "cy": 0.02, "chamfer": 0.16},
            {"z": l * 0.52, "hx": w * 0.24, "hy": h * 0.22, "cy": 0.02, "chamfer": 0.08},
        ]
        if lod == "LOD2":
            sections = [sections[0], sections[-1]]
        wk.loft(ctx, lod, "POD__MainCase", sections, "gunmetal", pitch)
        if lod != "LOD2":
            wk.box(ctx, lod, "POD__ClipStrap", (0.0, 0.02, -0.05), (w * 1.04, h * 0.90, 0.34), "hazard", pitch)
            wk.cyl(ctx, lod, "POD__ExhaustCone", (0.0, 0.02, l * 0.54), w * 0.24, 0.28, "dark_steel", pitch, axis="Z", segments=8)
    elif size == "M":
        # M: Armored box-launcher with angled open front launch doors & heavy rear blast deflector.
        wk.loft(ctx, lod, "POD__MainCase", [
            {"z": -l * 0.38, "hx": w * 0.48, "hy": h * 0.42, "cy": 0.04, "chamfer": 0.12},
            {"z": l * 0.36, "hx": w * 0.50, "hy": h * 0.44, "cy": 0.04, "chamfer": 0.14},
        ], "gunmetal", pitch)
        # Angled protective launch doors hinged open top/bottom at the front!
        wk.box(ctx, lod, "POD__TopDoor", (0.0, h * 0.56, -l * 0.42),
               (w * 0.94, 0.12, 0.58), "olive", pitch, rotation=Matrix.Rotation(0.42, 4, "X"))
        wk.box(ctx, lod, "POD__BottomDoor", (0.0, -h * 0.46, -l * 0.42),
               (w * 0.94, 0.12, 0.44), "olive", pitch, rotation=Matrix.Rotation(-0.35, 4, "X"))
        # Sloped rear exhaust blast deflector.
        wk.box(ctx, lod, "POD__BlastDeflector", (0.0, 0.08, l * 0.48),
               (w * 1.04, h * 0.92, 0.20), "dark_steel", pitch, rotation=Matrix.Rotation(-0.22, 4, "X"))
        if lod != "LOD2":
            wk.w_optic_unit(ctx, lod, pitch, "POD__SensorBar", (0.0, h * 0.58, 0.12), (w * 0.54, 0.20, 0.44), style="pod")
            for side in (-1, 1):
                wk.box(ctx, lod, f"POD__HazardStripe_{side}", (side * w * 0.52, 0.04, -l * 0.12),
                       (0.08, h * 0.62, 0.36), "hazard", pitch)
    else:
        # L: Twin-pod cradle battery — two armored 2x2 pods flanking a central target-illuminator mast!
        wk.box(ctx, lod, "POD__MainCase", (0.0, 0.04, 0.0), (0.86, h * 0.56, l * 0.48), "dark_steel", pitch)
        wk.w_optic_unit(ctx, lod, pitch, "POD__IlluminatorMast", (0.0, h * 0.68, -0.25), (0.48, 0.42, 0.66), style="aesa")
        for side in (-1, 1):
            cx = side * 1.08
            wk.loft(ctx, lod, f"POD__WingBox_{side}", [
                {"z": -l * 0.38, "hx": 0.56, "hy": h * 0.44, "cx": cx, "cy": 0.04, "chamfer": 0.12},
                {"z": l * 0.36, "hx": 0.58, "hy": h * 0.46, "cx": cx, "cy": 0.04, "chamfer": 0.14},
            ], "gunmetal", pitch)
            wk.box(ctx, lod, f"POD__BlastShield_{side}", (cx, 0.04, l * 0.44),
                   (1.22, h * 0.94, 0.18), "dark_steel", pitch)
            if lod != "LOD2":
                wk.box(ctx, lod, f"POD__TopLid_{side}", (cx, h * 0.52, -0.02), (1.06, 0.14, l * 0.68), "olive", pitch)
                wk.box(ctx, lod, f"POD__HazardBand_{side}", (cx + side * 0.59, 0.04, -l * 0.14),
                       (0.08, h * 0.66, 0.36), "hazard", pitch)

    cell_r = 0.16 if size == "S" else (0.20 if size == "M" else 0.19)
    for i, mdef in enumerate(ctx.job["validation"]["muzzles"]):
        mx, my, mz = mdef["local_position"]
        wk.cyl(ctx, lod, f"CELL_{i}__Tube", (mx, my, mz + 0.14), cell_r, 0.24, "dark_steel", pitch, axis="Z", segments=6)
        if lod == "LOD0":
            wk.cyl(ctx, lod, f"CELL_{i}__Warhead", (mx, my, mz + 0.10), cell_r * 0.52, 0.14,
                   "hazard", pitch, axis="Z", segments=6, radius_top=0.04)


# ---------------------------------------------------------------------------
# 5. Heavy Fixed Energy 1: S prism wedge | M tuning-fork prongs | L 3-rail spinal cage
# ---------------------------------------------------------------------------

def _build_heavy_energy(ctx, lod, mount, body):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]
    wk.w_base_fixed(ctx, lod, mount, w, h, l, "utility")

    if size == "S":
        # S: Compact brutal prism-wedge concentrator (open glowing front focus slot, zero round barrel!).
        wk.loft(ctx, lod, "BODY__RearCapacitor", [
            {"z": mz + 0.10, "hx": w * 0.28, "hy": h * 0.26, "cy": 0.08, "chamfer": 0.10},
            {"z": -l * 0.06, "hx": w * 0.48, "hy": h * 0.42, "cy": 0.08, "chamfer": 0.16},
            {"z": l * 0.46, "hx": w * 0.42, "hy": h * 0.38, "cy": 0.06, "chamfer": 0.14},
        ], "gunmetal", body)
        for side in (-1, 1):
            wk.box(ctx, lod, f"PRISM__Cheek_{side}", (side * w * 0.26, 0.08, mz + 0.55),
                   (w * 0.20, h * 0.56, 1.05), "dark_steel", body)
        wk.box(ctx, lod, "EMITTER_0__Lens", (mx, my, mz + 0.14), (w * 0.18, h * 0.40, 0.22), "engine", body)
        if lod != "LOD2":
            wk.w_radiator_bank(ctx, lod, body, "BODY__Cooler", (0.0, h * 0.48, l * 0.14),
                               (w * 0.62, 0.28, l * 0.42), fin_count=3)
    elif size == "M":
        # M: Tuning-fork dual-prong focus cradle + chunky rear HV capacitor block.
        wk.loft(ctx, lod, "BODY__RearCapacitor", [
            {"z": 0.10, "hx": w * 0.48, "hy": h * 0.44, "cy": 0.10, "chamfer": 0.16},
            {"z": l * 0.48, "hx": w * 0.42, "hy": h * 0.38, "cy": 0.08, "chamfer": 0.14},
        ], "gunmetal", body)
        wk.w_capacitor_pack(ctx, lod, body, "BODY__HVCore", (0.0, h * 0.48, l * 0.26), w * 0.26, l * 0.34, axis="Z", mat="utility")
        # Two long parallel field-coil tuning-fork arms.
        for side in (-1, 1):
            wk.box(ctx, lod, f"PRONG_{side}__Arm", (side * w * 0.38, 0.08, -l * 0.22),
                   (w * 0.20, h * 0.44, l * 0.56), "dark_steel", body)
            if lod != "LOD2":
                wk.box(ctx, lod, f"PRONG_{side}__CoilStrip", (side * w * 0.24, 0.08, -l * 0.22),
                       (0.08, h * 0.20, l * 0.48), "engine", body)
        # 2-3 suspended focus rings between the tuning-fork arms.
        ring_zs = (-l * 0.42, -l * 0.24, -l * 0.06) if lod == "LOD0" else (-l * 0.38, -l * 0.12)
        for i, z in enumerate(ring_zs):
            wk.ring(ctx, lod, f"COIL_{i}__Ring", (0.0, 0.08, z), w * 0.34, w * 0.20, 0.16, "warm_grey", body, axis="Z", segments=8)
        wk.cyl(ctx, lod, "EMITTER_0__Lens", (mx, my, mz + 0.08), w * 0.18, 0.14, "engine", body, axis="Z", segments=8)
    else:
        # L: Spinal 3-rail triangular magnetic cage projector + V-angled side radiator wings!
        wk.loft(ctx, lod, "BODY__RearCapacitor", [
            {"z": 0.20, "hx": w * 0.48, "hy": h * 0.44, "cy": 0.10, "chamfer": 0.18},
            {"z": l * 0.30, "hx": w * 0.52, "hy": h * 0.46, "cy": 0.10, "chamfer": 0.20},
            {"z": l * 0.48, "hx": w * 0.38, "hy": h * 0.34, "cy": 0.08, "chamfer": 0.14},
        ], "gunmetal", body)
        # 3 triangular cage rails around an open beam axis!
        for idx, ang in enumerate((0.0, 2.0944, 4.1888)):
            rx = math.sin(ang) * w * 0.38
            ry = 0.10 + math.cos(ang) * h * 0.34
            wk.box(ctx, lod, f"CAGE_{idx}__Rail", (rx, ry, -l * 0.22),
                   (w * 0.15, h * 0.18, l * 0.56), "dark_steel", body)
            if lod == "LOD0":
                wk.box(ctx, lod, f"CAGE_{idx}__Glow", (rx * 0.72, ry, -l * 0.22),
                       (0.08, 0.08, l * 0.48), "engine", body)
        for side in (-1, 1):
            # V-angled radiator wings on the heavy reactor block.
            wk.box(ctx, lod, f"RAD_{side}__Wing", (side * w * 0.68, 0.24, l * 0.24),
                   (0.16, h * 0.76, l * 0.32), "utility", body, rotation=Matrix.Rotation(side * 0.38, 4, "Z"))
            if lod != "LOD2":
                wk.w_capacitor_pack(ctx, lod, body, f"BODY__SideCap_{side}",
                                    (side * w * 0.48, -0.06, l * 0.26), h * 0.22, l * 0.32, axis="Z", mat="warm_grey")
        coils = (-l * 0.44, -l * 0.28, -l * 0.12) if lod != "LOD2" else (-l * 0.40, -l * 0.16)
        for i, z in enumerate(coils):
            wk.ring(ctx, lod, f"COIL_{i}__Ring", (0.0, 0.10, z), w * 0.40, w * 0.26, 0.16, "warm_grey", body, axis="Z", segments=9)
        wk.cyl(ctx, lod, "EMITTER_0__Lens", (mx, my, mz + 0.10), w * 0.22, 0.16, "engine", body, axis="Z", segments=8)


# ---------------------------------------------------------------------------
# 6. Heavy Fixed Cannon 1: S side-mag autocannon | M recoil naval gun | L girder siege gun
# ---------------------------------------------------------------------------

def _build_heavy_cannon(ctx, lod, mount, body):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]
    wk.w_base_fixed(ctx, lod, mount, w, h, l, "hazard")

    if size == "S":
        # S: Compact autocannon with prominent olive side ammo box (zero cyan glow!).
        wk.loft(ctx, lod, "BODY__Breech", [
            {"z": -l * 0.08, "hx": w * 0.38, "hy": h * 0.36, "cy": 0.10, "chamfer": 0.10},
            {"z": l * 0.42, "hx": w * 0.36, "hy": h * 0.34, "cy": 0.10, "chamfer": 0.10},
        ], "gunmetal", body)
        wk.box(ctx, lod, "BODY__SideAmmoBox", (w * 0.56, 0.06, l * 0.14),
               (w * 0.40, h * 0.62, l * 0.30), "olive", body)
        wk.cyl(ctx, lod, "BARREL_0__Tube", (mx, my, mz * 0.56), 0.18, abs(mz) * 0.84, "dark_steel", body, axis="Z", segments=8)
        wk.box(ctx, lod, "BARREL_0__Brake", (mx, my, mz + 0.18), (0.46, 0.40, 0.38), "warm_grey", body)
        wk.cyl(ctx, lod, "BARREL_0__Bore", (mx, my, mz + 0.01), 0.12, 0.08, "dark_steel", body, axis="Z", segments=8)
        if lod != "LOD2":
            wk.w_recoil_unit(ctx, lod, body, "BARREL_0__Recoil", (mx, my - 0.28, -l * 0.18), l * 0.32, 0.08)
    elif size == "M":
        # M: Heavy recoil-damped naval cannon — thick breech, underslung ammo drum, twin hydraulic pistons, bold muzzle brake.
        wk.loft(ctx, lod, "BODY__Breech", [
            {"z": -l * 0.02, "hx": w * 0.48, "hy": h * 0.44, "cy": 0.14, "chamfer": 0.14},
            {"z": l * 0.46, "hx": w * 0.44, "hy": h * 0.40, "cy": 0.12, "chamfer": 0.14},
        ], "gunmetal", body)
        wk.box(ctx, lod, "BODY__Mantlet", (0.0, 0.14, -l * 0.06), (w * 0.94, h * 0.80, 0.58), "dark_steel", body)
        # Prominent underslung cylindrical ammo drum!
        wk.cyl(ctx, lod, "BODY__AmmoDrum", (0.0, -h * 0.28, l * 0.14), h * 0.36, w * 0.96, "olive", body, axis="X", segments=8)
        wk.cyl(ctx, lod, "BARREL_0__Jacket", (mx, my, mz * 0.28), 0.38, abs(mz) * 0.44, "gunmetal", body, axis="Z", segments=8)
        wk.cyl(ctx, lod, "BARREL_0__Tube", (mx, my, mz * 0.56), 0.26, abs(mz) * 0.86, "dark_steel", body, axis="Z", segments=10)
        wk.box(ctx, lod, "BARREL_0__Brake", (mx, my, mz + 0.24), (0.78, 0.62, 0.56), "warm_grey", body)
        wk.cyl(ctx, lod, "BARREL_0__Bore", (mx, my, mz - 0.02), 0.19, 0.08, "dark_steel", body, axis="Z", segments=8)
        if lod != "LOD2":
            for side in (-1, 1):
                wk.w_recoil_unit(ctx, lod, body, f"BARREL_0__HydPiston_{side}",
                                 (side * 0.48, my - 0.10, mz * 0.32), abs(mz) * 0.48, 0.11)
        if lod == "LOD0":
            wk.box(ctx, lod, "BODY__HazardTrim", (0.0, h * 0.56, l * 0.16), (w * 0.64, 0.10, 0.42), "hazard", body)
    else:
        # L: Spinal siege/rail cannon — long girder support bed, heavy autoloader breech, side cassette, dual-chamber brake!
        wk.loft(ctx, lod, "BODY__Breech", [
            {"z": 0.05, "hx": w * 0.48, "hy": h * 0.46, "cy": 0.16, "chamfer": 0.16},
            {"z": l * 0.46, "hx": w * 0.44, "hy": h * 0.42, "cy": 0.14, "chamfer": 0.16},
        ], "gunmetal", body)
        # Heavy enclosed structural girder bed supporting the massive siege barrel.
        wk.box(ctx, lod, "BODY__GirderBed", (0.0, -h * 0.14, -l * 0.18),
               (w * 0.64, h * 0.36, l * 0.58), "dark_steel", body)
        wk.box(ctx, lod, "BODY__SideCassette", (w * 0.58, 0.14, l * 0.22),
               (w * 0.38, h * 0.72, l * 0.34), "olive", body)
        wk.cyl(ctx, lod, "BARREL_0__Jacket", (mx, my, mz * 0.26), 0.48, abs(mz) * 0.46, "gunmetal", body, axis="Z", segments=10)
        wk.cyl(ctx, lod, "BARREL_0__Tube", (mx, my, mz * 0.56), 0.34, abs(mz) * 0.88, "dark_steel", body, axis="Z", segments=10)
        # Iconic dual-chamber siege muzzle brake!
        wk.box(ctx, lod, "BARREL_0__Brake", (mx, my, mz + 0.38), (1.06, 0.80, 0.86), "warm_grey", body)
        wk.cyl(ctx, lod, "BARREL_0__Bore", (mx, my, mz - 0.03), 0.24, 0.08, "dark_steel", body, axis="Z", segments=8)
        if lod != "LOD2":
            wk.box(ctx, lod, "BARREL_0__BrakeSlotA", (mx, my, mz + 0.22), (1.10, 0.34, 0.18), "dark_steel", body)
            wk.box(ctx, lod, "BARREL_0__BrakeSlotB", (mx, my, mz + 0.54), (1.10, 0.34, 0.18), "dark_steel", body)
            wk.box(ctx, lod, "BODY__ExhaustStack", (0.0, h * 0.64, l * 0.32), (w * 0.38, 0.28, l * 0.22), "dark_steel", body)
            for side in (-1, 1):
                wk.w_recoil_unit(ctx, lod, body, f"BARREL_0__Recoil_{side}",
                                 (side * 0.58, my - 0.16, mz * 0.30), abs(mz) * 0.46, 0.13)
        if lod == "LOD0":
            wk.box(ctx, lod, "BODY__HazardTrim", (0.0, h * 0.60, l * 0.08), (w * 0.74, 0.12, 0.44), "hazard", body)


# ---------------------------------------------------------------------------
# 7. Mining Beam 1-F: S work emitter + bumper | M debris-shield cutter | L tri-collimator
# ---------------------------------------------------------------------------

def _build_mining_fixed(ctx, lod, mount, body):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]
    wk.w_base_fixed(ctx, lod, mount, w, h, l, "hazard")

    if size == "S":
        # S: Compact industrial work emitter with prominent Hazard-Orange roll-bar bumper.
        wk.box(ctx, lod, "BODY__Core", (0.0, 0.06, l * 0.14), (w * 0.84, h * 0.68, l * 0.56), "gunmetal", body)
        wk.box(ctx, lod, "BODY__HazardShroud", (0.0, 0.06, -l * 0.16), (w * 0.94, h * 0.76, l * 0.22), "hazard", body)
        wk.w_industrial_guard(ctx, lod, body, "GUARD", (0.0, 0.10, mz + 0.26), w * 0.92, h * 0.72, l * 0.24)
        wk.cyl(ctx, lod, "EMITTER_0__Housing", (mx, my, mz + 0.34), 0.30, 0.56, "dark_steel", body, axis="Z", segments=8)
        wk.cyl(ctx, lod, "EMITTER_0__BeamLens", (mx, my, mz + 0.04), 0.22, 0.08, "engine", body, axis="Z", segments=8)
        if lod != "LOD2":
            wk.w_optic_unit(ctx, lod, body, "BODY__Rangefinder", (w * 0.48, 0.16, -l * 0.10), (0.20, 0.20, 0.46), style="pod")
    elif size == "M":
        # M: Industrial cutter head with 3-sided angled dust/debris shield collar & utility coolant pipes.
        wk.box(ctx, lod, "BODY__Core", (0.0, 0.06, l * 0.16), (w * 0.82, h * 0.70, l * 0.58), "gunmetal", body)
        wk.box(ctx, lod, "BODY__HazardShroud", (0.0, 0.06, -l * 0.16), (w * 0.96, h * 0.80, l * 0.22), "hazard", body)
        # 3-sided angled debris/dust shield collar framing the stepped optics!
        wk.box(ctx, lod, "SHIELD__TopBaffle", (0.0, h * 0.54, mz + 0.46),
               (w * 1.06, 0.14, 0.86), "warm_grey", body, rotation=Matrix.Rotation(0.18, 4, "X"))
        for side in (-1, 1):
            wk.box(ctx, lod, f"SHIELD__SideBaffle_{side}", (side * w * 0.56, 0.06, mz + 0.46),
                   (0.14, h * 0.88, 0.86), "warm_grey", body, rotation=Matrix.Rotation(-side * 0.18, 4, "Y"))
            if lod != "LOD2":
                wk.cyl(ctx, lod, f"COOLANT__Pipe_{side}", (side * w * 0.46, -0.06, l * 0.12),
                       0.14, l * 0.62, "utility", body, axis="Z", segments=6)
        wk.cyl(ctx, lod, "EMITTER_0__OpticDrum", (mx, my, mz + 0.36), 0.42, 0.64, "dark_steel", body, axis="Z", segments=10)
        wk.cyl(ctx, lod, "EMITTER_0__BeamLens", (mx, my, mz + 0.04), 0.30, 0.08, "engine", body, axis="Z", segments=10)
    else:
        # L: Heavy triple-collimator — roll-cage frame with 3 converging triangular focus optics + dual transformer drums!
        wk.box(ctx, lod, "BODY__Core", (0.0, 0.06, l * 0.18), (w * 0.86, h * 0.72, l * 0.54), "gunmetal", body)
        wk.box(ctx, lod, "BODY__HazardShroud", (0.0, 0.06, -l * 0.14), (w * 0.98, h * 0.82, l * 0.24), "hazard", body)
        wk.w_industrial_guard(ctx, lod, body, "ROLLCAGE", (0.0, 0.10, mz + 0.52), w * 1.04, h * 0.92, l * 0.38)
        # 3 converging focus optics in a triangle around the central beam!
        for idx, ang in enumerate((0.0, 2.0944, 4.1888)):
            ox = math.sin(ang) * 0.48
            oy = my + math.cos(ang) * 0.42
            wk.cyl(ctx, lod, f"OPTIC_{idx}__LensPod", (ox, oy, mz + 0.38), 0.26, 0.66, "dark_steel", body, axis="Z", segments=8)
            if lod != "LOD2":
                wk.cyl(ctx, lod, f"OPTIC_{idx}__Glow", (ox, oy, mz + 0.06), 0.16, 0.08, "engine", body, axis="Z", segments=6)
        wk.cyl(ctx, lod, "EMITTER_0__BeamLens", (mx, my, mz + 0.08), 0.24, 0.10, "engine", body, axis="Z", segments=8)
        for side in (-1, 1):
            wk.w_capacitor_pack(ctx, lod, body, f"TRANS_{side}",
                                (side * w * 0.56, 0.08, l * 0.24), h * 0.28, l * 0.36, axis="Z", mat="utility")
        if lod == "LOD0":
            wk.w_radiator_bank(ctx, lod, body, "BODY__TopRad", (0.0, h * 0.54, l * 0.20),
                               (w * 0.68, 0.28, l * 0.34), fin_count=3)


# ---------------------------------------------------------------------------
# 8. Mining Beam 1-T: S swing-arm head | M hydraulic excavator yoke | L counterweight crane
# ---------------------------------------------------------------------------

def _build_mining_turret(ctx, lod, mount, yaw, pitch):
    w, h, l = ctx.job["geometry"]["body_dimensions"]
    size = ctx.job["size"]
    base = ctx.job["base"]
    py = _pitch_y(ctx, 0.9)
    mx, my, mz = ctx.job["validation"]["muzzles"][0]["local_position"]

    if size == "S":
        # S: Articulated single-side swing-arm mining head + side floodlight/sensor.
        wk.w_base_turret(ctx, lod, mount, yaw, base["radius"], base["height"], py, "hazard", style="low")
        wk.box(ctx, lod, "YAW__SwingArm", (-w * 0.48, py * 0.62, 0.08), (0.24, py * 0.94, 0.56), "hazard", yaw)
        wk.box(ctx, lod, "BODY__Core", (0.0, 0.06, l * 0.08), (w * 0.78, h * 0.66, l * 0.52), "gunmetal", pitch)
        wk.box(ctx, lod, "BODY__HazardShroud", (0.0, 0.06, -l * 0.20), (w * 0.88, h * 0.72, 0.42), "hazard", pitch)
        wk.cyl(ctx, lod, "EMITTER_0__Drum", (mx, my, mz + 0.34), 0.30, 0.58, "dark_steel", pitch, axis="Z", segments=8)
        wk.cyl(ctx, lod, "EMITTER_0__BeamLens", (mx, my, mz + 0.04), 0.22, 0.08, "engine", pitch, axis="Z", segments=8)
        if lod != "LOD2":
            wk.w_optic_unit(ctx, lod, pitch, "BODY__Floodlight", (w * 0.48, 0.14, -l * 0.12), (0.22, 0.22, 0.42), style="pod")
    elif size == "M":
        # M: Hydraulic excavator yoke turret with thick orange crane arms & armored drag-cable arch.
        wk.w_base_turret(ctx, lod, mount, yaw, base["radius"], base["height"], py, "hazard", style="crane")
        wk.box(ctx, lod, "BODY__Core", (0.0, 0.06, l * 0.08), (w * 0.76, h * 0.68, l * 0.52), "gunmetal", pitch)
        wk.box(ctx, lod, "BODY__HazardShroud", (0.0, 0.06, -l * 0.22), (w * 0.88, h * 0.76, 0.46), "hazard", pitch)
        # Armored overhead power-cable drag track (excavator industrial look!).
        wk.box(ctx, lod, "CABLE__DragTrack", (0.0, h * 0.54, 0.08), (0.34, 0.24, l * 0.54), "utility", pitch)
        wk.cyl(ctx, lod, "EMITTER_0__Drum", (mx, my, mz + 0.40), 0.42, 0.72, "dark_steel", pitch, axis="Z", segments=10)
        wk.cyl(ctx, lod, "EMITTER_0__BeamLens", (mx, my, mz + 0.04), 0.30, 0.08, "engine", pitch, axis="Z", segments=10)
        if lod != "LOD2":
            wk.w_industrial_guard(ctx, lod, pitch, "GUARD", (0.0, 0.10, mz + 0.34), w * 0.86, h * 0.76, 0.0)
    else:
        # L: Heavy industrial slew-crane projector with big rear counterweight cooler + bold roll-cage hoop!
        wk.w_base_turret(ctx, lod, mount, yaw, base["radius"], base["height"], py, "hazard", style="crane")
        wk.box(ctx, lod, "BODY__Core", (0.0, 0.08, -0.05), (w * 0.82, h * 0.70, l * 0.46), "gunmetal", pitch)
        wk.box(ctx, lod, "BODY__HazardShroud", (0.0, 0.08, -l * 0.26), (w * 0.94, h * 0.78, 0.54), "hazard", pitch)
        # Massive rear counterweight cooling block (classic heavy crane silhouette!).
        wk.box(ctx, lod, "BODY__Counterweight", (0.0, 0.12, l * 0.34), (w * 0.96, h * 0.84, l * 0.30), "warm_grey", pitch)
        wk.w_industrial_guard(ctx, lod, pitch, "ROLLCAGE", (0.0, 0.14, mz + 0.56), w * 0.98, h * 0.88, l * 0.34)
        wk.cyl(ctx, lod, "EMITTER_0__Drum", (mx, my, mz + 0.44), 0.54, 0.82, "dark_steel", pitch, axis="Z", segments=10)
        wk.cyl(ctx, lod, "EMITTER_0__BeamLens", (mx, my, mz + 0.04), 0.38, 0.08, "engine", pitch, axis="Z", segments=10)
        if lod != "LOD2":
            wk.w_radiator_bank(ctx, lod, pitch, "BODY__CounterRad", (0.0, h * 0.62, l * 0.32),
                               (w * 0.74, 0.28, l * 0.24), fin_count=3)
            for side in (-1, 1):
                wk.cyl(ctx, lod, f"COOLANT__Tank_{side}", (side * w * 0.54, 0.08, l * 0.08),
                       0.24, l * 0.38, "utility", pitch, axis="Z", segments=8)


# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------

def build_weapon(ctx):
    mount, yaw, pitch, body = _setup_frames(ctx)
    family = ctx.job["weapon_family"]
    w, h, l = ctx.job["geometry"]["body_dimensions"]

    for lod in LODS:
        if family == "fixed_pulse":
            _build_fixed_pulse(ctx, lod, mount, body)
        elif family == "defense_pulse":
            _build_defense_pulse(ctx, lod, mount, yaw, pitch)
        elif family == "point_defense":
            _build_point_defense(ctx, lod, mount, yaw, pitch)
        elif family == "missile":
            _build_missile(ctx, lod, mount, yaw, pitch)
        elif family == "heavy_fixed_energy":
            _build_heavy_energy(ctx, lod, mount, body)
        elif family == "heavy_fixed_cannon":
            _build_heavy_cannon(ctx, lod, mount, body)
        elif family == "mining_beam_fixed":
            _build_mining_fixed(ctx, lod, mount, body)
        elif family == "mining_beam_turret":
            _build_mining_turret(ctx, lod, mount, yaw, pitch)
        else:
            raise ValueError(f"Unsupported weapon family {family}")

    # Compute exact coarse collision box enveloping all LOD0 visible geometry.
    bpy.context.view_layer.update()
    root_inv = ctx.root.matrix_world.inverted()
    mins = [float("inf"), float("inf"), float("inf")]
    maxs = [float("-inf"), float("-inf"), float("-inf")]
    for obj in ctx.lod_collections["LOD0"].objects:
        if obj.type != "MESH" or obj.get("navpoint_role") != "visible":
            continue
        for corner in obj.bound_box:
            pt = root_inv @ (obj.matrix_world @ Vector(corner))
            for axis in range(3):
                mins[axis] = min(mins[axis], pt[axis])
                maxs[axis] = max(maxs[axis], pt[axis])
    pad = 0.12
    center = [(mins[i] + maxs[i]) * 0.5 for i in range(3)]
    size = [(maxs[i] - mins[i]) + 2.0 * pad for i in range(3)]
    if yaw is not None:
        base = ctx.job["base"]
        base_top = base["height"] + 0.10
        wk.col_cyl(ctx, "Base", (0.0, base["height"] * 0.5, 0.0),
                   base["radius"] * 1.12, base["height"] + 0.16, "Y", mount)
        upper_min_y = min(mins[1], base_top)
        upper_max_y = maxs[1] + pad
        upper_center = (center[0], (upper_min_y + upper_max_y) * 0.5, center[2])
        upper_size = (size[0], max(0.3, upper_max_y - upper_min_y), size[2])
        wk.col_box(ctx, "Body", upper_center, upper_size, mount)
    else:
        wk.col_box(ctx, "Body", tuple(center), tuple(size), mount)

    ctx.design_features.extend([
        f"Mobile-first weapon family {family} ({ctx.job['size']}) built from shared weapon_kit with bespoke S/M/L architecture.",
        "Canonical -Z muzzle direction and strict non-destructive editable .blend source.",
    ])


BUILDERS = {
    "modular_weapon": build_weapon,
}
