"""Rotating launchers on missile mounts: guided and swarm missiles, torpedoes
and mine layers.  Same node structure as the turrets (``rotating.py``).
"""
from __future__ import annotations

from weapons.kit import PITCH, YAW, mount_ring
from weapons.projectiles import CRATE
from weapons.rotating import RING


# ------------------------------------------------------------------ guided missiles
def missile_tube(s, x, y, z, r):
    """Front of one tube of a missile launcher at face ``z``."""
    reach = (0.34, 0.75, 0.48, 0.27)[s.variant]
    if not s.detail:  # one stub per tube
        if s.variant == 3:
            s.slab("Hatch", (x, y, z - 0.12), (r * 2.2, r * 2.2, 0.28), "var")
        else:
            s.tube("Warhead", x, y, z, z - reach, r * 0.9, "light" if s.variant == 0 else "var", tip=r * 0.2, seg=4)
    elif s.variant == 0:  # round mouth with the warhead showing
        s.tube("Mouth", x, y, z, z - 0.08, r * 1.15, "dark", seg=6)
        s.tube("Warhead", x, y, z - 0.08, z - reach, r * 0.75, "light", tip=r * 0.2, seg=6)
    elif s.variant == 1:  # tracker: long pointed seekers with vanes
        s.tube("Warhead", x, y, z, z - reach, r * 0.8, "var", tip=r * 0.08, seg=6)
        s.slab("Vane", (x, y, z - 0.3), (r * 2.3, r * 0.16, 0.2), "light")
    elif s.variant == 2:  # breaker: coil around a blue head
        s.tube("Coil", x, y, z - 0.02, z - 0.26, r * 1.3, "var", seg=6)
        s.tube("Warhead", x, y, z - 0.26, z - reach, r * 0.8, "var", tip=r * 0.3, seg=6)
        s.lens(x, y, z - reach, r * 0.3, seg=5)
    else:  # hardened: closed armoured hatches
        s.slab("Hatch", (x, y, z - 0.1), (r * 2.2, r * 2.2, 0.24), "var")
        s.slab("HatchBar", (x, y, z - 0.23), (r * 2.4, r * 0.4, 0.08), "dark")
    s.muzzle(x, y, z - reach)


def missile_extras(s, x, y, z):
    """Attachment on top of the launcher, at ``(x, y, z)`` on its roof."""
    if s.variant == 1:
        if s.detail:
            s.post("SeekerNeck", x, y, y + 0.18, z, 0.12, "dark", seg=5)
        s.ball("Seeker", (x, y + 0.4, z), 0.28, "var", seg=6, rings=4)
        if s.detail:
            s.lens(x, y + 0.4, z - 0.28, 0.13, "glass", seg=5)
    elif s.variant == 2:
        s.slab("Capacitor", (x, y + 0.14, z), (0.7, 0.28, 0.7), "var")
    elif s.variant == 3:
        for side in (-1, 1):
            s.slab("Mast", (x + side * 0.28, y + 0.38, z), (0.09, 0.76, 0.09), "light")
            s.slab("Aerial", (x + side * 0.28, y + 0.74, z), (0.34, 0.09, 0.09), "var")


def missile(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # slim clip pod on a low pylon with a claw
        s.rig(0.3, 1.2)
        with s.on(YAW):
            s.post("Pylon", 0.0, 0.3, 0.86, 0.1, 0.34, "second", tip=0.26, seg=8)
            for side in (-1, 1):
                s.slab("Claw", (side * 0.66, 1.06, 0.1), (0.12, 0.5, 0.5), "dark")
            s.slab("ClawBase", (0.0, 0.83, 0.1), (1.44, 0.14, 0.5), "dark")
        with s.on(PITCH):
            s.housing("Pod", [(-1.05, 0.5, 0.95, 1.45, 0.14), (-0.75, 0.58, 0.9, 1.5, 0.16),
                              (0.75, 0.58, 0.9, 1.5, 0.16), (0.95, 0.42, 0.98, 1.42, 0.12)], "olive")
            if not s.far:
                s.slab("PodBand", (0.0, 1.52, -0.2), (0.7, 0.06, 0.6), "var")
                if s.detail:
                    s.slab("Latch", (0.0, 1.54, 0.45), (0.3, 0.1, 0.34), "light")
            for side in (-1, 1):
                missile_tube(s, side * 0.27, 1.2, -1.05, 0.2)
            missile_extras(s, 0.0, 1.5, 0.3)
    elif size == "m":  # box launcher with split flaps and an exhaust deflector
        s.rig(0.4, 1.95)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.4, 0.68, 0.0, 1.18, "hull", seg=12)
            for side in (-1, 1):
                s.housing("Cheek", [(-0.4, 0.14, 0.66, 2.0, 0.05, side * 1.08), (0.55, 0.14, 0.66, 2.0, 0.05, side * 1.08)],
                          "second")
                s.axle("Trunnion", side * 0.85, side * 1.3, 1.95, 0.0, 0.26, "dark")
            if s.detail:
                s.slab("Footing", (0.0, 0.8, 0.75), (1.8, 0.24, 0.4), "olive")
        with s.on(PITCH):
            s.housing("Box", [(-1.15, 0.72, 1.47, 2.43, 0.24), (-0.85, 0.92, 1.4, 2.5, 0.26),
                              (1.0, 0.92, 1.4, 2.5, 0.26)], "olive")
            for up in (-1, 1):
                s.slab("Flap", (0.0, 1.95 + up * 0.66, -1.28), (1.45, 0.09, 0.5), "hull", pitch=up * 0.6)
            s.slab("Deflector", (0.0, 1.95, 1.2), (1.6, 0.85, 0.12), "dark", pitch=-0.35)
            if not s.far:
                s.slab("BoxBand", (0.0, 2.52, -0.35), (1.3, 0.06, 0.5), "var")
                for side in (-1, 1):
                    s.slab("Flank", (side * 0.94, 1.95, -0.3), (0.06, 0.3, 0.9), "var")
            for x in (-0.4, 0.4):
                for y in (1.72, 2.18):
                    missile_tube(s, x, y, -1.15, 0.2)
            missile_extras(s, 0.0, 2.5, 0.4)
    else:  # two magazine blocks on an illuminator mast
        s.rig(0.55, 2.4)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.55, 0.88, 0.0, 1.6, "hull", seg=12)
            s.slab("Mast", (0.0, 2.3, 0.15), (0.5, 2.9, 0.7), "second")
            s.tube("Illuminator", 0.0, 3.95, 0.35, -0.25, 0.3, "light", tip=0.6, seg=10)
            s.lens(0.0, 3.95, -0.25, 0.4, "glass", seg=10)
            s.slab("BlastShield", (0.0, 1.45, 1.75), (3.6, 1.15, 0.2), "dark")
            if not s.far:
                if s.detail:
                    s.slab("ShieldBand", (0.0, 1.95, 1.75), (3.62, 0.18, 0.24), "var")
                if s.detail:
                    for side in (-1, 1):
                        s.between("Piston", (side * 0.55, 0.9, -1.0), (side * 0.55, 2.0, -0.2), 0.16, "light")
        with s.on(PITCH):
            s.axle("Axle", -0.6, 0.6, 2.4, 0.0, 0.24, "dark")
            for side in (-1, 1):
                x = side * 1.3
                s.housing("Magazine", [(-1.3, 0.6, 1.75, 3.05, 0.22, x), (-1.0, 0.74, 1.65, 3.15, 0.26, x),
                                       (1.25, 0.74, 1.65, 3.15, 0.26, x)], "olive")
                if not s.far:
                    s.slab("MagazineBand", (x, 3.17, -0.3), (1.0, 0.06, 0.55), "var")
                    if s.detail:
                        s.slab("Flank", (x + side * 0.76, 2.4, -0.2), (0.06, 0.45, 1.3), "var")
                for dx, dy in ((-0.3, 0.3), (0.3, 0.3), (0.0, -0.33)):
                    missile_tube(s, x + dx, 2.4 + dy, -1.3, 0.24)
                missile_extras(s, x, 3.15, 0.5)


# ------------------------------------------------------------------- swarm missiles
def swarm_mouth(s, x, y, z, r):
    reach = (0.2, 0.5, 0.08 + 1.12 * r, 0.22)[s.variant]
    if not s.detail:  # one stub per mouth
        s.tube("Nose", x, y, z, z - reach, r * (1.0 if s.variant == 2 else 0.8), "var", seg=5)
        s.muzzle(x, y, z - reach)
        return
    if s.variant == 0:
        s.tube("Mouth", x, y, z, z - 0.07, r, "dark", seg=6)
        s.tube("Nose", x, y, z - 0.07, z - 0.2, r * 0.62, "light", tip=r * 0.12, seg=6)
        tip = z - 0.2
    elif s.variant == 1:  # hunter: slim pointed noses
        s.tube("Mouth", x, y, z, z - 0.07, r * 0.92, "dark", seg=6)
        s.tube("Nose", x, y, z - 0.07, z - 0.5, r * 0.55, "var", tip=r * 0.06, seg=6)
        tip = z - 0.5
    elif s.variant == 2:  # area: fat round warheads
        s.ball("Warhead", (x, y, z - 0.08), r * 1.12, "var", seg=6, rings=4)
        tip = z - 0.08 - r * 1.12
    else:  # dense
        s.tube("Mouth", x, y, z, z - 0.07, r, "dark", seg=6)
        s.tube("Nose", x, y, z - 0.07, z - 0.22, r * 0.6, "var", tip=r * 0.12, seg=5)
        tip = z - 0.22
    s.muzzle(x, y, tip)


def swarm(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # honeycomb case, six mouths (nine when dense)
        s.rig(0.3, 1.2)
        with s.on(YAW):
            s.post("Pylon", 0.0, 0.3, 0.72, 0.0, 0.5, "second", tip=0.34, seg=8)
            for side in (-1, 1):
                s.slab("Fork", (side * 0.8, 1.0, 0.0), (0.14, 0.72, 0.45), "dark")
            s.slab("ForkBase", (0.0, 0.68, 0.0), (1.72, 0.14, 0.45), "dark")
        with s.on(PITCH):
            s.housing("Case", [(-0.7, 0.62, 0.86, 1.54, 0.22), (-0.45, 0.7, 0.82, 1.58, 0.24),
                               (0.75, 0.7, 0.82, 1.58, 0.24)], "olive")
            if not s.far:
                s.slab("CaseBand", (0.0, 1.2, 0.35), (1.44, 0.78, 0.2), "var")
            for x in (-0.38, 0.0, 0.38):
                for y in (1.02, 1.38):
                    swarm_mouth(s, x, y, -0.7, 0.15)
            if s.variant == 1:  # whiskers of the hunter seekers
                for side in (-1, 1):
                    s.slab("Whisker", (side * 0.92, 1.2, -0.55), (0.45, 0.07, 0.22), "var", yaw=side * 0.5)
                    s.slab("WhiskerTip", (side * 1.12, 1.2, -0.66), (0.12, 0.2, 0.2), "light")
            elif s.variant == 2:
                s.slab("Fuse", (0.0, 1.7, -0.2), (1.0, 0.22, 0.5), "var")
            elif s.variant == 3:  # a third row on top
                s.housing("Rack", [(-0.55, 0.6, 1.6, 1.94, 0.1), (0.5, 0.6, 1.6, 1.94, 0.1)], "var")
                for x in (-0.38, 0.0, 0.38):
                    swarm_mouth(s, x, 1.77, -0.55, 0.14)
    else:  # broad drum, eight mouths (twelve when dense)
        import math
        s.rig(0.4, 1.95)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.4, 0.66, 0.0, 1.16, "hull", seg=12)
            for side in (-1, 1):
                s.slab("Cheek", (side * 1.17, 1.35, 0.1), (0.24, 1.45, 0.75), "second")
                if s.detail:
                    s.axle("Trunnion", side * 0.9, side * 1.36, 1.95, 0.0, 0.26, "dark")
        with s.on(PITCH):
            s.tube("Drum", 0.0, 1.95, 1.05, -1.0, 1.0, "olive", seg=12)
            s.tube("Face", 0.0, 1.95, -1.0, -1.1, 0.92, "second", seg=12)
            if not s.far:
                s.tube("DrumBand", 0.0, 1.95, 0.5, 0.2, 1.05, "var", seg=12)
            if s.detail:
                s.tube("Breech", 0.0, 1.95, 1.3, 1.05, 0.6, "dark", seg=10)
            swarm_mouth(s, 0.0, 1.95, -1.1, 0.2)
            for index in range(7):
                angle = math.pi / 2 + 2 * math.pi * index / 7
                swarm_mouth(s, math.cos(angle) * 0.62, 1.95 + math.sin(angle) * 0.62, -1.1, 0.2)
            if s.variant == 1:
                for dx, dy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
                    s.slab("Whisker", (dx * 0.95, 1.95 + dy * 0.82, -0.85), (0.55, 0.09, 0.26), "var", roll=dx * dy * 0.75)
                    if s.detail:
                        s.slab("WhiskerTip", (dx * 1.18, 1.95 + dy * 1.03, -0.9), (0.18, 0.18, 0.34), "light")
            elif s.variant == 2:
                s.ring("Fuse", 0.0, 1.95, -0.75, 1.24, 0.98, 0.28, "var", seg=12)
            elif s.variant == 3:
                s.housing("Rack", [(-0.85, 0.82, 2.9, 3.28, 0.1), (0.6, 0.82, 2.9, 3.28, 0.1)], "var")
                for x in (-0.57, -0.19, 0.19, 0.57):
                    swarm_mouth(s, x, 3.09, -0.85, 0.16)


# ----------------------------------------------------------------------- torpedoes
def torpedo(s, size):
    mount_ring(s, *RING[size])
    s.rig(0.55, 2.35)
    with s.on(YAW):
        s.post("Turntable", 0.0, 0.55, 0.88, 0.0, 1.65, "hull", seg=12)
        for side in (-1, 1):
            s.housing("Cradle", [(-0.75, 0.18, 0.85, 2.05, 0.08, side * 1.68), (-0.2, 0.22, 0.85, 2.75, 0.1, side * 1.68),
                                 (0.95, 0.22, 0.85, 2.55, 0.1, side * 1.68)], "second")
            s.axle("Trunnion", side * 1.3, side * 1.96, 2.35, 0.0, 0.34, "dark")
            if not s.far:
                if s.detail:
                    s.slab("CradleBand", (side * 1.92, 1.5, 0.2), (0.06, 0.25, 1.2), "var")
        if s.detail:
            s.slab("Loader", (0.0, 1.0, 1.35), (1.8, 0.3, 0.6), "olive")
    with s.on(PITCH):
        if s.variant == 0 or s.variant == 2:
            s.slab("Spine", (0.0, 2.35, 0.1), (1.0, 0.55, 2.2), "olive")
            for side in (-1, 1):
                x = side * 0.78
                s.tube("Barrel", x, 2.35, 1.4, -2.9, 0.62, "second", seg=10)
                s.tube("Breech", x, 2.35, 1.6, 1.2, 0.72, "dark", seg=10)
                if s.variant == 0:
                    s.tube("Mouth", x, 2.35, -2.9, -3.25, 0.74, "light", seg=10)
                    s.lens(x, 2.35, -3.25, 0.52, "dark", seg=10)
                    if not s.far:
                        s.tube("Band", x, 2.35, -0.9, -1.3, 0.66, "red", seg=10)
                    s.muzzle(x, 2.35, -3.25)
                else:  # EMP: coils and a glowing head in the mouth
                    for z in ((-2.7, -1.9, -1.1) if s.detail else (-2.7, -1.1)):
                        s.tube("Coil", x, 2.35, z + 0.16, z - 0.16, 0.86, "var", seg=8)
                    if s.detail:
                        s.ball("Charge", (x, 2.35, -2.95), 0.44, "engine")
                    else:
                        s.tube("Charge", x, 2.35, -2.9, -3.39, 0.42, "engine", tip=0.08, seg=8)
                    s.muzzle(x, 2.35, -3.39)
        elif s.variant == 1:  # siege: one huge striped tube
            s.tube("Barrel", 0.0, 2.35, 1.45, -2.8, 1.08, "second", seg=10)
            s.tube("Breech", 0.0, 2.35, 1.75, 1.15, 1.22, "dark", seg=10)
            for z in (-0.7, -1.4, -2.1):
                s.tube("Stripe", 0.0, 2.35, z, z - 0.32, 1.14, "var", seg=10)
            s.slab("Muzzle", (0.0, 2.35, -3.05), (2.5, 2.3, 0.6), "dark")
            s.lens(0.0, 2.35, -3.35, 0.85, "second", seg=10)
            if not s.far:
                for side in (-1, 1):
                    s.slab("Brace", (side * 1.22, 2.35, -1.6), (0.2, 0.55, 3.0), "olive")
            s.muzzle(0.0, 2.35, -3.35)
        else:  # light torpedo: three slim, short tubes
            s.slab("Spine", (0.0, 2.3, 0.3), (2.3, 0.4, 1.3), "olive")
            for x, y in ((-0.72, 2.12), (0.72, 2.12), (0.0, 2.95)):
                s.tube("Barrel", x, y, 1.2, -2.3, 0.4, "light", seg=8)
                s.tube("Mouth", x, y, -2.3, -2.55, 0.5, "var", seg=8)
                s.lens(x, y, -2.55, 0.34, "dark", seg=8)
                if not s.far:
                    s.tube("Band", x, y, -0.6, -0.9, 0.44, "var", seg=8)
                s.muzzle(x, y, -2.55)


# ----------------------------------------------------------------------- mine layers
def laid(s, x, y, z, scale):
    """The mine of this variant in a chute, built with fewer parts than the
    projectile so that the layer keeps its triangle budget."""
    k = scale
    if s.variant == 0:  # spiked ball
        if not s.detail:
            s.slab("Core", (x, y, z), (0.9 * k, 0.9 * k, 0.9 * k), "second")
        else:
            s.ball("Core", (x, y, z), 0.56 * k, "second", seg=6, rings=4)
            for size in ((1.9, 0.14, 0.14), (0.14, 1.9, 0.14), (0.14, 0.14, 1.9)):
                s.slab("Spikes", (x, y, z), tuple(v * k for v in size), "light")
    elif s.variant == 1:  # sensor disc with its lamp
        s.post("SensorRing", x, y - 0.12 * k, y + 0.12 * k, z, 1.0 * k, "var", seg=8)
        if s.detail:
            s.post("Dome", x, y + 0.12 * k, y + 0.45 * k, z, 0.45 * k, "glass", tip=0.2 * k, seg=6)
            s.slab("Lamp", (x, y + 0.55 * k, z), (0.24 * k, 0.2 * k, 0.24 * k), "flare")
    elif s.variant == 2:  # a small crate
        s.paint.update(CRATE)
        k *= 0.22
        s.slab("Container", (x, y, z), (4.0 * k, 3.6 * k, 8.0 * k), "crate")
        if s.detail:
            for offset in (-2.4, 2.4):
                s.slab("Band", (x, y, z + offset * k), (4.2 * k, 3.8 * k, 0.6 * k), "crate_dark")
            s.slab("Label", (x, y + 1.9 * k, z), (2.2 * k, 0.2 * k, 2.6 * k), "crate_label")
    else:  # sticky pad with claws
        s.tube("Pad", x, y, z + 0.35 * k, z - 0.15 * k, 0.68 * k, "var", seg=8)
        if s.detail:
            s.slab("Glow", (x, y, z + 0.45 * k), (0.4 * k, 0.4 * k, 0.2 * k), "flare")
            for dx, dy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
                s.slab("Claw", (x + dx * 0.72 * k, y + dy * 0.72 * k, z - 0.4 * k),
                       (0.18 * k, 0.18 * k, 0.9 * k), "light")


def chute(s, x, y, rear, front, width):
    """Open trough from ``front`` to the aft opening at ``rear``."""
    centre, length = (front + rear) / 2, rear - front
    s.slab("ChuteFloor", (x, y - 0.42, centre), (width, 0.14, length), "dark")
    for side in (-1, 1):
        s.slab("ChuteRail", (x + side * width / 2, y - 0.2, centre), (0.14, 0.44, length), "second")
        if not s.far:
            s.slab("Lip", (x + side * width / 2, y - 0.2, rear - 0.12), (0.2, 0.52, 0.26), "var")
    s.muzzle(x, y, rear + 0.15)


def mine(s, size):
    mount_ring(s, *RING[size])
    if size == "s":  # short rail chute with two mines
        s.rig(0.3, 1.25)
        with s.on(YAW):
            s.post("Pedestal", 0.0, 0.3, 0.74, 0.0, 0.6, "second", seg=8)
            s.slab("Saddle", (0.0, 0.8, 0.0), (0.9, 0.14, 0.9), "hull")
        with s.on(PITCH):
            chute(s, 0.0, 1.37, 1.15, -0.55, 1.05)
            s.housing("Feeder", [(-1.0, 0.45, 0.97, 1.6, 0.16), (-0.5, 0.62, 0.89, 1.85, 0.2)], "olive")
            if not s.far:
                s.slab("FeederBand", (0.0, 1.88, -0.55), (0.6, 0.06, 0.16), "var")
            for z in (-0.02, 0.78):
                laid(s, 0.0, 1.37, z, 0.36)
    elif size == "m":  # revolver drum feeding one aft chute
        s.rig(0.4, 1.8)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.4, 0.66, 0.0, 1.15, "hull", seg=12)
            for side in (-1, 1):
                s.slab("Cheek", (side * 1.02, 1.3, -0.35), (0.22, 1.4, 0.7), "second")
                s.axle("Hub", side * 0.8, side * 1.2, 1.8, -0.35, 0.3, "dark")
        with s.on(PITCH):
            s.axle("Drum", -0.82, 0.82, 1.8, -0.35, 0.82, "olive", seg=10)
            if not s.far:
                s.axle("DrumBand", -0.2, 0.2, 1.8, -0.35, 0.87, "var", seg=10)
            chute(s, 0.0, 1.62, 1.55, 0.2, 1.3)
            for x, y, z in ((-0.5, 2.62, -0.35), (0.5, 2.62, -0.35), (0.0, 1.66, 0.95)):
                laid(s, x, y, z, 0.42)
    else:  # twin chutes under a hopper
        s.rig(0.55, 2.0)
        with s.on(YAW):
            s.post("Turntable", 0.0, 0.55, 0.9, 0.0, 1.6, "hull", seg=12)
            s.slab("Saddle", (0.0, 1.15, -0.3), (2.0, 0.55, 1.4), "second")
            for side in (-1, 1):
                s.axle("Trunnion", side * 1.0, side * 1.8, 1.9, -0.3, 0.26, "dark")
        with s.on(PITCH):
            s.housing("Hopper", [(-1.9, 0.9, 1.75, 2.6, 0.3), (-1.3, 1.6, 1.65, 3.1, 0.45),
                                 (-0.25, 1.6, 1.65, 3.1, 0.45)], "olive")
            if not s.far:
                s.slab("HopperBand", (0.0, 3.12, -0.75), (2.4, 0.08, 0.35), "var")
                if s.detail:
                    for side in (-1, 1):
                        s.slab("Hatch", (side * 0.6, 3.14, -1.15), (0.7, 0.1, 0.4), "dark")
            for side in (-1, 1):
                chute(s, side * 0.9, 2.15, 1.85, -0.3, 1.35)
                for z in (0.3, 1.3):
                    laid(s, side * 0.9, 2.15, z, 0.48)
