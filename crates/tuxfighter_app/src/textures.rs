use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Creates a crisp patterned cyber-deck PBR texture (512x1024) with tiled floor panels,
/// glowing lane border rails, directional center chevrons, and subtle circuit seams.
pub fn make_arena_deck_texture() -> Image {
    let w = 512_u32;
    let h = 1024_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;

            // Subtle slate tile pattern with beveled metallic seams.
            let tile_x = x % 64;
            let tile_y = y % 64;
            let is_seam = tile_x < 2 || tile_y < 2;
            let is_bevel = tile_x == 2 || tile_y == 2;

            let checker = ((x / 64) + (y / 64)) % 2 == 0;
            let mut r = if checker { 190.0_f32 } else { 174.0 };
            let mut g = if checker { 202.0_f32 } else { 188.0 };
            let mut b = if checker { 222.0_f32 } else { 210.0 };

            if is_seam {
                r *= 0.56;
                g *= 0.62;
                b *= 0.72;
            } else if is_bevel {
                r = (r * 1.12).min(255.0);
                g = (g * 1.12).min(255.0);
                b = (b * 1.12).min(255.0);
            }

            // Soft vignette darkening toward lane edges for strong focal depth.
            let edge_dist = (u - 0.5).abs() * 2.0; // 0 at center, 1 at edge
            let vignette = 1.0 - (edge_dist * edge_dist) * 0.24;
            r *= vignette;
            g *= vignette;
            b *= vignette;

            // Dual glowing cyan guide tracks along left/right lane lanes (u ~ 0.16 & 0.84).
            let near_track = (u - 0.16).abs() < 0.010 || (u - 0.84).abs() < 0.010;
            if near_track && (y % 48) < 32 {
                r = 120.0;
                g = 232.0;
                b = 255.0;
            }

            // Center dashed divider + forward chevrons pointing toward enemy Monolith (low v).
            let cx = (u - 0.5).abs();
            let chev_y = ((y + 32) % 128) as f32 / 128.0;
            let chev_band = (chev_y - (0.35 + cx * 2.1)).abs();
            if cx < 0.14 && chev_band < 0.032 {
                r = (r * 0.35 + 115.0).min(255.0);
                g = (g * 0.35 + 215.0).min(255.0);
                b = (b * 0.35 + 255.0).min(255.0);
            }

            // Subtle red-amber hazard caution stripe band near bottom player defense line (v > 0.88).
            if v > 0.89 && v < 0.93 {
                let diag = ((x + y) / 16) % 2 == 0;
                if diag {
                    r = 255.0;
                    g = 110.0;
                    b = 75.0;
                } else {
                    r = 45.0;
                    g = 38.0;
                    b = 48.0;
                }
            }

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = r.clamp(0.0, 255.0) as u8;
            data[idx + 1] = g.clamp(0.0, 255.0) as u8;
            data[idx + 2] = b.clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        ..default()
    });
    image
}

/// Creates a bold diagonal hazard stripe texture for `iptables` firewall obstacles.
pub fn make_hazard_stripe_texture() -> Image {
    let s = 256_u32;
    let mut data = vec![0_u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..s {
            let border = x < 10 || x >= s - 10 || y < 10 || y >= s - 10;
            let stripe = ((x + y) / 28) % 2 == 0;
            let (r, g, b) = if border {
                (255, 190, 90)
            } else if stripe {
                (245, 118, 28)
            } else {
                (38, 34, 46)
            };
            let idx = ((y * s + x) * 4) as usize;
            data[idx] = r;
            data[idx + 1] = g;
            data[idx + 2] = b;
            data[idx + 3] = 255;
        }
    }
    Image::new(
        Extent3d {
            width: s,
            height: s,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Creates a glowing neon forward-chevron strip texture for `-O3` Speed Pads.
pub fn make_speed_pad_texture() -> Image {
    let s = 256_u32;
    let mut data = vec![0_u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / s as f32;
            let v = (y % 85) as f32 / 85.0;
            let cx = (u - 0.5).abs();
            let on_chev = (v - (0.20 + cx * 1.15)).abs() < 0.14 && cx < 0.42;
            let on_edge = x < 8 || x >= s - 8;
            let (r, g, b, a) = if on_chev {
                (170, 255, 245, 245)
            } else if on_edge {
                (65, 225, 255, 220)
            } else {
                (14, 72, 92, 130)
            };
            let idx = ((y * s + x) * 4) as usize;
            data[idx] = r;
            data[idx + 1] = g;
            data[idx + 2] = b;
            data[idx + 3] = a;
        }
    }
    Image::new(
        Extent3d {
            width: s,
            height: s,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Creates a high-contrast cyber crate / seasonal gift-box texture.
pub fn make_crate_texture() -> Image {
    let s = 256_u32;
    let mut data = vec![0_u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..s {
            let border = x < 16 || x >= s - 16 || y < 16 || y >= s - 16;
            let ribbon = (x as i32 - 128).abs() < 18 || (y as i32 - 128).abs() < 18;
            let (r, g, b) = if border {
                (235, 242, 252)
            } else if ribbon {
                (255, 228, 120)
            } else {
                (190, 205, 225)
            };
            let idx = ((y * s + x) * 4) as usize;
            data[idx] = r;
            data[idx + 1] = g;
            data[idx + 2] = b;
            data[idx + 3] = 255;
        }
    }
    Image::new(
        Extent3d {
            width: s,
            height: s,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Creates a translucent glowing vertical energy-curtain texture with soft scanlines & edge glow
/// for 3D Multiplier / Livepatch / Hazard gates.
pub fn make_gate_curtain_texture() -> Image {
    let w = 256_u32;
    let h = 256_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let edge_x = 1.0 - ((u - 0.5).abs() * 2.0);
            let edge_glow = (1.0 - edge_x).powf(2.6);
            let scanline = if (y / 8) % 2 == 0 { 1.08_f32 } else { 0.88 };
            let vert_fade = (1.0 - (v - 0.5).abs() * 0.55).clamp(0.45, 1.0);
            let intensity = ((0.65 + edge_glow * 0.55) * scanline * vert_fade).clamp(0.0, 1.0);
            let alpha = ((0.42 + edge_glow * 0.45) * vert_fade).clamp(0.22, 0.88);
            let idx = ((y * w + x) * 4) as usize;
            let c = (intensity * 255.0) as u8;
            data[idx] = c;
            data[idx + 1] = c;
            data[idx + 2] = c;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Renders a crisp, high-contrast 3D overhead Gate Signboard texture (512x160) with glowing
/// colored frame and centered bold bitmap typography so every gate's exact value (`x2`, `+4`,
/// `-3`, `/2`, `LIVEPATCH`, `XZ x3?`) is effortlessly readable in 3D space.
pub fn make_gate_banner_texture(label: &str, accent: [u8; 4], bg: [u8; 4]) -> Image {
    let w = 512_u32;
    let h = 160_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let border = x < 10 || x >= w - 10 || y < 10 || y >= h - 10;
            let inner_glow = !border && (x < 16 || x >= w - 16 || y < 16 || y >= h - 16);
            let col = if border {
                accent
            } else if inner_glow {
                [
                    ((bg[0] as u16 * 2 + accent[0] as u16) / 3) as u8,
                    ((bg[1] as u16 * 2 + accent[1] as u16) / 3) as u8,
                    ((bg[2] as u16 * 2 + accent[2] as u16) / 3) as u8,
                    245,
                ]
            } else {
                bg
            };
            let idx = ((y * w + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&col);
        }
    }

    let chars: Vec<char> = label.to_ascii_uppercase().chars().collect();
    if !chars.is_empty() {
        let glyph_w = 5_u32;
        let glyph_h = 7_u32;
        let spacing = 1_u32;
        let total_cols = chars.len() as u32 * (glyph_w + spacing) - spacing;
        let max_scale_x = ((w - 48) / total_cols.max(1)).max(2);
        let max_scale_y = ((h - 44) / glyph_h).max(2);
        let scale = max_scale_x.min(max_scale_y).min(13);

        let text_px_w = total_cols * scale;
        let text_px_h = glyph_h * scale;
        let start_x = (w.saturating_sub(text_px_w)) / 2;
        let start_y = (h.saturating_sub(text_px_h)) / 2;

        // Draw subtle drop shadow first, then pure crisp white glyph pixels.
        for pass in 0..2 {
            let (ox, oy, color) = if pass == 0 {
                (scale / 3 + 1, scale / 3 + 1, [8, 12, 20, 220])
            } else {
                (0, 0, [255, 255, 255, 255])
            };
            for (ci, &ch) in chars.iter().enumerate() {
                let bitmap = glyph_5x7(ch);
                let gx = start_x + ci as u32 * (glyph_w + spacing) * scale + ox;
                for (row, &bits) in bitmap.iter().enumerate() {
                    for col in 0..5_u32 {
                        if (bits >> (4 - col)) & 1 == 1 {
                            let px0 = gx + col * scale;
                            let py0 = start_y + row as u32 * scale + oy;
                            for dy in 0..scale {
                                for dx in 0..scale {
                                    let px = px0 + dx;
                                    let py = py0 + dy;
                                    if px < w && py < h {
                                        let idx = ((py * w + px) * 4) as usize;
                                        data[idx..idx + 4].copy_from_slice(&color);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '/' => [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
        '?' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100,
        ],
        '!' => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
        '|' => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        _ => [0; 7],
    }
}
