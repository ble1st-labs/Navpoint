"""The attachments which tell the variants apart.

Every family has one kit for its base form (index 0) and three variants; the
bodies of all sizes call it with their calibre ``r`` and length, so a variant
reads the same on S, M and L.  Each kit starts at the face ``z`` of the body,
points to -Z and records its muzzle.
"""
from __future__ import annotations

import math


def _round(count, radius, turn=math.pi / 2):
    """Offsets of ``count`` barrels on a circle."""
    return [(math.cos(turn + 2 * math.pi * i / count) * radius, math.sin(turn + 2 * math.pi * i / count) * radius)
            for i in range(count)]


def pulse(s, x, y, z, r, length):
    """Fixed and turret pulse: single emitter, three thin ones, a wide fork or
    a long lens tube."""
    if s.variant == 0:
        tip = z - length
        s.tube("Emitter", x, y, z, tip, r, "dark")
        s.tube("EmitterCollar", x, y, tip + length * 0.34, tip + length * 0.14, r * 1.5, "var")
        s.lens(x, y, tip, r * 0.8)
    elif s.variant == 1:  # rapid: five weak bursts
        tip = z - length * 0.8
        s.tube("Clamp", x, y, z - length * 0.32, z - length * 0.56, r * 2.3, "var")
        for dx, dy in _round(3, r * 1.45):
            s.tube("Barrel", x + dx, y + dy, z, tip, r * 0.62, "dark", seg=6)
            s.lens(x + dx, y + dy, tip, r * 0.46, seg=6)
    elif s.variant == 2:  # breaker: two heavy bursts against shields
        tip = z - length * 0.95
        for side in (-1, 1):
            s.slab("Jaw", (x, y + side * r * 1.75, z - length * 0.46), (r * 2.6, r * 0.8, length * 0.92), "var")
            if not s.far:
                s.slab("JawTooth", (x, y + side * r * 1.2, tip + length * 0.1), (r * 1.6, r * 0.7, length * 0.2),
                       "dark")
        s.tube("Emitter", x, y, z, z - length * 0.6, r * 1.45, "dark")
        s.lens(x, y, z - length * 0.6, r * 1.2)
        tip = z - length * 0.6
    else:  # longrange
        tip = z - length * 1.75
        s.tube("LongBarrel", x, y, z, tip, r * 0.68, "dark")
        for share in (0.45, 0.82):
            s.ring("FocusRing", x, y, z - length * 1.75 * share, r * 1.55, r * 0.68, r * 0.9, "var", seg=6)
        s.tube("Shade", x, y, tip + length * 0.22, tip, r * 1.05, "light")
        s.lens(x, y, tip, r * 0.7)
        if s.detail:
            s.slab("Sight", (x, y + r * 2.1, z - length * 0.3), (r * 0.9, r * 1.1, length * 0.55), "var")
    s.muzzle(x, y, tip)


def heavy_laser(s, x, y, z, r, length):
    """Focus crystal, long lance, wide cutting slit or two extra capacitors."""
    if s.variant == 0:
        tip = z - length * 0.5
        s.tube("FocusCollar", x, y, z, tip, r * 1.5, "light", tip=r * 1.15)
        s.lens(x, y, tip, r * 0.95)
    elif s.variant == 1:  # lance: longer reach
        tip = z - length * 1.7
        s.tube("Needle", x, y, z, tip, r * 0.85, "var", tip=r * 0.3, seg=6)
        for side in (-1, 1):
            s.slab("GuideRod", (x + side * r * 1.5, y, z - length * 0.55), (r * 0.35, r * 0.35, length * 1.1), "light")
        s.ring("LanceRing", x, y, z - length * 1.1, r * 1.3, r * 0.55, r * 0.5, "var", seg=8)
        s.lens(x, y, tip, r * 0.34, seg=6)
    elif s.variant == 2:  # cutter: a continuous blade of light
        tip = z - length * 0.55
        s.slab("Blade", (x, y, z - length * 0.3), (r * 5.4, r * 0.9, length * 0.5), "var")
        for side in (-1, 1):
            s.slab("BladeCheek", (x + side * r * 2.8, y, z - length * 0.4), (r * 0.5, r * 1.9, length * 0.55), "dark")
        s.slab("Slit", (x, y, tip + 0.01), (r * 4.8, r * 0.36, 0.08), "engine")
        if s.detail:
            for side in (-1, 1):
                s.slab("Clamp", (x + side * r * 2.8, y, tip + length * 0.06), (r * 0.8, r * 2.3, length * 0.1), "var")
    else:  # overcharger: more power, own shield off
        tip = z - length * 0.6
        for side in (-1, 1):
            s.ball("Charge", (x + side * r * 2.0, y + r * 1.0, z + length * 0.05), r * 1.2, "red")
            s.slab("Lead", (x + side * r * 1.2, y + r * 0.5, z - length * 0.12), (r * 1.3, r * 0.3, r * 0.3), "var")
        s.tube("Mouth", x, y, z, tip, r * 1.2, "dark", tip=r * 1.8)
        s.ring("Warning", x, y, tip + length * 0.22, r * 1.85, r * 1.2, r * 0.45, "var", seg=8)
        s.lens(x, y, tip, r * 1.35, "flare")
    s.muzzle(x, y, tip)


def autocannon(s, x, y, z, r, length):
    """One barrel, a short splayed cluster, a long barrel with sight or a thick
    one with a pointed sleeve."""
    if s.variant == 0:
        tip = z - length
        s.tube("Barrel", x, y, z, tip, r, "dark")
        s.slab("MuzzleBlock", (x, y, tip + length * 0.08), (r * 2.8, r * 2.2, length * 0.14), "light")
        if s.detail:
            s.tube("Jacket", x, y, z, z - length * 0.34, r * 1.5, "second")
    elif s.variant == 1:  # storm: spread
        tip = z - length * 0.68
        s.tube("Shroud", x, y, z, z - length * 0.26, r * 2.3, "var")
        for dx, dy in _round(3, r * 1.35):
            s.tube("Barrel", x + dx, y + dy, z - length * 0.2, tip, r * 0.75, "dark", tip=r * 1.15, seg=6)
    elif s.variant == 2:  # precision
        tip = z - length * 1.5
        s.tube("LongBarrel", x, y, z, tip, r * 0.82, "dark")
        for share in (0.04, 0.16):
            s.slab("Brake", (x, y, tip + length * share), (r * 3.2, r * 1.3, length * 0.07), "var")
        s.tube("Sight", x, y + r * 2.6, z - length * 0.05, z - length * 0.6, r * 0.8, "var", seg=6)
        if not s.far:
            s.slab("SightFoot", (x, y + r * 1.4, z - length * 0.32), (r * 0.6, r * 1.6, length * 0.12), "dark")
            s.lens(x, y + r * 2.6, z - length * 0.6, r * 0.55, "glass", seg=6)
    else:  # piercer
        tip = z - length * 1.05
        s.tube("Sleeve", x, y, z, z - length * 0.55, r * 1.7, "dark")
        s.tube("Band", x, y, z - length * 0.16, z - length * 0.34, r * 2.0, "var")
        s.tube("Core", x, y, z - length * 0.5, tip + length * 0.22, r * 1.2, "light")
        s.tube("Point", x, y, tip + length * 0.22, tip, r * 2.0, "var", tip=r * 0.8, seg=6)
    s.muzzle(x, y, tip)


def rotary(s, x, y, z, r, length):
    """Barrel cluster of the large autocannons, ``r`` the radius of the circle."""
    count, barrel, reach, paint = ((6, 0.26, 1.0, "dark"), (8, 0.22, 0.68, "dark"), (4, 0.24, 1.45, "dark"),
                                   (3, 0.46, 1.05, "light"))[s.variant]
    tip = z - length * reach
    if s.far:
        s.slab("Cluster", (x, y, (z + tip) / 2), (r * 1.7, r * 1.7, z - tip), "dark")
    else:
        for dx, dy in _round(count, r if s.variant != 1 else r * 1.2):
            s.tube("Barrel", x + dx, y + dy, z, tip, r * barrel, paint,
                   tip=r * barrel * 1.7 if s.variant == 1 else None, seg=6)
        s.tube("Spindle", x, y, z, z - length * reach * 0.85, r * 0.3, "second", seg=6)
    if s.variant == 0:
        s.ring("Clamp", x, y, tip + length * 0.18, r * 1.45, r * 0.55, r * 0.5, "var", seg=10)
    elif s.variant == 1:
        s.tube("Shroud", x, y, z, z - length * 0.2, r * 1.8, "var", seg=10)
    elif s.variant == 2:
        s.ring("Clamp", x, y, tip + length * 0.55, r * 1.4, r * 0.55, r * 0.45, "var", seg=10)
        s.slab("Brake", (x, y, tip + length * 0.05), (r * 3.2, r * 2.4, length * 0.08), "var")
        s.tube("Sight", x, y + r * 2.1, z, z - length * 0.6, r * 0.36, "var", seg=6)
    else:
        s.tube("Sleeve", x, y, z, z - length * 0.34, r * 1.6, "dark", seg=8)
        for dx, dy in _round(3, r):
            s.tube("Point", x + dx, y + dy, tip + length * 0.2, tip, r * 0.62, "var", tip=r * 0.2, seg=6)
    s.muzzle(x, y, tip)


def rail(s, x, y, z, r, length):
    """Twin rails, a square heavy bore, a long sharp fork or a short bore with
    a second magazine."""
    if s.variant == 0:
        tip = z - length
        s.tube("Bore", x, y, z, tip + length * 0.08, r * 0.85, "dark")
        for side in (-1, 1):
            s.slab("Rail", (x, y + side * r * 1.45, z - length * 0.47), (r * 1.7, r * 0.7, length * 0.94), "second")
        s.slab("MuzzleBrake", (x, y, tip + length * 0.07), (r * 3.0, r * 4.0, length * 0.14), "light")
    elif s.variant == 1:  # heavy slug
        tip = z - length * 1.04
        s.slab("HeavyBore", (x, y, z - length * 0.46), (r * 2.8, r * 2.8, length * 0.92), "second")
        for share in (0.28, 0.58):
            s.slab("Hoop", (x, y, z - length * share), (r * 3.7, r * 3.7, length * 0.09), "var")
        s.slab("HeavyBrake", (x, y, tip + length * 0.1), (r * 5.0, r * 3.4, length * 0.2), "var")
        s.lens(x, y, tip, r * 0.9, "dark")
    elif s.variant == 2:  # penetrator
        tip = z - length * 1.35
        s.tube("Bore", x, y, z, z - length * 0.6, r * 0.9, "dark")
        for side in (-1, 1):
            s.slab("Blade", (x + side * r * 1.25, y, z - length * 0.56), (r * 0.55, r * 2.2, length * 1.12), "var")
            s.tube("BladeTip", x + side * r * 1.25, y, z - length * 1.12, tip, r * 0.75, "light", tip=r * 0.08,
                   seg=5)
        s.ring("Brace", x, y, z - length * 0.62, r * 2.1, r * 1.0, r * 0.6, "var", seg=8)
        s.lens(x, y, z - length * 0.6, r * 0.7)
    else:  # fastloader: short and fed from two sides
        tip = z - length * 0.62
        s.tube("Bore", x, y, z, tip, r * 1.05, "dark")
        for side in (-1, 1):
            s.slab("Rail", (x, y + side * r * 1.45, z - length * 0.24), (r * 1.7, r * 0.7, length * 0.48), "second")
            s.slab("Feed", (x + side * r * 2.7, y, z + length * 0.02), (r * 2.4, r * 2.6, length * 0.3), "var")
            if not s.far:
                s.slab("Chute", (x + side * r * 1.3, y + r * 1.0, z + length * 0.02), (r * 1.2, r * 0.6, length * 0.2),
                       "dark")
        s.slab("MuzzleBrake", (x, y, tip + length * 0.04), (r * 3.0, r * 3.0, length * 0.08), "light")
    s.muzzle(x, y, tip)


def point_defense(s, x, y, z, r, length):
    """Gatling, laser lens, flak funnel or a stubby guard with shield disc."""
    if s.variant == 0:
        tip = z - length
        for dx, dy in _round(3, r * 1.15):
            s.tube("Barrel", x + dx, y + dy, z, tip, r * 0.62, "dark", seg=6)
        s.tube("Clamp", x, y, tip + length * 0.24, tip + length * 0.12, r * 2.0, "var")
    elif s.variant == 1:  # laser, no ammunition
        tip = z - length * 0.72
        s.tube("LensTube", x, y, z, tip, r * 1.9, "light")
        s.ring("LensRing", x, y, tip + length * 0.08, r * 2.6, r * 1.6, length * 0.14, "var", seg=8)
        s.lens(x, y, tip, r * 1.5, "glass")
        s.lens(x, y, tip - 0.05, r * 0.6, seg=6)
        tip -= 0.05
    elif s.variant == 2:  # flak
        tip = z - length * 0.8
        s.tube("FlakBore", x, y, z, z - length * 0.42, r * 1.6, "dark")
        s.tube("Funnel", x, y, z - length * 0.42, tip, r * 1.6, "var", tip=r * 3.1)
        s.lens(x, y, tip, r * 2.3, "dark")
    else:  # guard: half the range, twice the pace
        tip = z - length * 0.5
        for dx, dy in _round(3, r * 1.9):
            s.tube("Barrel", x + dx, y + dy, z, tip, r * 0.8, "dark", seg=6)
        s.ring("Guard", x, y, z - length * 0.18, r * 4.2, r * 2.6, length * 0.1, "var", seg=10)
    s.muzzle(x, y, tip)


def defense(s, x, y, z, r, length):
    """One sleeved barrel, twin light ones, one heavy one or a coil prong."""
    if s.variant == 0:
        tip = z - length
        s.tube("Barrel", x, y, z, tip, r, "dark")
        s.tube("Sleeve", x, y, z, z - length * 0.4, r * 1.5, "light")
        s.lens(x, y, tip, r * 0.75)
    elif s.variant == 1:  # watch: quick, against fighters
        tip = z - length * 0.88
        s.slab("Yoke", (x, y, z - length * 0.14), (r * 5.0, r * 1.5, length * 0.28), "var")
        for side in (-1, 1):
            s.tube("Barrel", x + side * r * 1.7, y, z - length * 0.1, tip, r * 0.58, "dark", seg=6)
            s.lens(x + side * r * 1.7, y, tip, r * 0.45, seg=6)
        if s.detail:
            s.slab("Whip", (x, y + r * 2.2, z - length * 0.1), (r * 0.3, r * 3.0, r * 0.3), "var")
    elif s.variant == 2:  # bulwark: heavy, against large ships
        tip = z - length * 1.12
        s.tube("HeavyBarrel", x, y, z, tip, r * 1.45, "dark")
        s.slab("Shroud", (x, y, z - length * 0.3), (r * 4.4, r * 3.6, length * 0.55), "var")
        s.tube("Mouth", x, y, tip + length * 0.18, tip, r * 2.1, "light")
        s.lens(x, y, tip, r * 1.3)
    else:  # stun: drives off for a while
        tip = z - length * 0.95
        for side in (-1, 1):
            s.slab("Prong", (x + side * r * 1.5, y, z - length * 0.5), (r * 0.6, r * 1.2, length * 0.9), "light")
        for share in (0.3, 0.55, 0.8):
            s.ring("Coil", x, y, z - length * share, r * 2.4, r * 1.3, r * 0.65, "var", seg=8)
        s.tube("Core", x, y, z, tip, r * 0.45, "engine", seg=6)
    s.muzzle(x, y, tip)


def mining(s, x, y, z, r, length):
    """Wide lens, toothed blast head, thin needle or a long dish."""
    if s.variant == 0:
        tip = z - length * 0.55
        s.tube("Collector", x, y, z, tip, r * 1.3, "dark", tip=r * 1.85)
        s.lens(x, y, tip, r * 1.55)
    elif s.variant == 1:  # blast drill: more ore, some lost
        tip = z - length * 0.75
        s.tube("DrillHead", x, y, z, tip + length * 0.1, r * 1.8, "var", tip=r * 0.75, seg=8)
        s.lens(x, y, tip + length * 0.1, r * 0.62, "flare")
        for dx, dy in _round(4, r * 1.45, math.pi / 4) if s.detail or r >= 0.25 else ():
            s.tube("Tooth", x + dx, y + dy, z - length * 0.15, tip - length * 0.12, r * 0.42, "light", tip=r * 0.06,
                   seg=5)
        tip += length * 0.1
    elif s.variant == 2:  # fine beam: valuable ore first
        tip = z - length * 1.2
        s.tube("Needle", x, y, z, tip, r * 0.55, "light", tip=r * 0.35)
        for share in ((0.35, 0.62, 0.89) if r >= 0.25 else (0.45, 0.85)):
            s.ring("FineRing", x, y, z - length * 1.2 * share, r * (1.55 - share * 0.6), r * 0.35, r * 0.35, "var",
                   seg=6)
        s.lens(x, y, tip, r * 0.36, seg=6)
    else:  # far beam: longer reach
        tip = z - length * 1.55
        s.tube("FarTube", x, y, z, tip + length * 0.35, r * 0.85, "second")
        s.tube("Dish", x, y, tip + length * 0.35, tip, r * 0.9, "var", tip=r * 2.3, seg=10)
        s.lens(x, y, tip, r * 1.7, "glass")
        s.tube("Feed", x, y, tip + 0.02, tip - length * 0.2, r * 0.3, "engine", seg=6)
        tip -= length * 0.2
    s.muzzle(x, y, tip)
