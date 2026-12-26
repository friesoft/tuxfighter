"""Generate glossy 9-slice painted UI chrome PNGs, metallic trophy medallions, and
studio-shaded 3D character/enemy portrait PNGs using vectorized numpy + pure PNG encoding.

Run via Blender's bundled Python (zero display/GPU needed):
    blender --background --python-exit-code 1 --python tools/blender/gen_ui_art.py
"""

import math
import os
import struct
import sys
import zlib
import numpy as np

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
REPO_ROOT = os.path.abspath(os.path.join(SCRIPT_DIR, "../.."))
CHROME_DIR = os.path.join(REPO_ROOT, "assets/ui/chrome")
MEDAL_DIR = os.path.join(REPO_ROOT, "assets/ui/medallions")
PORTRAIT_DIR = os.path.join(REPO_ROOT, "assets/ui/portraits")
WEAPONS_DIR = os.path.join(REPO_ROOT, "assets/ui/weapons")


def save_png_rgba(path: str, img: np.ndarray) -> None:
    """Write an (H, W, 4) float32 [0..1] RGBA array to a valid PNG file."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    h, w, _ = img.shape
    u8 = np.clip(img * 255.0 + 0.5, 0, 255).astype(np.uint8)
    raw = b"".join(b"\x00" + u8[y].tobytes() for y in range(h))

    def chunk(ctype: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + ctype
            + data
            + struct.pack(">I", zlib.crc32(ctype + data) & 0xFFFFFFFF)
        )

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def make_grid(w: int, h: int):
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    return x + 0.5, y + 0.5


def sd_rounded_box(px, py, cx, cy, hx, hy, r):
    dx = np.abs(px - cx) - (hx - r)
    dy = np.abs(py - cy) - (hy - r)
    return np.hypot(np.maximum(dx, 0.0), np.maximum(dy, 0.0)) + np.minimum(np.maximum(dx, dy), 0.0) - r


def sd_circle(px, py, cx, cy, r):
    return np.hypot(px - cx, py - cy) - r


def sd_ellipse(px, py, cx, cy, rx, ry):
    nx = (px - cx) / max(rx, 1e-4)
    ny = (py - cy) / max(ry, 1e-4)
    return (np.hypot(nx, ny) - 1.0) * min(rx, ry)


def sd_segment(px, py, ax, ay, bx, by, r):
    pax, pay = px - ax, py - ay
    bax, bay = bx - ax, by - ay
    denom = max(bax * bax + bay * bay, 1e-5)
    t = np.clip((pax * bax + pay * bay) / denom, 0.0, 1.0)
    return np.hypot(pax - bax * t, pay - bay * t) - r


def sd_triangle(px, py, ax, ay, bx, by, cx, cy):
    # Signed distance via edge cross products (CCW winding)
    def edge(x0, y0, x1, y1):
        ex, ey = x1 - x0, y1 - y0
        wx, wy = px - x0, py - y0
        denom = max(ex * ex + ey * ey, 1e-5)
        t = np.clip((wx * ex + wy * ey) / denom, 0.0, 1.0)
        d = np.hypot(wx - ex * t, wy - ey * t)
        s = ex * wy - ey * wx
        return d, s

    d0, s0 = edge(ax, ay, bx, by)
    d1, s1 = edge(bx, by, cx, cy)
    d2, s2 = edge(cx, cy, ax, ay)
    d = np.minimum(np.minimum(d0, d1), d2)
    inside = ((s0 >= 0) & (s1 >= 0) & (s2 >= 0)) | ((s0 <= 0) & (s1 <= 0) & (s2 <= 0))
    return np.where(inside, -d, d)


def sd_star(px, py, cx, cy, r_outer, r_inner, points=5, rot=-math.pi * 0.5):
    # Exact 5-point star via union of center-to-vertex triangles (crisp straight edges!)
    d = np.full_like(px, 1e6, dtype=np.float32)
    step = math.tau / points
    for i in range(points):
        a_out = rot + i * step
        a_prev = a_out - step * 0.5
        a_next = a_out + step * 0.5
        ox, oy = cx + math.cos(a_out) * r_outer, cy + math.sin(a_out) * r_outer
        px0, py0 = cx + math.cos(a_prev) * r_inner, cy + math.sin(a_prev) * r_inner
        nx0, ny0 = cx + math.cos(a_next) * r_inner, cy + math.sin(a_next) * r_inner
        d = np.minimum(d, sd_triangle(px, py, cx, cy, px0, py0, ox, oy))
        d = np.minimum(d, sd_triangle(px, py, cx, cy, ox, oy, nx0, ny0))
    return d


def alpha_from_sd(sd, feather=1.1):
    return np.clip(0.5 - sd / feather, 0.0, 1.0)


def blend_over(dst: np.ndarray, rgb, alpha: np.ndarray) -> np.ndarray:
    a = np.clip(alpha, 0.0, 1.0)[..., None]
    src_rgb = np.asarray(rgb, dtype=np.float32)
    if src_rgb.ndim == 1:
        src_rgb = src_rgb[None, None, :]
    out_a = a + dst[..., 3:4] * (1.0 - a)
    safe_a = np.maximum(out_a, 1e-5)
    out_rgb = (src_rgb * a + dst[..., :3] * dst[..., 3:4] * (1.0 - a)) / safe_a
    return np.concatenate([out_rgb, out_a], axis=-1)


def shade_sphere(canvas, px, py, cx, cy, rx, ry, base_rgb, rim_rgb=(0.55, 0.90, 1.0), spec=0.45, outline_rgb=None):
    sd = sd_ellipse(px, py, cx, cy, rx, ry)
    if outline_rgb is not None:
        oa = alpha_from_sd(sd - 2.2)
        canvas = blend_over(canvas, outline_rgb, oa)
    nx = np.clip((px - cx) / max(rx, 1e-4), -1.0, 1.0)
    ny = np.clip((py - cy) / max(ry, 1e-4), -1.0, 1.0)
    nz = np.sqrt(np.clip(1.0 - nx * nx - ny * ny, 0.0, 1.0))
    # Studio 3-point lighting: upper-left key + cool back rim
    lx, ly, lz = -0.45, -0.58, 0.68
    ndotl = np.clip(nx * lx + ny * ly + nz * lz, 0.0, 1.0)
    hx, hy, hz = lx * 0.5, ly * 0.5, (lz + 1.0) * 0.5
    hlen = math.sqrt(hx * hx + hy * hy + hz * hz)
    ndoth = np.clip((nx * hx + ny * hy + nz * hz) / hlen, 0.0, 1.0)
    rim = np.power(np.clip(1.0 - nz, 0.0, 1.0), 2.4) * np.clip(0.35 + 0.65 * (nx * 0.6 - ny * 0.4), 0.0, 1.0)
    base = np.asarray(base_rgb, dtype=np.float32)[None, None, :]
    rim_c = np.asarray(rim_rgb, dtype=np.float32)[None, None, :]
    col = base * (0.42 + 0.72 * ndotl[..., None]) + rim_c * (rim[..., None] * 0.52)
    col += (np.power(ndoth, 18.0) * spec)[..., None]
    col = np.clip(col, 0.0, 1.0)
    return blend_over(canvas, col, alpha_from_sd(sd))


# ---- 1. Matte-Tactile Flat-Geometric 9-Slice UI Chrome ----
def build_chrome_panel(
    name: str,
    fill_rgb,
    border_rgb,
    lip_rgb=None,
    alpha_fill=0.95,
    radius=12.0,
    border_px=1.6,
    lip_px=0.0,
):
    w, h = 96, 96
    px, py = make_grid(w, h)
    canvas = np.zeros((h, w, 4), dtype=np.float32)

    # Subtle crisp drop shadow underneath tactile buttons or floating panels
    shadow_y = 2.4 if lip_px > 0.0 else 1.8
    sd_shadow = sd_rounded_box(px, py, w * 0.5, h * 0.5 + shadow_y, w * 0.5 - 2.5, h * 0.5 - 3.0, radius)
    canvas = blend_over(canvas, (0.01, 0.02, 0.04), alpha_from_sd(sd_shadow, 1.8) * 0.34)

    # Bottom physical bevel lip for push-buttons (darker solid base strip)
    top_inset = 2.0
    bot_inset = 3.0
    outer_cy = h * 0.5 - 0.5
    outer_hh = h * 0.5 - max(top_inset, bot_inset)
    if lip_px > 0.0 and lip_rgb is not None:
        sd_lip = sd_rounded_box(px, py, w * 0.5, outer_cy, w * 0.5 - 2.5, outer_hh, radius)
        canvas = blend_over(canvas, lip_rgb, alpha_from_sd(sd_lip, 0.9) * alpha_fill)

    # Main crisp hairline border body (shifted up by lip_px for tactile buttons)
    body_cy = outer_cy - lip_px * 0.5
    body_hh = outer_hh - lip_px * 0.5
    sd_main = sd_rounded_box(px, py, w * 0.5, body_cy, w * 0.5 - 2.5, body_hh, radius)
    canvas = blend_over(canvas, border_rgb, alpha_from_sd(sd_main, 0.9) * min(1.0, alpha_fill + 0.03))

    # Crisp matte inner fill with subtle <=5% top-to-bottom tone depth (no blurry gloss sheen!)
    inner_r = max(3.0, radius - border_px)
    sd_in = sd_rounded_box(
        px,
        py,
        w * 0.5,
        body_cy,
        w * 0.5 - 2.5 - border_px,
        body_hh - border_px,
        inner_r,
    )
    v = np.clip((py - (body_cy - body_hh)) / max(body_hh * 2.0, 1.0), 0.0, 1.0)[..., None]
    base = np.asarray(fill_rgb, dtype=np.float32)[None, None, :]
    fcol = np.clip(base * (1.03 - 0.06 * v), 0.0, 1.0)
    canvas = blend_over(canvas, fcol, alpha_from_sd(sd_in, 0.9) * alpha_fill)

    # Crisp 1px matte top inner highlight on buttons for tactile keycap clarity
    if lip_px > 0.0:
        top_edge_y = body_cy - body_hh + border_px + 1.0
        sd_hi = sd_rounded_box(px, py, w * 0.5, top_edge_y, w * 0.5 - 2.5 - border_px - 3.0, 0.65, 0.6)
        canvas = blend_over(canvas, (1.0, 1.0, 1.0), alpha_from_sd(sd_hi, 0.8) * 0.22 * alpha_from_sd(sd_in, 0.9))

    save_png_rgba(os.path.join(CHROME_DIR, f"{name}.png"), canvas)


def generate_all_chrome():
    # Crisp solid-matte slate UI surfaces with clean double-bezel precision & tactile button lips
    build_chrome_panel("panel_dark", (0.068, 0.090, 0.142), (0.24, 0.33, 0.46), alpha_fill=0.95, radius=13.0, border_px=1.6)
    build_chrome_panel("panel_accent", (0.088, 0.128, 0.198), (0.28, 0.58, 0.78), alpha_fill=0.96, radius=13.0, border_px=1.7)
    build_chrome_panel("btn_primary", (0.13, 0.68, 0.40), (0.28, 0.84, 0.54), lip_rgb=(0.06, 0.38, 0.22), alpha_fill=1.0, radius=11.0, border_px=1.5, lip_px=3.8)
    build_chrome_panel("btn_secondary", (0.15, 0.21, 0.32), (0.33, 0.44, 0.62), lip_rgb=(0.08, 0.11, 0.19), alpha_fill=1.0, radius=11.0, border_px=1.5, lip_px=3.8)
    build_chrome_panel("btn_gold", (0.88, 0.62, 0.11), (1.0, 0.82, 0.34), lip_rgb=(0.54, 0.35, 0.04), alpha_fill=1.0, radius=11.0, border_px=1.5, lip_px=3.8)
    build_chrome_panel("btn_danger", (0.78, 0.19, 0.26), (0.96, 0.42, 0.48), lip_rgb=(0.45, 0.08, 0.13), alpha_fill=1.0, radius=11.0, border_px=1.5, lip_px=3.8)
    build_chrome_panel("stage_badge", (0.080, 0.112, 0.180), (0.82, 0.68, 0.26), alpha_fill=0.97, radius=14.0, border_px=1.8)
    build_chrome_panel("card_frame", (0.090, 0.120, 0.182), (0.26, 0.36, 0.50), alpha_fill=0.96, radius=11.0, border_px=1.5)
    build_chrome_panel("pill_badge", (0.12, 0.18, 0.28), (0.42, 0.60, 0.82), alpha_fill=0.94, radius=16.0, border_px=1.5)


# ---- 2. Metallic Trophy Medallions ----
def build_medallion(name: str, outer_hi, outer_lo, face_hi, face_lo, ribbon_rgb, star_rgb):
    w, h = 128, 128
    px, py = make_grid(w, h)
    canvas = np.zeros((h, w, 4), dtype=np.float32)

    # Twin bottom ribbons
    for side in (-1.0, 1.0):
        sd_r = sd_rounded_box(px, py, 64.0 + side * 18.0, 102.0, 11.0, 22.0, 3.0)
        v = np.clip((py - 80.0) / 44.0, 0.0, 1.0)[..., None]
        rc = np.asarray(ribbon_rgb)[None, None, :] * (1.0 - 0.35 * v)
        canvas = blend_over(canvas, rc, alpha_from_sd(sd_r, 1.1))

    # Drop shadow
    canvas = blend_over(canvas, (0.01, 0.02, 0.05), alpha_from_sd(sd_circle(px, py, 64.0, 62.0, 48.0), 4.0) * 0.55)

    # Ribbed metallic coin rim
    cx, cy = 64.0, 56.0
    ang = np.arctan2(py - cy, px - cx)
    ribs = np.sin(ang * 24.0) * 1.4
    sd_coin = np.hypot(px - cx, py - cy) - (45.0 + ribs)
    grad = np.clip(((px - cx) * -0.5 + (py - cy) * -0.7 + 45.0) / 90.0, 0.0, 1.0)[..., None]
    rim_col = np.asarray(outer_hi)[None, None, :] * grad + np.asarray(outer_lo)[None, None, :] * (1.0 - grad)
    canvas = blend_over(canvas, rim_col, alpha_from_sd(sd_coin, 1.0))

    # Smooth beveled inner ring + brushed face
    sd_bevel = sd_circle(px, py, cx, cy, 38.0)
    canvas = blend_over(canvas, outer_lo, alpha_from_sd(sd_bevel, 1.0))
    sd_face = sd_circle(px, py, cx, cy, 34.0)
    face_col = np.asarray(face_hi)[None, None, :] * grad + np.asarray(face_lo)[None, None, :] * (1.0 - grad)
    sheen = np.exp(-np.power(((py - 32.0) + (px - 52.0) * 0.35) / 14.0, 2.0)) * 0.28
    face_col = np.clip(face_col + sheen[..., None], 0.0, 1.0)
    canvas = blend_over(canvas, face_col, alpha_from_sd(sd_face, 1.0))

    # Embossed central 5-point star + specular glint
    sd_s = sd_star(px, py, cx, cy, 22.0, 9.5, 5)
    canvas = blend_over(canvas, outer_lo, alpha_from_sd(sd_s - 1.4, 1.0) * 0.65)
    star_col = np.asarray(star_rgb)[None, None, :] * (0.75 + 0.35 * grad)
    canvas = blend_over(canvas, np.clip(star_col, 0.0, 1.0), alpha_from_sd(sd_s, 1.0))

    # Top-left bright specular dot
    glint = np.exp(-((px - 44.0) ** 2 + (py - 34.0) ** 2) / 56.0) * 0.65
    canvas = blend_over(canvas, (1.0, 1.0, 1.0), glint * alpha_from_sd(sd_face, 1.0))

    save_png_rgba(os.path.join(MEDAL_DIR, f"{name}.png"), canvas)


def generate_all_medallions():
    build_medallion("medal_locked", (0.34, 0.38, 0.46), (0.14, 0.16, 0.22), (0.24, 0.28, 0.36), (0.10, 0.12, 0.18), (0.22, 0.25, 0.34), (0.42, 0.46, 0.56))
    build_medallion("medal_bronze", (0.94, 0.64, 0.34), (0.44, 0.24, 0.08), (0.86, 0.50, 0.22), (0.38, 0.18, 0.06), (0.76, 0.22, 0.20), (1.0, 0.84, 0.56))
    build_medallion("medal_silver", (0.92, 0.96, 1.0), (0.42, 0.48, 0.58), (0.78, 0.85, 0.94), (0.34, 0.42, 0.54), (0.18, 0.50, 0.88), (1.0, 1.0, 1.0))
    build_medallion("medal_gold", (1.0, 0.92, 0.42), (0.62, 0.38, 0.05), (1.0, 0.80, 0.18), (0.56, 0.30, 0.04), (0.88, 0.16, 0.22), (1.0, 0.98, 0.72))
    build_medallion("medal_platinum", (0.72, 0.98, 1.0), (0.22, 0.52, 0.78), (0.68, 0.86, 1.0), (0.20, 0.34, 0.68), (0.56, 0.22, 0.94), (0.95, 1.0, 1.0))


# ---- 3. Stylized 3D-Shaded Hero & Enemy Portraits (128x128) ----
def portrait_bg(px, py, top_rgb, bot_rgb, glow_rgb):
    canvas = np.zeros((128, 128, 4), dtype=np.float32)
    sd = sd_rounded_box(px, py, 64.0, 64.0, 61.0, 61.0, 22.0)
    v = np.clip(py / 128.0, 0.0, 1.0)[..., None]
    col = np.asarray(top_rgb)[None, None, :] * (1.0 - v) + np.asarray(bot_rgb)[None, None, :] * v
    halo = np.exp(-((px - 64.0) ** 2 + (py - 60.0) ** 2) / 1700.0) * 0.45
    col = np.clip(col + np.asarray(glow_rgb)[None, None, :] * halo[..., None], 0.0, 1.0)
    canvas = blend_over(canvas, col, alpha_from_sd(sd, 1.0))
    # Subtle outer metallic frame ring
    ring = np.clip(1.0 - np.abs(sd + 2.0) / 1.8, 0.0, 1.0)
    canvas = blend_over(canvas, glow_rgb, ring * 0.85)
    return canvas


def draw_eyes(c, px, py, lx, rx, y, erx, ery, pupil_rgb=(0.04, 0.06, 0.10), sclera_rgb=(1.0, 1.0, 1.0)):
    for ex in (lx, rx):
        c = shade_sphere(c, px, py, ex, y, erx, ery, sclera_rgb, rim_rgb=sclera_rgb, spec=0.2)
        c = shade_sphere(c, px, py, ex, y + 1.0, erx * 0.56, ery * 0.62, pupil_rgb, rim_rgb=(0.2, 0.3, 0.5), spec=0.7)
        c = blend_over(c, (1.0, 1.0, 1.0), alpha_from_sd(sd_circle(px, py, ex - erx * 0.25, y - ery * 0.25, erx * 0.24)))
    return c


def generate_portraits():
    px, py = make_grid(128, 128)

    # 6 Heroes
    # Cute Tux
    c = portrait_bg(px, py, (0.08, 0.20, 0.38), (0.03, 0.08, 0.16), (0.24, 0.88, 1.0))
    c = shade_sphere(c, px, py, 34, 90, 11, 22, (0.08, 0.10, 0.14), (0.4, 0.85, 1.0), 0.35)
    c = shade_sphere(c, px, py, 94, 90, 11, 22, (0.08, 0.10, 0.14), (0.4, 0.85, 1.0), 0.35)
    c = shade_sphere(c, px, py, 64, 88, 34, 34, (0.09, 0.11, 0.16), (0.35, 0.85, 1.0), 0.32)
    c = shade_sphere(c, px, py, 64, 92, 24, 26, (0.97, 0.98, 1.0), (0.8, 0.95, 1.0), 0.25)
    c = shade_sphere(c, px, py, 64, 52, 27, 25, (0.09, 0.11, 0.16), (0.35, 0.85, 1.0), 0.35)
    c = blend_over(c, (0.18, 0.88, 1.0), alpha_from_sd(sd_rounded_box(px, py, 64, 72, 24, 6.5, 5.5)))
    c = draw_eyes(c, px, py, 54, 74, 48, 8.5, 11.5)
    c = shade_sphere(c, px, py, 64, 61, 14, 7.5, (1.0, 0.66, 0.08), (1.0, 0.92, 0.55), 0.55)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "hero_tux.png"), c)

    # Ferris (Rust crab)
    c = portrait_bg(px, py, (0.32, 0.12, 0.06), (0.14, 0.04, 0.03), (1.0, 0.48, 0.18))
    for s in (-1.0, 1.0):
        c = shade_sphere(c, px, py, 64 + s * 36, 56, 15, 18, (0.95, 0.34, 0.12), (1.0, 0.78, 0.4), 0.55)
        c = blend_over(c, (0.14, 0.04, 0.03), alpha_from_sd(sd_triangle(px, py, 64 + s * 36, 54, 64 + s * 28, 36, 64 + s * 44, 36)))
    c = shade_sphere(c, px, py, 64, 74, 36, 26, (0.94, 0.32, 0.10), (1.0, 0.75, 0.35), 0.5)
    c = draw_eyes(c, px, py, 48, 80, 48, 8.5, 8.5)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "hero_ferris.png"), c)

    # Konqi (KDE dragon)
    c = portrait_bg(px, py, (0.06, 0.28, 0.16), (0.03, 0.11, 0.07), (0.28, 0.96, 0.54))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.98, 0.78, 0.24), alpha_from_sd(sd_triangle(px, py, 64 + s * 14, 32, 64 + s * 30, 14, 64 + s * 28, 42)))
    c = shade_sphere(c, px, py, 64, 86, 30, 28, (0.16, 0.74, 0.38), (0.55, 1.0, 0.7), 0.38)
    c = shade_sphere(c, px, py, 64, 52, 26, 24, (0.20, 0.80, 0.42), (0.65, 1.0, 0.75), 0.42)
    c = shade_sphere(c, px, py, 64, 62, 16, 10, (0.95, 0.92, 0.58), (1.0, 1.0, 0.8), 0.25)
    c = draw_eyes(c, px, py, 53, 75, 46, 7.5, 9.5)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "hero_konqi.png"), c)

    # Gopher (Go)
    c = portrait_bg(px, py, (0.06, 0.22, 0.34), (0.03, 0.10, 0.18), (0.42, 0.88, 1.0))
    for s in (-1.0, 1.0):
        c = shade_sphere(c, px, py, 64 + s * 28, 34, 11, 11, (0.34, 0.78, 0.94), (0.8, 0.98, 1.0), 0.35)
    c = shade_sphere(c, px, py, 64, 72, 34, 42, (0.36, 0.80, 0.96), (0.82, 0.98, 1.0), 0.45)
    c = draw_eyes(c, px, py, 49, 79, 54, 13.5, 13.5)
    c = blend_over(c, (1.0, 1.0, 1.0), alpha_from_sd(sd_rounded_box(px, py, 64, 78, 9, 8, 2.5)))
    c = shade_sphere(c, px, py, 64, 69, 9, 6, (0.28, 0.18, 0.12), (0.7, 0.55, 0.45), 0.65)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "hero_gopher.png"), c)

    # Wilber (GIMP)
    c = portrait_bg(px, py, (0.24, 0.18, 0.08), (0.10, 0.07, 0.04), (1.0, 0.78, 0.26))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.46, 0.38, 0.26), alpha_from_sd(sd_triangle(px, py, 64 + s * 16, 36, 64 + s * 40, 22, 64 + s * 32, 54)))
    c = shade_sphere(c, px, py, 64, 68, 34, 30, (0.48, 0.40, 0.28), (0.98, 0.82, 0.48), 0.35)
    c = draw_eyes(c, px, py, 51, 77, 56, 11.0, 12.0)
    c = shade_sphere(c, px, py, 64, 76, 11, 8, (0.08, 0.06, 0.05), (0.5, 0.45, 0.4), 0.75)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "hero_wilber.png"), c)

    # Beastie (BSD)
    c = portrait_bg(px, py, (0.34, 0.06, 0.10), (0.14, 0.02, 0.04), (1.0, 0.28, 0.36))
    for s in (-1.0, 1.0):
        c = blend_over(c, (1.0, 0.84, 0.26), alpha_from_sd(sd_triangle(px, py, 64 + s * 12, 34, 64 + s * 30, 10, 64 + s * 28, 42)))
    c = shade_sphere(c, px, py, 64, 70, 32, 32, (0.90, 0.16, 0.20), (1.0, 0.58, 0.52), 0.45)
    c = draw_eyes(c, px, py, 52, 76, 56, 8.5, 10.5)
    c = blend_over(c, (1.0, 0.96, 0.92), alpha_from_sd(sd_rounded_box(px, py, 64, 78, 16, 5, 4)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "hero_beastie.png"), c)

    # 11 Enemies & Bosses
    # Telemetry Drone
    c = portrait_bg(px, py, (0.28, 0.06, 0.10), (0.10, 0.02, 0.05), (1.0, 0.30, 0.36))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.22, 0.26, 0.36), alpha_from_sd(sd_rounded_box(px, py, 64 + s * 34, 42, 16, 4.5, 2.0)))
    c = shade_sphere(c, px, py, 64, 64, 30, 24, (0.82, 0.14, 0.22), (1.0, 0.55, 0.35), 0.65)
    c = shade_sphere(c, px, py, 64, 64, 15, 12, (0.06, 0.07, 0.10), (0.8, 0.2, 0.3), 0.3)
    c = shade_sphere(c, px, py, 64, 64, 9, 9, (1.0, 0.36, 0.12), (1.0, 0.9, 0.4), 0.85)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_drone.png"), c)

    # DRM Lock
    c = portrait_bg(px, py, (0.24, 0.08, 0.24), (0.08, 0.03, 0.10), (0.94, 0.40, 0.96))
    sd_sh = np.abs(sd_ellipse(px, py, 64, 48, 22, 26)) - 6.0
    c = blend_over(c, (0.76, 0.82, 0.92), alpha_from_sd(sd_sh) * (py < 66))
    c = blend_over(c, (0.58, 0.18, 0.50), alpha_from_sd(sd_rounded_box(px, py, 64, 78, 30, 26, 9.0)))
    c = blend_over(c, (1.0, 0.82, 0.22), alpha_from_sd(sd_circle(px, py, 64, 74, 8.5)))
    c = blend_over(c, (1.0, 0.82, 0.22), alpha_from_sd(sd_rounded_box(px, py, 64, 86, 4.5, 9.0, 2.0)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_drm_lock.png"), c)

    # Bloatware Cube
    c = portrait_bg(px, py, (0.20, 0.12, 0.26), (0.07, 0.04, 0.12), (0.98, 0.42, 0.26))
    c = blend_over(c, (0.22, 0.24, 0.34), alpha_from_sd(sd_rounded_box(px, py, 64, 68, 34, 34, 8.0)))
    c = blend_over(c, (1.0, 0.32, 0.16), alpha_from_sd(sd_rounded_box(px, py, 64, 58, 26, 12, 4.0)))
    c = blend_over(c, (0.96, 0.20, 0.46), alpha_from_sd(sd_rounded_box(px, py, 64, 84, 22, 6, 3.0)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_bloatware.png"), c)

    # Kernel Ogre
    c = portrait_bg(px, py, (0.30, 0.07, 0.09), (0.10, 0.02, 0.04), (1.0, 0.28, 0.30))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.96, 0.22, 0.18), alpha_from_sd(sd_triangle(px, py, 64 + s * 18, 40, 64 + s * 38, 12, 64 + s * 34, 48)))
    c = shade_sphere(c, px, py, 64, 72, 38, 34, (0.18, 0.16, 0.24), (1.0, 0.32, 0.38), 0.45)
    c = shade_sphere(c, px, py, 64, 86, 14, 14, (1.0, 0.18, 0.26), (1.0, 0.85, 0.4), 0.8)
    c = blend_over(c, (1.0, 0.34, 0.16), alpha_from_sd(sd_rounded_box(px, py, 48, 56, 10, 4.5, 2.0)))
    c = blend_over(c, (1.0, 0.34, 0.16), alpha_from_sd(sd_rounded_box(px, py, 80, 56, 10, 4.5, 2.0)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_kernel_ogre.png"), c)

    # Dirty Wrap (Unpriv & Root)
    for fname, crown in [("enemy_dirty_unpriv", False), ("enemy_dirty_root", True)]:
        glow = (1.0, 0.86, 0.22) if crown else (0.58, 0.96, 0.18)
        c = portrait_bg(px, py, (0.12, 0.24, 0.06), (0.04, 0.10, 0.03), glow)
        c = shade_sphere(c, px, py, 64, 74, 34, 32, (0.48, 0.90, 0.14) if not crown else (0.38, 0.82, 0.18), glow, 0.45)
        if crown:
            c = blend_over(c, (1.0, 0.84, 0.18), alpha_from_sd(sd_triangle(px, py, 40, 44, 48, 18, 58, 44)))
            c = blend_over(c, (1.0, 0.84, 0.18), alpha_from_sd(sd_triangle(px, py, 54, 44, 64, 14, 74, 44)))
            c = blend_over(c, (1.0, 0.84, 0.18), alpha_from_sd(sd_triangle(px, py, 70, 44, 80, 18, 88, 44)))
        c = draw_eyes(c, px, py, 52, 76, 68, 8.5, 9.5, pupil_rgb=(0.98, 0.16, 0.16), sclera_rgb=(0.12, 0.14, 0.10))
        save_png_rgba(os.path.join(PORTRAIT_DIR, f"{fname}.png"), c)

    # Root2Shell Elite
    c = portrait_bg(px, py, (0.30, 0.05, 0.20), (0.10, 0.02, 0.08), (1.0, 0.18, 0.68))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.98, 0.12, 0.56), alpha_from_sd(sd_triangle(px, py, 64 + s * 22, 62, 64 + s * 46, 22, 64 + s * 40, 74)))
    c = shade_sphere(c, px, py, 64, 66, 28, 36, (0.12, 0.10, 0.18), (1.0, 0.24, 0.68), 0.55)
    c = blend_over(c, (1.0, 0.20, 0.66), alpha_from_sd(sd_rounded_box(px, py, 64, 54, 18, 5.5, 3.0)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_root2shell.png"), c)

    # UAF Echo
    c = portrait_bg(px, py, (0.18, 0.08, 0.34), (0.06, 0.03, 0.14), (0.72, 0.36, 1.0))
    c = blend_over(c, (0.68, 0.32, 1.0), alpha_from_sd(sd_triangle(px, py, 64, 16, 28, 66, 100, 66)) * 0.9)
    c = blend_over(c, (0.50, 0.20, 0.92), alpha_from_sd(sd_triangle(px, py, 64, 112, 28, 66, 100, 66)) * 0.85)
    c = shade_sphere(c, px, py, 64, 64, 14, 14, (0.92, 0.78, 1.0), (1.0, 1.0, 1.0), 0.8)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_uaf_echo.png"), c)

    # Boss: Spider Mech
    c = portrait_bg(px, py, (0.36, 0.06, 0.08), (0.12, 0.02, 0.03), (1.0, 0.28, 0.22))
    for s in (-1.0, 1.0):
        for y0, y1 in [(56, 34), (72, 92)]:
            c = blend_over(c, (0.90, 0.18, 0.18), alpha_from_sd(sd_segment(px, py, 64 + s * 22, 66, 64 + s * 46, y0, 6.0)))
            c = blend_over(c, (0.20, 0.22, 0.30), alpha_from_sd(sd_segment(px, py, 64 + s * 46, y0, 64 + s * 54, y1, 5.0)))
    c = shade_sphere(c, px, py, 64, 66, 32, 28, (0.16, 0.16, 0.22), (1.0, 0.32, 0.26), 0.5)
    c = shade_sphere(c, px, py, 64, 64, 15, 11, (1.0, 0.16, 0.22), (1.0, 0.85, 0.4), 0.85)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "boss_spider_mech.png"), c)

    # Boss: DRM Titan
    c = portrait_bg(px, py, (0.28, 0.08, 0.28), (0.10, 0.03, 0.12), (1.0, 0.78, 0.24))
    sd_sh = np.abs(sd_ellipse(px, py, 64, 42, 28, 28)) - 8.5
    c = blend_over(c, (0.84, 0.88, 0.96), alpha_from_sd(sd_sh) * (py < 60))
    c = shade_sphere(c, px, py, 64, 76, 40, 34, (0.50, 0.14, 0.46), (1.0, 0.82, 0.28), 0.45)
    c = shade_sphere(c, px, py, 64, 74, 18, 18, (1.0, 0.18, 0.32), (1.0, 0.90, 0.45), 0.8)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "boss_drm_titan.png"), c)

    # Boss: Root2Shell Overlord
    c = portrait_bg(px, py, (0.38, 0.04, 0.24), (0.12, 0.02, 0.08), (1.0, 0.20, 0.72))
    for s in (-1.0, 1.0):
        c = blend_over(c, (1.0, 0.14, 0.58), alpha_from_sd(sd_triangle(px, py, 64 + s * 18, 52, 64 + s * 52, 12, 64 + s * 44, 68)))
        c = blend_over(c, (1.0, 0.72, 0.18), alpha_from_sd(sd_triangle(px, py, 64 + s * 16, 86, 64 + s * 42, 68, 64 + s * 36, 98)))
    c = shade_sphere(c, px, py, 64, 66, 30, 38, (0.12, 0.08, 0.18), (1.0, 0.28, 0.74), 0.55)
    c = blend_over(c, (1.0, 0.20, 0.72), alpha_from_sd(sd_rounded_box(px, py, 64, 56, 22, 8.0, 4.0)))
    c = blend_over(c, (1.0, 0.96, 1.0), alpha_from_sd(sd_rounded_box(px, py, 64, 56, 14, 3.0, 2.0)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "boss_root2shell.png"), c)

    # ---- 10 New Unique Enemy & Boss Portraits ----
    # Fork Bomb Imp
    c = portrait_bg(px, py, (0.34, 0.10, 0.06), (0.12, 0.03, 0.02), (1.0, 0.56, 0.14))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.96, 0.88, 0.68), alpha_from_sd(sd_triangle(px, py, 64 + s * 16, 48, 64 + s * 42, 14, 64 + s * 32, 54)))
        c = blend_over(c, (0.96, 0.88, 0.68), alpha_from_sd(sd_triangle(px, py, 64 + s * 22, 42, 64 + s * 18, 16, 64 + s * 30, 44)))
    c = shade_sphere(c, px, py, 64, 66, 28, 26, (0.94, 0.28, 0.12), (1.0, 0.72, 0.28), 0.55)
    c = shade_sphere(c, px, py, 64, 92, 16, 16, (0.14, 0.11, 0.13), (1.0, 0.62, 0.14), 0.45)
    c = blend_over(c, (1.0, 0.72, 0.16), alpha_from_sd(sd_circle(px, py, 52, 62, 6.5)))
    c = blend_over(c, (1.0, 0.72, 0.16), alpha_from_sd(sd_circle(px, py, 76, 62, 6.5)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_fork_bomb.png"), c)

    # Crypto Miner Rig
    c = portrait_bg(px, py, (0.28, 0.18, 0.06), (0.10, 0.06, 0.02), (1.0, 0.72, 0.14))
    c = blend_over(c, (0.16, 0.18, 0.24), alpha_from_sd(sd_rounded_box(px, py, 64, 66, 38, 30, 8.0)))
    c = blend_over(c, (0.86, 0.48, 0.20), alpha_from_sd(sd_rounded_box(px, py, 64, 34, 24, 6.0, 3.0)))
    for fx, r in [(38, 11.0), (64, 14.0), (90, 11.0)]:
        c = blend_over(c, (1.0, 0.72, 0.12), alpha_from_sd(np.abs(sd_circle(px, py, fx, 68, r)) - 2.6))
        c = blend_over(c, (1.0, 0.86, 0.36), alpha_from_sd(sd_circle(px, py, fx, 68, 4.5)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_crypto_miner.png"), c)

    # Ransomware Warden
    c = portrait_bg(px, py, (0.24, 0.16, 0.06), (0.08, 0.05, 0.02), (1.0, 0.80, 0.20))
    c = blend_over(c, (0.98, 0.78, 0.18), alpha_from_sd(np.abs(sd_circle(px, py, 64, 48, 34.0)) - 5.0))
    c = shade_sphere(c, px, py, 64, 68, 28, 36, (0.10, 0.09, 0.16), (1.0, 0.80, 0.22), 0.55)
    c = blend_over(c, (1.0, 0.66, 0.14), alpha_from_sd(sd_rounded_box(px, py, 64, 54, 18, 5.5, 2.5)))
    c = blend_over(c, (1.0, 0.82, 0.22), alpha_from_sd(sd_circle(px, py, 64, 82, 7.5)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_ransomware.png"), c)

    # Packet Siphon Leech
    c = portrait_bg(px, py, (0.14, 0.10, 0.34), (0.05, 0.03, 0.14), (0.64, 0.28, 1.0))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.20, 0.22, 0.66), alpha_from_sd(sd_triangle(px, py, 64 + s * 10, 44, 64 + s * 52, 68, 64 + s * 18, 86)))
        c = blend_over(c, (0.18, 0.94, 1.0), alpha_from_sd(sd_segment(px, py, 64 + s * 16, 62, 64 + s * 46, 68, 2.2)))
    c = shade_sphere(c, px, py, 64, 62, 20, 28, (0.22, 0.24, 0.72), (0.72, 0.36, 1.0), 0.65)
    c = shade_sphere(c, px, py, 64, 52, 9, 9, (0.20, 0.96, 1.0), (1.0, 1.0, 1.0), 0.85)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_packet_siphon.png"), c)

    # Zero-Day Specter
    c = portrait_bg(px, py, (0.06, 0.20, 0.28), (0.02, 0.08, 0.12), (0.18, 0.96, 1.0))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.72, 0.86, 0.96), alpha_from_sd(sd_triangle(px, py, 64 + s * 22, 46, 64 + s * 52, 24, 64 + s * 42, 82)))
    c = blend_over(c, (0.10, 0.14, 0.22), alpha_from_sd(sd_triangle(px, py, 64, 18, 36, 68, 92, 68)))
    c = blend_over(c, (0.10, 0.14, 0.22), alpha_from_sd(sd_triangle(px, py, 64, 108, 36, 68, 92, 68)))
    c = blend_over(c, (0.16, 0.98, 1.0), alpha_from_sd(sd_rounded_box(px, py, 52, 54, 10, 3.5, 1.5)))
    c = blend_over(c, (0.16, 0.98, 1.0), alpha_from_sd(sd_rounded_box(px, py, 76, 60, 10, 3.5, 1.5)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_zero_day.png"), c)

    # Botnet Hive Node
    c = portrait_bg(px, py, (0.28, 0.08, 0.16), (0.10, 0.03, 0.06), (1.0, 0.30, 0.44))
    c = blend_over(c, (0.64, 0.74, 0.88), alpha_from_sd(sd_segment(px, py, 64, 52, 64, 24, 3.2)))
    c = shade_sphere(c, px, py, 64, 24, 7, 7, (1.0, 0.28, 0.44), (1.0, 0.85, 0.8), 0.85)
    c = shade_sphere(c, px, py, 64, 68, 42, 18, (0.20, 0.24, 0.32), (1.0, 0.30, 0.44), 0.65)
    c = blend_over(c, (1.0, 0.30, 0.44), alpha_from_sd(sd_rounded_box(px, py, 64, 68, 38, 4.0, 2.0)))
    for px0 in (42, 64, 86):
        c = shade_sphere(c, px, py, px0, 88, 7, 7, (1.0, 0.32, 0.46), (1.0, 0.9, 0.8), 0.6)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_botnet_hive.png"), c)

    # Buffer Overflow Ram
    c = portrait_bg(px, py, (0.34, 0.08, 0.08), (0.12, 0.02, 0.03), (1.0, 0.42, 0.12))
    for s in (-1.0, 1.0):
        c = blend_over(c, (0.86, 0.90, 0.96), alpha_from_sd(sd_triangle(px, py, 64 + s * 22, 60, 64 + s * 52, 34, 64 + s * 40, 82)))
    c = blend_over(c, (0.78, 0.14, 0.18), alpha_from_sd(sd_rounded_box(px, py, 64, 66, 32, 28, 9.0)))
    c = blend_over(c, (0.14, 0.15, 0.20), alpha_from_sd(sd_rounded_box(px, py, 64, 76, 26, 14, 5.0)))
    c = blend_over(c, (1.0, 0.48, 0.10), alpha_from_sd(sd_rounded_box(px, py, 64, 74, 18, 5.0, 2.5)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_buffer_ram.png"), c)

    # DNS Poison Spore
    c = portrait_bg(px, py, (0.14, 0.10, 0.28), (0.04, 0.04, 0.12), (0.44, 1.0, 0.20))
    for rx in (44, 56, 72, 84):
        c = blend_over(c, (0.14, 0.16, 0.26), alpha_from_sd(sd_segment(px, py, rx, 76, rx + (rx - 64) * 0.2, 108, 3.0)))
    c = shade_sphere(c, px, py, 64, 56, 34, 26, (0.18, 0.14, 0.40), (0.44, 1.0, 0.22), 0.55)
    for sx, sy, sr in [(46, 46, 6), (64, 38, 7), (82, 48, 6), (64, 62, 8)]:
        c = shade_sphere(c, px, py, sx, sy, sr, sr, (0.44, 1.0, 0.20), (0.9, 1.0, 0.7), 0.75)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "enemy_dns_spore.png"), c)

    # Boss: Kernel Vortex
    c = portrait_bg(px, py, (0.36, 0.05, 0.14), (0.12, 0.02, 0.05), (1.0, 0.22, 0.38))
    c = blend_over(c, (1.0, 0.80, 0.24), alpha_from_sd(np.abs(sd_ellipse(px, py, 64, 64, 48, 22)) - 4.5))
    c = blend_over(c, (0.18, 0.18, 0.26), alpha_from_sd(np.abs(sd_ellipse(px, py, 64, 64, 22, 48)) - 4.5))
    c = shade_sphere(c, px, py, 64, 64, 22, 22, (1.0, 0.18, 0.34), (1.0, 0.88, 0.42), 0.9)
    save_png_rgba(os.path.join(PORTRAIT_DIR, "boss_kernel_vortex.png"), c)

    # Boss: Cloud Hydra
    c = portrait_bg(px, py, (0.06, 0.22, 0.32), (0.02, 0.08, 0.14), (0.22, 0.96, 1.0))
    for hx, hy, r in [(30, 52, 16), (98, 52, 16), (64, 34, 20)]:
        c = blend_over(c, (0.12, 0.18, 0.26), alpha_from_sd(sd_segment(px, py, 64, 92, hx, hy + 10, 7.0)))
        c = shade_sphere(c, px, py, hx, hy, r, r * 0.78, (0.14, 0.34, 0.50), (0.24, 0.98, 1.0), 0.65)
        c = blend_over(c, (0.22, 0.98, 1.0), alpha_from_sd(sd_rounded_box(px, py, hx, hy, r * 0.6, 3.5, 1.8)))
    c = blend_over(c, (0.12, 0.24, 0.36), alpha_from_sd(sd_rounded_box(px, py, 64, 94, 30, 16, 6.0)))
    save_png_rgba(os.path.join(PORTRAIT_DIR, "boss_cloud_hydra.png"), c)


def generate_icons():
    """Generate 9 crisp anti-aliased vector-style icon PNGs replacing all ASCII menu symbols."""
    icons_dir = os.path.join(REPO_ROOT, "assets/ui/icons")
    os.makedirs(icons_dir, exist_ok=True)
    w, h = 64, 64
    px, py = make_grid(w, h)

    # 1. chevron_left.png
    c = np.zeros((h, w, 4), dtype=np.float32)
    sd = np.minimum(sd_segment(px, py, 40, 12, 20, 32, 4.8), sd_segment(px, py, 20, 32, 40, 52, 4.8))
    c = blend_over(c, (0.94, 0.97, 1.0), alpha_from_sd(sd, 1.0))
    save_png_rgba(os.path.join(icons_dir, "chevron_left.png"), c)

    # 2. chevron_right.png
    c = np.zeros((h, w, 4), dtype=np.float32)
    sd = np.minimum(sd_segment(px, py, 24, 12, 44, 32, 4.8), sd_segment(px, py, 44, 32, 24, 52, 4.8))
    c = blend_over(c, (0.94, 0.97, 1.0), alpha_from_sd(sd, 1.0))
    save_png_rgba(os.path.join(icons_dir, "chevron_right.png"), c)

    # 3. arrow_forward.png
    c = np.zeros((h, w, 4), dtype=np.float32)
    sd = np.minimum(
        sd_segment(px, py, 12, 32, 46, 32, 4.6),
        np.minimum(sd_segment(px, py, 32, 16, 49, 32, 4.6), sd_segment(px, py, 32, 48, 49, 32, 4.6)),
    )
    c = blend_over(c, (0.96, 0.99, 1.0), alpha_from_sd(sd, 1.0))
    save_png_rgba(os.path.join(icons_dir, "arrow_forward.png"), c)

    # 4. star_filled.png
    c = np.zeros((h, w, 4), dtype=np.float32)
    sd_s = sd_star(px, py, 32, 32, 26.0, 11.5, 5)
    c = blend_over(c, (0.58, 0.36, 0.04), alpha_from_sd(sd_s - 2.0, 1.0) * 0.9)
    grad = np.clip((58.0 - py) / 52.0, 0.0, 1.0)[..., None]
    col = np.asarray((1.0, 0.92, 0.34))[None, None, :] * grad + np.asarray((0.96, 0.64, 0.10))[None, None, :] * (1.0 - grad)
    c = blend_over(c, col, alpha_from_sd(sd_s, 1.0))
    save_png_rgba(os.path.join(icons_dir, "star_filled.png"), c)

    # 5. star_empty.png
    c = np.zeros((h, w, 4), dtype=np.float32)
    sd_s = sd_star(px, py, 32, 32, 24.0, 10.5, 5)
    c = blend_over(c, (0.28, 0.34, 0.44), alpha_from_sd(sd_s, 1.0) * 0.65)
    c = blend_over(c, (0.14, 0.18, 0.26), alpha_from_sd(sd_s + 3.0, 1.0) * 0.85)
    save_png_rgba(os.path.join(icons_dir, "star_empty.png"), c)

    # 6. shield_break.png (cracked amber-red shield!)
    c = np.zeros((h, w, 4), dtype=np.float32)
    sd_sh = np.minimum(
        sd_rounded_box(px, py, 32, 24, 18, 13, 5.0),
        sd_triangle(px, py, 14, 30, 50, 30, 32, 56),
    )
    c = blend_over(c, (0.98, 0.26, 0.22), alpha_from_sd(sd_sh, 1.0))
    c = blend_over(c, (1.0, 0.72, 0.18), alpha_from_sd(sd_sh + 4.5, 1.0))
    # Jagged crack line through center
    crack = np.minimum(
        sd_segment(px, py, 34, 10, 27, 27, 2.8),
        np.minimum(sd_segment(px, py, 27, 27, 37, 34, 2.8), sd_segment(px, py, 37, 34, 29, 54, 2.8)),
    )
    c = blend_over(c, (0.08, 0.04, 0.06), alpha_from_sd(crack, 0.9))
    save_png_rgba(os.path.join(icons_dir, "shield_break.png"), c)

    # 7. icon_hp.png (clean emerald heart)
    c = np.zeros((h, w, 4), dtype=np.float32)
    sd_h = np.minimum(
        np.minimum(sd_circle(px, py, 22, 24, 12.5), sd_circle(px, py, 42, 24, 12.5)),
        sd_triangle(px, py, 10, 27, 54, 27, 32, 54),
    )
    c = blend_over(c, (0.24, 0.92, 0.56), alpha_from_sd(sd_h, 1.0))
    save_png_rgba(os.path.join(icons_dir, "icon_hp.png"), c)

    # 8. icon_atk.png (crisp crimson-orange blade)
    c = np.zeros((h, w, 4), dtype=np.float32)
    blade = np.minimum(
        sd_segment(px, py, 16, 48, 46, 18, 5.2),
        sd_triangle(px, py, 40, 14, 52, 12, 50, 24),
    )
    guard = sd_segment(px, py, 16, 36, 28, 48, 3.6)
    c = blend_over(c, (1.0, 0.42, 0.28), alpha_from_sd(blade, 1.0))
    c = blend_over(c, (1.0, 0.84, 0.30), alpha_from_sd(guard, 1.0))
    save_png_rgba(os.path.join(icons_dir, "icon_atk.png"), c)

    # 9. icon_spd.png (cyan double speed chevron)
    c = np.zeros((h, w, 4), dtype=np.float32)
    s1 = np.minimum(sd_segment(px, py, 14, 16, 28, 32, 4.2), sd_segment(px, py, 28, 32, 14, 48, 4.2))
    s2 = np.minimum(sd_segment(px, py, 32, 16, 46, 32, 4.2), sd_segment(px, py, 46, 32, 32, 48, 4.2))
    c = blend_over(c, (0.28, 0.88, 1.0), alpha_from_sd(np.minimum(s1, s2), 1.0))
    save_png_rgba(os.path.join(icons_dir, "icon_spd.png"), c)

    # 10. icon_bomb.png (tactical glowing fork-bomb icon)
    c = np.zeros((h, w, 4), dtype=np.float32)
    body = sd_circle(px, py, 30, 36, 17.5)
    cap = sd_rounded_box(px, py, 30, 17, 6.5, 4.5, 2.0)
    fuse = sd_segment(px, py, 32, 14, 46, 8, 2.6)
    spark = sd_star(px, py, 48, 9, 8.5, 3.6, points=6)
    c = blend_over(c, (0.14, 0.16, 0.24), alpha_from_sd(np.minimum(body, cap), 1.0))
    c = blend_over(c, (1.0, 0.56, 0.14), alpha_from_sd(fuse, 1.0))
    c = blend_over(c, (1.0, 0.88, 0.30), alpha_from_sd(spark, 1.0))
    hi = np.clip(1.0 - sd_circle(px, py, 24, 30, 7.0) / 10.0, 0.0, 1.0) * alpha_from_sd(body, 1.0)
    c = blend_over(c, (1.0, 0.68, 0.32), hi * 0.55)
    # Branching fork glyph inside bomb core
    stem = sd_segment(px, py, 30, 44, 30, 34, 2.3)
    arm_l = sd_segment(px, py, 30, 35, 21, 28, 2.2)
    arm_r = sd_segment(px, py, 30, 35, 39, 28, 2.2)
    c = blend_over(c, (1.0, 0.90, 0.42), alpha_from_sd(np.minimum(stem, np.minimum(arm_l, arm_r)), 0.9))
    save_png_rgba(os.path.join(icons_dir, "icon_bomb.png"), c)


def _perk_canvas(px, py, top_rgb, bot_rgb, glow_rgb, border_rgb):
    h, w = px.shape
    c = np.zeros((h, w, 4), dtype=np.float32)
    badge = sd_rounded_box(px, py, 64, 64, 58, 58, 24)
    inner = sd_rounded_box(px, py, 64, 64, 51, 51, 19)
    t = np.clip(py / float(h), 0.0, 1.0)[..., None]
    bg = np.asarray(top_rgb, dtype=np.float32) * (1.0 - t) + np.asarray(bot_rgb, dtype=np.float32) * t
    rad = np.hypot(px - 64.0, py - 58.0) / 56.0
    halo = np.clip(1.0 - rad, 0.0, 1.0)[..., None] ** 1.6
    bg = np.clip(bg + np.asarray(glow_rgb, dtype=np.float32) * halo * 0.45, 0.0, 1.0)
    c = blend_over(c, border_rgb, alpha_from_sd(badge, 1.4))
    c = blend_over(c, bg, alpha_from_sd(inner, 1.3))
    gloss = np.clip((52.0 - py) / 48.0, 0.0, 1.0) * alpha_from_sd(inner, 1.3) * 0.16
    c = blend_over(c, (1.0, 1.0, 1.0), gloss)
    return c


def generate_perk_badges():
    perks_dir = os.path.join(REPO_ROOT, "assets/ui/perks")
    os.makedirs(perks_dir, exist_ok=True)
    w = h = 128
    px, py = make_grid(w, h)

    # 1. Ricochet Shots (bouncing energy trajectory)
    c = _perk_canvas(px, py, (0.08, 0.28, 0.56), (0.03, 0.10, 0.24), (0.28, 0.86, 1.0), (0.48, 0.90, 1.0))
    path = np.minimum(sd_segment(px, py, 24, 92, 64, 34, 5.5), sd_segment(px, py, 64, 34, 102, 74, 5.5))
    c = blend_over(c, (0.36, 0.94, 1.0), alpha_from_sd(path, 1.2))
    c = blend_over(c, (1.0, 0.95, 0.50), alpha_from_sd(sd_circle(px, py, 64, 34, 11.0), 1.2))
    c = blend_over(c, (1.0, 1.0, 1.0), alpha_from_sd(sd_circle(px, py, 102, 74, 8.5), 1.1))
    save_png_rgba(os.path.join(perks_dir, "perk_ricochet.png"), c)

    # 2. Cryo Rounds (6-point ice crystal snowflake)
    c = _perk_canvas(px, py, (0.08, 0.34, 0.48), (0.03, 0.12, 0.24), (0.44, 0.96, 1.0), (0.64, 0.96, 1.0))
    d = sd_circle(px, py, 64, 64, 10.0)
    for k in range(6):
        a = k * (math.tau / 6.0)
        ex, ey = 64 + math.cos(a) * 40, 64 + math.sin(a) * 40
        d = np.minimum(d, sd_segment(px, py, 64, 64, ex, ey, 4.2))
        mx, my = 64 + math.cos(a) * 26, 64 + math.sin(a) * 26
        for da in (-0.65, 0.65):
            bx, by = mx + math.cos(a + da) * 14, my + math.sin(a + da) * 14
            d = np.minimum(d, sd_segment(px, py, mx, my, bx, by, 3.2))
    c = blend_over(c, (0.88, 0.98, 1.0), alpha_from_sd(d, 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_cryo.png"), c)

    # 3. Orbit Drones (central ring + 2 glowing drones)
    c = _perk_canvas(px, py, (0.24, 0.12, 0.48), (0.10, 0.05, 0.22), (0.78, 0.46, 1.0), (0.84, 0.62, 1.0))
    ring = np.abs(sd_ellipse(px, py, 64, 64, 38, 22)) - 3.2
    c = blend_over(c, (0.72, 0.56, 1.0), alpha_from_sd(ring, 1.2))
    c = blend_over(c, (0.34, 0.94, 1.0), alpha_from_sd(sd_circle(px, py, 64, 64, 12.0), 1.2))
    c = blend_over(c, (1.0, 0.88, 0.34), alpha_from_sd(sd_circle(px, py, 29, 54, 10.0), 1.2))
    c = blend_over(c, (1.0, 0.88, 0.34), alpha_from_sd(sd_circle(px, py, 99, 74, 10.0), 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_orbit_drones.png"), c)

    # 4. Explosive Crits (multi-spike supernova blast)
    c = _perk_canvas(px, py, (0.48, 0.12, 0.08), (0.20, 0.05, 0.04), (1.0, 0.52, 0.18), (1.0, 0.70, 0.32))
    outer = sd_star(px, py, 64, 64, 46, 20, points=8)
    inner = sd_star(px, py, 64, 64, 28, 12, points=8, rot=0.2)
    c = blend_over(c, (1.0, 0.42, 0.14), alpha_from_sd(outer, 1.3))
    c = blend_over(c, (1.0, 0.92, 0.36), alpha_from_sd(inner, 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_explosive_crits.png"), c)

    # 5. Giant Tux Squad (heroic crown + giant silhouette)
    c = _perk_canvas(px, py, (0.08, 0.36, 0.20), (0.04, 0.15, 0.09), (0.36, 0.96, 0.54), (0.52, 0.96, 0.66))
    body = sd_ellipse(px, py, 64, 78, 28, 26)
    head = sd_circle(px, py, 64, 48, 20)
    belly = sd_ellipse(px, py, 64, 80, 17, 19)
    beak = sd_triangle(px, py, 54, 52, 74, 52, 64, 62)
    c = blend_over(c, (0.09, 0.12, 0.18), alpha_from_sd(np.minimum(body, head), 1.3))
    c = blend_over(c, (0.96, 0.98, 1.0), alpha_from_sd(belly, 1.2))
    c = blend_over(c, (1.0, 0.74, 0.18), alpha_from_sd(beak, 1.2))
    c = blend_over(c, (1.0, 0.90, 0.32), alpha_from_sd(sd_segment(px, py, 86, 30, 104, 30, 4.0), 1.1))
    c = blend_over(c, (1.0, 0.90, 0.32), alpha_from_sd(sd_segment(px, py, 95, 21, 95, 39, 4.0), 1.1))
    save_png_rgba(os.path.join(perks_dir, "perk_giant_tux.png"), c)

    # 6. Chain Lightning (jagged twin lightning bolt)
    c = _perk_canvas(px, py, (0.44, 0.30, 0.06), (0.18, 0.11, 0.03), (1.0, 0.88, 0.24), (1.0, 0.86, 0.36))
    bolt = np.minimum(
        sd_segment(px, py, 76, 22, 46, 62, 7.5),
        np.minimum(sd_segment(px, py, 46, 62, 78, 62, 6.8), sd_segment(px, py, 78, 62, 48, 106, 7.2)),
    )
    c = blend_over(c, (1.0, 0.96, 0.56), alpha_from_sd(bolt, 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_chain_lightning.png"), c)

    # 7. Rapid Overclock (triple ascending speed chevrons)
    c = _perk_canvas(px, py, (0.44, 0.09, 0.30), (0.18, 0.04, 0.14), (1.0, 0.42, 0.82), (1.0, 0.56, 0.86))
    d = np.full_like(px, 1e6, dtype=np.float32)
    for cy in (42, 64, 86):
        ch = np.minimum(sd_segment(px, py, 34, cy + 12, 64, cy - 10, 5.8), sd_segment(px, py, 64, cy - 10, 94, cy + 12, 5.8))
        d = np.minimum(d, ch)
    c = blend_over(c, (1.0, 0.86, 0.96), alpha_from_sd(d, 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_rapid_overclock.png"), c)

    # 8. Vampire Shield (shield + glowing heart)
    c = _perk_canvas(px, py, (0.08, 0.28, 0.36), (0.04, 0.11, 0.18), (0.28, 0.94, 0.82), (0.42, 0.92, 0.86))
    sh = np.minimum(sd_rounded_box(px, py, 64, 54, 30, 26, 8), sd_triangle(px, py, 32, 66, 96, 66, 64, 104))
    c = blend_over(c, (0.18, 0.78, 0.86), alpha_from_sd(sh, 1.3))
    heart = np.minimum(
        np.minimum(sd_circle(px, py, 56, 58, 10.5), sd_circle(px, py, 72, 58, 10.5)),
        sd_triangle(px, py, 46, 61, 82, 61, 64, 84),
    )
    c = blend_over(c, (1.0, 0.32, 0.48), alpha_from_sd(heart, 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_vampire_shield.png"), c)

    # 9. Fork Bomb Cluster (glowing cluster bomb splitting outward)
    c = _perk_canvas(px, py, (0.46, 0.18, 0.06), (0.20, 0.07, 0.03), (1.0, 0.56, 0.18), (1.0, 0.74, 0.28))
    core = sd_circle(px, py, 64, 68, 22.0)
    c = blend_over(c, (0.14, 0.16, 0.24), alpha_from_sd(core, 1.3))
    for cx, cy in ((32, 36), (96, 36), (32, 96), (96, 96)):
        c = blend_over(c, (1.0, 0.58, 0.16), alpha_from_sd(sd_segment(px, py, 64, 68, cx, cy, 3.6), 1.1))
        c = blend_over(c, (1.0, 0.90, 0.34), alpha_from_sd(sd_circle(px, py, cx, cy, 9.5), 1.2))
    c = blend_over(c, (1.0, 0.92, 0.44), alpha_from_sd(sd_circle(px, py, 64, 68, 9.0), 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_fork_bomb.png"), c)

    # 10. Piercing Optics (crosshair beam slicing through 3 rings)
    c = _perk_canvas(px, py, (0.12, 0.24, 0.48), (0.04, 0.10, 0.22), (0.98, 0.88, 0.32), (0.98, 0.84, 0.36))
    for rx in (38, 64, 90):
        ring = np.abs(sd_ellipse(px, py, rx, 64, 11, 28)) - 3.6
        c = blend_over(c, (0.48, 0.92, 1.0), alpha_from_sd(ring, 1.2))
    beam = sd_segment(px, py, 16, 64, 112, 64, 5.2)
    c = blend_over(c, (1.0, 0.94, 0.42), alpha_from_sd(beam, 1.2))
    save_png_rgba(os.path.join(perks_dir, "perk_piercing_optics.png"), c)

    # 11. Aegis Capacitor (thick glowing sapphire hex dome shield)
    c = _perk_canvas(px, py, (0.06, 0.20, 0.46), (0.03, 0.08, 0.22), (0.30, 0.82, 1.0), (0.48, 0.92, 1.0))
    sh = np.minimum(sd_rounded_box(px, py, 64, 54, 34, 28, 10), sd_triangle(px, py, 28, 66, 100, 66, 64, 106))
    c = blend_over(c, (0.36, 0.88, 1.0), alpha_from_sd(sh, 1.3))
    inner_sh = np.minimum(sd_rounded_box(px, py, 64, 55, 22, 18, 6), sd_triangle(px, py, 40, 63, 88, 63, 64, 92))
    c = blend_over(c, (0.08, 0.30, 0.60), alpha_from_sd(inner_sh, 1.2))
    c = blend_over(c, (1.0, 0.96, 0.56), alpha_from_sd(sd_star(px, py, 64, 60, 14, 6, points=4), 1.1))
    save_png_rgba(os.path.join(perks_dir, "perk_aegis_shield.png"), c)

    # 12. Overdrive Magnet (golden starburst magnet core)
    c = _perk_canvas(px, py, (0.36, 0.20, 0.06), (0.14, 0.08, 0.03), (1.0, 0.82, 0.24), (1.0, 0.88, 0.38))
    u_arc = np.abs(sd_circle(px, py, 64, 56, 26.0)) - 9.0
    u_arc = np.where(py >= 56, u_arc, 1e6)
    leg_l = sd_segment(px, py, 38, 32, 38, 56, 9.0)
    leg_r = sd_segment(px, py, 90, 32, 90, 56, 9.0)
    mag = np.minimum(u_arc, np.minimum(leg_l, leg_r))
    c = blend_over(c, (1.0, 0.36, 0.36), alpha_from_sd(mag, 1.2))
    c = blend_over(c, (0.90, 0.94, 1.0), alpha_from_sd(sd_rounded_box(px, py, 38, 32, 9.5, 7.0, 2.0), 1.1))
    c = blend_over(c, (0.90, 0.94, 1.0), alpha_from_sd(sd_rounded_box(px, py, 90, 32, 9.5, 7.0, 2.0), 1.1))
    c = blend_over(c, (1.0, 0.92, 0.34), alpha_from_sd(sd_star(px, py, 64, 48, 12, 5, points=5), 1.1))
    save_png_rgba(os.path.join(perks_dir, "perk_overdrive_magnet.png"), c)


def generate_weapon_portraits():
    """Generate 6 crisp 128x128 RGBA painted weapon portraits for HUD badge, showcase card, and post-stage strip."""
    os.makedirs(WEAPONS_DIR, exist_ok=True)
    w = h = 128
    px, py = make_grid(w, h)

    # 1. ping Pistol (cyan precision sidearm with sonar pulse ring)
    c = _perk_canvas(px, py, (0.06, 0.22, 0.36), (0.03, 0.09, 0.16), (0.28, 0.88, 1.0), (0.44, 0.88, 1.0))
    slide = sd_rounded_box(px, py, 60, 50, 32, 11, 5)
    barrel = sd_rounded_box(px, py, 94, 48, 12, 5.5, 2.5)
    grip = sd_segment(px, py, 44, 58, 36, 94, 8.5)
    c = blend_over(c, (0.14, 0.18, 0.26), alpha_from_sd(grip, 1.2))
    c = blend_over(c, (0.22, 0.32, 0.44), alpha_from_sd(np.minimum(slide, barrel), 1.2))
    c = blend_over(c, (0.36, 0.96, 1.0), alpha_from_sd(sd_rounded_box(px, py, 60, 48, 22, 3.2, 1.5), 1.0))
    c = blend_over(c, (0.62, 0.98, 1.0), alpha_from_sd(np.abs(sd_circle(px, py, 106, 48, 8.5)) - 2.0, 1.0))
    save_png_rgba(os.path.join(WEAPONS_DIR, "weapon_ping_pistol.png"), c)

    # 2. sh Blaster (amber-gold twin-rail energy carbine)
    c = _perk_canvas(px, py, (0.10, 0.24, 0.30), (0.04, 0.10, 0.14), (0.36, 0.94, 0.72), (0.48, 0.92, 0.76))
    body = sd_rounded_box(px, py, 56, 56, 30, 12, 5)
    stock = sd_segment(px, py, 18, 66, 38, 56, 7.5)
    grip = sd_segment(px, py, 48, 64, 42, 96, 7.5)
    rail_t = sd_rounded_box(px, py, 88, 48, 20, 4.2, 2.0)
    rail_b = sd_rounded_box(px, py, 88, 62, 18, 4.2, 2.0)
    c = blend_over(c, (0.16, 0.20, 0.26), alpha_from_sd(np.minimum(stock, grip), 1.2))
    c = blend_over(c, (0.24, 0.34, 0.42), alpha_from_sd(np.minimum(body, np.minimum(rail_t, rail_b)), 1.2))
    c = blend_over(c, (0.38, 0.98, 0.70), alpha_from_sd(sd_rounded_box(px, py, 68, 55, 24, 3.6, 1.5), 1.0))
    c = blend_over(c, (0.98, 0.92, 0.42), alpha_from_sd(sd_circle(px, py, 108, 55, 6.5), 1.0))
    save_png_rgba(os.path.join(WEAPONS_DIR, "weapon_sh_blaster.png"), c)

    # 3. grep Spread (orange-gold wide scatter shotgun with triple cones)
    c = _perk_canvas(px, py, (0.34, 0.16, 0.06), (0.14, 0.06, 0.03), (1.0, 0.62, 0.18), (1.0, 0.72, 0.30))
    stock = sd_segment(px, py, 18, 74, 42, 60, 8.5)
    rec = sd_rounded_box(px, py, 56, 58, 26, 13, 5)
    muzzle = sd_rounded_box(px, py, 88, 56, 18, 10, 4)
    c = blend_over(c, (0.26, 0.18, 0.14), alpha_from_sd(stock, 1.2))
    c = blend_over(c, (0.24, 0.26, 0.32), alpha_from_sd(np.minimum(rec, muzzle), 1.2))
    for dy in (-14, 0, 14):
        c = blend_over(c, (1.0, 0.78, 0.24), alpha_from_sd(sd_segment(px, py, 98, 56, 114, 56 + dy, 3.0), 1.0))
    c = blend_over(c, (1.0, 0.56, 0.18), alpha_from_sd(sd_rounded_box(px, py, 64, 58, 16, 4.0, 2.0), 1.0))
    save_png_rgba(os.path.join(WEAPONS_DIR, "weapon_grep_spread.png"), c)

    # 4. gcc Railgun (sleek electric-blue sniper railgun with bright beam)
    c = _perk_canvas(px, py, (0.08, 0.18, 0.42), (0.03, 0.07, 0.18), (0.36, 0.86, 1.0), (0.58, 0.90, 1.0))
    stock = sd_segment(px, py, 14, 70, 38, 60, 7.0)
    core = sd_rounded_box(px, py, 50, 58, 22, 11, 4.5)
    rail_u = sd_rounded_box(px, py, 84, 50, 28, 3.6, 1.8)
    rail_l = sd_rounded_box(px, py, 84, 65, 28, 3.6, 1.8)
    scope = sd_rounded_box(px, py, 52, 42, 14, 5.0, 2.5)
    c = blend_over(c, (0.16, 0.20, 0.28), alpha_from_sd(np.minimum(stock, core), 1.2))
    c = blend_over(c, (0.28, 0.40, 0.54), alpha_from_sd(np.minimum(scope, np.minimum(rail_u, rail_l)), 1.2))
    c = blend_over(c, (0.48, 0.96, 1.0), alpha_from_sd(sd_segment(px, py, 52, 57.5, 114, 57.5, 3.2), 1.0))
    c = blend_over(c, (1.0, 0.96, 0.56), alpha_from_sd(sd_circle(px, py, 112, 57.5, 5.5), 1.0))
    save_png_rgba(os.path.join(WEAPONS_DIR, "weapon_gcc_railgun.png"), c)

    # 5. systemd Minigun (crimson-amber rotary gatling cannon)
    c = _perk_canvas(px, py, (0.34, 0.10, 0.14), (0.14, 0.04, 0.06), (1.0, 0.48, 0.22), (1.0, 0.60, 0.34))
    drum = sd_circle(px, py, 44, 78, 17.5)
    body = sd_rounded_box(px, py, 46, 54, 24, 15, 6)
    barrels = np.minimum(
        sd_rounded_box(px, py, 88, 44, 26, 3.4, 1.6),
        np.minimum(sd_rounded_box(px, py, 88, 54, 28, 3.6, 1.6), sd_rounded_box(px, py, 88, 64, 26, 3.4, 1.6)),
    )
    clamp = sd_rounded_box(px, py, 94, 54, 5.0, 14.5, 2.0)
    c = blend_over(c, (0.20, 0.20, 0.26), alpha_from_sd(np.minimum(drum, body), 1.2))
    c = blend_over(c, (0.36, 0.38, 0.46), alpha_from_sd(np.minimum(barrels, clamp), 1.2))
    c = blend_over(c, (1.0, 0.66, 0.20), alpha_from_sd(sd_circle(px, py, 44, 78, 8.0), 1.0))
    c = blend_over(c, (1.0, 0.36, 0.24), alpha_from_sd(sd_rounded_box(px, py, 46, 52, 12, 4.0, 2.0), 1.0))
    save_png_rgba(os.path.join(WEAPONS_DIR, "weapon_systemd_minigun.png"), c)

    # 6. rm -rf Plasma (violet-magenta heavy singularity cannon)
    c = _perk_canvas(px, py, (0.26, 0.08, 0.40), (0.10, 0.03, 0.18), (0.98, 0.34, 0.88), (0.96, 0.54, 0.94))
    body = sd_rounded_box(px, py, 48, 62, 28, 17, 7)
    fins = np.minimum(sd_rounded_box(px, py, 84, 42, 20, 5.5, 2.5), sd_rounded_box(px, py, 84, 80, 20, 5.5, 2.5))
    c = blend_over(c, (0.18, 0.16, 0.28), alpha_from_sd(np.minimum(body, fins), 1.2))
    c = blend_over(c, (0.98, 0.30, 0.84), alpha_from_sd(sd_circle(px, py, 88, 61, 15.0), 1.2))
    c = blend_over(c, (1.0, 0.92, 0.98), alpha_from_sd(sd_circle(px, py, 88, 61, 8.0), 1.1))
    c = blend_over(c, (0.52, 0.96, 1.0), alpha_from_sd(sd_rounded_box(px, py, 46, 62, 14, 4.5, 2.0), 1.0))
    save_png_rgba(os.path.join(WEAPONS_DIR, "weapon_rmrf_plasma.png"), c)


def main():
    overwrite = "--overwrite-painted" in sys.argv
    if overwrite:
        generate_all_chrome()
        generate_all_medallions()
        generate_portraits()
        generate_icons()
        generate_perk_badges()
        generate_weapon_portraits()
        print(
            "Overwrote all procedural UI chrome, trophy medallions, 27 portraits, 10 icons, 12 perk badges, and 6 weapon portraits."
        )
    else:
        icons_dir = os.path.join(REPO_ROOT, "assets/ui/icons")
        bomb_path = os.path.join(icons_dir, "icon_bomb.png")
        bomb_backup = None
        if os.path.exists(bomb_path):
            with open(bomb_path, "rb") as f:
                bomb_backup = f.read()
        generate_icons()
        if bomb_backup is not None:
            with open(bomb_path, "wb") as f:
                f.write(bomb_backup)
        print(
            "Preserved painted Nano Banana UI art (pass --overwrite-painted to regenerate procedural fallbacks)."
        )


if __name__ == "__main__":
    main()
