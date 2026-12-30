"""Turret weapons.  S, M and L are different constructions (design.md 4.3).

``Mount`` holds the slew ring on the deck, ``PIVOT_YAW`` the carriage and
``PIVOT_PITCH`` the guns.
"""
from __future__ import annotations

from weapons import muzzles
from weapons.kit import PITCH, YAW, mount_ring

# Slew ring per size: radius and height.
RING = {"s": (1.0, 0.3), "m": (1.3, 0.4), "l": (1.75, 0.55)}


def turret_pulse(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # low faceted dome with a flush beak
        s.rig(0.3, 0.78)
        with s.on(YAW):
            s.post("Dome", 0.0, 0.3, 0.68, 0.0, 0.98, "hull", tip=0.9, seg=10)
            s.post("DomeCrown", 0.0, 0.68, 1.12, 0.0, 0.9, "second", tip=0.42, seg=10)
            if not s.far:
                s.slab("Slot", (0.0, 0.79, -0.6), (0.56, 0.54, 0.45), "dark")
                s.slab("Band", (0.0, 1.14, 0.1), (0.3, 0.08, 0.7), "var")
            if s.detail:
                for side in (-1, 1):
                    s.slab("Cheek", (side * 0.82, 0.62, 0.1), (0.2, 0.42, 0.8), "olive")
                s.slab("Hatch", (0.0, 0.92, 0.66), (0.5, 0.2, 0.3), "dark")
        with s.on(PITCH):
            s.housing("Beak", [(-1.35, 0.2, 0.62, 0.94, 0.08), (-0.4, 0.32, 0.56, 1.0, 0.1)], "hull")
            muzzles.pulse(s, 0.0, 0.78, -1.3, 0.15, 1.05)
    elif size == "m":  # open yoke with a free cradle
        s.rig(0.4, 1.85)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.4, 0.72, 0.0, 1.15, "hull", seg=12)
            for side in (-1, 1):
                s.housing("Arm", [(-0.55, 0.16, 0.7, 1.9, 0.06, side * 0.96), (-0.1, 0.2, 0.7, 2.25, 0.08, side * 0.96),
                                  (0.6, 0.2, 0.7, 2.05, 0.08, side * 0.96)], "hull")
                s.axle("Trunnion", side * 0.7, side * 1.26, 1.85, 0.0, 0.26, "second")
                if not s.far:
                    s.slab("ArmStripe", (side * 1.17, 1.3, 0.2), (0.06, 0.2, 0.7), "var")
            if s.detail:
                s.slab("Footing", (0.0, 0.8, 0.75), (1.5, 0.22, 0.4), "olive")
        with s.on(PITCH):
            s.housing("Cradle", [(-0.9, 0.42, 1.62, 2.1, 0.12), (-0.3, 0.6, 1.5, 2.22, 0.16),
                                 (0.55, 0.6, 1.5, 2.22, 0.16)], "second")
            s.slab("Counterweight", (0.0, 1.88, 0.85), (0.9, 0.4, 0.6), "dark")
            s.tube("Jacket", 0.0, 1.82, -0.9, -1.6, 0.34, "hull")
            if not s.far:
                s.slab("Optic", (0.3, 2.34, -0.2), (0.34, 0.28, 0.6), "olive")
                s.lens(0.3, 2.34, -0.5, 0.12, "glass", seg=6)
            muzzles.pulse(s, 0.0, 1.82, -1.6, 0.21, 1.4)
    else:  # casemate with radiator wings and a fire-control dome
        s.rig(0.55, 1.45, -1.0)
        with s.on(YAW):
            s.housing("Casemate", [(-1.5, 1.3, 0.55, 1.85, 0.4), (-0.55, 1.75, 0.55, 2.4, 0.5),
                                   (1.35, 1.75, 0.55, 2.4, 0.5), (2.0, 1.35, 0.55, 1.95, 0.4)], "hull")
            for side in (-1, 1):
                s.slab("Wing", (side * 2.0, 1.25, 0.45), (0.3, 0.9, 1.9), "olive")
                if s.detail:
                    for index in range(4):
                        s.slab("Fin", (side * 2.2, 1.25, -0.25 + index * 0.47), (0.16, 1.05, 0.12), "dark")
                if not s.far:
                    s.slab("Terrace", (side * 0.7, 2.1, -1.0), (0.85, 0.3, 0.7), "second")
                    s.slab("Slot", (side * 0.66, 1.45, -1.5), (0.62, 0.72, 0.12), "dark")
            s.ball("Director", (1.05, 2.55, 0.7), 0.45, "light")
            if not s.far:
                s.slab("Spine", (-0.3, 2.45, 0.4), (0.7, 0.14, 1.5), "var")
                s.lens(1.05, 2.6, 0.26, 0.16, "glass", seg=6)
        with s.on(PITCH):
            for side in (-1, 1):
                s.slab("Mantlet", (side * 0.66, 1.45, -1.55), (0.5, 0.56, 0.9), "second")
                muzzles.pulse(s, side * 0.66, 1.45, -2.0, 0.24, 1.8)


def defense_pulse(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # closed mushroom hood with a sensor ring
        s.rig(0.3, 0.84)
        with s.on(YAW):
            s.post("Stem", 0.0, 0.3, 0.66, 0.0, 0.6, "second", seg=10)
            s.post("Brim", 0.0, 0.98, 1.1, 0.0, 1.14, "glass", seg=12)
            s.post("Hood", 0.0, 1.1, 1.58, 0.0, 1.04, "hull", tip=0.4, seg=12)
            s.post("Skirt", 0.0, 0.66, 0.98, 0.3, 0.72, "hull", tip=0.95, seg=12)
            if not s.far:
                s.post("Crest", 0.0, 1.58, 1.7, 0.0, 0.3, "var", seg=8)
        with s.on(PITCH):
            s.housing("Mantlet", [(-1.0, 0.26, 0.64, 0.96, 0.08), (-0.2, 0.34, 0.6, 0.98, 0.1)], "second")
            muzzles.defense(s, 0.0, 0.8, -0.95, 0.15, 1.15)
    elif size == "m":  # V-shaped shield and two heat exchangers
        s.rig(0.4, 1.35, -0.3)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.4, 0.68, 0.0, 1.2, "hull", seg=12)
            s.housing("Core", [(-0.35, 0.5, 0.66, 1.0, 0.15), (1.1, 0.7, 0.66, 1.9, 0.25)], "second")
            for side in (-1, 1):
                s.slab("Shield", (side * 0.8, 1.35, -0.86), (1.15, 1.4, 0.24), "hull", yaw=-side * 0.5)
                s.slab("Exchanger", (side * 1.12, 1.25, 0.45), (0.5, 0.9, 1.1), "dark")
                if not s.far:
                    s.slab("ShieldBand", (side * 0.86, 1.9, -0.93), (0.95, 0.18, 0.18), "var", yaw=-side * 0.5)
                if s.detail:
                    for index in range(3):
                        s.slab("Fin", (side * 1.3, 1.25, 0.12 + index * 0.34), (0.34, 1.05, 0.1), "light")
        with s.on(PITCH):
            s.housing("Mantlet", [(-0.9, 0.22, 1.12, 1.58, 0.08), (0.3, 0.3, 1.06, 1.64, 0.1)], "second")
            muzzles.defense(s, 0.0, 1.35, -0.9, 0.2, 1.9)
    else:  # citadel: octagonal base under a sensor bridge
        s.rig(0.55, 2.2)
        with s.on(YAW):
            s.post("Citadel", 0.0, 0.55, 1.45, 0.0, 1.8, "hull", tip=1.5, seg=8)
            for side in (-1, 1):
                s.slab("Pillar", (side * 1.15, 2.25, 0.6), (0.4, 1.8, 0.8), "second")
                if not s.far:
                    s.slab("Buttress", (side * 1.15, 1.6, -0.3), (0.34, 0.5, 1.0), "olive")
            s.slab("Bridge", (0.0, 3.25, 0.6), (3.0, 0.45, 0.9), "hull")
            s.slab("Eye", (0.0, 3.62, 0.5), (0.9, 0.34, 0.6), "olive")
            if not s.far:
                s.slab("BridgeBand", (0.0, 3.25, 0.11), (2.4, 0.16, 0.08), "var")
                s.lens(0.0, 3.62, 0.2, 0.14, "glass", seg=6)
            if s.detail:
                for side in (-1, 1):
                    s.ball("Sensor", (side * 1.15, 3.62, 0.6), 0.24, "light")
        with s.on(PITCH):
            s.housing("GunBlock", [(-1.3, 0.45, 1.88, 2.52, 0.18), (-0.5, 0.68, 1.78, 2.62, 0.22),
                                   (0.6, 0.68, 1.82, 2.58, 0.22)], "second")
            muzzles.defense(s, 0.0, 2.2, -1.3, 0.29, 2.5)


def point_defense(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # twin fork with a large tracking eye
        s.rig(0.3, 1.05)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.3, 0.5, 0.0, 0.8, "hull", seg=10)
            for side in (-1, 1):
                s.slab("Fork", (side * 0.46, 0.85, 0.05), (0.16, 0.8, 0.45), "second")
            s.ball("Eye", (-0.86, 1.22, -0.05), 0.42, "light")
            s.lens(-0.86, 1.22, -0.5, 0.2, "glass", seg=8)
            if not s.far:
                s.slab("EyeArm", (-0.62, 0.85, 0.0), (0.3, 0.16, 0.3), "var")
        with s.on(PITCH):
            s.housing("Breech", [(-0.55, 0.24, 0.85, 1.25, 0.08), (0.45, 0.3, 0.82, 1.28, 0.1)], "olive")
            if s.variant != 1:
                s.post("Drum", 0.3, 0.88, 1.22, 0.55, 0.3, "dark")
            muzzles.point_defense(s, 0.0, 1.05, -0.55, 0.1, 1.0)
    elif size == "m":  # upright radome over a compact cradle
        s.rig(0.4, 1.2)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.4, 0.62, 0.0, 1.05, "hull", seg=12)
            for side in (-1, 1):
                s.slab("Cheek", (side * 0.62, 1.05, 0.15), (0.24, 0.95, 0.75), "second")
            s.slab("Column", (0.0, 1.35, 0.78), (0.7, 1.55, 0.36), "second")
            s.slab("Shelf", (0.0, 2.1, 0.42), (0.9, 0.18, 1.0), "dark")
            s.post("Radome", 0.0, 2.19, 2.95, 0.35, 0.58, "light", seg=10)
            s.ball("RadomeCap", (0.0, 2.95, 0.35), 0.58, "light", seg=10, rings=6)
            if not s.far:
                s.post("RadomeBand", 0.0, 2.3, 2.48, 0.35, 0.61, "var", seg=10)
        with s.on(PITCH):
            s.housing("Breech", [(-0.7, 0.3, 0.95, 1.45, 0.1), (0.45, 0.4, 0.9, 1.5, 0.14)], "olive")
            if s.variant != 1:
                s.axle("Drum", 0.4, 0.95, 1.12, 0.1, 0.36, "dark")
            muzzles.point_defense(s, 0.0, 1.2, -0.7, 0.14, 1.55)
    else:  # two slanted radar arrays beside a central emitter
        s.rig(0.55, 1.7)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.55, 0.85, 0.0, 1.55, "hull", seg=12)
            for side in (-1, 1):
                s.slab("Array", (side * 1.4, 2.05, -0.15), (1.0, 1.9, 0.3), "second", yaw=-side * 0.42)
                s.slab("ArrayFace", (side * 1.45, 2.05, -0.34), (0.84, 1.6, 0.1), "glass", yaw=-side * 0.42)
                s.slab("ArrayFoot", (side * 1.15, 1.0, 0.05), (0.5, 0.4, 0.7), "dark")
                if not s.far:
                    s.slab("ArrayCap", (side * 1.4, 3.08, -0.15), (1.02, 0.18, 0.34), "var", yaw=-side * 0.42)
                s.slab("Cheek", (side * 0.66, 1.5, 0.2), (0.28, 1.3, 0.9), "second")
            s.housing("Cooler", [(0.75, 0.8, 0.85, 2.0, 0.25), (1.7, 0.6, 0.85, 1.6, 0.2)], "olive")
            if s.detail:
                for index in range(4):
                    s.slab("Fin", (0.0, 2.05, 0.85 + index * 0.24), (1.3, 0.22, 0.09), "light")
        with s.on(PITCH):
            s.housing("Breech", [(-1.0, 0.34, 1.42, 1.98, 0.14), (0.5, 0.5, 1.36, 2.04, 0.18)], "olive")
            if s.variant != 1:
                s.slab("AmmoBox", (0.0, 2.18, 0.05), (0.66, 0.34, 0.7), "dark")
            muzzles.point_defense(s, 0.0, 1.7, -1.0, 0.19, 1.85)


def autocannon(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # open pintle with a split gun shield
        s.rig(0.3, 1.15)
        with s.on(YAW):
            s.post("Pintle", 0.0, 0.3, 0.86, 0.1, 0.36, "second", tip=0.24, seg=8)
            for side in (-1, 1):
                s.slab("Shield", (side * 0.6, 1.2, -0.45), (0.62, 0.95, 0.14), "olive", yaw=-side * 0.25)
                s.slab("Fork", (side * 0.32, 1.05, 0.1), (0.1, 0.42, 0.34), "dark")
                if not s.far:
                    s.slab("ShieldBand", (side * 0.6, 1.72, -0.45), (0.6, 0.1, 0.16), "var", yaw=-side * 0.25)
        with s.on(PITCH):
            s.housing("Receiver", [(-0.75, 0.2, 0.95, 1.35, 0.06), (0.75, 0.24, 0.93, 1.37, 0.08)], "hull")
            s.slab("Magazine", (0.46, 1.05, 0.25), (0.42, 0.55, 0.62), "dark")
            if s.detail:
                s.slab("Grip", (0.0, 1.0, 0.95), (0.3, 0.2, 0.36), "dark")
            muzzles.autocannon(s, 0.0, 1.15, -0.75, 0.13, 1.5)
    elif size == "m":  # faceted gunhouse with side drums
        s.rig(0.4, 1.3, -0.7)
        with s.on(YAW):
            s.housing("Gunhouse", [(-0.9, 0.75, 0.4, 1.55, 0.3), (-0.2, 1.05, 0.4, 1.95, 0.4),
                                   (0.85, 1.05, 0.4, 1.95, 0.4), (1.35, 0.75, 0.4, 1.6, 0.3)], "hull")
            for side in (-1, 1):
                s.tube("Drum", side * 1.18, 1.05, 0.95, -0.25, 0.46, "olive", seg=10)
                if not s.far:
                    s.tube("DrumBand", side * 1.18, 1.05, 0.45, 0.25, 0.49, "var", seg=10)
            if not s.far:
                s.slab("Hatch", (0.3, 1.98, 0.4), (0.7, 0.1, 0.7), "dark")
                s.slab("Sight", (-0.55, 2.04, -0.05), (0.34, 0.24, 0.4), "second")
        with s.on(PITCH):
            s.slab("Mantlet", (0.0, 1.3, -0.95), (0.95, 0.6, 0.55), "second")
            for side in (-1, 1):
                muzzles.autocannon(s, side * 0.34, 1.3, -1.2, 0.14, 1.85)
    else:  # barbette with an ammunition bustle and a rotary gun
        s.rig(0.55, 1.95, -0.4)
        with s.on(YAW):
            s.post("Barbette", 0.0, 0.55, 1.15, 0.0, 1.7, "hull", seg=8)
            for side in (-1, 1):
                s.housing("Cheek", [(-0.95, 0.28, 1.15, 2.1, 0.12, side * 0.98), (0.55, 0.36, 1.15, 2.6, 0.14, side * 0.98)],
                          "second")
            s.housing("Bustle", [(0.55, 1.35, 1.15, 2.6, 0.35), (2.2, 1.2, 1.3, 2.45, 0.3)], "olive")
            if not s.far:
                s.slab("BustleBand", (0.0, 1.9, 1.45), (2.75, 0.3, 0.3), "var")
                s.slab("Hatch", (0.45, 2.63, 1.3), (0.8, 0.1, 0.8), "dark")
            if s.detail:
                s.ball("Sight", (-0.85, 2.8, 0.15), 0.28, "light")
        with s.on(PITCH):
            s.housing("Mantlet", [(-1.15, 0.55, 1.45, 2.45, 0.2), (0.25, 0.68, 1.4, 2.5, 0.22)], "dark")
            muzzles.rotary(s, 0.0, 1.95, -1.15, 0.36, 2.9)


def mining(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # swing arm on one side, roll bar and work lamp
        s.rig(0.3, 1.05)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.3, 0.5, 0.0, 0.82, "second", seg=10)
            s.slab("SwingArm", (-0.62, 0.95, 0.05), (0.26, 1.0, 0.42), "hull")
            s.axle("Joint", -0.82, -0.3, 1.05, 0.0, 0.22, "dark")
            for side in (-1, 1):
                s.slab("BarPost", (side * 0.85, 1.0, 0.55), (0.12, 1.3, 0.14), "hazard")
            s.slab("Bar", (0.0, 1.66, 0.55), (1.82, 0.14, 0.16), "hazard")
            if not s.far:
                s.slab("Lamp", (-0.62, 1.55, -0.1), (0.3, 0.22, 0.22), "dark")
                s.lens(-0.62, 1.55, -0.22, 0.09, "window", seg=6)
        with s.on(PITCH):
            s.housing("Head", [(-0.75, 0.26, 0.8, 1.3, 0.1), (0.3, 0.32, 0.76, 1.34, 0.12)], "olive")
            muzzles.mining(s, 0.0, 1.05, -0.75, 0.18, 1.0)
    elif size == "m":  # excavator yoke with hydraulic rams
        s.rig(0.4, 1.75)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.4, 0.68, 0.0, 1.18, "second", seg=12)
            for side in (-1, 1):
                s.housing("Jib", [(-0.35, 0.16, 0.66, 1.9, 0.06, side * 0.9), (0.7, 0.18, 0.66, 2.1, 0.07, side * 0.9)],
                          "hazard")
                s.axle("Joint", side * 0.6, side * 1.18, 1.75, 0.0, 0.24, "dark")
                if not s.far:
                    s.between("Ram", (side * 1.18, 0.7, -0.75), (side * 1.18, 1.62, -0.05), 0.17, "light")
                    s.between("RamSleeve", (side * 1.18, 0.6, -0.83), (side * 1.18, 1.1, -0.45), 0.24, "dark")
            if not s.far:
                s.slab("Duct", (0.0, 0.92, 0.95), (0.6, 0.45, 0.6), "olive")
                s.between("Cable", (0.0, 1.05, 1.0), (0.0, 1.62, 0.55), 0.16, "dark")
        with s.on(PITCH):
            s.housing("Head", [(-1.0, 0.4, 1.4, 2.1, 0.14), (0.45, 0.52, 1.35, 2.15, 0.18)], "olive")
            if not s.far:
                s.slab("HeadBand", (0.0, 2.19, -0.3), (0.7, 0.08, 0.6), "var")
            muzzles.mining(s, 0.0, 1.75, -1.0, 0.26, 1.45)
    else:  # geared slew ring, counterweight cooler and double fork
        s.rig(0.55, 2.2)
        with s.on("Mount"):
            if not s.far:
                import math
                for index in range(10 if s.detail else 6):
                    angle = 2 * math.pi * index / (10 if s.detail else 6)
                    s.slab("Gear", (math.cos(angle) * 1.8, 0.2, math.sin(angle) * 1.8), (0.3, 0.3, 0.3), "light",
                           yaw=-angle)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.55, 0.9, 0.0, 1.55, "second", seg=12)
            for side in (-1, 1):
                for x, height in ((0.82, 2.55), (1.28, 1.95)):
                    s.slab("Fork", (side * x, (0.9 + height) / 2, 0.0), (0.22, height - 0.9, 0.8), "hazard")
                s.axle("Joint", side * 0.6, side * 1.45, 2.2, 0.0, 0.25, "dark")
                s.slab("BarPost", (side * 1.45, 2.1, 0.7), (0.18, 2.4, 0.2), "hazard")
            s.slab("Bar", (0.0, 3.34, 0.7), (3.1, 0.2, 0.24), "hazard")
            s.slab("Weight", (0.0, 1.35, 1.55), (2.1, 0.9, 0.85), "olive")
            if s.detail:
                for index in range(5):
                    s.slab("Fin", (-0.84 + index * 0.42, 1.35, 2.05), (0.12, 0.85, 0.3), "light")
        with s.on(PITCH):
            s.housing("Head", [(-1.3, 0.42, 1.85, 2.55, 0.16), (0.5, 0.56, 1.75, 2.65, 0.2)], "olive")
            if not s.far:
                s.slab("HeadBand", (0.0, 2.69, -0.4), (0.8, 0.08, 0.8), "var")
                s.slab("Radiator", (0.0, 1.66, -0.4), (0.7, 0.18, 0.9), "dark")
            muzzles.mining(s, 0.0, 2.2, -1.3, 0.36, 2.0)


# ------------------------------------------------- large guns of station turrets
def trunnion_cradle(s, inner, height):
    """Turntable and two arms which hold a long gun at ``height``."""
    s.post("Turntable", 0.0, 0.55, 0.88, 0.0, 1.65, "hull", seg=12)
    for side in (-1, 1):
        x = side * (inner + 0.22)
        s.housing("Arm", [(-0.6, 0.18, 0.85, height - 0.25, 0.07, x),
                          (-0.15, 0.22, 0.85, height + 0.45, 0.1, x),
                          (0.85, 0.22, 0.85, height + 0.25, 0.1, x)], "second")
        s.axle("Trunnion", side * (inner - 0.2), side * (inner + 0.52), height, 0.0, 0.32, "dark")
        if s.detail:
            s.slab("ArmBand", (side * (inner + 0.45), height - 0.8, 0.2), (0.06, 0.22, 0.9), "var")
    if s.detail:
        s.slab("Footing", (0.0, 1.0, 1.2), (1.4, 0.3, 0.6), "olive")


def heavy_laser_turret(s, size):
    """The coil cage of the large heavy laser, swung in a cradle."""
    mount_ring(s, *RING[size])
    y = 2.5
    s.rig(0.55, y)
    with s.on(YAW):
        trunnion_cradle(s, 1.15, y)
    with s.on(PITCH):
        s.housing("Reactor", [(-0.35, 0.72, y - 0.62, y + 0.62, 0.26), (0.7, 0.92, y - 0.7, y + 0.74, 0.3),
                              (1.55, 0.7, y - 0.55, y + 0.55, 0.26)], "hull")
        for dx, dy in ((0.0, 0.6), (-0.56, -0.4), (0.56, -0.4)):
            s.slab("CageRod", (dx, y + dy, -1.85), (0.18, 0.18, 3.0), "second")
        for z in (-3.0, -2.0, -1.0):
            s.ring("Coil", 0.0, y, z, 0.84, 0.52, 0.3, "var", seg=10)
        for side in (-1, 1):
            s.slab("Radiator", (side * 0.72, y + 0.9, 0.95), (0.1, 0.95, 1.2), "olive", roll=-side * 0.6)
        if not s.far:
            s.slab("Coupling", (0.0, y + 0.8, 0.5), (0.6, 0.3, 0.9), "dark")
            s.tube("Core", 0.0, y, -0.35, -2.7, 0.13, "engine", seg=6)
        muzzles.heavy_laser(s, 0.0, y, -3.1, 0.34, 1.5)


def rail_turret(s, size):
    """The siege gun of the large railgun with its loader and cassette."""
    mount_ring(s, *RING[size])
    y = 2.5
    s.rig(0.55, y)
    with s.on(YAW):
        trunnion_cradle(s, 1.02, y)
    with s.on(PITCH):
        s.housing("Bed", [(-2.3, 0.46, y - 0.55, y - 0.12, 0.14), (-1.0, 0.72, y - 0.62, y + 0.02, 0.18),
                          (1.4, 0.72, y - 0.62, y + 0.02, 0.18)], "hull")
        s.housing("Loader", [(-0.6, 0.56, y - 0.04, y + 0.6, 0.2), (0.1, 0.76, y - 0.04, y + 0.76, 0.24),
                             (1.55, 0.76, y - 0.04, y + 0.76, 0.24)], "second")
        s.slab("Cassette", (0.0, y + 0.98, 0.75), (1.1, 0.46, 1.3), "olive")
        if not s.far:
            s.slab("CassetteBand", (0.0, y + 1.24, 0.75), (1.14, 0.08, 0.34), "var")
            for z in (-1.85, -1.2):
                s.slab("Saddle", (0.0, y - 0.02, z), (0.86, 0.34, 0.26), "dark")
        if s.detail:
            for side in (-1, 1):
                s.tube("Ram", side * 0.54, y + 0.18, -0.4, -2.2, 0.12, "light", seg=6)
        muzzles.rail(s, 0.0, y + 0.12, -0.7, 0.26, 3.5)
