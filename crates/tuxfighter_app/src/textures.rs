use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Creates a seamlessly tileable anodized PCB / system-bus conduit albedo texture (512x512)
/// with glowing data bus traces, gold IC pad vias, cooling grilles, and pulse chevrons.
pub fn make_arena_deck_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let edge_dist = (u - 0.5).abs() * 2.0;

            // Anodized dark silicon-slate PCB sub-tiles (64x64) with crisp milled seams.
            let tx = x % 64;
            let ty = y % 64;
            let is_seam = tx < 2 || ty < 2 || tx >= 63 || ty >= 63;
            let is_bevel = !is_seam && (tx == 2 || ty == 2 || tx == 62 || ty == 62);
            let grain =
                (((x.wrapping_mul(374_761) ^ y.wrapping_mul(668_265)) % 11) as f32 - 5.0) * 0.7;

            let checker = ((x / 64) + (y / 64)) % 2 == 0;
            let mut r = (if checker { 104.0_f32 } else { 92.0 }) + grain;
            let mut g = (if checker { 120.0_f32 } else { 108.0 }) + grain;
            let mut b = (if checker { 142.0_f32 } else { 130.0 }) + grain;

            // Subtle micro-bus horizontal copper/silver traces inside each tile.
            if !is_seam && (ty == 16 || ty == 32 || ty == 48) && (tx > 6 && tx < 58) {
                r += 16.0;
                g += 28.0;
                b += 38.0;
            }
            // Gold-plated IC pad vias at tile corners.
            let vx = (tx as i32 - 8).abs().min((tx as i32 - 56).abs());
            let vy = (ty as i32 - 8).abs().min((ty as i32 - 56).abs());
            let via_d2 = vx * vx + vy * vy;
            if via_d2 <= 5 {
                r = 38.0;
                g = 46.0;
                b = 58.0;
            } else if via_d2 <= 12 {
                r = 216.0;
                g = 178.0;
                b = 76.0;
            }

            if is_seam {
                r *= 0.36;
                g *= 0.44;
                b *= 0.54;
            } else if is_bevel {
                r = (r * 1.18).min(255.0);
                g = (g * 1.18).min(255.0);
                b = (b * 1.18).min(255.0);
            }

            // Side heatsink cooling fins running along the outer conduit rails.
            if edge_dist > 0.80 {
                if (y % 8) < 3 {
                    r *= 0.54;
                    g *= 0.60;
                    b *= 0.70;
                } else {
                    r *= 1.06;
                    g *= 1.08;
                    b *= 1.12;
                }
            }

            // Outer armored chassis clamp strip (no road hazard stripes!).
            if edge_dist > 0.94 {
                r *= 0.46;
                g *= 0.52;
                b *= 0.62;
                if (y % 32) < 6 {
                    r = 198.0;
                    g = 166.0;
                    b = 74.0;
                }
            }

            // Corridor vignette darkening toward flanks for clean bolt contrast.
            let vignette = 1.0 - (edge_dist * edge_dist) * 0.28;
            r *= vignette;
            g *= vignette;
            b *= vignette;

            // Parallel glowing primary bus traces flanking the center lane.
            let on_bus_rail = (u - 0.14).abs() < 0.011
                || (u - 0.18).abs() < 0.005
                || (u - 0.82).abs() < 0.005
                || (u - 0.86).abs() < 0.011;
            if on_bus_rail {
                let pulse = ((y + 12) % 64) < 44;
                if pulse {
                    r = 88.0;
                    g = 232.0;
                    b = 255.0;
                } else {
                    r = 52.0;
                    g = 148.0;
                    b = 188.0;
                }
            }

            // Subtle inner address-bus twin rails.
            let on_inner = (u - 0.34).abs() < 0.004 || (u - 0.66).abs() < 0.004;
            if on_inner && ((y + 8) % 64) < 38 {
                r = (r * 0.35 + 68.0).min(255.0);
                g = (g * 0.35 + 165.0).min(255.0);
                b = (b * 0.35 + 205.0).min(255.0);
            }

            // Directional data-packet pulse chevrons along the central spine.
            let cx = (u - 0.5).abs();
            let chev_y = ((y + 24) % 128) as f32 / 128.0;
            let chev_band = (chev_y - (0.30 + cx * 2.1)).abs();
            if cx < 0.14 && chev_band < 0.028 {
                r = (r * 0.25 + 115.0).min(255.0);
                g = (g * 0.25 + 225.0).min(255.0);
                b = (b * 0.25 + 255.0).min(255.0);
            }

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = r.clamp(0.0, 255.0) as u8;
            data[idx + 1] = g.clamp(0.0, 255.0) as u8;
            data[idx + 2] = b.clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }

    make_repeating_srgb_image(w, h, data)
}

/// Frost-blue coolant-channel deck texture for the Cryo Cache biome.
pub fn make_cryo_deck_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let edge_dist = (u - 0.5).abs() * 2.0;
            let tx = x % 64;
            let ty = y % 64;
            let is_seam = tx < 2 || ty < 2 || tx >= 63 || ty >= 63;
            let grain =
                (((x.wrapping_mul(224_737) ^ y.wrapping_mul(613_353)) % 13) as f32 - 6.0) * 0.8;

            let checker = ((x / 64) + (y / 64)) % 2 == 0;
            let mut r = (if checker { 118.0_f32 } else { 100.0 }) + grain;
            let mut g = (if checker { 154.0_f32 } else { 138.0 }) + grain;
            let mut b = (if checker { 188.0_f32 } else { 172.0 }) + grain;

            // Frost-blue recessed coolant pipes along flanks.
            let on_pipe = (u - 0.16).abs() < 0.022 || (u - 0.84).abs() < 0.022;
            if on_pipe {
                let flow = ((y as f32 * 0.08).sin() * 0.5 + 0.5) * 32.0;
                r = 128.0 + flow * 0.4;
                g = 224.0 + flow * 0.5;
                b = 255.0;
            }
            if (u - 0.34).abs() < 0.005 || (u - 0.66).abs() < 0.005 {
                r = 185.0;
                g = 238.0;
                b = 255.0;
            }
            // Radiator louver grilles in middle tiles.
            if (0.40..0.60).contains(&u) && (y % 16) < 4 {
                r *= 0.68;
                g *= 0.78;
                b *= 0.88;
            }
            if is_seam {
                r *= 0.52;
                g *= 0.64;
                b *= 0.76;
            }
            let cx = (u - 0.5).abs();
            let chev_y = ((y + 18) % 128) as f32 / 128.0;
            if cx < 0.13 && (chev_y - (0.32 + cx * 2.0)).abs() < 0.024 {
                r = 175.0;
                g = 245.0;
                b = 255.0;
            }
            let vig = 1.0 - edge_dist * edge_dist * 0.24;
            let idx = ((y * w + x) * 4) as usize;
            data[idx] = (r * vig).clamp(0.0, 255.0) as u8;
            data[idx + 1] = (g * vig).clamp(0.0, 255.0) as u8;
            data[idx + 2] = (b * vig).clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }

    make_repeating_srgb_image(w, h, data)
}

/// Obsidian fiber-optic waveguide deck texture for Optic Spine & Quantum Bus biomes.
pub fn make_optical_deck_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let edge_dist = (u - 0.5).abs() * 2.0;
            let tx = x % 64;
            let ty = y % 64;
            let is_seam = tx < 2 || ty < 2 || tx >= 63 || ty >= 63;

            let checker = ((x / 64) + (y / 64)) % 2 == 0;
            let mut r = if checker { 82.0_f32 } else { 70.0 };
            let mut g = if checker { 88.0_f32 } else { 78.0 };
            let mut b = if checker { 116.0_f32 } else { 104.0 };

            // Diagonal optical prism lattice facets.
            let diag = ((x as i32 - y as i32).rem_euclid(64)) < 2
                || ((x as i32 + y as i32).rem_euclid(64)) < 2;
            if diag {
                r += 18.0;
                g += 24.0;
                b += 42.0;
            }
            // Twin cyan / magenta-emerald fiber waveguide bundles.
            if (u - 0.14).abs() < 0.009 || (u - 0.86).abs() < 0.009 {
                r = 90.0;
                g = 246.0;
                b = 255.0;
            } else if (u - 0.18).abs() < 0.006 || (u - 0.82).abs() < 0.006 {
                r = 242.0;
                g = 112.0;
                b = 255.0;
            } else if ((u - 0.34).abs() < 0.004 || (u - 0.66).abs() < 0.004) && (y % 48) < 32 {
                r = 128.0;
                g = 248.0;
                b = 210.0;
            }
            // Gold optical repeater nodes every 128px along the rails.
            let ny = (y % 128) as i32 - 64;
            if ((u - 0.24).abs() < 0.018 || (u - 0.76).abs() < 0.018) && ny.abs() < 8 {
                r = 232.0;
                g = 194.0;
                b = 88.0;
            }
            if is_seam {
                r *= 0.42;
                g *= 0.42;
                b *= 0.56;
            }
            let cx = (u - 0.5).abs();
            let chev_y = ((y + 30) % 128) as f32 / 128.0;
            if cx < 0.14 && (chev_y - (0.30 + cx * 2.1)).abs() < 0.024 {
                r = 195.0;
                g = 248.0;
                b = 255.0;
            }
            let vig = 1.0 - edge_dist * edge_dist * 0.28;
            let idx = ((y * w + x) * 4) as usize;
            data[idx] = (r * vig).clamp(0.0, 255.0) as u8;
            data[idx + 1] = (g * vig).clamp(0.0, 255.0) as u8;
            data[idx + 2] = (b * vig).clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }

    make_repeating_srgb_image(w, h, data)
}

fn make_repeating_srgb_image(w: u32, h: u32, data: Vec<u8>) -> Image {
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
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    image
}

/// Companion tangent-space normal map (512x512 linear) matching the PCB system-bus conduit deck.
pub fn make_arena_deck_normal_map() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut height = vec![0.6_f32; (w * h) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let tx = x % 64;
            let ty = y % 64;
            let mut hv = 0.60_f32;
            if tx < 2 || ty < 2 || tx >= 63 || ty >= 63 {
                hv = 0.12;
            } else if tx == 2 || ty == 2 || tx == 62 || ty == 62 {
                hv = 0.44;
            } else if (ty == 16 || ty == 32 || ty == 48) && (tx > 6 && tx < 58) {
                hv = 0.72;
            }
            let vx = (tx as i32 - 8).abs().min((tx as i32 - 56).abs());
            let vy = (ty as i32 - 8).abs().min((ty as i32 - 56).abs());
            let via_d2 = vx * vx + vy * vy;
            if via_d2 <= 5 {
                hv = 0.08;
            } else if via_d2 <= 12 {
                hv = 0.86;
            }
            let edge_dist = (u - 0.5).abs() * 2.0;
            if edge_dist > 0.80 && (y % 8) < 3 {
                hv -= 0.22;
            }
            let cx = (u - 0.5).abs();
            let chev_y = ((y + 24) % 128) as f32 / 128.0;
            if cx < 0.14 && (chev_y - (0.30 + cx * 2.1)).abs() < 0.028 {
                hv = 0.84;
            }
            height[(y * w + x) as usize] = hv;
        }
    }

    heightfield_to_normal_image(w, h, &height, 3.6)
}

/// Companion metallic-roughness map (512x512 linear: G=roughness, B=metallic) for the PCB bus deck.
pub fn make_arena_deck_mr_map() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let tx = x % 64;
            let ty = y % 64;
            let is_seam = tx < 2 || ty < 2 || tx >= 63 || ty >= 63;
            let checker = ((x / 64) + (y / 64)) % 2 == 0;
            let vx = (tx as i32 - 8).abs().min((tx as i32 - 56).abs());
            let vy = (ty as i32 - 8).abs().min((ty as i32 - 56).abs());
            let on_via_ring = vx * vx + vy * vy > 5 && vx * vx + vy * vy <= 12;
            let on_rail = (u - 0.14).abs() < 0.011
                || (u - 0.18).abs() < 0.005
                || (u - 0.82).abs() < 0.005
                || (u - 0.86).abs() < 0.011;
            let cx = (u - 0.5).abs();
            let chev_y = ((y + 24) % 128) as f32 / 128.0;
            let on_chev = cx < 0.14 && (chev_y - (0.30 + cx * 2.1)).abs() < 0.028;

            let (rough, metal) = if is_seam {
                (0.88_f32, 0.10_f32)
            } else if on_via_ring {
                (0.18, 0.92)
            } else if on_rail || on_chev {
                (0.12, 0.72)
            } else if checker {
                (0.32, 0.48)
            } else {
                (0.42, 0.36)
            };

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = 255;
            data[idx + 1] = (rough * 255.0) as u8;
            data[idx + 2] = (metal * 255.0) as u8;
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
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    image
}

fn sample_biome_terrain(u: f32, v: f32) -> (f32, f32, f32) {
    let tau = std::f32::consts::TAU;
    // Seamless periodic domain warp breaks repetitive egg-carton symmetry.
    let wu = u + 0.055 * (v * 2.0 * tau).sin() + 0.028 * ((u + v) * 3.0 * tau).cos();
    let wv = v + 0.055 * (u * 2.0 * tau).cos() + 0.028 * ((u - v) * 3.0 * tau).sin();

    // Multi-octave topographic canyon ridges (strictly integer frequencies for seamless tiling).
    let o1 = (wu * 2.0 * tau).sin() * (wv * 2.0 * tau).cos();
    let o2 = ((wu * 3.0 - wv * 2.0) * tau).sin() * 0.52;
    let o3 = ((wu * 5.0 + wv * 4.0) * tau).cos() * 0.26;
    let o4 = ((wu * 8.0 - wv * 6.0) * tau).sin() * 0.14;
    let raw = (o1 + o2 + o3 + o4) / 1.92;
    let ridge = (1.0 - raw.abs()).powf(1.35);

    // Subtle mesa terrace steps and glowing canyon data-river arteries.
    let stepped = (ridge * 5.0).floor() / 5.0 + (ridge * 5.0).fract().powf(0.45) * 0.12;
    let river_glow = ((0.11 - raw.abs()) / 0.11).clamp(0.0, 1.0).powi(2);
    (ridge, stepped, river_glow)
}

/// Plowed winter asphalt street deck texture (512x512 sRGB) with tire tracks, dashed lane
/// stripes, and bright sculpted snowdrifts creeping onto both edges.
pub fn make_snow_street_deck_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let edge = (u - 0.5).abs() * 2.0;
            let grain =
                (((x.wrapping_mul(374_761) ^ y.wrapping_mul(668_265)) % 17) as f32 - 8.0) * 1.1;

            // Dark plowed winter asphalt base with slight wet blue sheen.
            let mut r = 68.0_f32 + grain;
            let mut g = 74.0_f32 + grain;
            let mut b = 86.0_f32 + grain;

            // Subtle worn tire tracks along left & right driving paths.
            let track_d = (u - 0.34).abs().min((u - 0.66).abs());
            if track_d < 0.06 {
                let wear = (1.0 - track_d / 0.06) * 14.0;
                r -= wear;
                g -= wear;
                b -= wear * 0.85;
            }

            // Crisp dashed winter road center line.
            if (u - 0.5).abs() < 0.012 && (y % 96) < 52 {
                r = 226.0;
                g = 220.0;
                b = 198.0;
            }
            // Faint side shoulder lines.
            if (u - 0.14).abs() < 0.008 || (u - 0.86).abs() < 0.008 {
                r = 186.0;
                g = 194.0;
                b = 204.0;
            }

            // Smooth, gently curving packed snowbanks creeping in from both street edges.
            let wave = (v * std::f32::consts::TAU).sin() * 0.032
                + (v * std::f32::consts::TAU * 2.0 + 1.1).cos() * 0.014;
            let snow_edge = 0.79 + wave;
            let shadow_edge = snow_edge - 0.045;
            if edge > shadow_edge && edge < snow_edge {
                let s = ((edge - shadow_edge) / 0.045).clamp(0.0, 1.0);
                let darken = 1.0 - s * 0.16;
                r *= darken;
                g *= darken * 1.01;
                b = (b * (1.0 - s * 0.08)).min(255.0);
            }
            let snow_mask = ((edge - snow_edge) / 0.12).clamp(0.0, 1.0);
            if snow_mask > 0.0 {
                let smooth_mask = snow_mask * snow_mask * (3.0 - 2.0 * snow_mask);
                let sparkle = (((x.wrapping_mul(919) ^ y.wrapping_mul(421)) % 23) as f32) * 0.28;
                let crest = ((edge - snow_edge) / 0.20).clamp(0.0, 1.0);
                let sr = (218.0 + crest * 18.0 + sparkle).min(255.0);
                let sg = (228.0 + crest * 14.0 + sparkle).min(255.0);
                let sb = (244.0 + crest * 8.0 + sparkle).min(255.0);
                r = r * (1.0 - smooth_mask) + sr * smooth_mask;
                g = g * (1.0 - smooth_mask) + sg * smooth_mask;
                b = b * (1.0 - smooth_mask) + sb * smooth_mask;
            }

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = r.clamp(0.0, 255.0) as u8;
            data[idx + 1] = g.clamp(0.0, 255.0) as u8;
            data[idx + 2] = b.clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }
    make_repeating_srgb_image(w, h, data)
}

/// Warm packed woodland earth trail texture (512x512 sRGB) with stepping flagstones & mossy grass flanks.
pub fn make_forest_trail_deck_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let edge = (u - 0.5).abs() * 2.0;
            let pebble =
                (((x.wrapping_mul(224_737) ^ y.wrapping_mul(613_353)) % 19) as f32 - 9.0) * 1.4;
            let patch =
                (u * std::f32::consts::TAU * 4.0).sin() * (v * std::f32::consts::TAU * 5.0).cos();

            // Warm packed forest loam dirt base.
            let mut r = 132.0 + patch * 12.0 + pebble;
            let mut g = 104.0 + patch * 10.0 + pebble * 0.85;
            let mut b = 72.0 + patch * 7.0 + pebble * 0.65;

            // Occasional rounded stepping flagstones down the center trail.
            let sy = (y % 96) as i32 - 48;
            let row_shift = if (y / 96) % 2 == 0 { -0.06 } else { 0.06 };
            let sx = ((u - (0.5 + row_shift)) * 512.0) as i32;
            let sd2 = (sx * sx) as f32 / (54.0 * 54.0) + (sy * sy) as f32 / (28.0 * 28.0);
            if sd2 < 0.72 {
                r = 154.0 + pebble * 0.6;
                g = 152.0 + pebble * 0.6;
                b = 142.0 + pebble * 0.5;
            } else if sd2 < 0.90 {
                r *= 0.72;
                g *= 0.82;
                b *= 0.68;
            }

            // Lush mossy woodland grass shoulders creeping along both flanks.
            let grass_wave = (v * std::f32::consts::TAU * 4.0).sin() * 0.055;
            let grass_mask = ((edge - (0.64 + grass_wave)) / 0.22).clamp(0.0, 1.0);
            if grass_mask > 0.0 {
                let blade = (((x.wrapping_mul(113) ^ y.wrapping_mul(389)) % 15) as f32 - 7.0) * 1.8;
                let gr = 56.0 + blade * 0.7;
                let gg = 122.0 + blade;
                let gb = 48.0 + blade * 0.5;
                r = r * (1.0 - grass_mask) + gr * grass_mask;
                g = g * (1.0 - grass_mask) + gg * grass_mask;
                b = b * (1.0 - grass_mask) + gb * grass_mask;
            }

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = r.clamp(0.0, 255.0) as u8;
            data[idx + 1] = g.clamp(0.0, 255.0) as u8;
            data[idx + 2] = b.clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }
    make_repeating_srgb_image(w, h, data)
}

/// Polished industrial warehouse concrete floor texture (512x512 sRGB) with expansion seams
/// and yellow-black aisle safety stripes.
pub fn make_warehouse_deck_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let tx = x % 128;
            let ty = y % 128;
            let seam = tx < 3 || ty < 3;
            let grit =
                (((x.wrapping_mul(521_413) ^ y.wrapping_mul(211_397)) % 15) as f32 - 7.0) * 1.0;

            let mut r = 132.0_f32 + grit;
            let mut g = 136.0_f32 + grit;
            let mut b = 140.0_f32 + grit;
            if seam {
                r *= 0.62;
                g *= 0.62;
                b *= 0.64;
            }

            // Crisp painted industrial yellow aisle border lines.
            if (u - 0.13).abs() < 0.016 || (u - 0.87).abs() < 0.016 {
                r = 236.0;
                g = 186.0;
                b = 34.0;
            }
            // Diagonal yellow/charcoal hazard buffer on outer shoulders.
            let edge = (u - 0.5).abs() * 2.0;
            if edge > 0.90 {
                let diag = ((x + y) / 20) % 2 == 0;
                if diag {
                    r = 224.0;
                    g = 172.0;
                    b = 26.0;
                } else {
                    r = 46.0;
                    g = 48.0;
                    b = 54.0;
                }
            }
            // Painted center forklift dashed guide line.
            if (u - 0.5).abs() < 0.008 && (y % 64) < 34 {
                r = 212.0;
                g = 182.0;
                b = 76.0;
            }

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = r.clamp(0.0, 255.0) as u8;
            data[idx + 1] = g.clamp(0.0, 255.0) as u8;
            data[idx + 2] = b.clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }
    make_repeating_srgb_image(w, h, data)
}

/// Sunlit European cobblestone boulevard / sandstone terrace deck texture (512x512 sRGB).
pub fn make_cobble_town_deck_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let row = y / 32;
            let bx = (x + (row % 2) * 24) % 48;
            let by = y % 32;
            let mortar = bx < 3 || by < 3;
            let var = (((x / 48).wrapping_mul(37) ^ row.wrapping_mul(91)) % 21) as f32 - 10.0;

            let mut r = 166.0 + var * 1.4;
            let mut g = 152.0 + var * 1.2;
            let mut b = 136.0 + var;
            if mortar {
                r = 88.0;
                g = 84.0;
                b = 78.0;
            }
            // Decorative lighter curb stones along both flanks.
            if u < 0.11 || u > 0.89 {
                r = if by < 2 { 112.0 } else { 196.0 + var * 0.5 };
                g = if by < 2 { 108.0 } else { 188.0 + var * 0.5 };
                b = if by < 2 { 102.0 } else { 174.0 + var * 0.5 };
            }

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = r.clamp(0.0, 255.0) as u8;
            data[idx + 1] = g.clamp(0.0, 255.0) as u8;
            data[idx + 2] = b.clamp(0.0, 255.0) as u8;
            data[idx + 3] = 255;
        }
    }
    make_repeating_srgb_image(w, h, data)
}

/// Strictly periodic, non-grid wind-swept drift height in [0.0, 1.0] for natural outdoor terrain
/// (smooth elongated diagonal waves with zero egg-carton sin*cos bumps and zero cell seams).
fn sample_natural_terrain_height(u: f32, v: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let warp_u = (v * tau).sin() * 0.18 + ((u + v) * tau).cos() * 0.09;
    let warp_v = (u * tau).cos() * 0.14 + ((u - v) * tau).sin() * 0.08;
    let d1 = ((u * 1.0 + v * 2.0) * tau + warp_u * 2.2).sin();
    let d2 = ((u * 2.0 - v * 1.0) * tau + warp_v * 1.8).cos() * 0.35;
    let d3 = ((u * 1.0 + v * 3.0) * tau).sin() * 0.18;
    let d4 = ((u * 3.0 + v * 1.0) * tau + warp_u * 1.4).cos() * 0.10;
    (0.5 + (d1 + d2 + d3 + d4) * 0.24).clamp(0.0, 1.0)
}

/// Soft natural outdoor ground plane texture (512x512 sRGB) with zero neon river lines,
/// tinted dynamically per WorldTheme (snowfields, woodland moss, sunlit meadow, sandstone, concrete).
pub fn make_natural_terrain_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let h_val = sample_natural_terrain_height(u, v);
            let speck = (((x.wrapping_mul(313) ^ y.wrapping_mul(977)) % 17) as f32 - 8.0) * 0.0022;
            let crest = (h_val + speck).clamp(0.0, 1.0);

            // Subtle cool-blue drift troughs transitioning smoothly to crisp sunlit white crests.
            let r = (0.89 + crest * 0.10).clamp(0.0, 1.0);
            let g = (0.915 + crest * 0.075).clamp(0.0, 1.0);
            let b = (0.955 + crest * 0.040).clamp(0.0, 1.0);

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = (r * 255.0) as u8;
            data[idx + 1] = (g * 255.0) as u8;
            data[idx + 2] = (b * 255.0) as u8;
            data[idx + 3] = 255;
        }
    }
    make_repeating_srgb_image(w, h, data)
}

/// Soft tangent-space normal map (512x512 linear) matching `make_natural_terrain_texture`.
/// Zero grid grooves and zero stepped mesas so snowfields read as broad continuous drifts.
pub fn make_natural_terrain_normal_map() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut height = vec![0.5_f32; (w * h) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let grain = (((x.wrapping_mul(733) ^ y.wrapping_mul(419)) % 19) as f32 - 9.0) * 0.0018;
            height[(y * w + x) as usize] =
                (sample_natural_terrain_height(u, v) + grain).clamp(0.0, 1.0);
        }
    }

    heightfield_to_normal_image(w, h, &height, 0.90)
}

/// Creates a sweeping multi-octave digital-topography lower world terrain texture (512x512 sRGB, repeat).
pub fn make_biome_terrain_texture() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut data = vec![0_u8; (w * h * 4) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let (ridge, _stepped, river_glow) = sample_biome_terrain(u, v);
            let terrace_fract = (ridge * 5.0).fract();
            let contour = terrace_fract < 0.055;
            let grid_major = (x % 128) < 2 || (y % 128) < 2;
            let grid_minor = (x % 32) == 0 || (y % 32) == 0;

            let mut r = 0.24 + ridge * 0.36;
            let mut g = 0.30 + ridge * 0.42;
            let mut b = 0.42 + ridge * 0.48;

            if contour {
                r += 0.10;
                g += 0.18;
                b += 0.24;
            }
            if grid_major {
                r += 0.10;
                g += 0.20;
                b += 0.26;
            } else if grid_minor {
                r += 0.03;
                g += 0.06;
                b += 0.09;
            }
            if river_glow > 0.01 {
                r += river_glow * 0.16;
                g += river_glow * 0.54;
                b += river_glow * 0.72;
            }

            let idx = ((y * w + x) * 4) as usize;
            data[idx] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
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
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    image
}

/// Companion tangent-space normal map (512x512 linear) matching the domain-warped topographic terrain.
pub fn make_biome_terrain_normal_map() -> Image {
    let w = 512_u32;
    let h = 512_u32;
    let mut height = vec![0.5_f32; (w * h) as usize];

    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let (_ridge, stepped, river_glow) = sample_biome_terrain(u, v);
            let grid_d = if (x % 128) < 2 || (y % 128) < 2 {
                -0.10
            } else {
                0.0
            };
            let river_trench = -river_glow * 0.16;
            height[(y * w + x) as usize] = (stepped + grid_d + river_trench).clamp(0.0, 1.0);
        }
    }

    heightfield_to_normal_image(w, h, &height, 5.2)
}

fn heightfield_to_normal_image(w: u32, h: u32, height: &[f32], strength: f32) -> Image {
    let mut data = vec![0_u8; (w * h * 4) as usize];
    let wi = w as usize;
    let hi = h as usize;
    for y in 0..hi {
        let ym = (y + hi - 1) % hi;
        let yp = (y + 1) % hi;
        for x in 0..wi {
            let xm = (x + wi - 1) % wi;
            let xp = (x + 1) % wi;
            let dx = (height[y * wi + xp] - height[y * wi + xm]) * 0.5 * strength;
            let dy = (height[yp * wi + x] - height[ym * wi + x]) * 0.5 * strength;
            let n = Vec3::new(-dx, dy, 1.0).normalize();
            let idx = (y * wi + x) * 4;
            data[idx] = ((n.x * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
            data[idx + 1] = ((n.y * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
            data[idx + 2] = ((n.z * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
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
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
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
    let mut image = Image::new(
        Extent3d {
            width: s,
            height: s,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    image
}

/// Creates a high-contrast cyber crate texture with metallic corner bumpers, latch ribs & framing.
pub fn make_crate_texture() -> Image {
    let s = 256_u32;
    let mut data = vec![0_u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..s {
            let border = x < 18 || x >= s - 18 || y < 18 || y >= s - 18;
            let inner_seam = x == 22 || x == s - 23 || y == 22 || y == s - 23;
            let corner_bumper = (x < 44 || x >= s - 44) && (y < 44 || y >= s - 44);
            let ribbon = (x as i32 - 128).abs() < 16 || (y as i32 - 128).abs() < 16;
            let diag = ((x as i32 - y as i32).abs() < 8) && !border && !ribbon;
            let (r, g, b) = if corner_bumper && border {
                (120, 136, 162)
            } else if inner_seam {
                (52, 62, 78)
            } else if border {
                (228, 238, 250)
            } else if ribbon {
                (255, 224, 112)
            } else if diag {
                (148, 168, 192)
            } else {
                (186, 202, 224)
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
        ':' => [
            0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
        ],
        '^' => [
            0b00100, 0b01010, 0b10001, 0b00100, 0b01010, 0b10001, 0b00000,
        ],
        _ => [0; 7],
    }
}

fn make_rgba_icon(size: u32, mut paint: impl FnMut(f32, f32) -> [u8; 4]) -> Image {
    let mut data = vec![0_u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32;
            let v = (y as f32 + 0.5) / size as f32;
            let px = paint(u, v);
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&px);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Crisp 3-bar hamburger menu icon for the HUD Menu button.
pub fn make_ui_icon_menu() -> Image {
    make_rgba_icon(48, |u, v| {
        let in_x = u > 0.14 && u < 0.86;
        let bar = (v - 0.24).abs() < 0.068 || (v - 0.50).abs() < 0.068 || (v - 0.76).abs() < 0.068;
        if in_x && bar {
            [245, 250, 255, 255]
        } else {
            [0, 0, 0, 0]
        }
    })
}

/// Glowing cyan cyber-shield icon for the Defender Garrison HUD badge.
pub fn make_ui_icon_shield() -> Image {
    make_rgba_icon(48, |u, v| {
        let dx = (u - 0.5).abs();
        let top_ok = v >= 0.12;
        let max_dx = if v < 0.52 {
            0.36
        } else {
            (0.36 * (1.0 - (v - 0.52) / 0.40)).max(0.0)
        };
        if top_ok && v <= 0.90 && dx <= max_dx {
            let border = v < 0.19 || (max_dx - dx) < 0.07;
            if border {
                [175, 245, 255, 255]
            } else {
                [42, 185, 245, 255]
            }
        } else {
            [0, 0, 0, 0]
        }
    })
}

/// Crimson fortress battlement icon for the Enemy Monolith HP bar.
pub fn make_ui_icon_fortress() -> Image {
    make_rgba_icon(48, |u, v| {
        let body = u > 0.18 && u < 0.82 && v > 0.34 && v < 0.88;
        let merlon = (0.14..=0.36).contains(&v)
            && ((u > 0.18 && u < 0.34) || (u > 0.42 && u < 0.58) || (u > 0.66 && u < 0.82));
        let gate = u > 0.41 && u < 0.59 && v > 0.58 && v < 0.88;
        if gate {
            [45, 18, 28, 255]
        } else if body || merlon {
            [255, 86, 98, 255]
        } else {
            [0, 0, 0, 0]
        }
    })
}

/// Golden Commit coin icon for the Commits counter pill.
pub fn make_ui_icon_commit() -> Image {
    make_rgba_icon(48, |u, v| {
        let dx = u - 0.5;
        let dy = v - 0.5;
        let d = (dx * dx + dy * dy).sqrt();
        if d <= 0.38 {
            if d > 0.28 {
                [255, 232, 118, 255]
            } else if dx.abs() + dy.abs() < 0.14 {
                [255, 248, 200, 255]
            } else {
                [245, 178, 32, 255]
            }
        } else {
            [0, 0, 0, 0]
        }
    })
}

/// Bright lightning-bolt icon for the Team-Up Ultimate button.
pub fn make_ui_icon_bolt() -> Image {
    make_rgba_icon(48, |u, v| {
        let upper = (0.10..=0.54).contains(&v) && {
            let cx = 0.62 - (v - 0.10) * 0.55;
            (u - cx).abs() < 0.13
        };
        let lower = (0.46..=0.90).contains(&v) && {
            let cx = 0.58 - (v - 0.46) * 0.60;
            (u - cx).abs() < 0.12
        };
        if upper || lower {
            [255, 238, 95, 255]
        } else {
            [0, 0, 0, 0]
        }
    })
}

/// Procedural 128x128 6-slice Linux Distro Chooser Wheel texture with crisp dividers, metallic
/// outer bezel, and center hub. Slice `i` spans clockwise from 12 o'clock (`[i*60°, (i+1)*60°)`).
pub fn make_distro_wheel_texture() -> Image {
    let slice_colors = tuxfighter_sim::components::DistroKind::ALL.map(|d| d.accent_rgba());
    make_rgba_icon(128, |u, v| {
        let dx = u - 0.5;
        let dy = v - 0.5;
        let r = (dx * dx + dy * dy).sqrt();
        if r > 0.485 {
            return [0, 0, 0, 0];
        }
        // Metallic glowing outer rim with 6 peg studs at slice boundaries.
        if r > 0.445 {
            let ang = dx.atan2(-dy).rem_euclid(std::f32::consts::TAU);
            let slice_f = ang / (std::f32::consts::TAU / 6.0);
            let near_peg = (slice_f - slice_f.round()).abs() < 0.08;
            if near_peg {
                return [255, 240, 140, 255];
            }
            return [210, 224, 245, 255];
        }
        // Center metallic hub.
        if r < 0.11 {
            if r < 0.055 {
                return [72, 236, 255, 255];
            }
            return [26, 36, 56, 255];
        }
        // 6 colored Distro slices with crisp radial spoke dividers and subtle inner shading.
        let ang = dx.atan2(-dy).rem_euclid(std::f32::consts::TAU);
        let slice_f = ang / (std::f32::consts::TAU / 6.0);
        let idx = (slice_f.floor() as usize) % 6;
        let frac_in_slice = slice_f.fract();
        let on_spoke = frac_in_slice < 0.045 || frac_in_slice > 0.955;
        if on_spoke {
            return [18, 24, 38, 255];
        }
        let base = slice_colors[idx];
        let shade = 0.78 + (r / 0.445) * 0.28;
        [
            ((base[0] as f32 * shade).min(255.0)) as u8,
            ((base[1] as f32 * shade).min(255.0)) as u8,
            ((base[2] as f32 * shade).min(255.0)) as u8,
            255,
        ]
    })
}

/// Soft radial-gradient grounded contact shadow disc (64x64 RGBA) so every Tux, enemy, and Boss
/// stays crisply anchored to the 3D deck even on Low/Medium mobile quality without shadow maps.
pub fn make_contact_shadow_texture() -> Image {
    make_rgba_icon(64, |u, v| {
        let dx = (u - 0.5) * 2.0;
        let dy = (v - 0.5) * 2.0;
        let r = (dx * dx + dy * dy).sqrt();
        if r >= 1.0 {
            [0, 0, 0, 0]
        } else {
            let alpha = ((1.0 - r * r).powf(2.4) * 80.0).clamp(0.0, 80.0) as u8;
            [6, 10, 20, alpha]
        }
    })
}

/// Crisp 64x64 golden Trophy Cup icon for the Achievements tab and Trophy cards.
pub fn make_ui_icon_trophy() -> Image {
    make_rgba_icon(64, |u, v| {
        let dx = (u - 0.5).abs();
        // Cup bowl (tapered U-shape from v=0.14..0.56).
        let cup_w = 0.25 - ((v - 0.14).max(0.0) * 0.28);
        let in_cup = (0.14..=0.56).contains(&v) && dx <= cup_w;
        // Side handles (rings on left & right of cup).
        let handle_dx = (dx - 0.27).abs();
        let handle_dy = (v - 0.30).abs();
        let handle_r = (handle_dx * handle_dx + handle_dy * handle_dy).sqrt();
        let in_handle = (0.07..=0.13).contains(&handle_r) && dx >= 0.20;
        // Stem & pedestal base.
        let in_stem = (0.56..=0.74).contains(&v) && dx <= 0.065;
        let in_base = (0.74..=0.86).contains(&v) && dx <= 0.22;
        if in_cup {
            if (u - 0.42).abs() < 0.05 && (0.20..=0.46).contains(&v) {
                [255, 250, 205, 255]
            } else {
                [255, 204, 52, 255]
            }
        } else if in_handle || in_stem {
            [236, 172, 34, 255]
        } else if in_base {
            [210, 142, 26, 255]
        } else {
            [0, 0, 0, 0]
        }
    })
}

/// Crisp 64x64 5-point golden Star icon for Stage ratings, Heroes, and Achievements.
pub fn make_ui_icon_star() -> Image {
    make_rgba_icon(64, |u, v| {
        let dx = u - 0.5;
        let dy = v - 0.52;
        let r = (dx * dx + dy * dy).sqrt();
        let ang = dy.atan2(dx) + std::f32::consts::FRAC_PI_2;
        let sector = std::f32::consts::TAU / 5.0;
        let a = (ang.rem_euclid(sector) - sector * 0.5).abs();
        // Classic 5-point star radius envelope.
        let outer = 0.42;
        let inner = 0.18;
        let t = (a / (sector * 0.5)).clamp(0.0, 1.0);
        let star_r = inner + (outer - inner) * (1.0 - t).powf(1.35);
        if r <= star_r {
            if r < star_r * 0.55 {
                [255, 244, 155, 255]
            } else {
                [255, 202, 46, 255]
            }
        } else {
            [0, 0, 0, 0]
        }
    })
}

/// Crisp 64x64 8-tooth metallic Gear icon for the Settings tab.
pub fn make_ui_icon_gear() -> Image {
    make_rgba_icon(64, |u, v| {
        let dx = u - 0.5;
        let dy = v - 0.5;
        let r = (dx * dx + dy * dy).sqrt();
        if r < 0.15 {
            return [0, 0, 0, 0];
        }
        let ang = dy.atan2(dx).rem_euclid(std::f32::consts::TAU);
        let tooth = ((ang / (std::f32::consts::TAU / 8.0)).fract() - 0.5).abs() < 0.24;
        let outer = if tooth { 0.44 } else { 0.34 };
        if r <= outer {
            if r < 0.23 {
                [150, 224, 255, 255]
            } else {
                [195, 218, 240, 255]
            }
        } else {
            [0, 0, 0, 0]
        }
    })
}
