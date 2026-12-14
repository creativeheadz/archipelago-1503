use bevy::asset::RenderAssetUsages;
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler,
    ImageSamplerDescriptor, ImageType,
};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::path::{Path, PathBuf};

#[derive(Resource)]
pub struct ProceduralTextures {
    pub terrain_albedo: Handle<Image>,
    pub terrain_normal: Handle<Image>,
    pub water_normal: Handle<Image>,
    pub fachwerk_albedo: Handle<Image>,
    pub fachwerk_normal: Handle<Image>,
    pub timber_albedo: Handle<Image>,
    pub timber_normal: Handle<Image>,
    pub shingle_albedo: Handle<Image>,
    pub shingle_normal: Handle<Image>,
    pub stone_albedo: Handle<Image>,
    pub stone_normal: Handle<Image>,
    pub brick_albedo: Handle<Image>,
    pub brick_normal: Handle<Image>,
    pub thatch_albedo: Handle<Image>,
    pub thatch_normal: Handle<Image>,
    pub solar_albedo: Handle<Image>,
    pub solar_normal: Handle<Image>,
    pub panel_albedo: Handle<Image>,
    pub panel_normal: Handle<Image>,
    pub mountain_albedo: Handle<Image>,
    pub mountain_normal: Handle<Image>,
    pub cobble_albedo: Handle<Image>,
    pub cobble_normal: Handle<Image>,
    pub cloud_albedo: Handle<Image>,
    pub warning_sign_road: Handle<Image>,
    pub warning_sign_territory: Handle<Image>,
    pub paused_sign: Handle<Image>,
    pub villager_skin: Option<Handle<Image>>,
    pub sail_emblem: Option<Handle<Image>>,
}

/// Writable user custom texture directory (`~/.local/share/archipelago-1503/custom_textures`),
/// so AppImage players and Academy students can drop painted PNGs without unpacking the binary.
pub fn user_custom_textures_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join(".local/share/archipelago-1503/custom_textures"))
}

fn load_custom_png(assets_dir: &Path, filename: &str, repeat: bool) -> Option<(Image, Vec<f32>, u32)> {
    let mut candidates = Vec::new();
    if let Some(udir) = user_custom_textures_dir() {
        candidates.push(udir.join(filename));
    }
    candidates.push(assets_dir.join("custom_textures").join(filename));

    for path in candidates {
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let address = if repeat {
            ImageAddressMode::Repeat
        } else {
            ImageAddressMode::ClampToEdge
        };
        let sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: address,
            address_mode_v: address,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            ..default()
        });
        let Ok(img) = Image::from_buffer(
            &bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            sampler,
            RenderAssetUsages::default(),
        ) else {
            continue;
        };
        let w = img.texture_descriptor.size.width;
        let h = img.texture_descriptor.size.height;
        let mut heights = Vec::new();
        if w == h && w >= 16 {
            if let Some(ref raw) = img.data {
                if raw.len() >= (w * h * 4) as usize {
                    heights.reserve((w * h) as usize);
                    for px in raw.chunks_exact(4).take((w * h) as usize) {
                        let lum = (0.299 * px[0] as f32
                            + 0.587 * px[1] as f32
                            + 0.114 * px[2] as f32)
                            / 255.0;
                        heights.push(lum);
                    }
                }
            }
        }
        return Some((img, heights, w));
    }
    None
}

fn load_surface_or_procedural(
    images: &mut Assets<Image>,
    assets_dir: &Path,
    filename: &str,
    size: u32,
    proc_rgb: Vec<u8>,
    proc_h: &[f32],
    normal_strength: f32,
) -> (Handle<Image>, Handle<Image>) {
    if let Some((img, custom_h, cw)) = load_custom_png(assets_dir, filename, true) {
        let albedo = images.add(img);
        let normal = if !custom_h.is_empty() && custom_h.len() == (cw * cw) as usize {
            images.add(height_to_normal_map(cw, &custom_h, normal_strength))
        } else {
            images.add(height_to_normal_map(size, proc_h, normal_strength))
        };
        (albedo, normal)
    } else {
        (
            images.add(make_image(size, proc_rgb, true)),
            images.add(height_to_normal_map(size, proc_h, normal_strength)),
        )
    }
}

fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x.wrapping_mul(374761393))
        .wrapping_add(y.wrapping_mul(668265263))
        .wrapping_add((seed as i32).wrapping_mul(1442695041)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

/// Seamless tileable value noise over period `period`.
fn tile_noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let x = u * period as f32;
    let y = v * period as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);

    let x0 = ix.rem_euclid(period);
    let x1 = (ix + 1).rem_euclid(period);
    let y0 = iy.rem_euclid(period);
    let y1 = (iy + 1).rem_euclid(period);

    let a = hash2(x0, y0, seed);
    let b = hash2(x1, y0, seed);
    let c = hash2(x0, y1, seed);
    let d = hash2(x1, y1, seed);

    let ab = a + (b - a) * sx;
    let cd = c + (d - c) * sx;
    ab + (cd - ab) * sy
}

fn fbm_tile(u: f32, v: f32, base_period: i32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.55;
    let mut p = base_period;
    for o in 0..4 {
        sum += tile_noise(u, v, p, seed + o * 97) * amp;
        amp *= 0.5;
        p *= 2;
    }
    sum
}

fn make_image(size: u32, data: Vec<u8>, srgb: bool) -> Image {
    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn height_to_normal_map(size: u32, heights: &[f32], strength: f32) -> Image {
    let s = size as usize;
    let mut data = Vec::with_capacity(s * s * 4);
    for y in 0..s {
        for x in 0..s {
            let xl = (x + s - 1) % s;
            let xr = (x + 1) % s;
            let yu = (y + s - 1) % s;
            let yd = (y + 1) % s;
            let dx = (heights[y * s + xr] - heights[y * s + xl]) * strength;
            let dy = (heights[yd * s + x] - heights[yu * s + x]) * strength;
            let n = Vec3::new(-dx, -dy, 1.0).normalize();
            data.push(((n.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8);
            data.push(((n.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8);
            data.push(((n.z * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8);
            data.push(255);
        }
    }
    make_image(size, data, false)
}

pub fn build_procedural_textures(
    images: &mut Assets<Image>,
    assets_dir: &Path,
) -> ProceduralTextures {
    let size = 256_u32;
    let s = size as usize;

    // 1. Terrain micro-detail (neutral bright tint so vertex colors shine cleanly)
    let mut terrain_rgb = Vec::with_capacity(s * s * 4);
    let mut terrain_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let n = fbm_tile(u, v, 8, 11);
            let blade = tile_noise(u, v, 32, 31);
            let h = n * 0.65 + blade * 0.35;
            terrain_h[y * s + x] = h;
            let shade = (0.84 + h * 0.24).clamp(0.70, 1.08);
            let c = (shade * 238.0).clamp(0.0, 255.0) as u8;
            terrain_rgb.extend_from_slice(&[c, (c as f32 * 1.01).min(255.0) as u8, c, 255]);
        }
    }

    // 2. Water wave normal map (tileable ripples)
    let mut water_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let w1 = ((u * 4.0 + v * 2.0) * std::f32::consts::TAU).sin() * 0.25;
            let w2 = ((u * 3.0 - v * 5.0) * std::f32::consts::TAU).cos() * 0.20;
            let n = fbm_tile(u, v, 6, 77) * 0.6;
            water_h[y * s + x] = w1 + w2 + n;
        }
    }

    // 3. Fachwerk (half-timbered plaster + oak beams)
    let mut fach_rgb = Vec::with_capacity(s * s * 4);
    let mut fach_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let plaster_n = fbm_tile(u, v, 10, 404);
            // Horizontal & vertical timber framing + diagonal brace
            let border_v = u < 0.08 || u > 0.92 || (u - 0.5).abs() < 0.05;
            let border_h = v < 0.09 || v > 0.91 || (v - 0.5).abs() < 0.05;
            let diag = (u - v).abs() < 0.045 && u > 0.08 && u < 0.5;
            let is_beam = border_v || border_h || diag;
            if is_beam {
                let grain = tile_noise(u * 4.0, v * 12.0, 8, 501);
                fach_h[y * s + x] = 0.78 + grain * 0.14;
                let r = (74.0 + grain * 26.0) as u8;
                let g = (48.0 + grain * 18.0) as u8;
                let b = (28.0 + grain * 12.0) as u8;
                fach_rgb.extend_from_slice(&[r, g, b, 255]);
            } else {
                fach_h[y * s + x] = 0.28 + plaster_n * 0.12;
                let p = (214.0 + plaster_n * 28.0).min(248.0) as u8;
                fach_rgb.extend_from_slice(&[p, (p as f32 * 0.97) as u8, (p as f32 * 0.90) as u8, 255]);
            }
        }
    }

    // 4. Timber planks (cabins, docks, ships, carts)
    let mut timb_rgb = Vec::with_capacity(s * s * 4);
    let mut timb_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let plank_y = (v * 6.0).fract();
            let seam = plank_y < 0.07 || plank_y > 0.95;
            let grain = tile_noise(u, v * 8.0, 12, 202);
            let plank_var = hash2(0, (v * 6.0).floor() as i32, 88) * 0.16;
            if seam {
                timb_h[y * s + x] = 0.15;
                timb_rgb.extend_from_slice(&[72, 54, 38, 255]);
            } else {
                timb_h[y * s + x] = 0.6 + grain * 0.2;
                let base = (176.0 + grain * 36.0 + plank_var * 80.0).min(245.0);
                timb_rgb.extend_from_slice(&[
                    base as u8,
                    (base * 0.90) as u8,
                    (base * 0.78) as u8,
                    255,
                ]);
            }
        }
    }

    // 5. Roof shingles (neutral light value so roof_color tints it cleanly)
    let mut shin_rgb = Vec::with_capacity(s * s * 4);
    let mut shin_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let row = (v * 8.0).floor() as i32;
            let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
            let col_f = (u * 8.0 + shift).fract();
            let row_f = (v * 8.0).fract();
            let edge = row_f < 0.10 || col_f < 0.06;
            let n = tile_noise(u, v, 16, 303);
            if edge {
                shin_h[y * s + x] = 0.20;
                shin_rgb.extend_from_slice(&[125, 120, 118, 255]);
            } else {
                let tile_tone = hash2((u * 8.0 + shift).floor() as i32, row, 71);
                shin_h[y * s + x] = 0.45 + row_f * 0.35 + n * 0.15;
                let c = (198.0 + tile_tone * 35.0 + n * 18.0).min(250.0) as u8;
                shin_rgb.extend_from_slice(&[c, c, c, 255]);
            }
        }
    }

    // 6. Chiseled stone masonry
    let mut stn_rgb = Vec::with_capacity(s * s * 4);
    let mut stn_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let row = (v * 6.0).floor() as i32;
            let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
            let col_f = (u * 5.0 + shift).fract();
            let row_f = (v * 6.0).fract();
            let mortar = row_f < 0.09 || col_f < 0.08;
            let grain = fbm_tile(u, v, 12, 606);
            if mortar {
                stn_h[y * s + x] = 0.18;
                stn_rgb.extend_from_slice(&[135, 132, 126, 255]);
            } else {
                let block_var = hash2((u * 5.0 + shift).floor() as i32, row, 91);
                stn_h[y * s + x] = 0.55 + grain * 0.30;
                let c = (182.0 + block_var * 32.0 + grain * 26.0).min(244.0) as u8;
                stn_rgb.extend_from_slice(&[c, c, (c as f32 * 0.98) as u8, 255]);
            }
        }
    }

    // 6b. Natural stratified alpine granite & basalt (for mountains)
    let mut mtn_rgb = Vec::with_capacity(s * s * 4);
    let mut mtn_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let warp = fbm_tile(u, v, 4, 701);
            let strata = ((u * 2.0 + v * 6.0 + warp * 1.5) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let crack_raw = fbm_tile(u, v, 8, 709);
            let ridge_crack = 1.0 - (crack_raw * 2.0 - 1.0).abs();
            let grain = tile_noise(u, v, 32, 719);
            let h = strata * 0.34 + ridge_crack * 0.46 + grain * 0.20;
            mtn_h[y * s + x] = h;
            let crevice_shade = if ridge_crack < 0.38 { 0.80 } else { 1.0 };
            let val = ((158.0 + h * 88.0) * crevice_shade).clamp(118.0, 248.0);
            let r = val as u8;
            let g = (val * 0.99) as u8;
            let b = (val * 0.97) as u8;
            mtn_rgb.extend_from_slice(&[r, g, b, 255]);
        }
    }

    // 6c. Kiln-fired brickwork (neutral warm base so brick_color tints cleanly)
    let mut brk_rgb = Vec::with_capacity(s * s * 4);
    let mut brk_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let row = (v * 10.0).floor() as i32;
            let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
            let col_f = (u * 5.0 + shift).fract();
            let row_f = (v * 10.0).fract();
            let mortar = row_f < 0.14 || col_f < 0.08;
            let grain = fbm_tile(u, v, 16, 631);
            if mortar {
                brk_h[y * s + x] = 0.20;
                brk_rgb.extend_from_slice(&[206, 198, 184, 255]);
            } else {
                let var = hash2((u * 5.0 + shift).floor() as i32, row, 103);
                brk_h[y * s + x] = 0.62 + grain * 0.25;
                let r = (196.0 + var * 36.0 + grain * 18.0).min(246.0) as u8;
                let g = (146.0 + var * 28.0 + grain * 14.0).min(210.0) as u8;
                let b = (128.0 + var * 24.0 + grain * 12.0).min(190.0) as u8;
                brk_rgb.extend_from_slice(&[r, g, b, 255]);
            }
        }
    }

    // 6d. Golden woven straw thatch
    let mut th_rgb = Vec::with_capacity(s * s * 4);
    let mut th_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let reed = tile_noise(u * 14.0, v * 2.0, 12, 653);
            let tier_step = (v * 6.0).fract();
            let edge = tier_step < 0.11;
            let n = fbm_tile(u, v, 10, 661);
            let h = if edge { 0.22 } else { 0.55 + reed * 0.30 + n * 0.12 };
            th_h[y * s + x] = h;
            let shade = if edge { 0.72 } else { 0.88 + reed * 0.18 };
            let r = (224.0 * shade).min(250.0) as u8;
            let g = (206.0 * shade).min(242.0) as u8;
            let b = (152.0 * shade).min(210.0) as u8;
            th_rgb.extend_from_slice(&[r, g, b, 255]);
        }
    }

    // 6e. Photovoltaic solar panel grid (Digital Age)
    let mut sol_rgb = Vec::with_capacity(s * s * 4);
    let mut sol_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let gx = (u * 6.0).fract();
            let gy = (v * 8.0).fract();
            let frame = u < 0.04 || u > 0.96 || v < 0.04 || v > 0.96;
            let bus = gx < 0.06 || gy < 0.06;
            if frame {
                sol_h[y * s + x] = 0.85;
                sol_rgb.extend_from_slice(&[198, 206, 214, 255]);
            } else if bus {
                sol_h[y * s + x] = 0.52;
                sol_rgb.extend_from_slice(&[136, 164, 198, 255]);
            } else {
                let sheen = ((u + v) * 4.0).sin() * 0.08 + 0.92;
                sol_h[y * s + x] = 0.38;
                sol_rgb.extend_from_slice(&[
                    (28.0 * sheen) as u8,
                    (62.0 * sheen) as u8,
                    (132.0 * sheen) as u8,
                    255,
                ]);
            }
        }
    }

    // 6f. Clean modern architectural composite panels (Digital Age)
    let mut pan_rgb = Vec::with_capacity(s * s * 4);
    let mut pan_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let gx = (u * 4.0).fract();
            let gy = (v * 4.0).fract();
            let seam = gx < 0.04 || gy < 0.04;
            let brush = tile_noise(u * 8.0, v * 2.0, 16, 777) * 0.08;
            if seam {
                pan_h[y * s + x] = 0.22;
                pan_rgb.extend_from_slice(&[154, 162, 172, 255]);
            } else {
                pan_h[y * s + x] = 0.65 + brush;
                let c = (224.0 + brush * 120.0).min(248.0) as u8;
                pan_rgb.extend_from_slice(&[c, c, (c as f32 * 1.02).min(252.0) as u8, 255]);
            }
        }
    }

    // 7. Cobblestone & dirt road pavers
    let mut cob_rgb = Vec::with_capacity(s * s * 4);
    let mut cob_h = vec![0.0_f32; s * s];
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let gx = (u * 6.0).fract() - 0.5;
            let gy = (v * 6.0).fract() - 0.5;
            let d = (gx * gx + gy * gy).sqrt();
            let n = fbm_tile(u, v, 12, 808);
            if d > 0.42 {
                cob_h[y * s + x] = 0.20 + n * 0.1;
                cob_rgb.extend_from_slice(&[122, 98, 68, 255]);
            } else {
                let stone_var = hash2((u * 6.0).floor() as i32, (v * 6.0).floor() as i32, 19);
                cob_h[y * s + x] = 0.65 + (0.42 - d) * 0.45 + n * 0.15;
                let r = (156.0 + stone_var * 35.0) as u8;
                let g = (138.0 + stone_var * 30.0) as u8;
                let b = (110.0 + stone_var * 25.0) as u8;
                cob_rgb.extend_from_slice(&[r, g, b, 255]);
            }
        }
    }

    // 8. Soft alpha-feathered cumulus cloud sprite (replaces hard solid white spheres!)
    let mut cloud_rgb = Vec::with_capacity(s * s * 4);
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            // Multi-lobe soft silhouette so every cloud looks organic and airy
            let mut density = 0.0_f32;
            for &(lx, ly, rx, ry, w) in &[
                (0.50_f32, 0.52_f32, 0.34_f32, 0.25_f32, 1.00_f32),
                (0.32, 0.56, 0.24, 0.20, 0.86),
                (0.68, 0.55, 0.25, 0.21, 0.88),
                (0.46, 0.40, 0.23, 0.20, 0.80),
                (0.58, 0.43, 0.21, 0.18, 0.74),
            ] {
                let dx = (u - lx) / rx;
                let dy = (v - ly) / ry;
                let d = (dx * dx + dy * dy).sqrt();
                let lobe = (1.0 - d).max(0.0);
                let smooth = lobe * lobe * (3.0 - 2.0 * lobe) * w;
                if smooth > density {
                    density = smooth;
                }
            }
            let wispy = fbm_tile(u, v, 4, 941);
            let alpha_f = ((density * 1.18 + (wispy - 0.5) * 0.42).clamp(0.0, 1.0)).powf(1.25);
            // Warm sunlit top fading into soft cool-blue underside shading
            let shade = (1.0 - v * 0.14 + wispy * 0.06).clamp(0.84, 1.0);
            let r = (255.0 * shade).min(255.0) as u8;
            let g = (252.0 * shade).min(255.0) as u8;
            let b = (248.0 * (shade + 0.03).min(1.0)) as u8;
            let a = (alpha_f * 230.0).clamp(0.0, 230.0) as u8;
            cloud_rgb.extend_from_slice(&[r, g, b, a]);
        }
    }
    let mut cloud_img = make_image(size, cloud_rgb, true);
    cloud_img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });

    // 9. Crisp 2x2 supersampled floating Warning Sign icons (amber for missing road, crimson for territory/no marketplace)
    let warning_sign_road = images.add(build_warning_sign_image(128, false));
    let warning_sign_territory = images.add(build_warning_sign_image(128, true));
    let paused_sign = images.add(build_paused_sign_image(128));

    let (terrain_albedo, terrain_normal) =
        load_surface_or_procedural(images, assets_dir, "terrain.png", size, terrain_rgb, &terrain_h, 2.4);
    let (fachwerk_albedo, fachwerk_normal) =
        load_surface_or_procedural(images, assets_dir, "fachwerk.png", size, fach_rgb, &fach_h, 4.2);
    let (timber_albedo, timber_normal) =
        load_surface_or_procedural(images, assets_dir, "timber.png", size, timb_rgb, &timb_h, 3.6);
    let (shingle_albedo, shingle_normal) =
        load_surface_or_procedural(images, assets_dir, "shingle.png", size, shin_rgb, &shin_h, 4.5);
    let (stone_albedo, stone_normal) =
        load_surface_or_procedural(images, assets_dir, "stone.png", size, stn_rgb, &stn_h, 4.2);
    let (brick_albedo, brick_normal) =
        load_surface_or_procedural(images, assets_dir, "brick.png", size, brk_rgb, &brk_h, 4.4);
    let (thatch_albedo, thatch_normal) =
        load_surface_or_procedural(images, assets_dir, "thatch.png", size, th_rgb, &th_h, 4.0);
    let (solar_albedo, solar_normal) =
        load_surface_or_procedural(images, assets_dir, "solar.png", size, sol_rgb, &sol_h, 3.2);
    let (panel_albedo, panel_normal) =
        load_surface_or_procedural(images, assets_dir, "panel.png", size, pan_rgb, &pan_h, 2.8);
    let (mountain_albedo, mountain_normal) =
        load_surface_or_procedural(images, assets_dir, "mountain_rock.png", size, mtn_rgb, &mtn_h, 5.2);
    let (cobble_albedo, cobble_normal) =
        load_surface_or_procedural(images, assets_dir, "cobble.png", size, cob_rgb, &cob_h, 4.5);

    let villager_skin = load_custom_png(assets_dir, "villager_skin.png", false)
        .map(|(img, _, _)| images.add(img))
        .or_else(|| Some(images.add(build_default_villager_skin(128))));
    let sail_emblem = load_custom_png(assets_dir, "sail_emblem.png", false)
        .map(|(img, _, _)| images.add(img))
        .or_else(|| Some(images.add(build_default_sail_emblem(128))));

    ProceduralTextures {
        terrain_albedo,
        terrain_normal,
        water_normal: images.add(height_to_normal_map(size, &water_h, 2.2)),
        fachwerk_albedo,
        fachwerk_normal,
        timber_albedo,
        timber_normal,
        shingle_albedo,
        shingle_normal,
        stone_albedo,
        stone_normal,
        brick_albedo,
        brick_normal,
        thatch_albedo,
        thatch_normal,
        solar_albedo,
        solar_normal,
        panel_albedo,
        panel_normal,
        mountain_albedo,
        mountain_normal,
        cobble_albedo,
        cobble_normal,
        cloud_albedo: images.add(cloud_img),
        warning_sign_road,
        warning_sign_territory,
        paused_sign,
        villager_skin,
        sail_emblem,
    }
}

fn build_default_villager_skin(size: u32) -> Image {
    let s = size as usize;
    let mut data = Vec::with_capacity(s * s * 4);
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let weave = (((u * 28.0).sin() * (v * 28.0).cos()) * 0.04) + 0.96;
            let seam = (u - 0.5).abs() < 0.025 || v < 0.08 || v > 0.92;
            let c = if seam { (188.0 * weave) as u8 } else { (232.0 * weave) as u8 };
            data.extend_from_slice(&[c, (c as f32 * 0.98) as u8, (c as f32 * 0.94) as u8, 255]);
        }
    }
    let mut img = make_image(size, data, true);
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn build_default_sail_emblem(size: u32) -> Image {
    let s = size as usize;
    let mut data = Vec::with_capacity(s * s * 4);
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let dx = (u - 0.5).abs();
            let dy = (v - 0.5).abs();
            let is_border = u < 0.09 || u > 0.91 || v < 0.09 || v > 0.91;
            let star = (dx < 0.055 && dy < 0.25)
                || (dy < 0.055 && dx < 0.25)
                || ((dx + dy) < 0.16 && (dx - dy).abs() < 0.08);
            let col = if is_border {
                [172, 46, 38, 255]
            } else if star {
                [218, 162, 54, 255]
            } else {
                let fold = 236.0 + (v * 18.0).sin() * 10.0;
                [fold as u8, (fold * 0.96) as u8, (fold * 0.87) as u8, 255]
            };
            data.extend_from_slice(&col);
        }
    }
    let mut img = make_image(size, data, true);
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn sd_triangle_2d(p: [f32; 2], p0: [f32; 2], p1: [f32; 2], p2: [f32; 2]) -> f32 {
    let dot = |a: [f32; 2], b: [f32; 2]| a[0] * b[0] + a[1] * b[1];
    let e0 = [p1[0] - p0[0], p1[1] - p0[1]];
    let e1 = [p2[0] - p1[0], p2[1] - p1[1]];
    let e2 = [p0[0] - p2[0], p0[1] - p2[1]];
    let v0 = [p[0] - p0[0], p[1] - p0[1]];
    let v1 = [p[0] - p1[0], p[1] - p1[1]];
    let v2 = [p[0] - p2[0], p[1] - p2[1]];

    let t0 = (dot(v0, e0) / dot(e0, e0)).clamp(0.0, 1.0);
    let t1 = (dot(v1, e1) / dot(e1, e1)).clamp(0.0, 1.0);
    let t2 = (dot(v2, e2) / dot(e2, e2)).clamp(0.0, 1.0);

    let pq0 = [v0[0] - e0[0] * t0, v0[1] - e0[1] * t0];
    let pq1 = [v1[0] - e1[0] * t1, v1[1] - e1[1] * t1];
    let pq2 = [v2[0] - e2[0] * t2, v2[1] - e2[1] * t2];

    let s = (e0[0] * e2[1] - e0[1] * e2[0]).signum();
    let d0_x = dot(pq0, pq0);
    let d0_y = s * (v0[0] * e0[1] - v0[1] * e0[0]);
    let d1_x = dot(pq1, pq1);
    let d1_y = s * (v1[0] * e1[1] - v1[1] * e1[0]);
    let d2_x = dot(pq2, pq2);
    let d2_y = s * (v2[0] * e2[1] - v2[1] * e2[0]);

    let min_x = d0_x.min(d1_x).min(d2_x);
    let min_y = d0_y.min(d1_y).min(d2_y);
    -min_x.sqrt() * min_y.signum()
}

/// Round slate-blue badge with two pale bars: "production paused".
fn build_paused_sign_image(size: u32) -> Image {
    let s = size as usize;
    let mut rgba = Vec::with_capacity(s * s * 4);
    let smooth = |edge0: f32, edge1: f32, x: f32| -> f32 {
        let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    for y in 0..s {
        for x in 0..s {
            let u = (x as f32 + 0.5) / s as f32;
            let v = (y as f32 + 0.5) / s as f32;
            let r = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt();
            // Disc with a dark oak rim and a soft drop shadow underneath
            let disc_a = 1.0 - smooth(0.405, 0.425, r);
            let rim = smooth(0.335, 0.355, r);
            let shadow_r = ((u - 0.5).powi(2) + (v - 0.53).powi(2)).sqrt();
            let shadow_a = (1.0 - smooth(0.40, 0.48, shadow_r)) * 0.38;
            // Two upright bars
            let bar = |cx: f32| -> f32 {
                let dx = (u - cx).abs();
                let dy = (v - 0.5).abs();
                (1.0 - smooth(0.050, 0.064, dx)) * (1.0 - smooth(0.170, 0.184, dy))
            };
            let bars = bar(0.405).max(bar(0.595));

            let slate = [0.27_f32, 0.36, 0.48];
            let oak = [0.16_f32, 0.12, 0.09];
            let parchment = [0.93_f32, 0.88, 0.76];
            let mut col = [
                slate[0] + (oak[0] - slate[0]) * rim,
                slate[1] + (oak[1] - slate[1]) * rim,
                slate[2] + (oak[2] - slate[2]) * rim,
            ];
            for c in 0..3 {
                col[c] += (parchment[c] - col[c]) * bars;
            }
            let (out, a) = if disc_a > 0.001 {
                (col, disc_a.max(shadow_a))
            } else {
                ([0.0, 0.0, 0.0], shadow_a)
            };
            rgba.extend_from_slice(&[
                (out[0] * 255.0) as u8,
                (out[1] * 255.0) as u8,
                (out[2] * 255.0) as u8,
                (a.clamp(0.0, 1.0) * 255.0) as u8,
            ]);
        }
    }
    make_image(size, rgba, true)
}

fn build_warning_sign_image(size: u32, is_territory: bool) -> Image {
    let s = size as usize;
    let mut rgba = Vec::with_capacity(s * s * 4);
    let p0 = [0.50_f32, 0.16_f32];
    let p1 = [0.16_f32, 0.80_f32];
    let p2 = [0.84_f32, 0.80_f32];
    let corner_r = 0.048_f32;

    let sample_uv = |u: f32, v: f32| -> [f32; 4] {
        let sd_tri = sd_triangle_2d([u, v], p0, p1, p2);
        let sd_outer = sd_tri - corner_r;

        // Soft drop shadow offset slightly downward
        let sd_shadow = sd_triangle_2d([u, v - 0.026], p0, p1, p2) - corner_r - 0.018;

        // Outer dark edge border + soft glow/drop shadow
        if sd_outer > 0.020 {
            let shadow_a = if sd_shadow < 0.068 {
                let k = (1.0 - (sd_shadow.max(0.0) / 0.068)).powf(1.8);
                k * 0.48
            } else {
                0.0
            };
            let glow_a = if sd_outer < 0.095 {
                let k = (1.0 - ((sd_outer - 0.020) / 0.075)).clamp(0.0, 1.0).powf(2.1);
                k * 0.42
            } else {
                0.0
            };
            let a = (shadow_a + glow_a).clamp(0.0, 1.0);
            if a <= 0.001 {
                return [0.0, 0.0, 0.0, 0.0];
            }
            let glow_col = if is_territory {
                [0.98, 0.34, 0.24]
            } else {
                [1.00, 0.72, 0.18]
            };
            let w_glow = glow_a / (shadow_a + glow_a);
            return [
                glow_col[0] * w_glow + 0.08 * (1.0 - w_glow),
                glow_col[1] * w_glow + 0.05 * (1.0 - w_glow),
                glow_col[2] * w_glow + 0.03 * (1.0 - w_glow),
                a,
            ];
        }

        // Crisp dark oak / iron outline for instant readability over any terrain or roof
        if sd_outer > 0.0 {
            return [0.18, 0.09, 0.05, 1.0];
        }

        // Thick outer warning rim
        if sd_outer > -0.068 {
            let grad = ((v - 0.12) / 0.72).clamp(0.0, 1.0);
            let bevel = ((sd_outer + 0.034).abs() / 0.034).clamp(0.0, 1.0);
            let lift = (1.0 - bevel) * 0.12;
            if is_territory {
                // Gleaming golden-brass rim around crimson warning sign
                return [
                    (0.95 - grad * 0.16 + lift).clamp(0.0, 1.0),
                    (0.76 - grad * 0.22 + lift).clamp(0.0, 1.0),
                    (0.24 - grad * 0.10 + lift * 0.5).clamp(0.0, 1.0),
                    1.0,
                ];
            } else {
                // Vivid vermilion-crimson rim around amber road warning sign
                return [
                    (0.88 - grad * 0.16 + lift).clamp(0.0, 1.0),
                    (0.18 - grad * 0.07 + lift * 0.4).clamp(0.0, 1.0),
                    (0.13 - grad * 0.05 + lift * 0.3).clamp(0.0, 1.0),
                    1.0,
                ];
            }
        }

        // Thin inner highlight hairline separating rim and face
        let mut col = if is_territory {
            let grad = ((v - 0.20) / 0.58).clamp(0.0, 1.0);
            [
                (0.90 - grad * 0.20).clamp(0.0, 1.0),
                (0.20 - grad * 0.09).clamp(0.0, 1.0),
                (0.16 - grad * 0.06).clamp(0.0, 1.0),
            ]
        } else {
            let grad = ((v - 0.20) / 0.58).clamp(0.0, 1.0);
            [
                (1.00 - grad * 0.04).clamp(0.0, 1.0),
                (0.88 - grad * 0.22).clamp(0.0, 1.0),
                (0.26 - grad * 0.14).clamp(0.0, 1.0),
            ]
        };

        if sd_outer > -0.080 {
            // Subtle warm inner bevel
            col[0] = (col[0] * 0.82).clamp(0.0, 1.0);
            col[1] = (col[1] * 0.80).clamp(0.0, 1.0);
            col[2] = (col[2] * 0.78).clamp(0.0, 1.0);
        }

        // Bold Exclamation Mark "!" centered inside the triangle
        // Tapered vertical stem from v = 0.38..0.57
        let stem_t = ((v - 0.38) / (0.57 - 0.38)).clamp(0.0, 1.0);
        let stem_y = 0.38 + stem_t * (0.57 - 0.38);
        let stem_r = 0.041 * (1.0 - stem_t) + 0.027 * stem_t;
        let sd_stem = ((u - 0.50).powi(2) + (v - stem_y).powi(2)).sqrt() - stem_r;

        // Crisp circular dot at (0.50, 0.695)
        let sd_dot = ((u - 0.50).powi(2) + (v - 0.695).powi(2)).sqrt() - 0.042;
        let sd_bang = sd_stem.min(sd_dot);

        if sd_bang < 0.0 {
            if is_territory {
                return [0.99, 0.96, 0.88, 1.0];
            } else {
                return [0.15, 0.08, 0.04, 1.0];
            }
        } else if sd_bang < 0.012 {
            // Subtle crisp halo around "!"
            let k = 1.0 - sd_bang / 0.012;
            if is_territory {
                col[0] = (col[0] * (1.0 - k * 0.45)).clamp(0.0, 1.0);
                col[1] = (col[1] * (1.0 - k * 0.45)).clamp(0.0, 1.0);
                col[2] = (col[2] * (1.0 - k * 0.45)).clamp(0.0, 1.0);
            } else {
                col[0] = (col[0] + k * 0.12).clamp(0.0, 1.0);
                col[1] = (col[1] + k * 0.10).clamp(0.0, 1.0);
                col[2] = (col[2] + k * 0.08).clamp(0.0, 1.0);
            }
        }

        [col[0], col[1], col[2], 1.0]
    };

    // 2x2 supersampling for silky-smooth anti-aliased silhouette
    for y in 0..s {
        for x in 0..s {
            let mut acc = [0.0_f32; 4];
            let mut alpha_sum = 0.0_f32;
            for sy in [0.25_f32, 0.75] {
                for sx in [0.25_f32, 0.75] {
                    let u = (x as f32 + sx) / size as f32;
                    let v = (y as f32 + sy) / size as f32;
                    let c = sample_uv(u, v);
                    acc[0] += c[0] * c[3];
                    acc[1] += c[1] * c[3];
                    acc[2] += c[2] * c[3];
                    alpha_sum += c[3];
                }
            }
            let a = (alpha_sum * 0.25).clamp(0.0, 1.0);
            let (r, g, b) = if alpha_sum > 0.0001 {
                (
                    (acc[0] / alpha_sum).clamp(0.0, 1.0),
                    (acc[1] / alpha_sum).clamp(0.0, 1.0),
                    (acc[2] / alpha_sum).clamp(0.0, 1.0),
                )
            } else {
                (0.0, 0.0, 0.0)
            };
            rgba.extend_from_slice(&[
                (r * 255.0) as u8,
                (g * 255.0) as u8,
                (b * 255.0) as u8,
                (a * 255.0) as u8,
            ]);
        }
    }

    let mut img = make_image(size, rgba, true);
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_warning_sign_textures_have_clear_corners_and_opaque_symbol() {
        for is_territory in [false, true] {
            let img = build_warning_sign_image(128, is_territory);
            let data = img.data.as_ref().expect("image bytes");
            assert_eq!(data.len(), 128 * 128 * 4);
            // Top-left corner must be completely transparent
            assert_eq!(data[3], 0, "corner alpha should be 0");
            // Center of exclamation stem (64, 60) must be fully opaque
            let stem_idx = (60 * 128 + 64) * 4;
            assert_eq!(data[stem_idx + 3], 255, "exclamation stem should be opaque");
            if is_territory {
                assert!(data[stem_idx] > 220, "territory sign ! should be bright cream");
            } else {
                assert!(data[stem_idx] < 60, "road sign ! should be dark high-contrast");
            }
        }
    }
}
