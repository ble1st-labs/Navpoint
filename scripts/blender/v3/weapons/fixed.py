"""Fixed weapons, centred on their hardpoint; S, M and L are different
constructions (design.md 4.3).  Each stands on a flat mounting shoe, which the
turret weapons do not have."""
from __future__ import annotations

from weapons import muzzles


def shoe(s, width, length, height, z=0.0):
    """Mounting plate under a fixed weapon; its top is at ``height``."""
    s.slab("Shoe", (0.0, height - 0.08, z), (width, 0.16, length), "dark")
    if s.detail:
        for side in (-1, 1):
            for end in (-1, 1):
                s.slab("Lug", (side * (width / 2 + 0.06), height - 0.08, z + end * length * 0.36), (0.16, 0.12, 0.3),
                       "light")


def fixed_pulse(s, size):
    if size == "s":  # armoured block with a back cooler (H50)
        shoe(s, 1.25, 2.0, -0.38, 0.45)
        s.housing("Block", [(-0.65, 0.34, -0.3, 0.26, 0.1), (-0.15, 0.55, -0.4, 0.38, 0.14),
                            (1.45, 0.55, -0.4, 0.38, 0.14)], "hull")
        s.slab("Cooler", (0.0, 0.48, 0.65), (0.7, 0.18, 1.2), "dark")
        if not s.far:
            for side in (-1, 1):
                s.slab("Flank", (side * 0.57, -0.02, 0.55), (0.06, 0.26, 1.0), "var")
        if s.detail:
            for index in range(5):
                s.slab("Fin", (0.0, 0.62, 0.2 + index * 0.23), (0.86, 0.16, 0.07), "light")
        muzzles.pulse(s, 0.0, -0.02, -0.65, 0.16, 1.05)
    elif size == "m":  # open energy channel between two jaws, capacitors aft
        shoe(s, 1.7, 2.6, -0.52, 0.55)
        s.housing("Breech", [(0.1, 0.8, -0.44, 0.4, 0.2), (1.1, 0.8, -0.44, 0.4, 0.2)], "hull")
        for side in (-1, 1):
            s.housing("Cheek", [(-1.7, 0.14, -0.26, 0.22, 0.05, side * 0.56), (-0.9, 0.22, -0.4, 0.38, 0.08, side * 0.6),
                                (0.15, 0.22, -0.4, 0.38, 0.08, side * 0.6)], "second")
            s.tube("Capacitor", side * 0.42, 0.02, 1.1, 2.3, 0.36, "olive", seg=10)
            if not s.far:
                s.tube("CapBand", side * 0.42, 0.02, 1.55, 1.75, 0.39, "var", seg=10)
        s.tube("Channel", 0.0, -0.02, 0.1, -1.0, 0.12, "engine", seg=6)
        if s.detail:
            for z in (-0.75, -0.35):
                s.ring("Guide", 0.0, -0.02, z, 0.34, 0.2, 0.12, "dark", seg=8)
        muzzles.pulse(s, 0.0, -0.02, -1.0, 0.22, 1.45)
    else:  # linear pulse rail: three magnet yokes over a long bed
        shoe(s, 2.0, 4.6, -0.78, 0.3)
        s.housing("Bed", [(-2.3, 0.44, -0.7, -0.34, 0.12), (-1.0, 0.66, -0.74, -0.24, 0.15),
                          (2.4, 0.66, -0.74, -0.24, 0.15)], "hull")
        for z in (-1.75, -0.6, 0.55):
            for side in (-1, 1):
                s.slab("YokeLeg", (side * 0.6, 0.0, z), (0.24, 0.62, 0.42), "second")
            s.slab("YokeCross", (0.0, 0.42, z), (1.44, 0.24, 0.42), "second")
            if not s.far:
                s.slab("YokeBand", (0.0, 0.57, z), (1.0, 0.08, 0.3), "var")
        s.tube("Rail", 0.0, 0.0, 1.4, -2.0, 0.2, "dark")
        for side in (-1, 1):
            s.axle("Drum", side * 0.1, side * 0.95, 0.12, 1.85, 0.56, "olive", seg=12)
        if s.detail:
            for z in (-1.18, -0.03):
                s.tube("Glowline", 0.0, 0.0, z + 0.2, z - 0.2, 0.24, "engine", seg=8)
        muzzles.pulse(s, 0.0, 0.0, -2.0, 0.28, 1.9)


def heavy_laser(s, size):
    if size == "s":  # wedge prism with an open focus slot, no barrel
        shoe(s, 1.4, 2.2, -0.5, 0.5)
        s.housing("Wedge", [(-1.0, 0.3, -0.18, 0.18, 0.06), (0.1, 0.72, -0.44, 0.46, 0.1),
                            (1.55, 0.72, -0.44, 0.46, 0.1)], "hull")
        if not s.far:
            s.slab("FocusSlot", (0.0, 0.34, -0.25), (0.22, 0.08, 1.0), "engine", pitch=-0.24)
            for side in (-1, 1):
                s.slab("Stripe", (side * 0.73, 0.0, 0.85), (0.06, 0.3, 1.0), "var")
        if s.detail:
            for index in range(5):
                s.slab("Fin", (0.0, 0.55, 0.3 + index * 0.27), (1.05, 0.24, 0.08), "light")
        muzzles.heavy_laser(s, 0.0, 0.0, -1.0, 0.2, 1.1)
    elif size == "m":  # tuning fork of field coils, capacitor set apart
        shoe(s, 1.8, 2.8, -0.62, 0.75)
        s.housing("Yoke", [(-0.35, 0.66, -0.36, 0.36, 0.16), (0.5, 0.66, -0.36, 0.36, 0.16)], "hull")
        for side in (-1, 1):
            s.housing("Tine", [(-2.4, 0.11, -0.16, 0.16, 0.04, side * 0.48), (-0.35, 0.19, -0.3, 0.3, 0.06, side * 0.48)],
                      "second")
            if not s.far:
                for z in (-1.7, -1.1):
                    s.slab("Coil", (side * 0.48, 0.0, z), (0.46, 0.68, 0.24), "var")
        s.post("Capacitor", 0.0, -0.54, 0.52, 1.45, 0.68, "olive", seg=12)
        s.post("CapCrown", 0.0, 0.52, 0.72, 1.45, 0.45, "light", seg=12)
        s.slab("Bus", (0.0, 0.0, 0.8), (0.4, 0.3, 0.7), "dark")
        if not s.far:
            s.lens(0.0, 0.0, -0.36, 0.26)
        muzzles.heavy_laser(s, 0.0, 0.0, -2.0, 0.24, 1.3)
    else:  # spinal cage of coils with V radiators and a reactor coupling
        shoe(s, 2.2, 3.4, -1.02, 1.7)
        s.housing("Reactor", [(0.6, 0.8, -0.86, 0.72, 0.3), (2.2, 1.05, -0.94, 0.86, 0.35),
                              (3.2, 0.8, -0.8, 0.64, 0.3)], "hull")
        for x, y in ((0.0, 0.68), (-0.64, -0.46), (0.64, -0.46)):
            s.slab("CageRod", (x, y, -1.25), (0.2, 0.2, 3.9), "second")
        for z in (-2.95, -1.75, -0.55):
            s.ring("Coil", 0.0, 0.0, z, 0.96, 0.6, 0.34, "var", seg=10)
        for side in (-1, 1):
            s.slab("Radiator", (side * 1.12, 0.92, 2.1), (0.12, 1.5, 1.6), "olive", roll=-side * 0.62)
        if not s.far:
            s.slab("Coupling", (0.0, 0.96, 1.6), (0.7, 0.34, 1.1), "dark")
            s.tube("Core", 0.0, 0.0, 0.6, -2.6, 0.14, "engine", seg=6)
        muzzles.heavy_laser(s, 0.0, 0.0, -3.0, 0.36, 1.7)


def autocannon(s, size):
    if size == "s":  # compact receiver with a side drum
        shoe(s, 1.1, 1.8, -0.36, 0.45)
        s.housing("Receiver", [(-0.45, 0.24, -0.28, 0.24, 0.08), (0.0, 0.36, -0.3, 0.32, 0.1),
                               (1.35, 0.36, -0.3, 0.32, 0.1)], "olive")
        s.axle("Drum", 0.34, 0.86, -0.02, 0.6, 0.42, "dark", seg=10)
        if not s.far:
            s.axle("DrumCap", 0.86, 0.94, -0.02, 0.6, 0.24, "var", seg=8)
        if s.detail:
            s.slab("Lid", (0.0, 0.37, 0.7), (0.42, 0.1, 0.8), "hull")
            s.slab("Charger", (-0.44, 0.08, 0.9), (0.18, 0.14, 0.4), "light")
        muzzles.autocannon(s, 0.0, 0.0, -0.45, 0.13, 1.35)
    elif size == "m":  # twin barrels under a saddle magazine
        shoe(s, 1.6, 2.4, -0.46, 0.55)
        s.housing("Receiver", [(-0.55, 0.6, -0.38, 0.22, 0.14), (0.2, 0.68, -0.38, 0.28, 0.16),
                               (1.7, 0.68, -0.38, 0.28, 0.16)], "hull")
        s.slab("Saddle", (0.0, 0.55, 0.65), (1.2, 0.56, 1.1), "olive")
        if not s.far:
            s.slab("SaddleBand", (0.0, 0.86, 0.65), (1.24, 0.1, 0.3), "var")
            for side in (-1, 1):
                s.slab("BeltChute", (side * 0.66, 0.34, 0.15), (0.24, 0.5, 0.34), "dark", roll=side * 0.35)
        for side in (-1, 1):
            muzzles.autocannon(s, side * 0.38, -0.1, -0.55, 0.14, 1.75)
    else:  # armoured rotary gun between two drums
        shoe(s, 2.3, 3.2, -0.82, 0.8)
        s.housing("Housing", [(-0.7, 0.62, -0.62, 0.62, 0.28), (0.2, 0.78, -0.74, 0.74, 0.3),
                              (2.4, 0.66, -0.66, 0.64, 0.28)], "hull")
        for side in (-1, 1):
            s.tube("Drum", side * 1.05, -0.08, 2.1, 0.4, 0.56, "olive", seg=10)
            if not s.far:
                s.tube("DrumBand", side * 1.05, -0.08, 1.35, 1.1, 0.6, "var", seg=10)
        if not s.far:
            s.slab("Motor", (0.0, 0.88, 1.2), (0.7, 0.32, 1.3), "dark")
        muzzles.rotary(s, 0.0, 0.0, -0.7, 0.36, 2.9)


def rail(s, size):
    if size == "s":  # heavy barrel on a recoil slide with a side box
        shoe(s, 1.3, 2.2, -0.42, 0.5)
        s.housing("Receiver", [(-0.3, 0.34, -0.3, 0.32, 0.1), (1.5, 0.4, -0.34, 0.36, 0.12)], "hull")
        for side in (-1, 1):
            s.slab("Slide", (side * 0.26, -0.26, -0.2), (0.12, 0.12, 2.0), "light")
        s.slab("AmmoBox", (0.72, -0.04, 0.72), (0.6, 0.6, 0.9), "olive")
        if s.detail:
            s.tube("Recoil", 0.0, 0.46, 1.25, -0.05, 0.12, "light")
            s.slab("Lid", (0.0, 0.4, 0.9), (0.4, 0.09, 0.7), "second")
            for side in (-1, 1):
                s.slab("Buffer", (side * 0.26, -0.26, 0.86), (0.2, 0.2, 0.22), "dark")
        if not s.far:
            s.slab("BoxBand", (0.72, 0.29, 0.72), (0.62, 0.08, 0.3), "var")
        muzzles.rail(s, 0.0, 0.02, -0.3, 0.15, 2.0)
    elif size == "m":  # heavy breech, twin recoil cylinders and a drum
        shoe(s, 1.7, 3.0, -0.6, 0.6)
        s.housing("Breech", [(-0.2, 0.46, -0.44, 0.44, 0.14), (0.45, 0.64, -0.52, 0.54, 0.18),
                             (1.9, 0.64, -0.52, 0.54, 0.18)], "hull")
        for side in (-1, 1):
            s.tube("Recoil", side * 0.36, 0.66, 1.4, -0.2, 0.19, "light")
            s.tube("RecoilRod", side * 0.36, 0.66, -0.2, -1.2, 0.09, "dark", seg=6)
        s.tube("Drum", -0.98, -0.04, 1.6, 0.5, 0.52, "olive", seg=10)
        if not s.far:
            s.tube("DrumBand", -0.98, -0.04, 1.15, 0.95, 0.56, "var", seg=10)
            s.slab("Collar", (0.0, 0.34, -1.22), (1.0, 0.86, 0.18), "second")
        muzzles.rail(s, 0.0, 0.0, -0.2, 0.21, 2.7)
    else:  # siege gun: closed bed, armoured loader and a cassette
        shoe(s, 2.4, 5.0, -0.94, 0.4)
        s.housing("Bed", [(-2.2, 0.58, -0.86, -0.34, 0.16), (-0.6, 0.85, -0.9, -0.2, 0.2),
                          (2.9, 0.85, -0.9, -0.2, 0.2)], "hull")
        s.housing("Loader", [(-0.3, 0.64, -0.24, 0.6, 0.22), (0.5, 0.86, -0.24, 0.78, 0.26),
                             (2.6, 0.86, -0.24, 0.78, 0.26)], "second")
        s.slab("Cassette", (0.0, 1.04, 1.55), (1.3, 0.54, 1.6), "olive")
        if not s.far:
            s.slab("CassetteBand", (0.0, 1.34, 1.55), (1.34, 0.1, 0.4), "var")
            for z in (-1.7, -1.0):
                s.slab("Saddle", (0.0, -0.24, z), (1.0, 0.4, 0.3), "dark")
        if s.detail:
            for side in (-1, 1):
                s.tube("Ram", side * 0.62, -0.02, 0.4, -1.6, 0.13, "light", seg=6)
        muzzles.rail(s, 0.0, 0.1, -0.3, 0.29, 3.9)


def mining(s, size):
    if size == "s":  # short industrial case, orange guard bar, wide lens
        shoe(s, 1.4, 1.8, -0.5, 0.35)
        s.housing("Case", [(-0.55, 0.38, -0.36, 0.34, 0.12), (-0.1, 0.5, -0.42, 0.42, 0.14),
                           (1.15, 0.5, -0.42, 0.42, 0.14)], "olive")
        for side in (-1, 1):
            s.slab("BarArm", (side * 0.68, 0.1, -0.35), (0.12, 0.14, 1.5), "hazard")
            s.slab("BarFoot", (side * 0.6, 0.1, 0.3), (0.2, 0.3, 0.2), "hazard")
        s.slab("Bar", (0.0, 0.1, -1.15), (1.48, 0.14, 0.14), "hazard")
        if not s.far:
            s.slab("TopBand", (0.0, 0.45, 0.45), (0.6, 0.08, 0.8), "var")
            s.slab("Lamp", (0.0, 0.56, -0.1), (0.3, 0.2, 0.24), "dark")
            s.lens(0.0, 0.56, -0.23, 0.09, "window", seg=6)
        muzzles.mining(s, 0.0, 0.0, -0.55, 0.2, 0.9)
    elif size == "m":  # cutting head in a three-sided debris collar
        shoe(s, 1.9, 2.4, -0.82, 0.55)
        s.housing("Case", [(-0.45, 0.48, -0.46, 0.46, 0.16), (0.2, 0.62, -0.62, 0.54, 0.18),
                           (1.7, 0.62, -0.62, 0.54, 0.18)], "olive")
        s.slab("ShieldTop", (0.0, 0.76, -1.0), (1.5, 0.14, 1.1), "hazard")
        for side in (-1, 1):
            s.slab("ShieldSide", (side * 0.8, 0.24, -1.0), (0.14, 1.0, 1.1), "hazard")
            s.tube("Exchanger", side * 0.82, -0.34, 1.5, -0.2, 0.18, "light", seg=6)
            if s.detail:
                s.tube("Pipe", side * 0.82, -0.02, 1.2, 0.1, 0.1, "dark", seg=6)
        s.tube("Stage", 0.0, 0.0, -0.45, -0.9, 0.42, "dark", seg=10)
        if not s.far:
            s.slab("TopBand", (0.0, 0.58, 0.9), (0.8, 0.08, 0.9), "var")
        muzzles.mining(s, 0.0, 0.0, -0.9, 0.26, 1.3)
    else:  # three converging optics in a roll cage
        shoe(s, 2.6, 3.4, -1.22, 0.9)
        s.housing("Case", [(-0.3, 0.9, -1.02, 0.86, 0.35), (0.5, 1.02, -1.1, 0.96, 0.38),
                           (2.6, 0.9, -1.0, 0.84, 0.35)], "olive")
        for side in (-1, 1):
            for y in (-1.06, 1.12):
                s.slab("CageRail", (side * 1.22, y, -0.9), (0.16, 0.16, 3.0), "hazard")
            s.slab("CagePost", (side * 1.22, 0.03, -2.35), (0.16, 2.34, 0.16), "hazard")
            s.slab("CageStay", (side * 1.22, 0.03, 0.4), (0.16, 2.34, 0.16), "hazard")
        for y in (-1.06, 1.12):
            s.slab("CageCross", (0.0, y, -2.35), (2.6, 0.16, 0.16), "hazard")
        if not s.far:
            s.slab("TopBand", (0.0, 0.99, 1.5), (1.2, 0.08, 1.2), "var")
        for x, y in ((0.0, 0.52), (-0.5, -0.36), (0.5, -0.36)):
            s.tube("Optic", x, y, -0.3, -1.3, 0.3, "dark", seg=8)
            muzzles.mining(s, x * 0.86, y * 0.86, -1.3, 0.2, 1.05)
