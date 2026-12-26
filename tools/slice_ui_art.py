#!/usr/bin/env python3
"""Slice Nano Banana painted art sheets into optimized RGBA8 game UI assets + QA contact sheets.
Pure Python + Pillow (zero numpy dependency).
"""

from collections import deque
import glob
import math
import os
import sys
from PIL import Image

ARTIFACT_DIR = "/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/e40dc08a-4742-436e-b389-05fd958bc667"
REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
UI_ROOT = os.path.join(REPO_ROOT, "assets/ui")
QA_DIR = os.path.join(ARTIFACT_DIR, "scratch")


def find_sheet(prefix: str) -> str:
    matches = sorted(glob.glob(os.path.join(ARTIFACT_DIR, f"{prefix}_*.jpg")))
    if not matches:
        matches = sorted(glob.glob(os.path.join(ARTIFACT_DIR, f"{prefix}_*.png")))
    if not matches:
        raise FileNotFoundError(f"Missing generated sheet for prefix {prefix} in {ARTIFACT_DIR}")
    return matches[-1]


def save_rgba_optimized(img: Image.Image, path: str, colors: int = 256) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    rgba = img.convert("RGBA")
    alpha = rgba.getchannel("A")
    q = rgba.quantize(colors=colors, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    out = q.convert("RGBA")
    out.putalpha(alpha)
    out.save(path, format="PNG", optimize=True, compress_level=9)


def remove_white_bg_flood(img: Image.Image, hard_thresh: int = 228, soft_thresh: int = 192) -> Image.Image:
    """BFS flood-fill from image borders to remove flat white background + decontaminate white fringe."""
    rgba = img.convert("RGBA")
    w, h = rgba.size
    px = list(rgba.getdata())

    is_bg = bytearray(w * h)
    for i, (r, g, b, _a) in enumerate(px):
        lo = r if r < g else g
        if b < lo:
            lo = b
        hi = r if r > g else g
        if b > hi:
            hi = b
        if lo >= hard_thresh and (hi - lo) <= 28:
            is_bg[i] = 1

    visited = bytearray(w * h)
    q = deque()
    for x in range(w):
        for y in (0, h - 1):
            idx = y * w + x
            if is_bg[idx] and not visited[idx]:
                visited[idx] = 1
                q.append(idx)
    for y in range(h):
        for x in (0, w - 1):
            idx = y * w + x
            if is_bg[idx] and not visited[idx]:
                visited[idx] = 1
                q.append(idx)

    while q:
        idx = q.popleft()
        x = idx % w
        y = idx // w
        if x > 0:
            n = idx - 1
            if is_bg[n] and not visited[n]:
                visited[n] = 1
                q.append(n)
        if x + 1 < w:
            n = idx + 1
            if is_bg[n] and not visited[n]:
                visited[n] = 1
                q.append(n)
        if y > 0:
            n = idx - w
            if is_bg[n] and not visited[n]:
                visited[n] = 1
                q.append(n)
        if y + 1 < h:
            n = idx + w
            if is_bg[n] and not visited[n]:
                visited[n] = 1
                q.append(n)

    out = [list(p) for p in px]
    for i in range(w * h):
        if visited[i]:
            out[i][3] = 0

    # Smooth 2px boundary feather + white fringe color decontamination.
    for _ in range(2):
        updates = []
        for y in range(h):
            row = y * w
            for x in range(w):
                idx = row + x
                if visited[idx]:
                    continue
                adj_zero = (
                    (x == 0 or out[idx - 1][3] == 0)
                    or (x + 1 == w or out[idx + 1][3] == 0)
                    or (y == 0 or out[idx - w][3] == 0)
                    or (y + 1 == h or out[idx + w][3] == 0)
                )
                if not adj_zero:
                    continue
                r, g, b, a = out[idx]
                lo = min(r, g, b)
                hi = max(r, g, b)
                if lo >= soft_thresh and (hi - lo) <= 48:
                    t = max(0.0, min(1.0, (255.0 - lo) / max(255.0 - soft_thresh, 1.0)))
                    new_a = min(a, int(round(t * 255.0)))
                    a_norm = max(new_a / 255.0, 0.14)
                    nr = max(0, min(255, int(round((r - (1.0 - a_norm) * 255.0) / a_norm))))
                    ng = max(0, min(255, int(round((g - (1.0 - a_norm) * 255.0) / a_norm))))
                    nb = max(0, min(255, int(round((b - (1.0 - a_norm) * 255.0) / a_norm))))
                    updates.append((idx, nr, ng, nb, new_a))
        if not updates:
            break
        for idx, nr, ng, nb, new_a in updates:
            out[idx] = [nr, ng, nb, new_a]
            if new_a < 24:
                visited[idx] = 1

    res = Image.new("RGBA", (w, h))
    res.putdata([tuple(p) for p in out])
    return res


def crop_alpha_bounds(img: Image.Image, pad: int = 4) -> Image.Image:
    bbox = img.getchannel("A").point(lambda a: 255 if a > 20 else 0).getbbox()
    if bbox is None:
        return img
    x0, y0, x1, y1 = bbox
    return img.crop((max(0, x0 - pad), max(0, y0 - pad), min(img.width, x1 + pad), min(img.height, y1 + pad)))


def split_2x2_tiles(path: str) -> list[Image.Image]:
    """Auto-detect white cross-line gutters and return [TL, TR, BL, BR] trimmed square tiles."""
    img = Image.open(path).convert("RGB")
    w, h = img.size
    pix = img.load()

    y_lo, y_hi = int(h * 0.44), int(h * 0.56)
    x_lo, x_hi = int(w * 0.44), int(w * 0.56)
    mid_y = max(range(y_lo, y_hi), key=lambda y: sum(sum(pix[x, y]) for x in range(0, w, 4)))
    mid_x = max(range(x_lo, x_hi), key=lambda x: sum(sum(pix[x, y]) for y in range(0, h, 4)))

    def trim_white_edges(tile: Image.Image) -> Image.Image:
        tw, th = tile.size
        tp = tile.load()

        def is_white_row(y: int) -> bool:
            tot_lum = 0.0
            tot_sat = 0.0
            cnt = 0
            for x in range(0, tw, 4):
                r, g, b = tp[x, y]
                tot_lum += (r + g + b) / 3.0
                tot_sat += max(r, g, b) - min(r, g, b)
                cnt += 1
            return (tot_lum / cnt) > 228.0 and (tot_sat / cnt) < 20.0

        def is_white_col(x: int) -> bool:
            tot_lum = 0.0
            tot_sat = 0.0
            cnt = 0
            for y in range(0, th, 4):
                r, g, b = tp[x, y]
                tot_lum += (r + g + b) / 3.0
                tot_sat += max(r, g, b) - min(r, g, b)
                cnt += 1
            return (tot_lum / cnt) > 228.0 and (tot_sat / cnt) < 20.0

        y0 = 0
        while y0 < th // 4 and is_white_row(y0):
            y0 += 1
        y1 = th
        while y1 > th * 3 // 4 and is_white_row(y1 - 1):
            y1 -= 1
        x0 = 0
        while x0 < tw // 4 and is_white_col(x0):
            x0 += 1
        x1 = tw
        while x1 > tw * 3 // 4 and is_white_col(x1 - 1):
            x1 -= 1

        # 5px inward safety margin prevents any JPEG white ringing seam from leaking into badges.
        y0, y1 = min(y0 + 5, th - 12), max(y1 - 5, y0 + 12)
        x0, x1 = min(x0 + 5, tw - 12), max(x1 - 5, x0 + 12)
        cropped = tile.crop((x0, y0, x1, y1))
        cw, ch = cropped.size
        side = min(cw, ch)
        return cropped.crop(((cw - side) // 2, (ch - side) // 2, (cw + side) // 2, (ch + side) // 2))

    quads = [
        img.crop((0, 0, mid_x, mid_y)),
        img.crop((mid_x, 0, w, mid_y)),
        img.crop((0, mid_y, mid_x, h)),
        img.crop((mid_x, mid_y, w, h)),
    ]
    return [trim_white_edges(q) for q in quads]


def apply_squircle_badge_mask(tile: Image.Image, size: int = 128, radius: float = 22.0) -> Image.Image:
    """Resize to square and apply anti-aliased squircle mask + subtle warm brushed-bronze bevel rim."""
    img = tile.convert("RGBA").resize((size, size), Image.Resampling.LANCZOS)
    px = list(img.getdata())
    cx = cy = size * 0.5
    hx = hy = size * 0.5 - 1.5
    out = []
    for y in range(size):
        py = y + 0.5
        dy = abs(py - cy) - (hy - radius)
        max_dy = dy if dy > 0.0 else 0.0
        for x in range(size):
            p_x = x + 0.5
            dx = abs(p_x - cx) - (hx - radius)
            max_dx = dx if dx > 0.0 else 0.0
            sd = math.hypot(max_dx, max_dy) + min(max(dx, dy), 0.0) - radius

            r, g, b, a = px[y * size + x]
            mask_a = max(0.0, min(1.0, 0.5 - sd / 1.2))
            if mask_a <= 0.0:
                out.append((0, 0, 0, 0))
                continue

            outer_rim = max(0.0, min(1.0, 1.0 - abs(sd + 1.1) / 1.4)) * 0.52
            inner_rim = max(0.0, min(1.0, 1.0 - abs(sd + 3.0) / 1.5))
            light = max(0.30, min(1.0, 0.68 - 0.35 * ((p_x - cx) + (py - cy)) / float(size)))
            rim_mix = inner_rim * 0.42 * light

            nr = r * (1.0 - outer_rim) + 42.0 * outer_rim
            ng = g * (1.0 - outer_rim) + 34.0 * outer_rim
            nb = b * (1.0 - outer_rim) + 28.0 * outer_rim

            nr = nr * (1.0 - rim_mix) + 232.0 * rim_mix
            ng = ng * (1.0 - rim_mix) + 198.0 * rim_mix
            nb = nb * (1.0 - rim_mix) + 138.0 * rim_mix

            out.append((
                max(0, min(255, int(round(nr)))),
                max(0, min(255, int(round(ng)))),
                max(0, min(255, int(round(nb)))),
                max(0, min(255, int(round(a * mask_a)))),
            ))

    res = Image.new("RGBA", (size, size))
    res.putdata(out)
    return res


def slice_title_logo() -> None:
    src = Image.open(find_sheet("ui_title_logo"))
    clean = crop_alpha_bounds(remove_white_bg_flood(src, hard_thresh=228, soft_thresh=192), pad=4)
    target_w = 768
    target_h = max(64, int(round(clean.height * (target_w / clean.width))))
    out = clean.resize((target_w, target_h), Image.Resampling.LANCZOS)
    save_rgba_optimized(out, os.path.join(UI_ROOT, "chrome/title_logo.png"), colors=256)
    print(f"title_logo.png: {out.size}")


def slice_buttons_kit() -> None:
    src = Image.open(find_sheet("ui_buttons_kit"))
    clean = remove_white_bg_flood(src, hard_thresh=228, soft_thresh=192)
    a_px = clean.getchannel("A").load()
    w, h = clean.size

    bands = []
    in_band = False
    start = 0
    for y in range(h):
        ink = sum(1 for x in range(0, w, 4) if a_px[x, y] > 32) > (w / 4.0) * 0.08
        if ink and not in_band:
            start = y
            in_band = True
        elif not ink and in_band:
            if y - start > 30:
                bands.append((start, y))
            in_band = False
    if in_band and h - start > 30:
        bands.append((start, h))

    if len(bands) != 4:
        raise RuntimeError(f"Expected 4 button rows in ui_buttons_kit, found {len(bands)}: {bands}")

    names = ["btn_primary.png", "btn_secondary.png", "btn_gold.png", "btn_danger.png"]
    for name, (y0, y1) in zip(names, bands):
        band = crop_alpha_bounds(clean.crop((0, max(0, y0 - 2), w, min(h, y1 + 2))), pad=2)
        out = band.resize((200, 64), Image.Resampling.LANCZOS)
        save_rgba_optimized(out, os.path.join(UI_ROOT, "chrome", name), colors=192)
        print(f"{name}: {out.size}")

    # Cohesive pill_badge.png derived directly from sculpted btn_secondary.png with deep teal-slate tint.
    sec = Image.open(os.path.join(UI_ROOT, "chrome/btn_secondary.png")).convert("RGBA")
    graded = [
        (
            max(0, min(255, int(r * 0.62))),
            max(0, min(255, int(g * 0.78 + 8))),
            max(0, min(255, int(b * 0.86 + 6))),
            a,
        )
        for (r, g, b, a) in sec.getdata()
    ]
    pill = Image.new("RGBA", sec.size)
    pill.putdata(graded)
    pill = pill.resize((160, 52), Image.Resampling.LANCZOS)
    save_rgba_optimized(pill, os.path.join(UI_ROOT, "chrome/pill_badge.png"), colors=192)
    print(f"pill_badge.png: {pill.size}")


def slice_panels_kit() -> None:
    src = Image.open(find_sheet("ui_panels_kit")).convert("RGBA")
    w, h = src.size
    mx, my = w // 2, h // 2
    specs = [
        ("panel_dark.png", src.crop((0, 0, mx, my)), (192, 144)),
        ("panel_accent.png", src.crop((mx, 0, w, my)), (224, 96)),
        ("stage_badge.png", src.crop((0, my, mx, h)), (128, 128)),
        ("card_frame.png", src.crop((mx, my, w, h)), (160, 160)),
    ]
    for name, quad, size in specs:
        clean = crop_alpha_bounds(remove_white_bg_flood(quad, hard_thresh=226, soft_thresh=190), pad=2)
        out = clean.resize(size, Image.Resampling.LANCZOS)
        save_rgba_optimized(out, os.path.join(UI_ROOT, "chrome", name), colors=192)
        print(f"{name}: {out.size}")


def slice_all_icon_sheets() -> None:
    mapping = [
        ("ui_weapons_sheet_1", [
            "weapons/weapon_ping_pistol.png",
            "weapons/weapon_sh_blaster.png",
            "weapons/weapon_grep_spread.png",
            "weapons/weapon_gcc_railgun.png",
        ]),
        ("ui_weapons_sheet_2", [
            "weapons/weapon_systemd_minigun.png",
            "weapons/weapon_rmrf_plasma.png",
            "icons/icon_bomb.png",
            "medallions/medal_gold.png",
        ]),
        ("ui_heroes_sheet_1", [
            "portraits/hero_tux.png",
            "portraits/hero_ferris.png",
            "portraits/hero_konqi.png",
            "portraits/hero_gopher.png",
        ]),
        ("ui_heroes_sheet_2", [
            "portraits/hero_wilber.png",
            "portraits/hero_beastie.png",
            "medallions/medal_silver.png",
            "medallions/medal_bronze.png",
        ]),
        ("ui_enemies_sheet_1", [
            "portraits/enemy_drone.png",
            "portraits/enemy_drm_lock.png",
            "portraits/enemy_bloatware.png",
            "portraits/enemy_kernel_ogre.png",
        ]),
        ("ui_enemies_sheet_2", [
            "portraits/enemy_dirty_unpriv.png",
            "portraits/enemy_dirty_root.png",
            "portraits/enemy_root2shell.png",
            "portraits/enemy_uaf_echo.png",
        ]),
        ("ui_enemies_sheet_3", [
            "portraits/enemy_fork_bomb.png",
            "portraits/enemy_crypto_miner.png",
            "portraits/enemy_ransomware.png",
            "portraits/enemy_packet_siphon.png",
        ]),
        ("ui_enemies_sheet_4", [
            "portraits/enemy_zero_day.png",
            "portraits/enemy_botnet_hive.png",
            "portraits/enemy_buffer_ram.png",
            "portraits/enemy_dns_spore.png",
        ]),
        ("ui_bosses_sheet_1", [
            "portraits/boss_spider_mech.png",
            "portraits/boss_drm_titan.png",
            "portraits/boss_root2shell.png",
            "portraits/boss_kernel_vortex.png",
        ]),
        ("ui_boss5_medals_perk", [
            "portraits/boss_cloud_hydra.png",
            "medallions/medal_platinum.png",
            "medallions/medal_locked.png",
            "perks/perk_giant_tux.png",
        ]),
        ("ui_perks_sheet_1", [
            "perks/perk_ricochet.png",
            "perks/perk_cryo.png",
            "perks/perk_orbit_drones.png",
            "perks/perk_explosive_crits.png",
        ]),
    ]
    for prefix, rels in mapping:
        tiles = split_2x2_tiles(find_sheet(prefix))
        for rel, tile in zip(rels, tiles):
            badge = apply_squircle_badge_mask(tile, size=256, radius=44.0)
            save_rgba_optimized(badge, os.path.join(UI_ROOT, rel), colors=256)
            if rel == "icons/icon_bomb.png":
                save_rgba_optimized(badge, os.path.join(UI_ROOT, "perks/perk_fork_bomb.png"), colors=256)
    print("Sliced 11 2x2 sheets -> 45 painted 256x256 RGBA icons.")

    legacy_perks = [
        "perks/perk_chain_lightning.png",
        "perks/perk_rapid_overclock.png",
        "perks/perk_vampire_shield.png",
        "perks/perk_piercing_optics.png",
        "perks/perk_aegis_shield.png",
        "perks/perk_overdrive_magnet.png",
    ]
    for rel in legacy_perks:
        full = os.path.join(UI_ROOT, rel)
        if os.path.exists(full):
            im = Image.open(full).convert("RGBA")
            pad = 10
            im = im.crop((pad, pad, im.width - pad, im.height - pad))
            badge = apply_squircle_badge_mask(im, size=256, radius=44.0)
            save_rgba_optimized(badge, full, colors=256)
    print("Unified squircle rim on remaining 6 perk icons.")


def build_qa_sheets() -> None:
    os.makedirs(QA_DIR, exist_ok=True)
    bg = (16, 24, 40, 255)

    c1 = Image.new("RGBA", (1020, 820), bg)
    logo = Image.open(os.path.join(UI_ROOT, "chrome/title_logo.png")).convert("RGBA")
    if logo.width > 480:
        logo_h = max(64, int(round(logo.height * (480.0 / logo.width))))
        logo = logo.resize((480, logo_h), Image.Resampling.LANCZOS)
    c1.alpha_composite(logo, (20, 12))
    y = 260
    for name in ["btn_primary.png", "btn_secondary.png", "btn_gold.png", "btn_danger.png", "pill_badge.png"]:
        im = Image.open(os.path.join(UI_ROOT, "chrome", name)).convert("RGBA")
        c1.alpha_composite(im, (20, y))
        y += im.height + 14
    x = 260
    for name in ["panel_dark.png", "panel_accent.png", "stage_badge.png", "card_frame.png"]:
        im = Image.open(os.path.join(UI_ROOT, "chrome", name)).convert("RGBA")
        c1.alpha_composite(im, (x, 220))
        x += im.width + 14
    weapons = [
        "weapons/weapon_ping_pistol.png",
        "weapons/weapon_sh_blaster.png",
        "weapons/weapon_grep_spread.png",
        "weapons/weapon_gcc_railgun.png",
        "weapons/weapon_systemd_minigun.png",
        "weapons/weapon_rmrf_plasma.png",
        "icons/icon_bomb.png",
        "medallions/medal_locked.png",
        "medallions/medal_bronze.png",
        "medallions/medal_silver.png",
        "medallions/medal_gold.png",
        "medallions/medal_platinum.png",
    ]
    for i, rel in enumerate(weapons):
        im = Image.open(os.path.join(UI_ROOT, rel)).convert("RGBA").resize((128, 128), Image.Resampling.LANCZOS)
        gx = 260 + (i % 5) * 140
        gy = 396 + (i // 5) * 136
        c1.alpha_composite(im, (gx, gy))
    c1.convert("RGB").save(os.path.join(QA_DIR, "qa_chrome_weapons.png"))

    c2 = Image.new("RGBA", (1120, 720), bg)
    all_rels = sorted(
        [f"portraits/{f}" for f in os.listdir(os.path.join(UI_ROOT, "portraits")) if f.endswith(".png")]
        + [f"perks/{f}" for f in os.listdir(os.path.join(UI_ROOT, "perks")) if f.endswith(".png")]
    )
    cols = 8
    for i, rel in enumerate(all_rels):
        im = Image.open(os.path.join(UI_ROOT, rel)).convert("RGBA").resize((128, 128), Image.Resampling.LANCZOS)
        gx = 16 + (i % cols) * 136
        gy = 16 + (i // cols) * 136
        c2.alpha_composite(im, (gx, gy))
    c2.convert("RGB").save(os.path.join(QA_DIR, "qa_portraits_perks.png"))
    print(f"Saved QA contact sheets in {QA_DIR}")


def main() -> None:
    slice_title_logo()
    slice_buttons_kit()
    slice_panels_kit()
    slice_all_icon_sheets()
    build_qa_sheets()
    total = 0
    for root, _, files in os.walk(UI_ROOT):
        for f in files:
            total += os.path.getsize(os.path.join(root, f))
    print(f"Total assets/ui size: {total:,} bytes ({total / (1024*1024):.2f} MiB)")
    if total >= 12 * 1024 * 1024:
        print("WARNING: assets/ui exceeds 12 MiB budget!", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
