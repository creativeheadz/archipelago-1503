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
    pub mountain_albedo: Handle<Image>,
    pub mountain_normal: Handle<Image>,
    pub cobble_albedo: Handle<Image>,
    pub cobble_normal: Handle<Image>,
    pub cloud_albedo: Handle<Image>,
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
    let size = 128_u32;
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

    // 3. Fachwerk (half-timbered Anno plaster + oak beams!)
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
    let (mountain_albedo, mountain_normal) =
        load_surface_or_procedural(images, assets_dir, "mountain_rock.png", size, mtn_rgb, &mtn_h, 5.2);
    let (cobble_albedo, cobble_normal) =
        load_surface_or_procedural(images, assets_dir, "cobble.png", size, cob_rgb, &cob_h, 4.5);

    let villager_skin = load_custom_png(assets_dir, "villager_skin.png", false)
        .map(|(img, _, _)| images.add(img));
    let sail_emblem = load_custom_png(assets_dir, "sail_emblem.png", false)
        .map(|(img, _, _)| images.add(img));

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
        mountain_albedo,
        mountain_normal,
        cobble_albedo,
        cobble_normal,
        cloud_albedo: images.add(cloud_img),
        villager_skin,
        sail_emblem,
    }
}
