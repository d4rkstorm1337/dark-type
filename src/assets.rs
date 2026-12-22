use std::f32::consts::{PI, TAU};

#[cfg(not(target_os = "freebsd"))]
use bevy::solari::prelude::RaytracingMesh3d;
use bevy::{
    asset::RenderAssetUsages,
    ecs::hierarchy::ChildSpawnerCommands,
    image::{Image, ImageSampler},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    world_serialization::WorldAsset,
};

use crate::core::WeaponKind;

#[derive(Resource, Clone)]
#[allow(dead_code)]
pub struct GameAssets {
    // Meshes unitaires
    pub cube: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub sphere_lo: Handle<Mesh>,
    pub sphere_planet: Handle<Mesh>,
    pub ico: Handle<Mesh>,
    pub ico1: Handle<Mesh>,
    pub capsule: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub torus: Handle<Mesh>,
    pub sky_sphere: Handle<Mesh>,

    // Matériaux vaisseau joueur
    pub player_hull: Handle<StandardMaterial>,
    pub player_dark: Handle<StandardMaterial>,
    pub player_accent: Handle<StandardMaterial>,
    pub canopy: Handle<StandardMaterial>,

    // Matériaux ennemis / boss
    pub enemy_hull: Handle<StandardMaterial>,
    pub enemy_dark: Handle<StandardMaterial>,
    pub enemy_trim: Handle<StandardMaterial>,
    pub enemy_glow: Handle<StandardMaterial>,
    pub enemy_glow_green: Handle<StandardMaterial>,
    pub boss_hull: Handle<StandardMaterial>,
    pub boss_trim: Handle<StandardMaterial>,
    pub boss_core: Handle<StandardMaterial>,
    /// Matériaux de coque des boss 4 à 10 (émeraude, forge, glace, améthyste, obsidienne, or, oméga).
    pub boss_mats: [Handle<StandardMaterial>; 7],

    // Matériaux émissifs (HDR)
    pub glow_cyan: Handle<StandardMaterial>,
    pub glow_blue: Handle<StandardMaterial>,
    pub glow_red: Handle<StandardMaterial>,
    pub glow_green: Handle<StandardMaterial>,
    pub glow_gold: Handle<StandardMaterial>,
    pub glow_orange: Handle<StandardMaterial>,
    pub glow_magenta: Handle<StandardMaterial>,
    pub glow_white: Handle<StandardMaterial>,

    // Bonus
    pub pickup_mats: [Handle<StandardMaterial>; 5],
    pub pickup_repair: Handle<StandardMaterial>,

    // Décor
    pub asteroid_mats: [Handle<StandardMaterial>; 3],
    pub planet_mats: [Handle<StandardMaterial>; 10],
    pub ring_mats: [Handle<StandardMaterial>; 2],
    pub star_mats: [Handle<StandardMaterial>; 3],
    pub sky_mats: [Handle<StandardMaterial>; 3],
    pub shield_mat: Handle<StandardMaterial>,
    pub station_mat: Handle<StandardMaterial>,

    // Modèles 3D construits dans Blender (GLB)
    pub model_player: Handle<WorldAsset>,
    pub model_drone: Handle<WorldAsset>,
    pub model_interceptor: Handle<WorldAsset>,
    pub model_gunner: Handle<WorldAsset>,
    pub model_bomber: Handle<WorldAsset>,
    pub model_splitter: Handle<WorldAsset>,
    pub model_asteroids: [Handle<WorldAsset>; 3],
    pub model_pod: Handle<WorldAsset>,
    pub model_bosses: [Handle<WorldAsset>; 3],
}

impl GameAssets {
    pub fn weapon_mat(&self, kind: WeaponKind) -> Handle<StandardMaterial> {
        match kind {
            WeaponKind::Pulse => self.glow_cyan.clone(),
            WeaponKind::Spread => self.glow_blue.clone(),
            WeaponKind::Laser => self.glow_red.clone(),
            WeaponKind::Homing => self.glow_green.clone(),
            WeaponKind::Force => self.glow_gold.clone(),
        }
    }
}

pub fn prim(m: impl Into<Mesh>) -> Mesh {
    let m: Mesh = m.into();
    match m.clone().with_generated_tangents() {
        Ok(t) => t,
        Err(_) => m,
    }
}

fn pbr(base: Color, metallic: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: base,
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

fn glow(r: f32, g: f32, b: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.02, 0.02, 0.03),
        emissive: LinearRgba::rgb(r, g, b),
        perceptual_roughness: 0.3,
        metallic: 0.0,
        ..default()
    }
}

fn unlit_texture(tex: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex),
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        ..default()
    }
}

fn lit_texture(tex: Handle<Image>, glow_strength: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex.clone()),
        emissive: LinearRgba::rgb(glow_strength, glow_strength, glow_strength),
        emissive_texture: Some(tex),
        metallic: 0.0,
        perceptual_roughness: 0.9,
        ..default()
    }
}

/// Ajoute un maillage enfant, éventuellement marqué pour le ray tracing (Solari).
pub fn add_part(
    p: &mut ChildSpawnerCommands,
    rt: bool,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    tf: Transform,
) {
    let mut e = p.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), tf));
    #[cfg(not(target_os = "freebsd"))]
    if rt {
        e.insert(RaytracingMesh3d(mesh.clone()));
    }
    #[cfg(target_os = "freebsd")]
    let _ = rt;
}

// ---------------------------------------------------------------------------
// Génération procédurale des textures
// ---------------------------------------------------------------------------

#[inline]
fn hash3i(x: i32, y: i32, z: i32, seed: u64) -> f32 {
    let mut h = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h ^= (x as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= (y as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= (z as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 40) as f32 / 16_777_216.0
}

fn noise3(p: Vec3, seed: u64) -> f32 {
    let fl = p.floor();
    let f = p - fl;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let x = fl.x as i32;
    let y = fl.y as i32;
    let z = fl.z as i32;
    let c000 = hash3i(x, y, z, seed);
    let c100 = hash3i(x + 1, y, z, seed);
    let c010 = hash3i(x, y + 1, z, seed);
    let c110 = hash3i(x + 1, y + 1, z, seed);
    let c001 = hash3i(x, y, z + 1, seed);
    let c101 = hash3i(x + 1, y, z + 1, seed);
    let c011 = hash3i(x, y + 1, z + 1, seed);
    let c111 = hash3i(x + 1, y + 1, z + 1, seed);
    let x00 = c000 + (c100 - c000) * u.x;
    let x10 = c010 + (c110 - c010) * u.x;
    let x01 = c001 + (c101 - c001) * u.x;
    let x11 = c011 + (c111 - c011) * u.x;
    let y0 = x00 + (x10 - x00) * u.y;
    let y1 = x01 + (x11 - x01) * u.y;
    y0 + (y1 - y0) * u.z
}

fn fbm3(mut p: Vec3, seed: u64, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    for o in 0..octaves {
        sum += noise3(p, seed.wrapping_add(o as u64 * 7919)) * amp;
        norm += amp;
        amp *= 0.5;
        p = p * 2.03 + Vec3::new(13.1, 7.7, 3.3);
    }
    sum / norm
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn image_from_rgba(w: u32, h: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

fn make_nebula(seed: u64, palette: [[f32; 3]; 3], accent: [f32; 3]) -> Image {
    let w = 768u32;
    let h = 384u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        let lat = (v - 0.5) * PI;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let lon = u * TAU;
            let dir = Vec3::new(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin());
            let n1 = fbm3(dir * 2.1 + Vec3::new(3.1, 1.7, 9.2), seed, 5);
            let n2 = fbm3(dir * 4.7 + Vec3::new(-5.0, 2.0, 1.0), seed ^ 0xABCD, 4);
            let n3 = fbm3(dir * 9.0 + Vec3::new(8.3, -1.2, 4.4), seed ^ 0x5151, 3);

            let cloud = ((n1 * 1.65 - 0.42).max(0.0)).powf(1.7) * (0.45 + 0.85 * n2);
            let detail = ((n3 - 0.45).max(0.0) * 2.2).clamp(0.0, 1.0);

            let base = [4.0 + 8.0 * n2, 6.0 + 10.0 * n1, 14.0 + 18.0 * n2];
            let mut col = mix3(base, palette[0], cloud * 1.15);
            col = mix3(col, palette[1], (cloud * cloud * 1.1).clamp(0.0, 1.0));
            col = mix3(col, palette[2], detail * cloud * 0.85);
            col = mix3(col, accent, (cloud * detail * 0.6).clamp(0.0, 1.0));

            // Étoiles lointaines dans la texture
            let star_hash = hash3i(x as i32, y as i32, 7, seed ^ 0xFACE_B00C);
            if star_hash > 0.9975 {
                let b = 140.0 + 115.0 * ((star_hash - 0.9975) / 0.0025).clamp(0.0, 1.0);
                let tint = hash3i(x as i32, y as i32, 11, seed ^ 0x1234_5678);
                col = [
                    col[0] + b * (0.75 + 0.25 * tint),
                    col[1] + b * 0.9,
                    col[2] + b * (1.0 - 0.2 * tint),
                ];
            }

            let i = ((y * w + x) * 4) as usize;
            data[i] = col[0].clamp(0.0, 255.0) as u8;
            data[i + 1] = col[1].clamp(0.0, 255.0) as u8;
            data[i + 2] = col[2].clamp(0.0, 255.0) as u8;
            data[i + 3] = 255;
        }
    }
    image_from_rgba(w, h, data)
}

fn make_planet(seed: u64, pal: [[f32; 3]; 4], bands: bool, cracks: bool) -> Image {
    let w = 512u32;
    let h = 256u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        let lat = (v - 0.5) * PI;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let lon = u * TAU;
            let dir = Vec3::new(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin());
            let n = fbm3(dir * 2.4 + Vec3::splat(1.3), seed, 5);
            let n2 = fbm3(dir * 6.0 + Vec3::splat(4.1), seed ^ 0x777, 4);
            let pattern = if bands {
                let warp =
                    (dir.y * 8.5 + n * 3.4 + (n2 - 0.5) * 1.6).sin() * 0.5 + 0.5 + (n2 - 0.5) * 0.5;
                warp.clamp(0.0, 1.0)
            } else {
                (n * 0.75 + n2 * 0.35).clamp(0.0, 1.0)
            };
            let mut col = mix3(pal[0], pal[1], pattern);
            col = mix3(col, pal[2], (pattern * pattern * 0.8).clamp(0.0, 1.0));
            // calottes polaires
            let pole = (dir.y.abs() - 0.82) / 0.18;
            if pole > 0.0 {
                col = mix3(col, pal[3], pole.clamp(0.0, 1.0) * 0.85);
            }
            if cracks {
                let c = fbm3(dir * 5.5 + Vec3::new(9.0, 3.0, 6.0), seed ^ 0xBEEF, 3);
                let ridge = 1.0 - (c * 2.0 - 1.0).abs();
                if ridge > 0.86 {
                    let t = ((ridge - 0.86) / 0.14).clamp(0.0, 1.0);
                    col = mix3(col, [255.0, 120.0, 30.0], t);
                }
            }
            // léger éclairage diffus pour les zones non éclairées
            let i = ((y * w + x) * 4) as usize;
            data[i] = col[0].clamp(0.0, 255.0) as u8;
            data[i + 1] = col[1].clamp(0.0, 255.0) as u8;
            data[i + 2] = col[2].clamp(0.0, 255.0) as u8;
            data[i + 3] = 255;
        }
    }
    image_from_rgba(w, h, data)
}

// ---------------------------------------------------------------------------
// Construction des assets
// ---------------------------------------------------------------------------

pub fn setup_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // --- Meshes unitaires ---
    let cube = meshes.add(prim(Cuboid::new(1.0, 1.0, 1.0)));
    let sphere = meshes.add(prim(Sphere::new(0.5).mesh().uv(40, 20)));
    let sphere_lo = meshes.add(prim(Sphere::new(0.5).mesh().ico(2).unwrap()));
    let sphere_planet = meshes.add(prim(Sphere::new(0.5).mesh().uv(96, 48)));
    let ico = meshes.add(prim(Sphere::new(0.5).mesh().ico(0).unwrap()));
    let ico1 = meshes.add(prim(Sphere::new(0.5).mesh().ico(1).unwrap()));
    let capsule = meshes.add(prim(Capsule3d::new(0.25, 0.5)));
    let cone = meshes.add(prim(Cone {
        radius: 0.5,
        height: 1.0,
    }));
    let cylinder = meshes.add(prim(Cylinder::new(0.5, 1.0)));
    let torus = meshes.add(prim(Torus::new(0.34, 0.5)));
    let sky_sphere = meshes.add(prim(Sphere::new(140.0).mesh().uv(48, 24)));

    // --- Matériaux ---
    let player_hull = materials.add(pbr(Color::srgb(0.9, 0.93, 1.0), 0.12, 0.32));
    let player_dark = materials.add(pbr(Color::srgb(0.15, 0.18, 0.26), 0.2, 0.38));
    let player_accent = materials.add(pbr(Color::srgb(0.9, 0.12, 0.08), 0.35, 0.3));
    let canopy = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.16, 0.34),
        metallic: 0.75,
        perceptual_roughness: 0.04,
        ..default()
    });

    let enemy_hull = materials.add(pbr(Color::srgb(0.42, 0.31, 0.6), 0.4, 0.34));
    let enemy_dark = materials.add(pbr(Color::srgb(0.22, 0.17, 0.32), 0.4, 0.4));
    let enemy_trim = materials.add(pbr(Color::srgb(0.72, 0.68, 0.82), 0.55, 0.28));
    let enemy_glow = materials.add(glow(11.0, 2.0, 0.35));
    let enemy_glow_green = materials.add(glow(1.5, 10.0, 2.0));
    let boss_hull = materials.add(pbr(Color::srgb(0.28, 0.25, 0.38), 0.5, 0.32));
    let boss_trim = materials.add(pbr(Color::srgb(0.8, 0.54, 0.2), 0.65, 0.26));
    let boss_core = materials.add(glow(12.0, 2.2, 0.4));
    let boss_mats = [
        materials.add(pbr(Color::srgb(0.08, 0.34, 0.20), 0.55, 0.28)),
        materials.add(pbr(Color::srgb(0.45, 0.17, 0.05), 0.62, 0.26)),
        materials.add(pbr(Color::srgb(0.36, 0.58, 0.78), 0.5, 0.16)),
        materials.add(pbr(Color::srgb(0.30, 0.13, 0.48), 0.55, 0.24)),
        materials.add(pbr(Color::srgb(0.035, 0.035, 0.055), 0.72, 0.20)),
        materials.add(pbr(Color::srgb(0.78, 0.58, 0.16), 0.82, 0.18)),
        materials.add(pbr(Color::srgb(0.38, 0.04, 0.09), 0.65, 0.24)),
    ];

    let glow_cyan = materials.add(glow(0.4, 6.0, 11.0));
    let glow_blue = materials.add(glow(0.8, 3.2, 12.0));
    let glow_red = materials.add(glow(14.0, 0.8, 1.4));
    let glow_green = materials.add(glow(0.6, 12.0, 2.4));
    let glow_gold = materials.add(glow(12.0, 7.0, 0.7));
    let glow_orange = materials.add(glow(13.0, 3.2, 0.35));
    let glow_magenta = materials.add(glow(11.0, 1.2, 8.0));
    let glow_white = materials.add(glow(9.0, 9.5, 10.5));

    let pickup_mats = [
        materials.add(glow(1.2, 9.0, 14.0)),
        materials.add(glow(1.4, 5.0, 15.0)),
        materials.add(glow(17.0, 1.2, 2.0)),
        materials.add(glow(1.2, 15.0, 3.2)),
        materials.add(glow(15.0, 9.5, 1.0)),
    ];
    let pickup_repair = materials.add(glow(2.0, 13.0, 9.0));

    let shield_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.15, 0.65, 1.0, 0.16),
        emissive: LinearRgba::rgb(0.2, 1.8, 3.2),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    let asteroid_mats = [
        materials.add(pbr(Color::srgb(0.4, 0.34, 0.3), 0.08, 0.9)),
        materials.add(pbr(Color::srgb(0.3, 0.35, 0.44), 0.2, 0.82)),
        materials.add(pbr(Color::srgb(0.48, 0.28, 0.2), 0.12, 0.86)),
    ];

    let station_mat = materials.add(pbr(Color::srgb(0.16, 0.17, 0.24), 0.5, 0.4));

    // --- Textures de planètes ---
    let planet_specs: [(u64, [[f32; 3]; 4], bool, bool); 10] = [
        // océanique
        (
            11,
            [
                [12.0, 42.0, 92.0],
                [24.0, 108.0, 132.0],
                [118.0, 176.0, 128.0],
                [225.0, 235.0, 245.0],
            ],
            false,
            false,
        ),
        // rouge désertique
        (
            22,
            [
                [70.0, 18.0, 12.0],
                [168.0, 52.0, 24.0],
                [220.0, 120.0, 48.0],
                [240.0, 205.0, 175.0],
            ],
            false,
            false,
        ),
        // géante gazeuse ambre
        (
            33,
            [
                [110.0, 42.0, 16.0],
                [220.0, 120.0, 38.0],
                [250.0, 205.0, 110.0],
                [230.0, 180.0, 140.0],
            ],
            true,
            false,
        ),
        // glacée violette
        (
            44,
            [
                [42.0, 28.0, 82.0],
                [96.0, 78.0, 168.0],
                [168.0, 190.0, 230.0],
                [235.0, 245.0, 255.0],
            ],
            false,
            false,
        ),
        // volcanique
        (
            55,
            [
                [24.0, 16.0, 18.0],
                [62.0, 34.0, 30.0],
                [120.0, 66.0, 42.0],
                [160.0, 150.0, 160.0],
            ],
            false,
            true,
        ),
        // lune grise
        (
            66,
            [
                [52.0, 54.0, 62.0],
                [110.0, 112.0, 122.0],
                [165.0, 166.0, 176.0],
                [210.0, 212.0, 222.0],
            ],
            false,
            false,
        ),
        // geante emeraude
        (
            77,
            [
                [8.0, 38.0, 28.0],
                [18.0, 95.0, 58.0],
                [70.0, 190.0, 118.0],
                [205.0, 255.0, 225.0],
            ],
            true,
            false,
        ),
        // geante solaire doree
        (
            88,
            [
                [90.0, 18.0, 6.0],
                [215.0, 82.0, 18.0],
                [255.0, 178.0, 48.0],
                [255.0, 242.0, 190.0],
            ],
            true,
            false,
        ),
        // geante de glace bleue
        (
            99,
            [
                [16.0, 46.0, 78.0],
                [64.0, 138.0, 192.0],
                [168.0, 226.0, 252.0],
                [244.0, 252.0, 255.0],
            ],
            false,
            false,
        ),
        // monde d'obsidienne et d'or
        (
            111,
            [
                [28.0, 20.0, 34.0],
                [105.0, 70.0, 52.0],
                [220.0, 162.0, 72.0],
                [255.0, 236.0, 182.0],
            ],
            false,
            true,
        ),
    ];
    let mut planet_mats_vec = Vec::new();
    for (seed, pal, bands, cracks) in planet_specs {
        let img = images.add(make_planet(seed, pal, bands, cracks));
        planet_mats_vec.push(materials.add(lit_texture(img, 0.12)));
    }
    let planet_mats: [Handle<StandardMaterial>; 10] = planet_mats_vec.try_into().unwrap();

    let ring_mats = [
        materials.add(pbr(Color::srgb(0.62, 0.5, 0.34), 0.2, 0.7)),
        materials.add(pbr(Color::srgb(0.3, 0.45, 0.7), 0.2, 0.65)),
    ];

    let star_mats = [
        materials.add(glow(7.0, 7.5, 9.0)),
        materials.add(glow(2.2, 4.5, 11.0)),
        materials.add(glow(10.0, 5.0, 2.2)),
    ];

    // --- Nébuleuses (3 thèmes) ---
    let neb_specs: [(u64, [[f32; 3]; 3], [f32; 3]); 3] = [
        (
            101,
            [
                [18.0, 48.0, 96.0],
                [36.0, 116.0, 172.0],
                [140.0, 90.0, 200.0],
            ],
            [210.0, 220.0, 235.0],
        ),
        (
            202,
            [
                [78.0, 22.0, 18.0],
                [170.0, 60.0, 28.0],
                [220.0, 140.0, 60.0],
            ],
            [245.0, 190.0, 130.0],
        ),
        (
            303,
            [
                [22.0, 16.0, 52.0],
                [44.0, 140.0, 110.0],
                [140.0, 50.0, 170.0],
            ],
            [150.0, 230.0, 200.0],
        ),
    ];
    let sky_mats: [Handle<StandardMaterial>; 3] = std::array::from_fn(|i| {
        let (seed, pal, accent) = neb_specs[i];
        let img = images.add(make_nebula(seed, pal, accent));
        materials.add(unlit_texture(img))
    });

    let load_glb = |ath: &str| -> Handle<WorldAsset> {
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(ath.to_string()))
    };
    let model_player = load_glb("models/player.glb");
    let model_drone = load_glb("models/enemy_drone.glb");
    let model_interceptor = load_glb("models/enemy_interceptor.glb");
    let model_gunner = load_glb("models/enemy_gunner.glb");
    let model_bomber = load_glb("models/enemy_bomber.glb");
    let model_splitter = load_glb("models/enemy_splitter.glb");
    let model_asteroids = [
        load_glb("models/asteroid_a.glb"),
        load_glb("models/asteroid_b.glb"),
        load_glb("models/asteroid_c.glb"),
    ];
    let model_pod = load_glb("models/pod.glb");
    let model_bosses = [
        load_glb("models/boss_cruiser.glb"),
        load_glb("models/boss_sentinel.glb"),
        load_glb("models/boss_tyrant.glb"),
    ];

    commands.insert_resource(GameAssets {
        cube,
        sphere,
        sphere_lo,
        sphere_planet,
        ico,
        ico1,
        capsule,
        cone,
        cylinder,
        torus,
        sky_sphere,
        player_hull,
        player_dark,
        player_accent,
        canopy,
        enemy_hull,
        enemy_dark,
        enemy_trim,
        enemy_glow,
        enemy_glow_green,
        boss_hull,
        boss_trim,
        boss_core,
        boss_mats,
        glow_cyan,
        glow_blue,
        glow_red,
        glow_green,
        glow_gold,
        glow_orange,
        glow_magenta,
        glow_white,
        pickup_mats,
        pickup_repair,
        asteroid_mats,
        planet_mats,
        ring_mats,
        star_mats,
        sky_mats,
        shield_mat,
        station_mat,
        model_player,
        model_drone,
        model_interceptor,
        model_gunner,
        model_bomber,
        model_splitter,
        model_asteroids,
        model_pod,
        model_bosses,
    });
}
