#!/usr/bin/env python3
"""Generate 24 deterministic, seamless 3D-sampled equirectangular space skyboxes.

12 skyboxes contain pure nebulae/starfields (no planet) and 12 feature a close
lit planet (with atmospheric rim glow and optional rings with planet shadow).
All noise, stars, sun, and planet shading are evaluated directly in 3D unit
sphere directions so there is no horizontal seam and no polar pinching.

Outputs:
  - assets/runtime/skyboxes/<id>.png (4096x2048 RGB PNG)
  - assets/manifest.d/skyboxes/manifest.json (stable IDs, SHA-256, license)
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass
from pathlib import Path
from typing import Optional

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

WIDTH = 4096
HEIGHT = 2048
OUT_DIR = Path("assets/runtime/skyboxes")
MANIFEST_PATH = Path("assets/manifest.d/skyboxes/manifest.json")
GENERATOR_SCRIPT = "scripts/generate_skyboxes.py"


@dataclass(frozen=True)
class PlanetSpec:
    kind: str  # "gas", "terran", "ice", "desert", "volcanic", "barren", "toxic"
    direction: tuple[float, float, float]
    angular_radius_deg: float
    base_color: tuple[float, float, float]
    secondary_color: tuple[float, float, float]
    atmosphere_color: tuple[float, float, float]
    rings: bool = False
    ring_color: tuple[float, float, float] = (0.85, 0.78, 0.65)
    ring_axis: tuple[float, float, float] = (0.2, 1.0, 0.15)


@dataclass(frozen=True)
class SkyboxSpec:
    asset_id: str
    filename: str
    seed: int
    bg_color: tuple[float, float, float]
    nebula_a: tuple[float, float, float]
    nebula_b: tuple[float, float, float]
    band_color: tuple[float, float, float]
    nebula_strength: float
    star_density: float
    sun_dir: tuple[float, float, float]
    sun_color: tuple[float, float, float]
    planet: Optional[PlanetSpec] = None


SKYBOX_SPECS: list[SkyboxSpec] = [
    # --- 12 without planet (pure nebulae / starfields) ---
    SkyboxSpec(
        "sky.nebula.01.deep_blue", "nebula_01_deep_blue.png", 101,
        (0.008, 0.014, 0.032), (0.06, 0.22, 0.65), (0.12, 0.45, 0.85), (0.18, 0.34, 0.72),
        1.05, 1.0, (0.7, 0.35, -0.6), (0.82, 0.90, 1.0),
    ),
    SkyboxSpec(
        "sky.nebula.02.amber_drift", "nebula_02_amber_drift.png", 102,
        (0.018, 0.011, 0.008), (0.72, 0.36, 0.08), (0.95, 0.58, 0.18), (0.55, 0.28, 0.10),
        1.0, 0.95, (-0.65, 0.3, -0.7), (1.0, 0.88, 0.68),
    ),
    SkyboxSpec(
        "sky.nebula.03.emerald_veil", "nebula_03_emerald_veil.png", 103,
        (0.006, 0.018, 0.014), (0.06, 0.55, 0.34), (0.16, 0.78, 0.52), (0.10, 0.38, 0.28),
        0.95, 1.0, (0.5, 0.45, -0.72), (0.80, 1.0, 0.88),
    ),
    SkyboxSpec(
        "sky.nebula.04.crimson_dust", "nebula_04_crimson_dust.png", 104,
        (0.020, 0.006, 0.010), (0.68, 0.10, 0.16), (0.92, 0.28, 0.22), (0.45, 0.12, 0.20),
        1.0, 0.9, (-0.75, 0.25, -0.6), (1.0, 0.74, 0.65),
    ),
    SkyboxSpec(
        "sky.nebula.05.violet_core", "nebula_05_violet_core.png", 105,
        (0.014, 0.008, 0.026), (0.42, 0.12, 0.72), (0.78, 0.22, 0.68), (0.30, 0.18, 0.55),
        1.1, 1.0, (0.6, 0.4, -0.68), (0.92, 0.82, 1.0),
    ),
    SkyboxSpec(
        "sky.nebula.06.cyan_rift", "nebula_06_cyan_rift.png", 106,
        (0.005, 0.016, 0.024), (0.04, 0.48, 0.68), (0.20, 0.82, 0.88), (0.12, 0.36, 0.48),
        1.0, 1.05, (-0.4, 0.5, -0.75), (0.78, 0.96, 1.0),
    ),
    SkyboxSpec(
        "sky.nebula.07.cold_void", "nebula_07_cold_void.png", 107,
        (0.004, 0.006, 0.011), (0.08, 0.12, 0.22), (0.14, 0.18, 0.28), (0.16, 0.20, 0.30),
        0.45, 1.35, (0.8, 0.2, -0.55), (0.92, 0.95, 1.0),
    ),
    SkyboxSpec(
        "sky.nebula.08.gold_galactic", "nebula_08_gold_galactic.png", 108,
        (0.012, 0.010, 0.014), (0.62, 0.48, 0.18), (0.88, 0.72, 0.35), (0.58, 0.46, 0.24),
        0.85, 1.2, (0.35, 0.55, -0.75), (1.0, 0.94, 0.78),
    ),
    SkyboxSpec(
        "sky.nebula.09.indigo_storm", "nebula_09_indigo_storm.png", 109,
        (0.008, 0.008, 0.028), (0.18, 0.14, 0.62), (0.36, 0.28, 0.86), (0.16, 0.18, 0.48),
        1.1, 0.95, (-0.6, 0.35, -0.72), (0.82, 0.85, 1.0),
    ),
    SkyboxSpec(
        "sky.nebula.10.rust_expanse", "nebula_10_rust_expanse.png", 110,
        (0.016, 0.010, 0.007), (0.52, 0.22, 0.09), (0.76, 0.34, 0.14), (0.40, 0.20, 0.11),
        0.9, 1.0, (0.55, 0.28, -0.78), (1.0, 0.84, 0.64),
    ),
    SkyboxSpec(
        "sky.nebula.11.silver_mist", "nebula_11_silver_mist.png", 111,
        (0.009, 0.012, 0.016), (0.28, 0.34, 0.42), (0.52, 0.58, 0.66), (0.32, 0.38, 0.46),
        0.72, 1.15, (-0.5, 0.42, -0.75), (0.94, 0.97, 1.0),
    ),
    SkyboxSpec(
        "sky.nebula.12.plasma_teal", "nebula_12_plasma_teal.png", 112,
        (0.004, 0.015, 0.018), (0.04, 0.44, 0.48), (0.18, 0.84, 0.72), (0.08, 0.32, 0.38),
        1.05, 1.0, (0.72, 0.32, -0.60), (0.76, 1.0, 0.96),
    ),
    # --- 12 with close planet ---
    SkyboxSpec(
        "sky.planet.01.ring_amber", "planet_01_ring_amber.png", 201,
        (0.012, 0.010, 0.018), (0.48, 0.26, 0.10), (0.22, 0.34, 0.58), (0.42, 0.28, 0.18),
        0.65, 1.05, (0.78, 0.28, -0.55), (1.0, 0.90, 0.72),
        PlanetSpec("gas", (-0.30, -0.10, -0.95), 25.0, (0.78, 0.54, 0.28), (0.46, 0.24, 0.12), (0.95, 0.68, 0.35), rings=True, ring_color=(0.88, 0.75, 0.54), ring_axis=(0.0, 1.0, 0.0)),
    ),
    SkyboxSpec(
        "sky.planet.02.terran_blue", "planet_02_terran_blue.png", 202,
        (0.006, 0.012, 0.024), (0.08, 0.22, 0.48), (0.14, 0.36, 0.62), (0.16, 0.26, 0.44),
        0.55, 1.1, (0.72, 0.35, -0.60), (0.95, 0.96, 1.0),
        PlanetSpec("terran", (-0.18, -0.18, -0.96), 27.0, (0.10, 0.36, 0.72), (0.26, 0.52, 0.24), (0.35, 0.68, 1.0)),
    ),
    SkyboxSpec(
        "sky.planet.03.ice_moon", "planet_03_ice_moon.png", 203,
        (0.006, 0.012, 0.022), (0.10, 0.28, 0.46), (0.24, 0.48, 0.68), (0.18, 0.28, 0.40),
        0.60, 1.1, (-0.70, 0.30, -0.65), (0.88, 0.96, 1.0),
        PlanetSpec("ice", (0.24, -0.10, -0.96), 24.0, (0.74, 0.86, 0.94), (0.34, 0.54, 0.72), (0.55, 0.82, 1.0)),
    ),
    SkyboxSpec(
        "sky.planet.04.ring_cobalt", "planet_04_ring_cobalt.png", 204,
        (0.006, 0.010, 0.026), (0.10, 0.24, 0.66), (0.28, 0.16, 0.58), (0.16, 0.28, 0.52),
        0.72, 1.0, (-0.75, 0.32, -0.58), (0.86, 0.92, 1.0),
        PlanetSpec("gas", (0.26, -0.11, -0.96), 26.0, (0.22, 0.44, 0.82), (0.10, 0.22, 0.50), (0.38, 0.66, 1.0), rings=True, ring_color=(0.68, 0.80, 0.96), ring_axis=(0.0, 1.0, 0.0)),
    ),
    SkyboxSpec(
        "sky.planet.05.desert_ochre", "planet_05_desert_ochre.png", 205,
        (0.014, 0.010, 0.008), (0.48, 0.24, 0.10), (0.28, 0.18, 0.14), (0.36, 0.24, 0.16),
        0.58, 1.05, (0.76, 0.25, -0.58), (1.0, 0.88, 0.66),
        PlanetSpec("desert", (-0.24, -0.14, -0.96), 26.0, (0.78, 0.50, 0.26), (0.48, 0.26, 0.12), (0.94, 0.64, 0.36)),
    ),
    SkyboxSpec(
        "sky.planet.06.volcanic_ember", "planet_06_volcanic_ember.png", 206,
        (0.016, 0.007, 0.008), (0.52, 0.12, 0.10), (0.28, 0.08, 0.14), (0.34, 0.12, 0.10),
        0.68, 0.95, (-0.72, 0.28, -0.63), (1.0, 0.76, 0.58),
        PlanetSpec("volcanic", (0.22, -0.12, -0.97), 25.0, (0.22, 0.18, 0.18), (0.96, 0.34, 0.08), (0.92, 0.38, 0.16)),
    ),
    SkyboxSpec(
        "sky.planet.07.gas_emerald", "planet_07_gas_emerald.png", 207,
        (0.005, 0.014, 0.014), (0.06, 0.42, 0.30), (0.14, 0.56, 0.48), (0.10, 0.32, 0.26),
        0.66, 1.0, (0.68, 0.36, -0.64), (0.86, 1.0, 0.90),
        PlanetSpec("gas", (-0.26, -0.06, -0.96), 26.0, (0.24, 0.68, 0.48), (0.10, 0.34, 0.28), (0.42, 0.92, 0.68)),
    ),
    SkyboxSpec(
        "sky.planet.08.ring_crimson", "planet_08_ring_crimson.png", 208,
        (0.016, 0.006, 0.014), (0.54, 0.14, 0.24), (0.26, 0.10, 0.38), (0.36, 0.14, 0.22),
        0.70, 1.0, (0.76, 0.26, -0.59), (1.0, 0.80, 0.74),
        PlanetSpec("gas", (-0.20, -0.10, -0.98), 24.0, (0.74, 0.28, 0.26), (0.38, 0.12, 0.18), (0.94, 0.46, 0.40), rings=True, ring_color=(0.86, 0.64, 0.58), ring_axis=(0.0, 1.0, 0.0)),
    ),
    SkyboxSpec(
        "sky.planet.09.barren_silver", "planet_09_barren_silver.png", 209,
        (0.006, 0.008, 0.012), (0.18, 0.22, 0.30), (0.28, 0.32, 0.38), (0.20, 0.24, 0.30),
        0.48, 1.2, (-0.74, 0.28, -0.61), (0.94, 0.96, 1.0),
        PlanetSpec("barren", (0.22, -0.15, -0.96), 27.0, (0.58, 0.60, 0.64), (0.28, 0.30, 0.34), (0.62, 0.68, 0.76)),
    ),
    SkyboxSpec(
        "sky.planet.10.toxic_gold", "planet_10_toxic_gold.png", 210,
        (0.014, 0.012, 0.006), (0.48, 0.42, 0.10), (0.28, 0.36, 0.12), (0.34, 0.30, 0.12),
        0.66, 0.98, (0.70, 0.34, -0.62), (1.0, 0.95, 0.68),
        PlanetSpec("toxic", (-0.28, -0.10, -0.95), 25.0, (0.74, 0.64, 0.24), (0.36, 0.42, 0.14), (0.88, 0.84, 0.36)),
    ),
    SkyboxSpec(
        "sky.planet.11.violet_giant", "planet_11_violet_giant.png", 211,
        (0.012, 0.008, 0.024), (0.34, 0.14, 0.58), (0.56, 0.20, 0.62), (0.26, 0.16, 0.44),
        0.72, 1.0, (-0.72, 0.30, -0.62), (0.94, 0.86, 1.0),
        PlanetSpec("gas", (0.22, -0.06, -0.97), 27.0, (0.52, 0.32, 0.76), (0.24, 0.14, 0.42), (0.76, 0.48, 0.98)),
    ),
    SkyboxSpec(
        "sky.planet.12.twin_ice_ring", "planet_12_twin_ice_ring.png", 212,
        (0.005, 0.014, 0.022), (0.06, 0.38, 0.56), (0.20, 0.56, 0.74), (0.14, 0.30, 0.44),
        0.62, 1.1, (0.74, 0.34, -0.58), (0.84, 0.96, 1.0),
        PlanetSpec("ice", (-0.22, -0.10, -0.97), 24.0, (0.58, 0.82, 0.92), (0.24, 0.50, 0.68), (0.58, 0.90, 1.0), rings=True, ring_color=(0.76, 0.92, 0.98), ring_axis=(0.0, 1.0, 0.0)),
    ),
]


def normalize(v: np.ndarray) -> np.ndarray:
    n = np.linalg.norm(v, axis=-1, keepdims=True)
    return v / np.maximum(n, 1e-8)


def sphere_directions(width: int, height: int) -> np.ndarray:
    u = (np.arange(width, dtype=np.float32) + 0.5) / width
    v = (np.arange(height, dtype=np.float32) + 0.5) / height
    lon = (u - 0.5) * (2.0 * math.pi)
    lat = (0.5 - v) * math.pi
    cos_lat = np.cos(lat)[:, None]
    x = cos_lat * np.sin(lon)[None, :]
    y = np.broadcast_to(np.sin(lat)[:, None], (height, width))
    z = -cos_lat * np.cos(lon)[None, :]
    return np.stack([x, y, z], axis=-1).astype(np.float32)


def sample_3d_noise(dirs: np.ndarray, grid_size: int, seed: int) -> np.ndarray:
    """Trilinear interpolation over a periodic 3D random lattice."""
    rng = np.random.default_rng(seed)
    grid = rng.random((grid_size, grid_size, grid_size), dtype=np.float32)
    coords = (dirs * 0.5 + 0.5) * grid_size
    c0 = np.floor(coords).astype(np.int32)
    f = coords - c0
    # Smoothstep for organic nebula transitions.
    f = f * f * (3.0 - 2.0 * f)
    ix0, iy0, iz0 = c0[..., 0] % grid_size, c0[..., 1] % grid_size, c0[..., 2] % grid_size
    ix1, iy1, iz1 = (ix0 + 1) % grid_size, (iy0 + 1) % grid_size, (iz0 + 1) % grid_size
    fx, fy, fz = f[..., 0], f[..., 1], f[..., 2]

    c000 = grid[ix0, iy0, iz0]
    c100 = grid[ix1, iy0, iz0]
    c010 = grid[ix0, iy1, iz0]
    c110 = grid[ix1, iy1, iz0]
    c001 = grid[ix0, iy0, iz1]
    c101 = grid[ix1, iy0, iz1]
    c011 = grid[ix0, iy1, iz1]
    c111 = grid[ix1, iy1, iz1]

    c00 = c000 * (1 - fx) + c100 * fx
    c10 = c010 * (1 - fx) + c110 * fx
    c01 = c001 * (1 - fx) + c101 * fx
    c11 = c011 * (1 - fx) + c111 * fx
    c0_ = c00 * (1 - fy) + c10 * fy
    c1_ = c01 * (1 - fy) + c11 * fy
    return c0_ * (1 - fz) + c1_ * fz


def fbm3d(dirs: np.ndarray, seed: int, octaves: int = 5, base_grid: int = 4) -> np.ndarray:
    acc = np.zeros(dirs.shape[:2], dtype=np.float32)
    amp = 0.5
    norm = 0.0
    for i in range(octaves):
        # Cap lattice size to keep memory reasonable while preserving crisp detail.
        grid = min(base_grid * (2 ** i), 192)
        acc += amp * sample_3d_noise(dirs, grid, seed + i * 31)
        norm += amp
        amp *= 0.52
    return acc / norm


def ridged3d(dirs: np.ndarray, seed: int, octaves: int = 4, base_grid: int = 6) -> np.ndarray:
    acc = np.zeros(dirs.shape[:2], dtype=np.float32)
    amp = 0.5
    norm = 0.0
    for i in range(octaves):
        grid = min(base_grid * (2 ** i), 192)
        n = sample_3d_noise(dirs, grid, seed + i * 37)
        acc += amp * (1.0 - np.abs(2.0 * n - 1.0)) ** 2.2
        norm += amp
        amp *= 0.5
    return acc / norm


def add_starfield(img: np.ndarray, rng: np.random.Generator, density: float) -> None:
    h, w, _ = img.shape
    count = int(9500 * density)
    # Sample uniformly on the sphere (avoid crowding at poles).
    u = rng.random(count)
    sin_lat = rng.uniform(-1.0, 1.0, count)
    lat = np.arcsin(sin_lat)
    v = 0.5 - lat / math.pi
    px = np.clip((u * w).astype(np.int32), 0, w - 1)
    py = np.clip((v * h).astype(np.int32), 0, h - 1)

    mag = rng.power(0.14, count)  # rich bed of dim stars + crisp bright stars
    temps = rng.random(count)
    r = np.where(temps < 0.28, 0.72, np.where(temps < 0.72, 0.96, 1.0))
    g = np.where(temps < 0.28, 0.84, np.where(temps < 0.72, 0.96, 0.78))
    b = np.where(temps < 0.28, 1.0, np.where(temps < 0.72, 0.98, 0.58))
    colors = np.stack([r, g, b], axis=-1) * (0.28 + 1.85 * mag[:, None])

    np.add.at(img, (py, px), colors)

    # Soft halo layer for medium-bright and bright stars.
    bright = mag > 0.62
    halo = np.zeros_like(img)
    np.add.at(halo, (py[bright], px[bright]), colors[bright] * 1.15)
    for c in range(3):
        img[..., c] += gaussian_filter(halo[..., c], sigma=1.6, mode="wrap")

    # Subtle 4-point diffraction spikes on the brightest hero stars.
    hero = np.nonzero(mag > 0.94)[0]
    for idx in hero[:45]:
        x0, y0 = int(px[idx]), int(py[idx])
        col = colors[idx] * 0.45
        for d in range(1, 7):
            fall = (1.0 - d / 7.0) ** 2
            img[y0, (x0 + d) % w] += col * fall
            img[y0, (x0 - d) % w] += col * fall
            if y0 + d < h:
                img[y0 + d, x0] += col * fall
            if y0 - d >= 0:
                img[y0 - d, x0] += col * fall


def render_skybox(spec: SkyboxSpec, dirs: np.ndarray) -> np.ndarray:
    rng = np.random.default_rng(spec.seed)
    h, w, _ = dirs.shape
    img = np.zeros((h, w, 3), dtype=np.float32)
    img += np.array(spec.bg_color, dtype=np.float32) * 0.35

    # Tilted galactic plane.
    tilt = rng.uniform(-0.65, 0.65)
    roll = rng.uniform(-0.4, 0.4)
    plane_normal = normalize(np.array([math.sin(roll), math.cos(tilt), math.sin(tilt)], dtype=np.float32))
    band_dist = np.abs(np.einsum("ijk,k->ij", dirs, plane_normal))
    band = np.exp(-((band_dist / 0.23) ** 2)).astype(np.float32)

    # Domain warp: bend the sample directions so clouds curl instead of blobbing.
    warp = np.stack(
        [fbm3d(dirs, spec.seed + 301 + axis * 13, octaves=3, base_grid=4) for axis in range(3)],
        axis=-1,
    )
    warped = normalize(dirs + (warp - 0.5) * 0.9).astype(np.float32)
    del warp

    n1 = fbm3d(warped, spec.seed + 7, octaves=7, base_grid=4)
    n2 = fbm3d(warped, spec.seed + 97, octaves=6, base_grid=5)
    ridge = ridged3d(warped, spec.seed + 151, octaves=5, base_grid=6)
    dust = fbm3d(warped, spec.seed + 211, octaves=6, base_grid=8)

    nebula_mask_a = np.clip((n1 - 0.42) * 3.4, 0.0, 1.0) ** 1.7
    nebula_mask_b = np.clip((n2 - 0.47) * 3.6, 0.0, 1.0) ** 1.8
    filament = np.clip((ridge - 0.50) * 3.0, 0.0, 1.0) ** 2.0
    lane = np.clip(1.0 - (dust - 0.47) * 4.2, 0.06, 1.0)

    img += (band * n1 * lane * 0.55)[..., None] * np.array(spec.band_color, dtype=np.float32) * spec.nebula_strength
    img += (nebula_mask_a * (0.35 + 0.65 * band) * lane)[..., None] * np.array(spec.nebula_a, dtype=np.float32) * (1.15 * spec.nebula_strength)
    # Second hue is pushed towards its complement so both cloud layers separate.
    second = np.array(spec.nebula_b, dtype=np.float32)[[2, 0, 1]] * 0.45 + np.array(spec.nebula_b, dtype=np.float32) * 0.55
    img += (nebula_mask_b * (0.30 + 0.70 * band) * (0.4 + 0.6 * lane))[..., None] * second * (0.95 * spec.nebula_strength)
    ridge_col = np.array(spec.nebula_b, dtype=np.float32) * 0.6 + 0.4
    img += (filament * nebula_mask_a * lane)[..., None] * ridge_col * (0.85 * spec.nebula_strength)

    # Stars behind sun/planet.
    add_starfield(img, rng, spec.star_density)

    # Distant starlight sun disc + corona.  Planet skies move the sun to the
    # side (same left/right as specified) so the planet shows a lit day side.
    sun = spec.sun_dir
    if spec.planet is not None:
        sun = (math.copysign(0.92, sun[0]), sun[1], 0.12)
    sun_dir = normalize(np.array(sun, dtype=np.float32))
    sun_dot = np.clip(np.einsum("ijk,k->ij", dirs, sun_dir), -1.0, 1.0)
    sun_corona = np.exp(-((1.0 - sun_dot) / 0.008)) * 0.45 + np.exp(-((1.0 - sun_dot) / 0.0005)) * 1.4
    sun_disc = np.clip((sun_dot - 0.99945) / 0.00035, 0.0, 1.0) ** 2 * 3.0
    img += (sun_corona + sun_disc)[..., None] * np.array(spec.sun_color, dtype=np.float32)

    # Optional close planet + rings.
    if spec.planet is not None:
        render_planet(img, dirs, sun_dir, spec.planet, spec.seed + 500)

    # Filmic-ish soft shoulder to avoid harsh clipping.
    img = img / (1.0 + img * 0.35)
    img = np.clip(img, 0.0, 1.0)
    # Linear -> sRGB approximation.
    srgb = np.where(img <= 0.0031308, img * 12.92, 1.055 * (img ** (1.0 / 2.2)) - 0.055)
    return (np.clip(srgb, 0.0, 1.0) * 255.0 + 0.5).astype(np.uint8)


def render_planet(
    img: np.ndarray,
    dirs: np.ndarray,
    sun_dir: np.ndarray,
    planet: PlanetSpec,
    seed: int,
) -> None:
    p_dir = normalize(np.array(planet.direction, dtype=np.float32))
    # Place sphere at distance D with radius R so its apparent angular radius matches spec.
    theta = math.radians(planet.angular_radius_deg)
    dist = 1.0
    radius = dist * math.sin(theta)
    center = p_dir * dist

    # Ray-sphere intersection from origin along `dirs`.
    b = np.einsum("ijk,k->ij", dirs, center)
    c = float(np.dot(center, center) - radius * radius)
    disc = b * b - c
    hit_planet = (disc >= 0.0) & (b > 0.0)
    t_planet = np.where(hit_planet, b - np.sqrt(np.maximum(disc, 0.0)), np.inf)

    # Rings intersection (optional).
    ring_alpha = np.zeros(dirs.shape[:2], dtype=np.float32)
    ring_rgb = np.zeros_like(img)
    t_ring = np.full(dirs.shape[:2], np.inf, dtype=np.float32)
    if planet.rings:
        r_axis = normalize(np.array(planet.ring_axis, dtype=np.float32))
        denom = np.einsum("ijk,k->ij", dirs, r_axis)
        numer = float(np.dot(center, r_axis))
        valid_ray = np.abs(denom) > 1e-4
        t = np.where(valid_ray, numer / np.where(valid_ray, denom, 1.0), -1.0)
        p_hit = dirs * t[..., None] - center
        r = np.linalg.norm(p_hit, axis=-1)
        r_inner = radius * 1.32
        r_outer = radius * 2.25
        in_ring = (t > 0.0) & (r >= r_inner) & (r <= r_outer)
        if np.any(in_ring):
            u_r = np.clip((r - r_inner) / (r_outer - r_inner), 0.0, 1.0)
            # Fine multi-frequency concentric ringlets + subtle radial color tint.
            stripes = (
                0.48
                + 0.24 * np.sin(u_r * 52.0)
                + 0.14 * np.cos(u_r * 138.0)
                + 0.10 * np.sin(u_r * 285.0)
                + 0.06 * np.cos(u_r * 490.0)
            )
            # Cassini and Encke gaps.
            cassini = np.where((u_r > 0.55) & (u_r < 0.61), 0.08, 1.0)
            encke = np.where((u_r > 0.84) & (u_r < 0.865), 0.22, 1.0)
            crepe = np.where(u_r < 0.16, 0.35 + 0.65 * (u_r / 0.16), 1.0)
            edge = np.clip(u_r * 14.0, 0.0, 1.0) * np.clip((1.0 - u_r) * 14.0, 0.0, 1.0)
            alpha = np.clip(stripes * cassini * encke * crepe * edge * 0.82, 0.0, 0.92)

            # Shadow of planet sphere on rings.
            p_world = dirs * t[..., None] - center
            s_b = np.einsum("ijk,k->ij", p_world, sun_dir)
            in_shadow = (s_b < 0.0) & (np.sum(p_world * p_world, axis=-1) - s_b * s_b < radius * radius)
            shade = np.where(in_shadow, 0.11, 1.0).astype(np.float32)

            tint_shift = 0.82 + 0.28 * np.sin(u_r * 18.0 + 0.7)
            base_r = np.array(planet.ring_color, dtype=np.float32)
            ring_alpha = np.where(in_ring, alpha, 0.0)
            ring_rgb = (
                base_r
                * shade[..., None]
                * (0.68 + 0.36 * stripes[..., None])
                * tint_shift[..., None]
            )
            t_ring = np.where(in_ring, t, np.inf)

    # Composite rings BEHIND planet first.
    behind = t_ring > t_planet
    a_behind = np.where(behind, ring_alpha, 0.0)[..., None]
    img[:] = img * (1.0 - a_behind) + ring_rgb * a_behind

    # Shade planet surface.
    if np.any(hit_planet):
        t_safe = np.where(hit_planet, t_planet, 1.0)
        hp = dirs * t_safe[..., None]
        normal = normalize(hp - center)
        ndotl = np.clip(np.einsum("ijk,k->ij", normal, sun_dir), 0.0, 1.0)
        view_dot = np.clip(np.einsum("ijk,ijk->ij", normal, -dirs), 0.0, 1.0)
        fresnel = (1.0 - view_dot) ** 3.2

        # Procedural high-detail surface bands/continents in planet-local 3D normal space.
        turb = fbm3d(normal, seed, octaves=6, base_grid=6)
        detail = fbm3d(normal, seed + 41, octaves=5, base_grid=12)
        cracks = ridged3d(normal, seed + 79, octaves=4, base_grid=10)
        c1 = np.array(planet.base_color, dtype=np.float32)
        c2 = np.array(planet.secondary_color, dtype=np.float32)

        if planet.kind == "gas":
            band_coord = normal[..., 1] * 22.0 + turb * 3.4 + np.sin(normal[..., 0] * 8.0) * 0.45
            mix = 0.5 + 0.5 * np.sin(band_coord)
            fine = 0.5 + 0.5 * np.cos(normal[..., 1] * 54.0 + detail * 2.8)
            mix = np.clip(mix * 0.62 + fine * 0.22 + detail * 0.16, 0.0, 1.0)
            albedo = c1 * (1.0 - mix[..., None]) + c2 * mix[..., None]
        elif planet.kind == "terran":
            land = np.clip((turb - 0.49) * 7.5, 0.0, 1.0)
            shelf = np.clip((turb - 0.43) * 14.0, 0.0, 1.0) * (1.0 - land)
            ocean_col = c1 * (1.0 - shelf[..., None] * 0.55) + np.array([0.16, 0.58, 0.78], dtype=np.float32) * (shelf[..., None] * 0.55)
            land_col = c2 * (0.72 + 0.48 * detail[..., None])
            albedo = ocean_col * (1.0 - land[..., None]) + land_col * land[..., None]
            clouds = np.clip((detail * 0.65 + cracks * 0.35 - 0.52) * 4.8, 0.0, 1.0)
            albedo = albedo * (1.0 - clouds[..., None] * 0.88) + np.array([0.94, 0.96, 1.0], dtype=np.float32) * (clouds[..., None] * 0.88)
        elif planet.kind == "ice":
            fracture = np.clip((cracks - 0.48) * 3.8, 0.0, 1.0)
            mix = np.clip((turb * 0.55 + detail * 0.45 - 0.22) * 1.8, 0.0, 1.0)
            albedo = c1 * (1.0 - mix[..., None]) + c2 * mix[..., None]
            albedo = albedo * (1.0 - fracture[..., None] * 0.42) + np.array([0.22, 0.42, 0.66], dtype=np.float32) * (fracture[..., None] * 0.42)
        elif planet.kind == "volcanic":
            lava = np.clip((cracks - 0.62) * 7.5, 0.0, 1.0)
            albedo = c1 * (0.55 + 0.5 * turb[..., None]) + c2 * (lava[..., None] * 1.55)
            # Nightside lava glows slightly.
            lit = 0.04 + 0.96 * (ndotl ** 0.85)
            surface = albedo * lit[..., None] + c2 * (lava[..., None] * (1.0 - ndotl[..., None]) * 0.92)
            atmo = np.array(planet.atmosphere_color, dtype=np.float32) * (fresnel * (0.2 + 0.9 * ndotl))[..., None]
            img[hit_planet] = (surface + atmo)[hit_planet]
            # Rings in front of planet.
            front = t_ring < t_planet
            a_front = np.where(front, ring_alpha, 0.0)[..., None]
            img[:] = img * (1.0 - a_front) + ring_rgb * a_front
            return
        else:
            mix = np.clip((turb * 0.55 + detail * 0.30 + cracks * 0.20 - 0.26) * 1.75, 0.0, 1.0)
            albedo = c1 * (1.0 - mix[..., None]) + c2 * mix[..., None]

        lit = 0.03 + 0.97 * (ndotl ** 0.85)
        surface = albedo * lit[..., None]
        atmo = np.array(planet.atmosphere_color, dtype=np.float32) * (fresnel * (0.14 + 0.95 * ndotl))[..., None]
        img[hit_planet] = (surface + atmo)[hit_planet]

    # Outer atmospheric halo just outside the lit limb.
    cos_ang = np.clip(np.einsum("ijk,k->ij", dirs, p_dir), -1.0, 1.0)
    ang = np.arccos(cos_ang)
    outer = (~hit_planet) & (ang < theta * 1.14)
    if np.any(outer):
        falloff = np.exp(-(((ang - theta) / (theta * 0.055)) ** 2))
        sun_side = np.clip(np.einsum("ijk,k->ij", dirs, sun_dir) * 0.5 + 0.65, 0.08, 1.0)
        glow = (falloff * sun_side * 0.38)[..., None] * np.array(planet.atmosphere_color, dtype=np.float32)
        img[outer] += glow[outer]

    # Composite rings IN FRONT of planet.
    front = t_ring < t_planet
    a_front = np.where(front, ring_alpha, 0.0)[..., None]
    img[:] = img * (1.0 - a_front) + ring_rgb * a_front


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def render_one(spec: SkyboxSpec) -> dict:
    out_path = OUT_DIR / spec.filename
    pixels = render_skybox(spec, sphere_directions(WIDTH, HEIGHT))
    Image.fromarray(pixels, mode="RGB").save(out_path, format="PNG", compress_level=9)
    return {
        "id": spec.asset_id,
        "path": out_path.as_posix(),
        "category": "close_planet" if spec.planet is not None else "nebula_only",
        "format": "equirectangular_png",
        "width": WIDTH,
        "height": HEIGHT,
        "bytes": out_path.stat().st_size,
        "sha256": sha256_file(out_path),
        "seed": spec.seed,
        "source": GENERATOR_SCRIPT,
        "license": "CC0-1.0",
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--jobs", type=int, default=1, help="parallel worker processes (~2 GB RAM each)")
    parser.add_argument("--only", nargs="*", help="render only these file names; skips the manifest")
    args = parser.parse_args()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    MANIFEST_PATH.parent.mkdir(parents=True, exist_ok=True)
    specs = [s for s in SKYBOX_SPECS if not args.only or s.filename in args.only]

    entries = []
    with ProcessPoolExecutor(max_workers=args.jobs) as pool:
        for index, entry in enumerate(pool.map(render_one, specs), start=1):
            entries.append(entry)
            print(f"[{index:02d}/{len(specs)}] {entry['path']} - {entry['bytes'] / 1024:.1f} KiB", flush=True)
    if args.only:
        return

    manifest = {
        "schema_version": 1,
        "group": "skyboxes",
        "generator": GENERATOR_SCRIPT,
        "count": len(entries),
        "assets": entries,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote manifest: {MANIFEST_PATH} ({len(entries)} entries)")


if __name__ == "__main__":
    main()
