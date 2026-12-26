"""Shared Blender 4.0 helpers for procedural PBR textures, sculpting, rigging, AO baking & glTF export."""

import math
import os
import bpy
import bmesh
import numpy as np
from mathutils import Vector, Matrix

_TEX_CACHE = {}
_MAT_TEX_CACHE = {}


def reset_scene():
    """Clear all objects, meshes, materials, armatures, actions & texture caches."""
    global _TEX_CACHE, _MAT_TEX_CACHE
    _TEX_CACHE = {}
    _MAT_TEX_CACHE = {}
    bpy.ops.wm.read_factory_settings(use_empty=True)
    if not bpy.context.scene.collection:
        col = bpy.data.collections.new("Collection")
        bpy.context.scene.collection.children.link(col)


def _hash_noise_2d(h, w, freq_y, freq_x, seed=1):
    """Smooth seamlessly-tileable periodic value noise using numpy."""
    rng = np.random.default_rng(seed)
    grid = rng.random((freq_y, freq_x), dtype=np.float32)
    ys = np.linspace(0, freq_y, h, endpoint=False, dtype=np.float32)
    xs = np.linspace(0, freq_x, w, endpoint=False, dtype=np.float32)
    yi = np.floor(ys).astype(np.int32)
    xi = np.floor(xs).astype(np.int32)
    yf = ys - yi
    xf = xs - xi
    yf = yf * yf * (3.0 - 2.0 * yf)
    xf = xf * xf * (3.0 - 2.0 * xf)
    y1 = (yi + 1) % freq_y
    x1 = (xi + 1) % freq_x
    c00 = grid[yi[:, None], xi[None, :]]
    c10 = grid[yi[:, None], x1[None, :]]
    c01 = grid[y1[:, None], xi[None, :]]
    c11 = grid[y1[:, None], x1[None, :]]
    top = c00 + (c10 - c00) * xf[None, :]
    bot = c01 + (c11 - c01) * xf[None, :]
    return top + (bot - top) * yf[:, None]


def _fbm_tileable(size, base_freq=8, octaves=3, seed=7):
    acc = np.zeros((size, size), dtype=np.float32)
    amp = 0.55
    norm = 0.0
    for i in range(octaves):
        f = base_freq * (1 << i)
        acc += _hash_noise_2d(size, size, f, f, seed=seed + i * 17) * amp
        norm += amp
        amp *= 0.5
    return acc / max(norm, 1e-5)


def _height_to_normal_rgba(height, strength=3.2):
    """Compute a seamlessly tileable tangent-space normal map RGBA float32 array."""
    dx = (np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)) * 0.5 * strength
    dy = (np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)) * 0.5 * strength
    nx = -dx
    ny = dy
    nz = np.ones_like(height)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    out = np.empty((height.shape[0], height.shape[1], 4), dtype=np.float32)
    out[..., 0] = nx * inv_len * 0.5 + 0.5
    out[..., 1] = ny * inv_len * 0.5 + 0.5
    out[..., 2] = nz * inv_len * 0.5 + 0.5
    out[..., 3] = 1.0
    return out


def _synthesize_height_and_rough(preset, size=128):
    y, x = np.mgrid[0:size, 0:size].astype(np.float32)
    u = x / float(size)
    v = y / float(size)
    n1 = _fbm_tileable(size, 8, 3, seed=11)
    n2 = _fbm_tileable(size, 16, 2, seed=43)

    if preset == "armor_panel":
        # Beveled sci-fi plate grid with corner rivets & fine brushed grain
        gx = np.abs(((u * 2.0) % 1.0) - 0.5) * 2.0
        gy = np.abs(((v * 2.0) % 1.0) - 0.5) * 2.0
        seam = np.maximum(gx, gy)
        panel = np.clip((0.94 - seam) / 0.08, 0.0, 1.0)
        # Recessed sub-seam
        sub_seam = np.where((np.abs(u - 0.5) < 0.018) & (gy < 0.65), -0.35, 0.0)
        # Corner rivets
        rx = np.abs((((u * 2.0) % 1.0) - 0.5))
        ry = np.abs((((v * 2.0) % 1.0) - 0.5))
        rdist = np.sqrt((rx - 0.37) ** 2 + (ry - 0.37) ** 2)
        rivet = np.clip((0.042 - rdist) / 0.018, 0.0, 1.0) * 0.45
        brush = _hash_noise_2d(size, size, 6, 48, seed=19) * 0.08
        h = panel * 0.72 + sub_seam + rivet + brush + n2 * 0.05
        rough_var = 0.55 - panel * 0.20 + (1.0 - panel) * 0.35 + (n2 - 0.5) * 0.16
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.8

    if preset == "organic_feather":
        # Soft directional plumage / fur micro-ripples
        wave = np.sin((u * 14.0 + np.sin(v * math.tau * 3.0) * 0.35) * math.tau) * 0.5 + 0.5
        tuft = np.sin((v * 10.0 + n1 * 0.6) * math.tau) * 0.5 + 0.5
        h = wave * 0.28 + tuft * 0.22 + n2 * 0.35
        rough_var = 0.48 + (n1 - 0.5) * 0.28 + (1.0 - wave) * 0.14
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 2.1

    if preset == "chitin_scale":
        # Overlapping rounded carapace scales
        rows = 8.0
        cols = 8.0
        row_idx = np.floor(v * rows)
        su = (u * cols + (row_idx % 2.0) * 0.5) % 1.0 - 0.5
        sv = (v * rows) % 1.0 - 0.5
        d = np.sqrt(su * su * 1.15 + sv * sv * 1.35)
        scale = np.clip(1.0 - d * 1.65, 0.0, 1.0)
        h = scale * 0.78 + n2 * 0.14
        rough_var = 0.35 + (1.0 - scale) * 0.45 + (n2 - 0.5) * 0.15
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.2

    if preset == "brushed_metal":
        # Directional fine lathe/brushed streaks + micro wear
        streak_x = _hash_noise_2d(size, size, 32, 4, seed=29)
        streak_f = _hash_noise_2d(size, size, 64, 8, seed=31)
        h = streak_x * 0.45 + streak_f * 0.35 + n2 * 0.18
        rough_var = 0.45 + (streak_x - 0.5) * 0.34 + (n2 - 0.5) * 0.20
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 2.4

    if preset == "concrete_hazard":
        # Industrial cast concrete/iron grit, ribbed expansion joints, bolt dimples
        grit = _fbm_tileable(size, 16, 3, seed=71)
        rib = np.clip((0.92 - np.abs(((v * 4.0) % 1.0) - 0.5) * 2.0) / 0.12, 0.0, 1.0)
        pit = np.where(grit < 0.28, -0.25, 0.0)
        h = rib * 0.55 + grit * 0.35 + pit + n1 * 0.15
        rough_var = 0.62 + (grit - 0.5) * 0.30 + (1.0 - rib) * 0.22
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.6

    if preset == "circuit_glass":
        # Architectural glass mullions & server louver bays
        mx = np.abs(((u * 4.0) % 1.0) - 0.5) * 2.0
        my = np.abs(((v * 8.0) % 1.0) - 0.5) * 2.0
        mullion = np.maximum(np.clip((mx - 0.82) / 0.10, 0.0, 1.0), np.clip((my - 0.78) / 0.12, 0.0, 1.0))
        louver = (np.sin(v * 16.0 * math.tau) * 0.5 + 0.5) * 0.18
        h = mullion * 0.78 + louver * (1.0 - mullion) + n2 * 0.06
        rough_var = 0.22 + mullion * 0.56 + (n2 - 0.5) * 0.12
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.6

    if preset == "organic_slime":
        # Cellular bio-organic bubbles & glistening ripples
        c1 = np.sin(u * math.tau * 3.0 + n1 * 2.4) * np.cos(v * math.tau * 3.0 + n2 * 2.0)
        c2 = np.sin((u + v) * math.tau * 5.0 - n2 * 1.8)
        h = (c1 * 0.45 + c2 * 0.28 + n1 * 0.35) * 0.5 + 0.5
        rough_var = 0.28 + (1.0 - h) * 0.38
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 2.8

    if preset == "wood_planks":
        # Horizontal beveled timber planks with grain streaks & subtle nail dimples
        plank_v = (v * 5.0) % 1.0
        plank_idx = np.floor(v * 5.0)
        h_seam = np.clip(np.minimum(plank_v, 1.0 - plank_v) / 0.07, 0.0, 1.0)
        joint_u = (u * 2.0 + (plank_idx % 2.0) * 0.5) % 1.0
        v_seam = np.clip(np.minimum(joint_u, 1.0 - joint_u) / 0.03, 0.0, 1.0)
        grain = _hash_noise_2d(size, size, 48, 6, seed=83) * 0.22 + np.sin((v * 28.0 + n1 * 1.6) * math.tau) * 0.08
        nail_d = np.sqrt((joint_u - 0.08) ** 2 + (plank_v - 0.5) ** 2)
        nail = np.where(nail_d < 0.03, -0.22, 0.0)
        h = (h_seam * v_seam) * 0.68 + grain + nail + n2 * 0.08
        rough_var = 0.58 + (1.0 - h_seam * v_seam) * 0.30 + (n2 - 0.5) * 0.16
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.4

    if preset == "brick_stucco":
        # Staggered running-bond brick masonry mortar joints with organic plaster grit
        rows = 8.0
        cols = 4.0
        r_idx = np.floor(v * rows)
        bu = (u * cols + (r_idx % 2.0) * 0.5) % 1.0
        bv = (v * rows) % 1.0
        edge_u = np.minimum(bu, 1.0 - bu)
        edge_v = np.minimum(bv, 1.0 - bv)
        brick = np.clip(np.minimum(edge_u / 0.055, edge_v / 0.095), 0.0, 1.0)
        brick_var = _hash_noise_2d(size, size, 8, 8, seed=97) * 0.18
        h = brick * 0.62 + brick_var + n1 * 0.22
        rough_var = 0.66 + (1.0 - brick) * 0.28 + (n2 - 0.5) * 0.18
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.8

    if preset == "foliage_bark":
        # Organic ruffled bark ridges & layered botanical bumps
        ridge = np.sin((u * 10.0 + n1 * 2.2) * math.tau) * 0.32 + 0.35
        tufts = np.sin((v * 7.0 - n2 * 1.9) * math.tau) * 0.20 + 0.22
        h = ridge * 0.55 + tufts * 0.35 + n2 * 0.30
        rough_var = 0.58 + (1.0 - h) * 0.32 + (n1 - 0.5) * 0.18
        return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.2

    if preset == "snow_drift":
        # Ultra-smooth periodic wind-swept snow ripples with matte sparkling roughness
        warp = np.sin(v * math.tau) * 0.22 + np.cos((u - v) * math.tau) * 0.12
        ripple = np.sin((u + v * 2.0) * math.tau + warp * 2.0) * 0.5 + 0.5
        h = ripple * 0.45 + n1 * 0.38 + n2 * 0.17
        rough_var = 0.78 + (1.0 - h) * 0.14
        return h.astype(np.float32), np.clip(rough_var, 0.78, 0.92).astype(np.float32), 0.95

    if preset == "woven_cloth":
        # Diagonal twill/knit weave with gentle soft fabric folds
        twill = (np.sin((u * 26.0 + v * 26.0) * math.tau) * 0.5 + 0.5) * 0.22
        cross = (np.sin((u * 26.0 - v * 26.0) * math.tau) * 0.5 + 0.5) * 0.12
        folds = (np.sin((u * 3.0 + n1 * 1.1) * math.tau) * 0.5 + 0.5) * 0.52
        h = folds + twill + cross + n2 * 0.14
        rough_var = 0.72 + (1.0 - h) * 0.22
        return np.clip(h, 0.0, 1.0).astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 1.8

    if preset == "volcanic_stone":
        # Cracked charred basalt stone plates with deep magma fissure channels
        warp_u = u + (n1 - 0.5) * 0.18
        warp_v = v + (n2 - 0.5) * 0.18
        crack1 = np.abs(np.sin((warp_u * 3.0 + warp_v * 2.0) * math.pi))
        crack2 = np.abs(np.sin((warp_u * 2.0 - warp_v * 4.0) * math.pi + n1 * 1.2))
        fissure = np.minimum(crack1, crack2)
        plates = np.clip((fissure - 0.09) / 0.16, 0.0, 1.0)
        grit = _fbm_tileable(size, 24, 2, seed=107)
        h = plates * 0.76 + grit * 0.24
        rough_var = 0.62 + (1.0 - plates) * 0.28 + (grit - 0.5) * 0.18
        return np.clip(h, 0.0, 1.0).astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.8

    if preset == "runic_metal":
        # Dark forged metal with crisp beveled border trim & carved rune grooves
        gx = np.abs(((u * 2.0) % 1.0) - 0.5) * 2.0
        gy = np.abs(((v * 2.0) % 1.0) - 0.5) * 2.0
        border = np.maximum(gx, gy)
        trim = np.clip((border - 0.80) / 0.08, 0.0, 1.0)
        # Geometric rune band in the middle strip
        in_band = (gy > 0.22) & (gy < 0.58)
        rune_x = np.abs(((u * 8.0) % 1.0) - 0.5)
        rune_y = np.abs(((v * 8.0) % 1.0) - 0.5)
        diag_a = np.abs(rune_x - rune_y) < 0.085
        diag_b = np.abs(rune_x + rune_y - 0.42) < 0.075
        vert = (rune_x < 0.075) & (rune_y < 0.34)
        glyph = np.where(in_band & (diag_a | diag_b | vert), 1.0, 0.0)
        h = 0.56 + trim * 0.34 - glyph * 0.42 + n2 * 0.10
        rough_var = 0.42 - trim * 0.18 + glyph * 0.34 + (n1 - 0.5) * 0.16
        return np.clip(h, 0.0, 1.0).astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 3.4

    if preset == "bio_spore":
        # Organic mottled bio-membrane with raised spore nodules
        cell1 = np.sin(u * math.tau * 4.0 + n1 * 2.6) * np.cos(v * math.tau * 4.0 + n2 * 2.2)
        cell2 = np.cos((u * 3.0 - v * 5.0) * math.tau + n1 * 1.8)
        nodules = np.clip((cell1 * 0.65 + cell2 * 0.35 - 0.20) / 0.60, 0.0, 1.0)
        h = 0.38 + n1 * 0.28 + nodules * 0.38
        rough_var = 0.46 + (1.0 - nodules) * 0.32 + (n2 - 0.5) * 0.14
        return np.clip(h, 0.0, 1.0).astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 2.6

    # "crystal_facet" default
    plane1 = np.abs(np.sin((u * 3.0 + v * 2.0) * math.pi + n1 * 0.45))
    plane2 = np.abs(np.cos((u * 2.0 - v * 4.0) * math.pi + n2 * 0.35))
    h = np.maximum(plane1, plane2 * 0.85) * 0.82 + n2 * 0.12
    rough_var = 0.20 + (1.0 - h) * 0.36
    return h.astype(np.float32), np.clip(rough_var, 0.0, 1.0).astype(np.float32), 4.2


def _linear_to_srgb(arr):
    arr = np.clip(arr, 0.0, 1.0)
    return np.where(arr <= 0.0031308, arr * 12.92, 1.055 * (arr ** (1.0 / 2.4)) - 0.055)


def get_surface_textures(preset, size=192):
    """Return cached packed Blender `(normal_img, rough_var_array, height_array)` for a preset."""
    if preset in _TEX_CACHE:
        return _TEX_CACHE[preset]

    height, rough_var, n_strength = _synthesize_height_and_rough(preset, size=size)
    n_rgba = _height_to_normal_rgba(height, strength=n_strength)
    n_img = bpy.data.images.new(f"ProcN_{preset}", width=size, height=size, alpha=True)
    n_img.colorspace_settings.name = "Non-Color"
    n_img.pixels.foreach_set(n_rgba.ravel())
    n_img.pack()

    result = (n_img, rough_var, height)
    _TEX_CACHE[preset] = result
    return result


def _get_albedo_img(preset, base_rgba, height, rough_var):
    """Synthesize a crisp hand-painted stylized sRGB albedo texture matching the Nano Banana look."""
    br, bg, bb = float(base_rgba[0]), float(base_rgba[1]), float(base_rgba[2])
    key = ("A", preset, int(round(br * 255)), int(round(bg * 255)), int(round(bb * 255)))
    if key in _MAT_TEX_CACHE:
        return _MAT_TEX_CACHE[key]

    size = height.shape[0]
    y, x = np.mgrid[0:size, 0:size].astype(np.float32)
    u = x / float(size)
    v = y / float(size)
    n1 = _fbm_tileable(size, 8, 3, seed=53)
    n2 = _fbm_tileable(size, 16, 2, seed=89)

    rgb = np.empty((size, size, 3), dtype=np.float32)
    rgb[..., 0] = br
    rgb[..., 1] = bg
    rgb[..., 2] = bb

    if preset == "armor_panel":
        gx = np.abs((u % 1.0) - 0.5) * 2.0
        gy = np.abs((v % 1.0) - 0.5) * 2.0
        seam = np.maximum(gx, gy)
        groove = np.clip((seam - 0.94) / 0.045, 0.0, 1.0)
        edge_wear = np.clip(1.0 - np.abs(seam - 0.91) / 0.055, 0.0, 1.0)
        rx = np.abs((u % 1.0) - 0.5)
        ry = np.abs((v % 1.0) - 0.5)
        rdist = np.sqrt((rx - 0.40) ** 2 + (ry - 0.40) ** 2)
        rivet_ring = np.clip(1.0 - np.abs(rdist - 0.032) / 0.015, 0.0, 1.0)
        rivet_top = np.clip((0.026 - rdist) / 0.014, 0.0, 1.0)
        shade = 0.90 + 0.14 * n1 + 0.06 * (n2 - 0.5)
        rgb *= shade[..., None]
        # Subtle recessed panel seams & shaded rivet rings (never heavy graph paper)
        dark_mask = np.maximum(groove * 0.24, rivet_ring * 0.22)
        rgb *= (1.0 - dark_mask)[..., None]
        # Soft painted edge-wear & rivet specular gleam
        wear = np.maximum(edge_wear * 0.20, rivet_top * 0.22)
        hi = np.clip(rgb * 1.32 + 0.08, 0.0, 1.0)
        rgb = rgb * (1.0 - wear[..., None]) + hi * wear[..., None]

    elif preset == "organic_feather":
        wave = np.sin((u * 14.0 + np.sin(v * math.tau * 3.0) * 0.35) * math.tau) * 0.5 + 0.5
        tuft = np.sin((v * 10.0 + n1 * 0.6) * math.tau) * 0.5 + 0.5
        stroke = 0.84 + 0.14 * wave + 0.10 * tuft + 0.08 * (n2 - 0.5)
        # Slightly cool crevices and warm-bright brush tips
        rgb[..., 0] *= np.clip(stroke + 0.03 * (wave - 0.5), 0.72, 1.18)
        rgb[..., 1] *= np.clip(stroke, 0.72, 1.15)
        rgb[..., 2] *= np.clip(stroke - 0.025 * (wave - 0.5), 0.72, 1.16)

    elif preset == "chitin_scale":
        rows, cols = 8.0, 8.0
        row_idx = np.floor(v * rows)
        su = (u * cols + (row_idx % 2.0) * 0.5) % 1.0 - 0.5
        sv = (v * rows) % 1.0 - 0.5
        d = np.sqrt(su * su * 1.15 + sv * sv * 1.35)
        scale = np.clip(1.0 - d * 1.65, 0.0, 1.0)
        rim = np.clip((0.46 - d) / 0.10, 0.0, 1.0)
        tone = 0.82 + rim * 0.12 + scale * 0.14 + (n2 - 0.5) * 0.06
        rgb *= tone[..., None]
        # Subtle warm-bright crest tint on raised scale centers
        crest = np.clip((scale - 0.50) / 0.42, 0.0, 1.0) * 0.10
        rgb[..., 0] += crest * (0.20 + 0.45 * br)
        rgb[..., 1] += crest * (0.18 + 0.40 * bg)
        rgb[..., 2] += crest * (0.06 + 0.25 * bb)

    elif preset == "brushed_metal":
        streak = _hash_noise_2d(size, size, 32, 4, seed=29)
        fine = _hash_noise_2d(size, size, 64, 8, seed=31)
        band = 0.86 + streak * 0.16 + fine * 0.08 + (n1 - 0.5) * 0.08
        rgb *= band[..., None]
        gleam = np.clip(1.0 - np.abs(((v * 4.0) % 1.0) - 0.12) / 0.06, 0.0, 1.0) * 0.12
        rgb += gleam[..., None]

    elif preset == "woven_cloth":
        twill = (np.sin((u * 26.0 + v * 26.0) * math.tau) * 0.5 + 0.5)
        folds = (np.sin((u * 3.0 + n1 * 1.1) * math.tau) * 0.5 + 0.5)
        tone = 0.82 + folds * 0.20 + (twill - 0.5) * 0.09 + (n2 - 0.5) * 0.05
        rgb *= tone[..., None]

    elif preset == "volcanic_stone":
        tone = 0.62 + height * 0.52 + (n2 - 0.5) * 0.12
        rgb *= tone[..., None]
        # Glowing orange-red ember magma fissures painted deep in cracks
        magma = np.clip((0.30 - height) / 0.22, 0.0, 1.0)
        hot = np.clip((0.14 - height) / 0.12, 0.0, 1.0)
        rgb[..., 0] = rgb[..., 0] * (1.0 - magma) + (0.96 + 0.04 * hot) * magma
        rgb[..., 1] = rgb[..., 1] * (1.0 - magma) + (0.28 + 0.52 * hot) * magma
        rgb[..., 2] = rgb[..., 2] * (1.0 - magma) + (0.04 + 0.20 * hot) * magma

    elif preset == "runic_metal":
        tone = 0.82 + height * 0.26 + (n2 - 0.5) * 0.06
        rgb *= tone[..., None]
        # Subtle antique-gold rune inlays inside carved grooves (never noisy checkerboard)
        inlay = np.clip((0.34 - height) / 0.18, 0.0, 1.0) * 0.58
        trim = np.clip((height - 0.78) / 0.16, 0.0, 1.0) * 0.18
        rgb = rgb * (1.0 - trim[..., None]) + np.clip(rgb * 1.40 + 0.08, 0.0, 1.0) * trim[..., None]
        rgb[..., 0] = rgb[..., 0] * (1.0 - inlay) + 0.98 * inlay
        rgb[..., 1] = rgb[..., 1] * (1.0 - inlay) + 0.72 * inlay
        rgb[..., 2] = rgb[..., 2] * (1.0 - inlay) + 0.20 * inlay

    elif preset == "bio_spore":
        nod = np.clip((height - 0.62) / 0.28, 0.0, 1.0)
        tone = 0.76 + height * 0.28 + (n1 - 0.5) * 0.14
        rgb *= tone[..., None]
        # Bio-luminous acid-lime spot highlights on raised spore nodules
        rgb[..., 0] = rgb[..., 0] * (1.0 - nod * 0.65) + 0.38 * nod * 0.65
        rgb[..., 1] = rgb[..., 1] * (1.0 - nod * 0.65) + 0.96 * nod * 0.65
        rgb[..., 2] = rgb[..., 2] * (1.0 - nod * 0.65) + 0.26 * nod * 0.65

    elif preset == "snow_drift":
        tone = 0.94 + height * 0.08
        rgb *= tone[..., None]

    else:
        # Painterly cavity darkening + crisp ridge highlights for wood, brick, bark, concrete, etc.
        tone = 0.78 + np.clip(height, 0.0, 1.0) * 0.30 + (n1 - 0.5) * 0.08
        rgb *= tone[..., None]

    srgb = _linear_to_srgb(rgb)
    rgba = np.empty((size, size, 4), dtype=np.float32)
    rgba[..., :3] = srgb
    rgba[..., 3] = 1.0
    a_img = bpy.data.images.new(
        f"ProcA_{preset}_{key[2]}_{key[3]}_{key[4]}",
        width=size,
        height=size,
        alpha=True,
    )
    a_img.colorspace_settings.name = "sRGB"
    a_img.pixels.foreach_set(rgba.ravel())
    a_img.pack()
    _MAT_TEX_CACHE[key] = a_img
    return a_img


def _get_roughness_img(preset, base_rough, rough_var):
    key = (preset, int(round(base_rough * 100)))
    if key in _MAT_TEX_CACHE:
        return _MAT_TEX_CACHE[key]
    size = rough_var.shape[0]
    lo = max(0.52, base_rough - 0.10)
    hi = min(0.96, base_rough + 0.10)
    g_vals = np.clip(lo + (hi - lo) * rough_var, 0.52, 0.96)
    rgba = np.empty((size, size, 4), dtype=np.float32)
    rgba[..., 0] = g_vals
    rgba[..., 1] = g_vals
    rgba[..., 2] = g_vals
    rgba[..., 3] = 1.0
    r_img = bpy.data.images.new(f"ProcR_{preset}_{key[1]}", width=size, height=size, alpha=True)
    r_img.colorspace_settings.name = "Non-Color"
    r_img.pixels.foreach_set(rgba.ravel())
    r_img.pack()
    _MAT_TEX_CACHE[key] = r_img
    return r_img


def make_pbr_mat(
    name,
    base_rgba,
    metallic=0.0,
    roughness=0.68,
    emission_rgba=None,
    emission_strength=0.0,
    coat=0.0,
    alpha=1.0,
    surface=None,
    normal_strength=0.65,
    uv_scale=1.0,
):
    """Create a rich Blender 4.0 Principled BSDF material with painted PBR albedo, normal & roughness maps."""
    mat = bpy.data.materials.get(name)
    if mat is not None:
        return mat
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    eff_roughness = max(0.58, min(0.94, roughness * 0.55 + 0.44))
    eff_metallic = min(metallic * 0.55, 0.52)
    eff_coat = 0.0
    eff_em = min(emission_strength, 2.4) if emission_strength > 0.0 else 0.0
    if bsdf is not None:
        bsdf.inputs["Base Color"].default_value = base_rgba
        bsdf.inputs["Metallic"].default_value = eff_metallic
        bsdf.inputs["Roughness"].default_value = eff_roughness
        if "Specular IOR Level" in bsdf.inputs:
            bsdf.inputs["Specular IOR Level"].default_value = 0.24
        if "Coat Weight" in bsdf.inputs:
            bsdf.inputs["Coat Weight"].default_value = eff_coat
        if "Alpha" in bsdf.inputs:
            bsdf.inputs["Alpha"].default_value = alpha
        if emission_rgba is not None and eff_em > 0.0:
            if "Emission Color" in bsdf.inputs:
                bsdf.inputs["Emission Color"].default_value = emission_rgba
            if "Emission Strength" in bsdf.inputs:
                bsdf.inputs["Emission Strength"].default_value = eff_em

        if surface is not None and emission_strength <= 0.5:
            n_img, rough_var, height = get_surface_textures(surface, size=192)
            a_img = _get_albedo_img(surface, base_rgba, height, rough_var)
            r_img = _get_roughness_img(surface, eff_roughness, rough_var)

            tc = nt.nodes.new("ShaderNodeTexCoord")
            mp = nt.nodes.new("ShaderNodeMapping")
            mp.inputs["Scale"].default_value = (uv_scale, uv_scale, uv_scale)
            nt.links.new(tc.outputs["UV"], mp.inputs["Vector"])

            atex = nt.nodes.new("ShaderNodeTexImage")
            atex.image = a_img
            nt.links.new(mp.outputs["Vector"], atex.inputs["Vector"])
            nt.links.new(atex.outputs["Color"], bsdf.inputs["Base Color"])

            ntex = nt.nodes.new("ShaderNodeTexImage")
            ntex.image = n_img
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = normal_strength
            nt.links.new(mp.outputs["Vector"], ntex.inputs["Vector"])
            nt.links.new(ntex.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

            rtex = nt.nodes.new("ShaderNodeTexImage")
            rtex.image = r_img
            nt.links.new(mp.outputs["Vector"], rtex.inputs["Vector"])
            nt.links.new(rtex.outputs["Color"], bsdf.inputs["Roughness"])

    mat["is_emissive"] = bool(eff_em > 0.8)
    if alpha < 0.99:
        mat.blend_method = "BLEND" if hasattr(mat, "blend_method") else "OPAQUE"
    return mat


def apply_box_uvs(obj, scale=1.0):
    """Assign deterministic triplanar/box-projected UVs in local space (zero EditMode calls)."""
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                u, v = co.x, co.y
            elif ax >= ay:
                u, v = co.y, co.z
            else:
                u, v = co.x, co.z
            loop[uv_layer].uv = (u * scale + 0.5, v * scale + 0.5)
    bm.to_mesh(obj.data)
    bm.free()


def _finish_obj(obj, mat, smooth=True, bevel_width=0.0, bevel_segs=2, subsurf=0, uv_scale=1.0):
    if mat is not None:
        if obj.data.materials:
            obj.data.materials[0] = mat
        else:
            obj.data.materials.append(mat)

    if bevel_width > 0.0:
        bev = obj.modifiers.new(name="Bevel", type="BEVEL")
        bev.width = bevel_width
        bev.segments = bevel_segs
        bev.limit_method = "ANGLE"
        bev.angle_limit = math.radians(32.0)

    if subsurf > 0:
        sub = obj.modifiers.new(name="Subsurf", type="SUBSURF")
        sub.levels = subsurf
        sub.render_levels = subsurf

    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    for mod in list(obj.modifiers):
        try:
            bpy.ops.object.modifier_apply(modifier=mod.name)
        except RuntimeError:
            pass
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    apply_box_uvs(obj, scale=uv_scale)
    if smooth:
        bpy.ops.object.shade_smooth()
    obj.select_set(False)
    return obj


def add_sphere(name, loc, scale, mat, segments=22, rings=14, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=segments, ring_count=rings, radius=1.0, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish_obj(obj, mat, smooth=True)


def add_beveled_box(
    name, loc, size, mat, rot=(0, 0, 0), bevel_width=0.04, bevel_segs=2, subsurf=0
):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    return _finish_obj(
        obj, mat, smooth=True, bevel_width=bevel_width, bevel_segs=bevel_segs, subsurf=subsurf
    )


def add_cylinder(name, loc, radius, depth, mat, verts=18, rot=(0, 0, 0), bevel_width=0.0):
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=verts, radius=radius, depth=depth, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    return _finish_obj(obj, mat, smooth=True, bevel_width=bevel_width, bevel_segs=2)


def add_cone(name, loc, r1, r2, depth, mat, verts=16, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cone_add(
        vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    return _finish_obj(obj, mat, smooth=True)


def add_torus(name, loc, major_r, minor_r, mat, major_seg=24, minor_seg=12, rot=(0, 0, 0), scale=(1, 1, 1)):
    bpy.ops.mesh.primitive_torus_add(
        major_segments=major_seg,
        minor_segments=minor_seg,
        major_radius=major_r,
        minor_radius=minor_r,
        location=loc,
        rotation=rot,
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish_obj(obj, mat, smooth=True)


def add_capsule(name, loc, radius, length, mat, rot=(0, 0, 0), verts=14):
    """Create a smooth rounded capsule along local Z."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=verts, v_segments=10, radius=radius)
    half = length * 0.5
    for v in bm.verts:
        if v.co.z > 0.0:
            v.co.z += half
        elif v.co.z < 0.0:
            v.co.z -= half
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    return _finish_obj(obj, mat, smooth=True)


def add_lathe(name, loc, profile_rz, mat, verts=20, rot=(0, 0, 0), caps=True, scale=(1, 1, 1)):
    """Revolve a list of `(radius, z)` points around local Z for sculpted organic/industrial shapes."""
    bm = bmesh.new()
    rings = []
    for r, z in profile_rz:
        rr = max(r, 0.002)
        ring = []
        for i in range(verts):
            ang = i * (math.tau / verts)
            ring.append(bm.verts.new((math.cos(ang) * rr * scale[0], math.sin(ang) * rr * scale[1], z * scale[2])))
        rings.append(ring)

    for k in range(len(rings) - 1):
        r0, r1 = rings[k], rings[k + 1]
        for i in range(verts):
            ni = (i + 1) % verts
            try:
                bm.faces.new((r0[i], r0[ni], r1[ni], r1[i]))
            except ValueError:
                pass

    if caps and len(rings) >= 2:
        try:
            bm.faces.new(list(reversed(rings[0])))
        except ValueError:
            pass
        try:
            bm.faces.new(rings[-1])
        except ValueError:
            pass

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    return _finish_obj(obj, mat, smooth=True)


def add_curved_tube(name, points, radii, mat, verts=12, cap_ends=True):
    """Sweep a smooth variable-radius tube along a 3D polyline using parallel-transport frames."""
    pts = [Vector(p) for p in points]
    n = len(pts)
    if n < 2:
        return add_sphere(name, points[0], (radii[0], radii[0], radii[0]), mat)

    tangents = []
    for i in range(n):
        if i == 0:
            t = (pts[1] - pts[0]).normalized()
        elif i == n - 1:
            t = (pts[-1] - pts[-2]).normalized()
        else:
            t = ((pts[i + 1] - pts[i]).normalized() + (pts[i] - pts[i - 1]).normalized())
            if t.length < 1e-5:
                t = (pts[i + 1] - pts[i]).normalized()
            else:
                t.normalize()
        tangents.append(t)

    # Initial orthogonal normal
    ref = Vector((0, 0, 1)) if abs(tangents[0].z) < 0.85 else Vector((1, 0, 0))
    normal = tangents[0].cross(ref).normalized()

    bm = bmesh.new()
    rings = []
    for i in range(n):
        t = tangents[i]
        if i > 0:
            rot_q = tangents[i - 1].rotation_difference(t)
            normal = (rot_q @ normal).normalized()
        binorm = t.cross(normal).normalized()
        normal = binorm.cross(t).normalized()
        r = max(radii[i], 0.002)
        ring = []
        for j in range(verts):
            ang = j * (math.tau / verts)
            offset = (normal * math.cos(ang) + binorm * math.sin(ang)) * r
            ring.append(bm.verts.new(pts[i] + offset))
        rings.append(ring)

    for k in range(n - 1):
        r0, r1 = rings[k], rings[k + 1]
        for j in range(verts):
            nj = (j + 1) % verts
            try:
                bm.faces.new((r0[j], r0[nj], r1[nj], r1[j]))
            except ValueError:
                pass

    if cap_ends:
        try:
            bm.faces.new(list(reversed(rings[0])))
        except ValueError:
            pass
        try:
            bm.faces.new(rings[-1])
        except ValueError:
            pass

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return _finish_obj(obj, mat, smooth=True)


def add_extruded_plate(name, loc, outline_xy, thickness, mat, rot=(0, 0, 0), bevel_width=0.018):
    """Extrude a 2D polygon silhouette along local Z with crisp beveled edges."""
    bm = bmesh.new()
    half = thickness * 0.5
    bot = [bm.verts.new((x, y, -half)) for (x, y) in outline_xy]
    top = [bm.verts.new((x, y, half)) for (x, y) in outline_xy]
    try:
        bm.faces.new(list(reversed(bot)))
        bm.faces.new(top)
    except ValueError:
        pass
    m = len(outline_xy)
    for i in range(m):
        ni = (i + 1) % m
        try:
            bm.faces.new((bot[i], bot[ni], top[ni], top[i]))
        except ValueError:
            pass
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    return _finish_obj(obj, mat, smooth=True, bevel_width=bevel_width, bevel_segs=2)


def add_gear(name, loc, outer_r, inner_r, teeth, thickness, mat, rot=(0, 0, 0), bevel_width=0.016):
    """Build a beveled mechanical cogwheel with protruding teeth and an optional inner bore."""
    bm = bmesh.new()
    root_r = outer_r * 0.80
    half = thickness * 0.5
    steps = teeth * 4
    outer_pts = []
    for i in range(steps):
        ang = i * (math.tau / steps)
        mod = i % 4
        r = outer_r if mod in (1, 2) else root_r
        outer_pts.append((math.cos(ang) * r, math.sin(ang) * r))

    if inner_r > 0.02:
        inner_pts = [
            (math.cos(i * (math.tau / steps)) * inner_r, math.sin(i * (math.tau / steps)) * inner_r)
            for i in range(steps)
        ]
        ob = [bm.verts.new((x, y, -half)) for (x, y) in outer_pts]
        ot = [bm.verts.new((x, y, half)) for (x, y) in outer_pts]
        ib = [bm.verts.new((x, y, -half)) for (x, y) in inner_pts]
        it = [bm.verts.new((x, y, half)) for (x, y) in inner_pts]
        for i in range(steps):
            ni = (i + 1) % steps
            bm.faces.new((ob[i], ob[ni], ot[ni], ot[i]))
            bm.faces.new((it[i], it[ni], ib[ni], ib[i]))
            bm.faces.new((ot[i], ot[ni], it[ni], it[i]))
            bm.faces.new((ib[i], ib[ni], ob[ni], ob[i]))
    else:
        ob = [bm.verts.new((x, y, -half)) for (x, y) in outer_pts]
        ot = [bm.verts.new((x, y, half)) for (x, y) in outer_pts]
        bm.faces.new(list(reversed(ob)))
        bm.faces.new(ot)
        for i in range(steps):
            ni = (i + 1) % steps
            bm.faces.new((ob[i], ob[ni], ot[ni], ot[i]))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    return _finish_obj(obj, mat, smooth=True, bevel_width=bevel_width, bevel_segs=1)


def add_organic_blob(name, loc, scale, mat, bumps=6, seed=1, segs=22, rings=14, amp=0.14):
    """Multi-frequency displaced organic sphere for bio-slime, clouds, and floating island rocks."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=1.0)
    rng = np.random.default_rng(seed)
    dirs = rng.normal(size=(bumps, 3)).astype(np.float32)
    dirs /= np.linalg.norm(dirs, axis=1, keepdims=True) + 1e-6
    freqs = rng.uniform(2.2, 5.2, size=bumps).astype(np.float32)
    phases = rng.uniform(0.0, math.tau, size=bumps).astype(np.float32)

    for v in bm.verts:
        p = np.array([v.co.x, v.co.y, v.co.z], dtype=np.float32)
        disp = 1.0
        for d, f, ph in zip(dirs, freqs, phases):
            disp += (amp / math.sqrt(bumps)) * math.sin(float(np.dot(p, d)) * float(f) + float(ph))
        v.co.x *= scale[0] * disp
        v.co.y *= scale[1] * disp
        v.co.z *= scale[2] * disp

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    return _finish_obj(obj, mat, smooth=True)


def add_faceted_crystal(name, loc, radius, height, mat, sides=6, rot=(0, 0, 0), double_ended=True):
    """Sharp flat-shaded crystal prism with tapered point(s)."""
    bm = bmesh.new()
    half_h = height * 0.5
    belt_z = 0.0 if double_ended else -half_h + height * 0.25
    ring_lo = []
    ring_hi = []
    for i in range(sides):
        ang = i * (math.tau / sides)
        jit = 0.88 + 0.22 * ((i * 3 + 1) % 3) * 0.5
        r = radius * jit
        ring_lo.append(bm.verts.new((math.cos(ang) * r, math.sin(ang) * r, -half_h * 0.35 if double_ended else -half_h)))
        ring_hi.append(bm.verts.new((math.cos(ang) * r * 0.84, math.sin(ang) * r * 0.84, belt_z + height * 0.22)))

    top_v = bm.verts.new((0.0, 0.0, half_h))
    if double_ended:
        bot_v = bm.verts.new((0.0, 0.0, -half_h))
    else:
        bot_v = None

    for i in range(sides):
        ni = (i + 1) % sides
        bm.faces.new((ring_lo[i], ring_lo[ni], ring_hi[ni], ring_hi[i]))
        bm.faces.new((ring_hi[i], ring_hi[ni], top_v))
        if bot_v is not None:
            bm.faces.new((ring_lo[ni], ring_lo[i], bot_v))
    if bot_v is None:
        bm.faces.new(list(reversed(ring_lo)))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    return _finish_obj(obj, mat, smooth=False)


def _compute_world_bounds(obj):
    mw = obj.matrix_world
    pts = [mw @ Vector(corner) for corner in obj.bound_box]
    center = sum(pts, Vector((0, 0, 0))) / 8.0
    radius = max((p - center).length for p in pts)
    return center, radius


def _bake_parts_ao(objs):
    """Bake hemisphere + ground contact + curvature + inter-part proximity AO into BYTE_COLOR 'Color'."""
    bounds = []
    for o in objs:
        c, r = _compute_world_bounds(o)
        mat = o.data.materials[0] if o.data.materials else None
        is_emissive = bool(mat is not None and mat.get("is_emissive", False))
        bounds.append((c, r, is_emissive))

    for idx, obj in enumerate(objs):
        mesh = obj.data
        mat = mesh.materials[0] if mesh.materials else None
        is_emissive = bool(mat is not None and mat.get("is_emissive", False))
        ca = mesh.color_attributes.get("Color")
        if ca is None:
            ca = mesh.color_attributes.new(name="Color", type="BYTE_COLOR", domain="POINT")
        mesh.color_attributes.active_color = ca

        if is_emissive:
            for d in ca.data:
                d.color = (1.0, 1.0, 1.0, 1.0)
            continue

        # Edge concavity/convexity curvature via bmesh
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bm.verts.ensure_lookup_table()
        bm.edges.ensure_lookup_table()
        curv = [0.0] * len(bm.verts)
        for e in bm.edges:
            if len(e.link_faces) == 2:
                try:
                    ang = e.calc_face_angle_signed()
                except ValueError:
                    ang = 0.0
                # Negative signed angle = concave crease; positive = convex bevel edge
                if ang < -0.18:
                    d_c = -0.14 * min(1.0, (-ang) / 1.4)
                elif ang > 0.25:
                    d_c = 0.06 * min(1.0, ang / 1.4)
                else:
                    d_c = 0.0
                curv[e.verts[0].index] += d_c
                curv[e.verts[1].index] += d_c
        bm.free()

        mw = obj.matrix_world
        mw_rot = mw.to_3x3()
        other_bounds = [
            (c, r) for j, (c, r, em) in enumerate(bounds) if j != idx and not em and r >= 0.07
        ]

        for vi, v in enumerate(mesh.vertices):
            wp = mw @ v.co
            wn = (mw_rot @ v.normal).normalized()
            # Sky hemisphere shading
            hemi = 0.80 + 0.20 * (0.5 + 0.5 * wn.z)
            # Soft ground contact occlusion near z = 0
            ground_ao = 0.84 + 0.16 * min(1.0, max(0.0, wp.z) / 0.35)
            # Curvature highlight/crease
            c_off = max(-0.18, min(0.08, curv[vi] * 0.45))
            # Inter-part proximity occlusion
            prox = 1.0
            for oc, orad in other_bounds:
                dist = (wp - oc).length
                if dist < orad * 0.92:
                    prox -= 0.065 * (1.0 - dist / (orad * 0.92))
            shade = max(0.50, min(1.04, hemi * ground_ao * max(0.70, prox) + c_off))
            ca.data[vi].color = (shade, shade, shade, 1.0)


def add_expressive_eye(
    parts,
    bone,
    prefix,
    loc,
    radius,
    m_white,
    m_iris,
    m_pupil,
    m_rim=None,
    iris_offset_y=-0.028,
    dual_catchlight=True,
    scale_z=1.10,
):
    """Build a crisp stylized cartoon/painterly eye (optional rim, sclera, iris, pupil, dual catchlights)."""
    x, y, z = loc
    sy = radius * 0.68
    sz = radius * scale_z
    if m_rim is not None:
        parts.append((
            add_torus(
                f"{prefix}_Rim",
                (x, y + sy * 0.12, z),
                radius * 1.04,
                radius * 0.14,
                m_rim,
                major_seg=18,
                minor_seg=8,
                rot=(math.pi * 0.5, 0.0, 0.0),
                scale=(1.0, scale_z, 1.0),
            ),
            bone,
        ))
    parts.append((
        add_sphere(f"{prefix}_Sclera", (x, y, z), (radius, sy, sz), m_white, 16, 12),
        bone,
    ))
    ir_y = y + iris_offset_y
    parts.append((
        add_sphere(
            f"{prefix}_Iris",
            (x, ir_y - radius * 0.18, z - radius * 0.03),
            (radius * 0.68, sy * 0.58, sz * 0.70),
            m_iris,
            14,
            10,
        ),
        bone,
    ))
    parts.append((
        add_sphere(
            f"{prefix}_Pupil",
            (x, ir_y - radius * 0.34, z - radius * 0.02),
            (radius * 0.44, sy * 0.42, sz * 0.48),
            m_pupil,
            12,
            8,
        ),
        bone,
    ))
    # Primary upper-right specular catchlight (glaring crisp white)
    parts.append((
        add_sphere(
            f"{prefix}_Shine1",
            (x + radius * 0.25, ir_y - radius * 0.52, z + sz * 0.30),
            (radius * 0.24, sy * 0.22, sz * 0.24),
            m_white,
            8,
            6,
        ),
        bone,
    ))
    if dual_catchlight:
        parts.append((
            add_sphere(
                f"{prefix}_Shine2",
                (x - radius * 0.22, ir_y - radius * 0.50, z - sz * 0.24),
                (radius * 0.13, sy * 0.15, sz * 0.13),
                m_white,
                8,
                6,
            ),
            bone,
        ))


def create_armature(name, bone_specs):
    """Create a clean armature from list of (bone_name, head, tail, parent_name_or_None)."""
    arm_data = bpy.data.armatures.new(name)
    arm_obj = bpy.data.objects.new(name, arm_data)
    bpy.context.scene.collection.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")
    created = {}
    for bname, head, tail, parent in bone_specs:
        b = arm_data.edit_bones.new(bname)
        b.head = Vector(head)
        b.tail = Vector(tail)
        if parent is not None:
            b.parent = created[parent]
        created[bname] = b
    bpy.ops.object.mode_set(mode="OBJECT")
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
    return arm_obj


def bind_parts_to_bones(armature, part_bone_pairs):
    """Bake AO vertex colors, assign rigid bone weights, and join into one skinned mesh."""
    objs = [p[0] for p in part_bone_pairs]
    _bake_parts_ao(objs)

    for obj, bname in part_bone_pairs:
        vg = obj.vertex_groups.get(bname) or obj.vertex_groups.new(name=bname)
        all_idx = [v.index for v in obj.data.vertices]
        vg.add(all_idx, 1.0, "REPLACE")

    bpy.ops.object.select_all(action="DESELECT")
    for obj in objs:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    joined = bpy.context.active_object
    joined.name = f"{armature.name}_Mesh"

    joined.parent = armature
    mod = joined.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = armature
    mod.use_vertex_groups = True
    bpy.ops.object.select_all(action="DESELECT")
    return joined


def add_pose_action(armature, action_name, fps, frame_count, pose_fn):
    """Create a looping keyframed Action and push it to its own NLA track for glTF export."""
    scene = bpy.context.scene
    scene.render.fps = fps
    scene.frame_start = 1
    scene.frame_end = frame_count

    armature.animation_data_create()
    action = bpy.data.actions.new(name=action_name)
    action.use_fake_user = True
    armature.animation_data.action = action

    pb_map = {pb.name: pb for pb in armature.pose.bones}
    steps = max(frame_count, 2)
    sample_frames = sorted(set([1] + list(range(1, steps + 1, max(1, steps // 8))) + [steps]))

    for frame in sample_frames:
        t = (frame - 1) / float(steps - 1) if steps > 1 else 0.0
        for pb in pb_map.values():
            pb.location = (0.0, 0.0, 0.0)
            pb.rotation_euler = (0.0, 0.0, 0.0)
            pb.scale = (1.0, 1.0, 1.0)
        updates = pose_fn(pb_map, t) or {}
        for bname, vals in updates.items():
            pb = pb_map.get(bname)
            if pb is None:
                continue
            loc = vals[0] if len(vals) > 0 and vals[0] is not None else (0.0, 0.0, 0.0)
            rot = vals[1] if len(vals) > 1 and vals[1] is not None else (0.0, 0.0, 0.0)
            scl = vals[2] if len(vals) > 2 and vals[2] is not None else (1.0, 1.0, 1.0)
            pb.location = loc
            pb.rotation_euler = rot
            pb.scale = scl
            pb.keyframe_insert(data_path="location", frame=frame)
            pb.keyframe_insert(data_path="rotation_euler", frame=frame)
            pb.keyframe_insert(data_path="scale", frame=frame)

    for fcurve in action.fcurves:
        for kp in fcurve.keyframe_points:
            kp.interpolation = "LINEAR" if action_name in ("Move",) and "rot" in fcurve.data_path else "BEZIER"

    track = armature.animation_data.nla_tracks.new()
    track.name = action_name
    strip = track.strips.new(action_name, 1, action)
    strip.name = action_name
    armature.animation_data.action = None

    for pb in pb_map.values():
        pb.location = (0.0, 0.0, 0.0)
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)


def join_static_parts(name, objs):
    """Bake AO vertex colors and join static prop/world meshes into a single draw-call-friendly object."""
    _bake_parts_ao(objs)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objs:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    joined = bpy.context.active_object
    joined.name = name
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    bpy.ops.object.select_all(action="DESELECT")
    return joined


def export_glb(filepath, objects, has_animations=True):
    """Export selected objects to an optimized glTF binary (.glb) compatible with Bevy 0.20 & WebGL2."""
    os.makedirs(os.path.dirname(filepath), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]

    bpy.ops.export_scene.gltf(
        filepath=filepath,
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_tangents=False,
        export_colors=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_animations=has_animations,
        export_animation_mode="NLA_TRACKS" if has_animations else "ACTIONS",
        export_nla_strips=has_animations,
        export_optimize_animation_size=True,
        export_skins=has_animations,
        export_all_influences=False,
    )
    size_kb = os.path.getsize(filepath) / 1024.0
    print(f"  [glTF] Exported {os.path.basename(filepath):32s} ({size_kb:6.1f} KB)")
