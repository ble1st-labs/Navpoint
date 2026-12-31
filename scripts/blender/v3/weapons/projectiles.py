"""Projectiles, mines and the decoy, one model per ammunition ID of
docs/trade-concept.md 3.2.  Origin in the middle, nose to -Z.
"""
from __future__ import annotations

# Colours of the small cargo container, which the lure mine imitates.
CRATE = {"crate": "#C3C7C4", "crate_dark": "#2B323A", "crate_label": "#D9A521"}


def glow_aft(s, x, y, z, radius, paint="engine"):
    """Glowing disc facing +Z, its face at ``z``."""
    if s.far:
        r = radius * 0.85
        s.quad("Exhaust", [(x - r, y - r, z + 0.01), (x + r, y - r, z + 0.01), (x + r, y + r, z + 0.01),
                           (x - r, y + r, z + 0.01)], paint)
        return
    s.cyl("Exhaust", (x, y, z - 0.03), radius, 0.08, paint, segments=8)


def fins(s, z, length, span, paint, thickness=0.05):
    """Cross of four fins."""
    s.slab("Fin", (0.0, 0.0, z), (span, thickness, length), paint)
    s.slab("Fin", (0.0, 0.0, z), (thickness, span, length * 0.96), paint)


def body(s, radius, front, rear, paint="light", nose=None, nose_paint=None, seg=8):
    """Tube from ``rear`` to the nose, with a pointed tip of length ``nose``."""
    nose = radius * 2.0 if nose is None else nose
    s.tube("Body", 0.0, 0.0, rear, front + nose, radius, paint, seg=seg)
    s.tube("Nose", 0.0, 0.0, front + nose, front, radius, nose_paint or paint, tip=radius * 0.15, seg=seg)


def rail_slug(s):
    body(s, 0.12, -1.0, 0.75, "light", nose=0.5, nose_paint="second")
    if not s.far:
        fins(s, 0.62, 0.32, 0.46, "dark")
        s.tube("Band", 0.0, 0.0, -0.05, -0.25, 0.14, "var")
    glow_aft(s, 0.0, 0.0, 0.8, 0.1, "flare")


def rail_heavy(s):
    s.tube("Body", 0.0, 0.0, 0.8, -0.4, 0.27, "second")
    s.tube("Nose", 0.0, 0.0, -0.4, -0.9, 0.27, "dark", tip=0.13)
    for z in (-0.2, 0.35):
        s.tube("Band", 0.0, 0.0, z + 0.12, z - 0.12, 0.31, "var")
    if s.detail:
        s.tube("Skirt", 0.0, 0.0, 0.95, 0.8, 0.33, "dark")
    glow_aft(s, 0.0, 0.0, 0.96, 0.18, "flare")


def rail_penetrator(s):
    s.tube("Needle", 0.0, 0.0, 1.2, -0.9, 0.09, "light", seg=6)
    s.tube("Point", 0.0, 0.0, -0.9, -1.6, 0.13, "var", tip=0.01, seg=6)
    fins(s, 0.95, 0.55, 0.5, "var")
    if not s.far:
        fins(s, -0.55, 0.3, 0.3, "dark")
    glow_aft(s, 0.0, 0.0, 1.26, 0.08, "flare")


def rocket(s, radius, length, paint, nose_paint=None, nose=None, fin=2.6, seg=8):
    """Body, tail fins and exhaust shared by all rockets."""
    half = length / 2
    body(s, radius, -half, half, paint, nose=nose, nose_paint=nose_paint, seg=seg)
    fins(s, half - length * 0.11, length * 0.22, radius * fin * 1.7, "dark", radius * 0.22)
    glow_aft(s, 0.0, 0.0, half + 0.05, radius * 0.75)


def swarm_pack(s):
    rocket(s, 0.12, 1.2, "light", "dark", seg=6)
    if not s.far:
        s.tube("Band", 0.0, 0.0, 0.05, -0.12, 0.14, "var", seg=6)


def swarm_hunter(s):
    rocket(s, 0.11, 1.35, "light", "var", nose=0.42, seg=6)
    fins(s, -0.22, 0.22, 0.62, "var")


def swarm_area(s):
    rocket(s, 0.12, 1.15, "second", "dark", seg=6)
    s.ball("Warhead", (0.0, 0.0, -0.42), 0.26, "var", seg=8, rings=5)


def swarm_dense(s):
    rocket(s, 0.085, 0.85, "var", "dark", fin=3.0, seg=6)


def missile(s):
    rocket(s, 0.22, 3.0, "light", "dark")
    if not s.far:
        s.tube("Band", 0.0, 0.0, -0.55, -0.8, 0.245, "red")
        if s.detail:
            fins(s, 0.15, 0.3, 0.7, "second")


def missile_chaser(s):
    rocket(s, 0.2, 3.1, "light", "var", nose=0.55)
    fins(s, -0.75, 0.42, 1.0, "var")
    s.ball("Seeker", (0.0, 0.0, -1.42), 0.17, "glass")


def missile_breaker(s):
    rocket(s, 0.22, 3.0, "second", "var", nose=0.75)
    s.ring("Coil", 0.0, 0.0, -0.62, 0.44, 0.2, 0.16, "var", seg=8)
    if not s.far:
        s.ring("Coil", 0.0, 0.0, -0.2, 0.38, 0.2, 0.12, "var", seg=8)
        s.tube("Tip", 0.0, 0.0, -1.45, -1.78, 0.06, "engine", tip=0.02, seg=6)


def missile_hardened(s):
    rocket(s, 0.28, 2.9, "olive", "dark", nose=0.45, fin=2.3, seg=6)
    for z in (-0.6, 0.35):
        s.tube("Armour", 0.0, 0.0, z + 0.22, z - 0.22, 0.33, "var", seg=6)
    if not s.far:
        for side in (-1, 1):
            s.slab("Antenna", (side * 0.38, 0.22, 0.9), (0.05, 0.3, 0.3), "light", roll=-side * 0.7)


def torpedo(s):
    rocket(s, 0.52, 5.4, "second", "dark", nose=1.2, fin=1.9, seg=10)
    s.tube("Warband", 0.0, 0.0, -0.95, -1.35, 0.56, "red", seg=10)
    if not s.far:
        s.ring("TailRing", 0.0, 0.0, 2.3, 0.95, 0.82, 0.45, "dark", seg=10)


def torpedo_siege(s):
    rocket(s, 0.5, 5.8, "second", "dark", nose=0.3, fin=2.0, seg=10)
    s.tube("Warhead", 0.0, 0.0, -0.8, -2.45, 0.82, "dark", seg=10)
    s.tube("Cap", 0.0, 0.0, -2.45, -3.15, 0.82, "var", tip=0.22, seg=10)
    for z in (-1.1, -1.7, -2.3):
        s.tube("Stripe", 0.0, 0.0, z + 0.12, z - 0.12, 0.85, "var", seg=10)


def torpedo_emp(s):
    rocket(s, 0.45, 5.2, "light", "dark", nose=0.35, fin=2.1, seg=10)
    for z in (-1.5, -0.7, 0.1):
        s.ring("Coil", 0.0, 0.0, z, 0.82, 0.44, 0.26, "var", seg=10)
    s.ball("Charge", (0.0, 0.0, -2.55), 0.36, "engine")


def torpedo_light(s):
    rocket(s, 0.33, 4.4, "light", "var", nose=1.15, fin=2.4)
    s.tube("Band", 0.0, 0.0, 0.3, 0.0, 0.36, "var")
    if not s.far:
        fins(s, -0.7, 0.4, 1.05, "var")


# --------------------------------------------------------------------------- mines
def mine_contact(s, at=(0.0, 0.0, 0.0), scale=1.0):
    """Spiked ball."""
    x, y, z = at
    k = scale
    s.ball("Core", at, 0.56 * k, "second")
    for axis in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
        start = tuple(c + a * 0.45 * k for c, a in zip(at, axis))
        end = tuple(c + a * 0.95 * k for c, a in zip(at, axis))
        centre = tuple((a + b) / 2 for a, b in zip(start, end))
        size = tuple(0.5 * k if a else 0.13 * k for a in axis)
        s.slab("Spike", centre, size, "light")
        if s.detail:
            s.slab("Horn", end, (0.2 * k, 0.2 * k, 0.2 * k), "var")


def mine_proximity(s, at=(0.0, 0.0, 0.0), scale=1.0):
    """Flat sensor disc with a lamp on both sides."""
    x, y, z = at
    k = scale
    s.post("Disc", x, y - 0.2 * k, y + 0.2 * k, z, 0.82 * k, "second", seg=10)
    s.post("SensorRing", x, y - 0.07 * k, y + 0.07 * k, z, 1.0 * k, "var", seg=10)
    s.post("Dome", x, y + 0.2 * k, y + 0.42 * k, z, 0.45 * k, "glass", tip=0.2 * k, seg=8)
    s.post("Lamp", x, y + 0.42 * k, y + 0.56 * k, z, 0.15 * k, "flare", seg=6)
    if not s.far:
        s.post("Keel", x, y - 0.42 * k, y - 0.2 * k, z, 0.2 * k, "dark", tip=0.45 * k, seg=8)
        for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            s.slab("Feeler", (x + dx * 1.15 * k, y, z + dz * 1.15 * k), (0.3 * k, 0.1 * k, 0.3 * k), "light")


def mine_lure(s, at=(0.0, 0.0, 0.0), scale=1.0):
    """Looks like ``cargo.container.v3.small`` (4 x 3.6 x 8 at scale 1 of the
    projectile); only the unlit red eye at the stern gives it away."""
    s.paint.update(CRATE)
    x, y, z = at
    k = scale
    s.housing("Container", [(z - 4.0 * k, 1.5 * k, y - 1.4 * k, y + 1.4 * k, 0.4 * k, x),
                            (z - 3.5 * k, 2.0 * k, y - 1.8 * k, y + 1.8 * k, 0.5 * k, x),
                            (z + 3.5 * k, 2.0 * k, y - 1.8 * k, y + 1.8 * k, 0.5 * k, x),
                            (z + 4.0 * k, 1.5 * k, y - 1.4 * k, y + 1.4 * k, 0.4 * k, x)], "crate")
    if not s.far:
        for offset in (-2.4, 2.4):
            s.slab("Band", (x, y, z + offset * k), (4.08 * k, 3.68 * k, 0.5 * k), "crate_dark")
        s.slab("Label", (x, y + 1.82 * k, z), (2.2 * k, 0.1 * k, 2.6 * k), "crate_label")
        s.slab("Eye", (x, y, z + 4.02 * k), (0.5 * k, 0.3 * k, 0.08 * k), "red")


def mine_sticky(s, at=(0.0, 0.0, 0.0), scale=1.0):
    """Low pad with four claws reaching forward and a red glow."""
    x, y, z = at
    k = scale
    s.tube("Pad", x, y, z + 0.4 * k, z - 0.1 * k, 0.68 * k, "olive", seg=10)
    s.tube("Gel", x, y, z - 0.1 * k, z - 0.28 * k, 0.5 * k, "var", seg=10)
    s.ball("Glow", (x, y, z + 0.45 * k), 0.26 * k, "flare")
    for dx, dy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
        root = (x + dx * 0.4 * k, y + dy * 0.4 * k, z + 0.2 * k)
        knee = (x + dx * 0.85 * k, y + dy * 0.85 * k, z - 0.15 * k)
        tip = (x + dx * 0.6 * k, y + dy * 0.6 * k, z - 0.85 * k)
        if s.far:
            s.slab("Claw", knee, (0.2 * k, 0.2 * k, 0.8 * k), "light")
        else:
            s.between("ClawArm", root, knee, 0.11 * k, "light")
            s.between("ClawTip", knee, tip, 0.08 * k, "var")


MINE_SHAPES = (mine_contact, mine_proximity, mine_lure, mine_sticky)


def decoy(s):
    """A hot, glowing ball."""
    s.ball("Core", (0.0, 0.0, 0.0), 0.42, "flare", seg=10, rings=6)
    if not s.far:
        s.ring("Band", 0.0, 0.0, 0.0, 0.5, 0.38, 0.1, "dark", seg=10)
        for axis in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
            s.slab("Spark", tuple(a * 0.52 for a in axis), tuple(0.26 if a else 0.08 for a in axis), "flare")


# ammunition ID: (builder, variant colour)
PROJECTILES = {
    "rail_slug": (rail_slug, 0), "rail_heavy": (rail_heavy, 1), "rail_penetrator": (rail_penetrator, 2),
    "swarm_pack": (swarm_pack, 0), "swarm_hunter": (swarm_hunter, 1), "swarm_area": (swarm_area, 2),
    "swarm_dense": (swarm_dense, 3),
    "missile": (missile, 0), "missile_chaser": (missile_chaser, 1), "missile_breaker": (missile_breaker, 2),
    "missile_hardened": (missile_hardened, 3),
    "torpedo": (torpedo, 0), "torpedo_siege": (torpedo_siege, 1), "torpedo_emp": (torpedo_emp, 2),
    "torpedo_light": (torpedo_light, 3),
    "mine_contact": (mine_contact, 0), "mine_proximity": (mine_proximity, 1), "mine_lure": (mine_lure, 2),
    "mine_sticky": (mine_sticky, 3),
    "decoy": (decoy, 1),
}

SHEETS = {
    "rail": ("rail_slug", "rail_heavy", "rail_penetrator"),
    "swarm": ("swarm_pack", "swarm_hunter", "swarm_area", "swarm_dense"),
    "missile": ("missile", "missile_chaser", "missile_breaker", "missile_hardened"),
    "torpedo": ("torpedo", "torpedo_siege", "torpedo_emp", "torpedo_light"),
    "mine": ("mine_contact", "mine_proximity", "mine_lure", "mine_sticky"),
    "decoy": ("decoy",),
}
