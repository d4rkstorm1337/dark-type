use bevy::{
    anti_alias::{fxaa::Fxaa, taa::TemporalAntiAliasing},
    camera::Hdr,
    core_pipeline::tonemapping::Tonemapping,
    pbr::{ScreenSpaceAmbientOcclusion, ScreenSpaceReflections},
    post_process::{
        bloom::Bloom,
        effect_stack::{ChromaticAberration, Vignette},
    },
    prelude::*,
};

use crate::{
    assets::GameAssets,
    core::{CameraShake, MenuRoot, Quality, QualityLevel, RtEnabled, Run, SceneRoot},
};

pub struct PlanetSpec {
    pub mat: usize,
    pub pos: [f32; 3],
    pub radius: f32,
    pub ring: Option<usize>,
}

const PLANETS_0: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 0,
        pos: [-26.0, 9.0, -58.0],
        radius: 19.0,
        ring: None,
    },
    PlanetSpec {
        mat: 5,
        pos: [-8.0, -13.0, -50.0],
        radius: 4.5,
        ring: None,
    },
    PlanetSpec {
        mat: 5,
        pos: [22.0, 14.0, -70.0],
        radius: 2.6,
        ring: None,
    },
];

const PLANETS_1: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 2,
        pos: [34.0, -17.0, -82.0],
        radius: 17.0,
        ring: Some(0),
    },
    PlanetSpec {
        mat: 1,
        pos: [-22.0, 13.0, -66.0],
        radius: 10.5,
        ring: None,
    },
    PlanetSpec {
        mat: 4,
        pos: [-6.0, -17.0, -48.0],
        radius: 6.0,
        ring: None,
    },
];

const PLANETS_2: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 3,
        pos: [26.0, 19.0, -78.0],
        radius: 12.0,
        ring: Some(1),
    },
    PlanetSpec {
        mat: 4,
        pos: [-25.0, -12.0, -56.0],
        radius: 9.0,
        ring: None,
    },
    PlanetSpec {
        mat: 5,
        pos: [2.0, -15.0, -52.0],
        radius: 3.4,
        ring: None,
    },
];

const PLANETS_3: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 6,
        pos: [-28.0, 12.0, -72.0],
        radius: 22.0,
        ring: Some(0),
    },
    PlanetSpec {
        mat: 5,
        pos: [18.0, -14.0, -54.0],
        radius: 4.2,
        ring: None,
    },
    PlanetSpec {
        mat: 0,
        pos: [26.0, 16.0, -78.0],
        radius: 3.2,
        ring: None,
    },
];
const PLANETS_4: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 7,
        pos: [26.0, -10.0, -78.0],
        radius: 22.0,
        ring: Some(0),
    },
    PlanetSpec {
        mat: 2,
        pos: [-26.0, 14.0, -66.0],
        radius: 11.0,
        ring: None,
    },
    PlanetSpec {
        mat: 5,
        pos: [-8.0, -16.0, -50.0],
        radius: 4.0,
        ring: None,
    },
];
const PLANETS_5: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 8,
        pos: [-26.0, -10.0, -72.0],
        radius: 18.0,
        ring: Some(1),
    },
    PlanetSpec {
        mat: 3,
        pos: [24.0, 15.0, -66.0],
        radius: 8.5,
        ring: None,
    },
    PlanetSpec {
        mat: 5,
        pos: [4.0, -15.0, -54.0],
        radius: 3.6,
        ring: None,
    },
];
const PLANETS_6: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 3,
        pos: [28.0, 12.0, -76.0],
        radius: 20.0,
        ring: Some(1),
    },
    PlanetSpec {
        mat: 4,
        pos: [-26.0, -12.0, -58.0],
        radius: 8.0,
        ring: None,
    },
    PlanetSpec {
        mat: 0,
        pos: [-6.0, 18.0, -60.0],
        radius: 4.0,
        ring: None,
    },
];
const PLANETS_7: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 4,
        pos: [-28.0, 15.0, -74.0],
        radius: 18.0,
        ring: None,
    },
    PlanetSpec {
        mat: 9,
        pos: [28.0, -12.0, -64.0],
        radius: 11.0,
        ring: Some(0),
    },
    PlanetSpec {
        mat: 5,
        pos: [2.0, -17.0, -52.0],
        radius: 3.4,
        ring: None,
    },
];
const PLANETS_8: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 9,
        pos: [-30.0, 9.0, -76.0],
        radius: 23.0,
        ring: Some(0),
    },
    PlanetSpec {
        mat: 2,
        pos: [22.0, 16.0, -66.0],
        radius: 7.5,
        ring: None,
    },
    PlanetSpec {
        mat: 0,
        pos: [8.0, -15.0, -52.0],
        radius: 3.8,
        ring: None,
    },
];
const PLANETS_9: &[PlanetSpec] = &[
    PlanetSpec {
        mat: 9,
        pos: [0.0, 22.0, -82.0],
        radius: 19.0,
        ring: Some(1),
    },
    PlanetSpec {
        mat: 3,
        pos: [-30.0, -11.0, -62.0],
        radius: 10.0,
        ring: None,
    },
    PlanetSpec {
        mat: 4,
        pos: [27.0, -13.0, -58.0],
        radius: 8.5,
        ring: None,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeStyle {
    Open,
    Citadel,
    CrystalGarden,
    SolarFoundry,
    IceSpires,
    PrismGates,
    Armada,
    GoldenRings,
    OmegaThrone,
}

pub struct Theme {
    pub sky: usize,
    pub ambient_color: Color,
    pub ambient_brightness: f32,
    pub sun_color: Color,
    pub sun_illuminance: f32,
    pub fill_color: Color,
    pub fill_illuminance: f32,
    pub bg_speed: f32,
    pub planets: &'static [PlanetSpec],
    pub style: ThemeStyle,
}

pub fn theme(index: usize) -> Theme {
    match index.min(9) {
        0 => Theme {
            sky: 0,
            ambient_color: Color::srgb(0.55, 0.65, 0.85),
            ambient_brightness: 110.0,
            sun_color: Color::srgb(1.0, 0.98, 0.95),
            sun_illuminance: 34_000.0,
            fill_color: Color::srgb(0.3, 0.5, 1.0),
            fill_illuminance: 2_600.0,
            bg_speed: 1.0,
            planets: PLANETS_0,
            style: ThemeStyle::Open,
        },
        1 => Theme {
            sky: 1,
            ambient_color: Color::srgb(0.85, 0.6, 0.45),
            ambient_brightness: 120.0,
            sun_color: Color::srgb(1.0, 0.88, 0.72),
            sun_illuminance: 34_000.0,
            fill_color: Color::srgb(1.0, 0.35, 0.15),
            fill_illuminance: 2_800.0,
            bg_speed: 1.15,
            planets: PLANETS_1,
            style: ThemeStyle::Open,
        },
        2 => Theme {
            sky: 2,
            ambient_color: Color::srgb(0.55, 0.72, 0.7),
            ambient_brightness: 120.0,
            sun_color: Color::srgb(0.85, 1.0, 0.93),
            sun_illuminance: 34_000.0,
            fill_color: Color::srgb(0.7, 0.3, 1.0),
            fill_illuminance: 3_000.0,
            bg_speed: 1.1,
            planets: PLANETS_2,
            style: ThemeStyle::Citadel,
        },
        3 => Theme {
            sky: 2,
            ambient_color: Color::srgb(0.42, 0.82, 0.62),
            ambient_brightness: 135.0,
            sun_color: Color::srgb(0.82, 1.0, 0.9),
            sun_illuminance: 36_000.0,
            fill_color: Color::srgb(0.16, 0.95, 0.52),
            fill_illuminance: 4_200.0,
            bg_speed: 1.05,
            planets: PLANETS_3,
            style: ThemeStyle::CrystalGarden,
        },
        4 => Theme {
            sky: 1,
            ambient_color: Color::srgb(0.9, 0.58, 0.32),
            ambient_brightness: 135.0,
            sun_color: Color::srgb(1.0, 0.78, 0.42),
            sun_illuminance: 42_000.0,
            fill_color: Color::srgb(1.0, 0.28, 0.08),
            fill_illuminance: 5_000.0,
            bg_speed: 1.2,
            planets: PLANETS_4,
            style: ThemeStyle::SolarFoundry,
        },
        5 => Theme {
            sky: 0,
            ambient_color: Color::srgb(0.55, 0.82, 0.96),
            ambient_brightness: 140.0,
            sun_color: Color::srgb(0.86, 0.96, 1.0),
            sun_illuminance: 36_000.0,
            fill_color: Color::srgb(0.22, 0.62, 1.0),
            fill_illuminance: 4_400.0,
            bg_speed: 0.95,
            planets: PLANETS_5,
            style: ThemeStyle::IceSpires,
        },
        6 => Theme {
            sky: 1,
            ambient_color: Color::srgb(0.72, 0.52, 0.95),
            ambient_brightness: 130.0,
            sun_color: Color::srgb(0.96, 0.86, 1.0),
            sun_illuminance: 37_000.0,
            fill_color: Color::srgb(1.0, 0.25, 0.85),
            fill_illuminance: 4_800.0,
            bg_speed: 1.15,
            planets: PLANETS_6,
            style: ThemeStyle::PrismGates,
        },
        7 => Theme {
            sky: 2,
            ambient_color: Color::srgb(0.34, 0.42, 0.62),
            ambient_brightness: 95.0,
            sun_color: Color::srgb(0.82, 0.88, 1.0),
            sun_illuminance: 32_000.0,
            fill_color: Color::srgb(1.0, 0.16, 0.12),
            fill_illuminance: 3_800.0,
            bg_speed: 1.25,
            planets: PLANETS_7,
            style: ThemeStyle::Armada,
        },
        8 => Theme {
            sky: 1,
            ambient_color: Color::srgb(0.92, 0.76, 0.42),
            ambient_brightness: 140.0,
            sun_color: Color::srgb(1.0, 0.9, 0.66),
            sun_illuminance: 40_000.0,
            fill_color: Color::srgb(1.0, 0.52, 0.16),
            fill_illuminance: 4_400.0,
            bg_speed: 1.1,
            planets: PLANETS_8,
            style: ThemeStyle::GoldenRings,
        },
        _ => Theme {
            sky: 2,
            ambient_color: Color::srgb(0.62, 0.36, 0.58),
            ambient_brightness: 110.0,
            sun_color: Color::srgb(1.0, 0.78, 0.82),
            sun_illuminance: 38_000.0,
            fill_color: Color::srgb(1.0, 0.12, 0.5),
            fill_illuminance: 5_000.0,
            bg_speed: 1.3,
            planets: PLANETS_9,
            style: ThemeStyle::OmegaThrone,
        },
    }
}

#[derive(Resource)]
pub struct WorldTheme {
    pub chapter: usize,
    pub speed: f32,
}

impl Default for WorldTheme {
    fn default() -> Self {
        Self {
            chapter: 0,
            speed: 1.0,
        }
    }
}

#[derive(Component)]
pub struct GameCamera;

#[derive(Component)]
pub struct CameraRig {
    pub focus: Vec3,
}

#[derive(Component)]
pub struct SkySphere;

#[derive(Component)]
pub struct NoRaytrace;

#[derive(Component)]
pub struct Star {
    pub speed: f32,
    pub phase: f32,
    pub base_scale: f32,
    pub twinkle: f32,
}

#[derive(Component)]
pub struct Asteroid {
    pub vel: Vec3,
    pub spin: Vec3,
    pub phase: f32,
    pub amp: f32,
    pub wrap_span: f32,
}

#[derive(Component)]
pub struct ThemeProp;

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct FillLight;

// ---------------------------------------------------------------------------
// Caméra et qualité
// ---------------------------------------------------------------------------

pub fn configure_camera(commands: &mut Commands, entity: Entity, quality: QualityLevel, rt: bool) {
    let mut e = commands.entity(entity);
    // Nettoyage des effets variables
    e.remove::<Bloom>()
        .remove::<ScreenSpaceAmbientOcclusion>()
        .remove::<ScreenSpaceReflections>()
        .remove::<TemporalAntiAliasing>()
        .remove::<Fxaa>()
        .remove::<Vignette>()
        .remove::<ChromaticAberration>();

    match quality {
        QualityLevel::Low => {
            e.insert((
                Msaa::Sample2,
                Bloom {
                    intensity: 0.12,
                    ..Bloom::NATURAL
                },
                Fxaa::default(),
            ));
        }
        QualityLevel::Medium => {
            e.insert((
                Msaa::Off,
                Bloom {
                    intensity: 0.18,
                    ..Bloom::NATURAL
                },
                Fxaa::default(),
                ScreenSpaceAmbientOcclusion::default(),
            ));
        }
        QualityLevel::High => {
            e.insert((
                Msaa::Off,
                Bloom {
                    intensity: 0.24,
                    ..Bloom::NATURAL
                },
                TemporalAntiAliasing::default(),
                ScreenSpaceAmbientOcclusion::default(),
                ScreenSpaceReflections::default(),
            ));
        }
        QualityLevel::Ultra => {
            e.insert((
                Msaa::Off,
                Bloom {
                    intensity: 0.28,
                    ..Bloom::NATURAL
                },
                TemporalAntiAliasing::default(),
                ScreenSpaceAmbientOcclusion::default(),
                ScreenSpaceReflections::default(),
                Vignette::default(),
                ChromaticAberration::default(),
            ));
        }
    }
    #[cfg(not(target_os = "freebsd"))]
    if rt {
        use bevy::camera::Exposure;
        use bevy::{
            camera::CameraMainTextureUsages, render::render_resource::TextureUsages,
            solari::prelude::SolariLighting,
        };
        e.insert((
            CameraMainTextureUsages::default().with(TextureUsages::STORAGE_BINDING),
            Exposure {
                ev100: Exposure::BLENDER.ev100 - 2.2,
            },
            SolariLighting {
                restir: true,
                primary_di_samples: 8,
                secondary_di_samples: 4,
                max_bounces: 1,
                confidence_weight_cap: 16.0,
                ..default()
            },
        ));
    }
}

pub fn spawn_game_camera(commands: &mut Commands, quality: Quality, rt: bool) {
    let entity = commands
        .spawn((
            Camera3d::default(),
            Camera::default(),
            Hdr,
            Transform::from_xyz(0.0, 0.0, 25.0).looking_at(Vec3::ZERO, Vec3::Y),
            Projection::Perspective(PerspectiveProjection {
                fov: 38f32.to_radians(),
                ..default()
            }),
            Tonemapping::TonyMcMapface,
            GameCamera,
            CameraRig { focus: Vec3::ZERO },
            SceneRoot,
        ))
        .id();
    configure_camera(commands, entity, quality.level, rt);
}

pub fn apply_quality_to_cameras(
    mut commands: Commands,
    quality: Res<Quality>,
    rt: Res<RtEnabled>,
    cameras: Query<Entity, With<GameCamera>>,
) {
    if !quality.is_changed() {
        return;
    }
    for entity in &cameras {
        configure_camera(&mut commands, entity, quality.level, rt.0);
    }
}

// ---------------------------------------------------------------------------
// Lumières
// ---------------------------------------------------------------------------

pub fn spawn_lights(commands: &mut Commands, chapter: usize, quality: QualityLevel) {
    let th = theme(chapter);
    let shadows = matches!(quality, QualityLevel::High | QualityLevel::Ultra);
    commands.insert_resource(GlobalAmbientLight {
        color: th.ambient_color,
        brightness: th.ambient_brightness,
        affects_lightmapped_meshes: true,
    });
    commands.spawn((
        DirectionalLight {
            color: th.sun_color,
            illuminance: th.sun_illuminance,
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_rotation(
            Quat::from_rotation_x(-0.55) * Quat::from_rotation_y(0.65) * Quat::from_rotation_z(0.2),
        ),
        SunLight,
        SceneRoot,
    ));
    commands.spawn((
        DirectionalLight {
            color: th.fill_color,
            illuminance: th.fill_illuminance,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_x(0.7) * Quat::from_rotation_y(-0.8)),
        FillLight,
        SceneRoot,
    ));
}

// ---------------------------------------------------------------------------
// Décor spatial
// ---------------------------------------------------------------------------

pub fn spawn_environment(
    commands: &mut Commands,
    assets: &GameAssets,
    chapter: usize,
    quality: QualityLevel,
    rt: bool,
) {
    let th = theme(chapter);

    // Ciel / nébuleuse
    commands.spawn((
        Mesh3d(assets.sky_sphere.clone()),
        MeshMaterial3d(assets.sky_mats[th.sky].clone()),
        Transform::default(),
        SkySphere,
        NoRaytrace,
        SceneRoot,
    ));

    // Étoiles 3D (HDR, bloom)
    let star_count = match quality {
        QualityLevel::Low => 110,
        QualityLevel::Medium => 150,
        QualityLevel::High => 190,
        QualityLevel::Ultra => 230,
    };
    let mut seed = 0x1234_5678u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 33) as u32) as f32 / (1u32 << 31) as f32
    };
    for i in 0..star_count {
        let x = (next() * 2.0 - 1.0) * 80.0;
        let y = (next() * 2.0 - 1.0) * 38.0;
        let z = -20.0 - next() * 70.0;
        let scale = 0.12 + next() * 0.34;
        let mat = assets.star_mats[i % 3].clone();
        commands.spawn((
            Mesh3d(assets.sphere_lo.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(x, y, z).with_scale(Vec3::splat(scale)),
            Star {
                speed: 0.5 + next() * 2.2,
                phase: next() * std::f32::consts::TAU,
                base_scale: scale,
                twinkle: 1.5 + next() * 3.5,
            },
            SceneRoot,
        ));
    }

    // Astéroïdes (champ de profondeur)
    let ast_count = match quality {
        QualityLevel::Low => 24,
        QualityLevel::Medium => 32,
        QualityLevel::High => 40,
        QualityLevel::Ultra => 48,
    };
    for i in 0..ast_count {
        let z = -26.0 + next() * 24.0;
        let big = z < -14.0;
        let scale = if big {
            1.6 + next() * 3.2
        } else {
            0.5 + next() * 1.4
        };
        let x = (next() * 2.0 - 1.0) * 50.0;
        let y = (next() * 2.0 - 1.0) * 18.0;
        let mat_idx = (i + chapter) % 3;
        let speed = if big {
            1.2 + next() * 1.5
        } else {
            1.8 + next() * 2.4
        };
        commands.spawn((
            Mesh3d(assets.ico1.clone()),
            MeshMaterial3d(assets.asteroid_mats[mat_idx].clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    next() * 6.0,
                    next() * 6.0,
                    next() * 6.0,
                ))
                .with_scale(Vec3::new(
                    scale,
                    scale * (0.7 + next() * 0.3),
                    scale * (0.65 + next() * 0.3),
                )),
            Asteroid {
                vel: Vec3::new(-speed * th.bg_speed, 0.0, 0.0),
                spin: Vec3::new(
                    (next() - 0.5) * 0.8,
                    (next() - 0.5) * 0.8,
                    (next() - 0.5) * 0.8,
                ),
                phase: next() * std::f32::consts::TAU,
                amp: 0.2 + next() * 0.6,
                wrap_span: 100.0,
            },
            SceneRoot,
        ));
    }
    // Quelques rochers au premier plan pour la parallaxe
    for i in 0..6 {
        let x = (next() * 2.0 - 1.0) * 55.0;
        let y = if next() > 0.5 {
            5.0 + next() * 4.0
        } else {
            -5.0 - next() * 4.0
        };
        let scale = 0.25 + next() * 0.5;
        let z = 5.0 + next() * 3.0;
        let mat_idx = (i + chapter) % 3;
        commands.spawn((
            Mesh3d(assets.ico1.clone()),
            MeshMaterial3d(assets.asteroid_mats[mat_idx].clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    next() * 6.0,
                    next() * 6.0,
                    0.0,
                ))
                .with_scale(Vec3::new(scale, scale * 0.75, scale)),
            Asteroid {
                vel: Vec3::new(-(5.0 + next() * 4.0) * th.bg_speed, 0.0, 0.0),
                spin: Vec3::new((next() - 0.5) * 1.6, (next() - 0.5) * 1.6, 0.0),
                phase: next() * std::f32::consts::TAU,
                amp: 0.1,
                wrap_span: 130.0,
            },
            SceneRoot,
        ));
    }

    spawn_theme_props(commands, assets, chapter, rt);
}

fn spawn_prop(
    commands: &mut Commands,
    _assets: &GameAssets,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    tf: Transform,
) {
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        tf,
        ThemeProp,
        SceneRoot,
    ));
}

fn spawn_theme_light(commands: &mut Commands, color: Color, intensity: f32, pos: Vec3) {
    commands.spawn((
        PointLight {
            color,
            intensity,
            range: 80.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(pos),
        ThemeProp,
        SceneRoot,
    ));
}

pub fn spawn_theme_props(commands: &mut Commands, assets: &GameAssets, chapter: usize, _rt: bool) {
    let th = theme(chapter);
    for spec in th.planets {
        commands.spawn((
            Mesh3d(assets.sphere_planet.clone()),
            MeshMaterial3d(assets.planet_mats[spec.mat].clone()),
            Transform::from_xyz(spec.pos[0], spec.pos[1], spec.pos[2])
                .with_rotation(Quat::from_rotation_z(0.35))
                .with_scale(Vec3::splat(spec.radius * 2.0)),
            ThemeProp,
            SceneRoot,
        ));
        if let Some(ring_idx) = spec.ring {
            commands.spawn((
                Mesh3d(assets.torus.clone()),
                MeshMaterial3d(assets.ring_mats[ring_idx].clone()),
                Transform::from_xyz(spec.pos[0], spec.pos[1], spec.pos[2])
                    .with_rotation(Quat::from_rotation_x(1.25) * Quat::from_rotation_z(0.25))
                    .with_scale(Vec3::new(
                        spec.radius * 4.4,
                        spec.radius * 0.06,
                        spec.radius * 4.4,
                    )),
                ThemeProp,
                SceneRoot,
            ));
        }
    }

    match th.style {
        ThemeStyle::Open => {}
        ThemeStyle::Citadel => {
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.station_mat,
                Transform::from_xyz(-16.0, 6.0, -74.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(50.0, 2.4, 50.0)),
            );
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.boss_trim,
                Transform::from_xyz(-16.0, 6.0, -73.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(35.0, 1.0, 35.0)),
            );
            let towers = [
                (-28.0, -17.0, -62.0, 1.7, 12.0, 1.7),
                (-22.0, 22.0, -66.0, 2.0, 9.0, 2.0),
                (11.0, -21.0, -64.0, 1.8, 10.0, 1.8),
                (26.0, 10.0, -68.0, 2.2, 13.0, 2.2),
                (-42.0, 9.0, -72.0, 2.0, 15.0, 2.0),
            ];
            for (x, y, z, sx, sy, sz) in towers {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.station_mat,
                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.glow_green,
                    Transform::from_xyz(x, y, z + 1.5).with_scale(Vec3::new(
                        sx * 0.25,
                        sy * 0.8,
                        0.12,
                    )),
                );
            }
        }
        ThemeStyle::CrystalGarden => {
            let crystals = [
                (-40.0, -14.0, -58.0, 2.2, 15.0, 0.2),
                (-34.0, 18.0, -66.0, 1.8, 11.0, -0.35),
                (38.0, -17.0, -62.0, 2.4, 16.0, -0.15),
                (30.0, 21.0, -72.0, 1.6, 10.0, 0.3),
                (-10.0, -22.0, -74.0, 2.0, 12.0, 0.1),
                (12.0, 24.0, -70.0, 1.9, 13.0, -0.2),
            ];
            for (x, y, z, sx, sy, rz) in crystals {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cone,
                    &assets.boss_mats[0],
                    Transform::from_xyz(x, y, z)
                        .with_rotation(Quat::from_rotation_z(rz))
                        .with_scale(Vec3::new(sx, sy, sx)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.sphere_lo,
                    &assets.glow_green,
                    Transform::from_xyz(x - rz * y * 0.3, y + sy * 0.45, z)
                        .with_scale(Vec3::splat(1.1)),
                );
            }
            for i in 0..14 {
                let a = i as f32 * 2.399;
                let r = 22.0 + (i % 4) as f32 * 5.0;
                spawn_prop(
                    commands,
                    assets,
                    &assets.ico1,
                    &assets.glow_green,
                    Transform::from_xyz(
                        a.cos() * r,
                        a.sin() * r * 0.55,
                        -48.0 - (i % 3) as f32 * 7.0,
                    )
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, a, a * 0.7, 0.0))
                    .with_scale(Vec3::splat(0.6 + (i % 3) as f32 * 0.25)),
                );
            }
            spawn_theme_light(
                commands,
                Color::srgb(0.2, 1.0, 0.55),
                48_000.0,
                Vec3::new(-20.0, 8.0, -42.0),
            );
        }
        ThemeStyle::SolarFoundry => {
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.boss_trim,
                Transform::from_xyz(26.0, -10.0, -77.0)
                    .with_rotation(Quat::from_rotation_x(1.25) * Quat::from_rotation_z(0.2))
                    .with_scale(Vec3::new(80.0, 1.6, 80.0)),
            );
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.glow_orange,
                Transform::from_xyz(26.0, -10.0, -75.0)
                    .with_rotation(Quat::from_rotation_x(1.1) * Quat::from_rotation_z(-0.25))
                    .with_scale(Vec3::new(64.0, 0.7, 64.0)),
            );
            let platforms = [
                (-38.0, -14.0, -56.0, 8.0, 1.4, 4.0),
                (-32.0, 17.0, -66.0, 6.0, 1.2, 3.0),
                (34.0, 18.0, -68.0, 7.0, 1.3, 3.5),
                (8.0, -23.0, -60.0, 5.0, 1.0, 2.6),
            ];
            for (x, y, z, sx, sy, sz) in platforms {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.boss_mats[1],
                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.glow_orange,
                    Transform::from_xyz(x, y + sy * 0.7, z).with_scale(Vec3::new(
                        sx * 0.78,
                        0.16,
                        sz * 0.3,
                    )),
                );
            }
            for i in 0..10 {
                let a = i as f32 * 0.63;
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.glow_gold,
                    Transform::from_xyz(
                        a.cos() * 30.0,
                        -18.0 + (i % 5) as f32 * 9.0,
                        -52.0 - (i % 3) as f32 * 6.0,
                    )
                    .with_rotation(Quat::from_rotation_z(a))
                    .with_scale(Vec3::new(0.5, 1.4, 0.5)),
                );
            }
            spawn_theme_light(
                commands,
                Color::srgb(1.0, 0.45, 0.12),
                52_000.0,
                Vec3::new(15.0, -5.0, -45.0),
            );
        }
        ThemeStyle::IceSpires => {
            let spires = [
                (-42.0, -12.0, -56.0, 2.8, 22.0),
                (-36.0, 14.0, -64.0, 2.2, 16.0),
                (40.0, -16.0, -58.0, 3.0, 24.0),
                (33.0, 19.0, -68.0, 2.4, 18.0),
                (-14.0, -24.0, -74.0, 2.4, 20.0),
                (16.0, 25.0, -72.0, 2.6, 19.0),
            ];
            for (x, y, z, sx, sy) in spires {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cylinder,
                    &assets.planet_mats[8],
                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sx)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.cone,
                    &assets.glow_cyan,
                    Transform::from_xyz(x, y + sy * 0.48, z).with_scale(Vec3::new(
                        sx * 0.9,
                        sy * 0.28,
                        sx * 0.9,
                    )),
                );
            }
            for i in 0..16 {
                let a = i as f32 * 1.9;
                let r = 18.0 + (i % 4) as f32 * 6.0;
                spawn_prop(
                    commands,
                    assets,
                    &assets.ico,
                    &assets.glow_white,
                    Transform::from_xyz(
                        a.cos() * r,
                        a.sin() * r * 0.5,
                        -44.0 - (i % 3) as f32 * 8.0,
                    )
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, a, a * 0.6, a * 1.4))
                    .with_scale(Vec3::splat(0.5 + (i % 3) as f32 * 0.3)),
                );
            }
            spawn_theme_light(
                commands,
                Color::srgb(0.42, 0.82, 1.0),
                50_000.0,
                Vec3::new(-5.0, 5.0, -42.0),
            );
        }
        ThemeStyle::PrismGates => {
            let gates = [
                (-36.0, 7.0, -62.0, 15.0, &assets.glow_magenta),
                (36.0, 8.0, -66.0, 17.0, &assets.glow_cyan),
                (0.0, 24.0, -82.0, 13.0, &assets.glow_gold),
            ];
            for (x, y, z, scale, mat) in gates {
                spawn_prop(
                    commands,
                    assets,
                    &assets.torus,
                    mat,
                    Transform::from_xyz(x, y, z)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(scale, 0.55, scale)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.torus,
                    &assets.boss_mats[3],
                    Transform::from_xyz(x, y, z - 1.0)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(scale * 0.72, 1.2, scale * 0.72)),
                );
            }
            for i in 0..14 {
                let a = i as f32 * 0.9;
                let x = -34.0 + (i % 5) as f32 * 17.0;
                let y = -16.0 + (i % 3) as f32 * 15.0;
                spawn_prop(
                    commands,
                    assets,
                    &assets.ico,
                    if i % 3 == 0 {
                        &assets.glow_magenta
                    } else if i % 3 == 1 {
                        &assets.glow_cyan
                    } else {
                        &assets.glow_gold
                    },
                    Transform::from_xyz(x, y, -48.0 - (i % 4) as f32 * 6.0)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, a, a * 1.3, a * 0.7))
                        .with_scale(Vec3::new(1.2, 1.7, 1.2)),
                );
            }
            spawn_theme_light(
                commands,
                Color::srgb(1.0, 0.22, 0.86),
                50_000.0,
                Vec3::new(-22.0, 5.0, -44.0),
            );
            spawn_theme_light(
                commands,
                Color::srgb(0.3, 0.75, 1.0),
                42_000.0,
                Vec3::new(24.0, 4.0, -44.0),
            );
        }
        ThemeStyle::Armada => {
            let ships = [
                (-40.0, 15.0, -60.0, 9.0, 1.6, 2.6),
                (-28.0, -16.0, -68.0, 11.0, 1.8, 3.0),
                (38.0, 18.0, -70.0, 10.0, 1.8, 3.0),
                (28.0, -14.0, -62.0, 8.0, 1.4, 2.4),
                (-6.0, 25.0, -78.0, 12.0, 2.0, 3.4),
                (12.0, -25.0, -76.0, 10.0, 1.8, 3.0),
            ];
            for (i, (x, y, z, sx, sy, sz)) in ships.into_iter().enumerate() {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.boss_mats[4],
                    Transform::from_xyz(x, y, z)
                        .with_rotation(Quat::from_rotation_z(if i % 2 == 0 { 0.08 } else { -0.1 }))
                        .with_scale(Vec3::new(sx, sy, sz)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.cone,
                    &assets.boss_mats[4],
                    Transform::from_xyz(x - sx * 0.55, y, z)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(sy * 1.4, sx * 0.45, sy * 1.4)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.sphere_lo,
                    &assets.glow_red,
                    Transform::from_xyz(x + sx * 0.52, y, z).with_scale(Vec3::splat(0.9)),
                );
            }
            for i in 0..18 {
                let x = -44.0 + (i % 6) as f32 * 17.0;
                let y = -22.0 + (i % 4) as f32 * 14.0;
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.glow_red,
                    Transform::from_xyz(x, y, -44.0 - (i % 3) as f32 * 7.0)
                        .with_scale(Vec3::new(0.35, 0.35, 2.2)),
                );
            }
            spawn_theme_light(
                commands,
                Color::srgb(1.0, 0.16, 0.12),
                52_000.0,
                Vec3::new(8.0, 12.0, -44.0),
            );
        }
        ThemeStyle::GoldenRings => {
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.boss_mats[5],
                Transform::from_xyz(-30.0, 9.0, -75.0)
                    .with_rotation(Quat::from_rotation_x(1.22) * Quat::from_rotation_z(0.22))
                    .with_scale(Vec3::new(68.0, 1.2, 68.0)),
            );
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.glow_gold,
                Transform::from_xyz(-30.0, 9.0, -73.0)
                    .with_rotation(Quat::from_rotation_x(1.05) * Quat::from_rotation_z(-0.28))
                    .with_scale(Vec3::new(84.0, 0.5, 84.0)),
            );
            let spires = [
                (-40.0, -15.0, -58.0, 1.4, 15.0),
                (-34.0, 20.0, -68.0, 1.2, 11.0),
                (38.0, -18.0, -62.0, 1.5, 16.0),
                (32.0, 22.0, -72.0, 1.3, 12.0),
            ];
            for (x, y, z, sx, sy) in spires {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.boss_mats[5],
                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sx)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.glow_gold,
                    Transform::from_xyz(x, y, z + 1.2).with_scale(Vec3::new(
                        sx * 0.35,
                        sy * 0.8,
                        0.2,
                    )),
                );
            }
            for i in 0..12 {
                let a = i as f32 * 0.52;
                spawn_prop(
                    commands,
                    assets,
                    &assets.sphere_lo,
                    &assets.glow_white,
                    Transform::from_xyz(-30.0 + a.cos() * 36.0, 9.0 + a.sin() * 24.0, -60.0)
                        .with_scale(Vec3::splat(0.8)),
                );
            }
            spawn_theme_light(
                commands,
                Color::srgb(1.0, 0.78, 0.3),
                56_000.0,
                Vec3::new(-20.0, 8.0, -42.0),
            );
        }
        ThemeStyle::OmegaThrone => {
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.boss_mats[6],
                Transform::from_xyz(0.0, 6.0, -74.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(58.0, 2.0, 58.0)),
            );
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.glow_magenta,
                Transform::from_xyz(0.0, 6.0, -72.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(42.0, 0.8, 42.0)),
            );
            spawn_prop(
                commands,
                assets,
                &assets.torus,
                &assets.boss_trim,
                Transform::from_xyz(0.0, 6.0, -73.0)
                    .with_rotation(
                        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
                            * Quat::from_rotation_z(0.3),
                    )
                    .with_scale(Vec3::new(30.0, 0.5, 30.0)),
            );
            let obelisks = [
                (-34.0, -18.0, -58.0, 2.0, 17.0),
                (-24.0, 24.0, -68.0, 1.8, 13.0),
                (34.0, -19.0, -60.0, 2.2, 18.0),
                (26.0, 23.0, -70.0, 1.8, 14.0),
                (0.0, -26.0, -66.0, 2.4, 16.0),
            ];
            for (x, y, z, sx, sy) in obelisks {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.boss_mats[4],
                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sx)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.glow_red,
                    Transform::from_xyz(x, y, z + 1.2).with_scale(Vec3::new(
                        sx * 0.3,
                        sy * 0.82,
                        0.18,
                    )),
                );
            }
            for (x, y, z, sx, sy, sz) in [
                (-44.0, 0.0, -52.0, 9.0, 1.2, 3.0),
                (44.0, 0.0, -52.0, 9.0, 1.2, 3.0),
                (0.0, 38.0, -64.0, 12.0, 1.0, 3.0),
            ] {
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.boss_mats[4],
                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz)),
                );
                spawn_prop(
                    commands,
                    assets,
                    &assets.cube,
                    &assets.glow_magenta,
                    Transform::from_xyz(x, y, z + 1.2).with_scale(Vec3::new(sx * 0.8, 0.16, 0.2)),
                );
            }
            spawn_theme_light(
                commands,
                Color::srgb(1.0, 0.12, 0.45),
                56_000.0,
                Vec3::new(-15.0, 6.0, -42.0),
            );
            spawn_theme_light(
                commands,
                Color::srgb(0.25, 0.65, 1.0),
                42_000.0,
                Vec3::new(18.0, 10.0, -42.0),
            );
        }
    }
}

pub fn apply_theme_change(
    mut commands: Commands,
    assets: Res<GameAssets>,
    run: Res<Run>,
    mut world_theme: ResMut<WorldTheme>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sky_q: Query<&mut MeshMaterial3d<StandardMaterial>, With<SkySphere>>,
    mut sun_q: Query<&mut DirectionalLight, (With<SunLight>, Without<FillLight>)>,
    mut fill_q: Query<&mut DirectionalLight, (With<FillLight>, Without<SunLight>)>,
    props: Query<Entity, With<ThemeProp>>,
) {
    if world_theme.chapter == run.chapter {
        return;
    }
    world_theme.chapter = run.chapter;
    let th = theme(run.chapter);
    world_theme.speed = th.bg_speed;
    for e in &props {
        commands.entity(e).despawn();
    }
    spawn_theme_props(&mut commands, &assets, run.chapter, false);
    for mut mat in &mut sky_q {
        mat.0 = assets.sky_mats[th.sky].clone();
    }
    ambient.color = th.ambient_color;
    ambient.brightness = th.ambient_brightness;
    for mut light in &mut sun_q {
        light.color = th.sun_color;
        light.illuminance = th.sun_illuminance;
    }
    for mut light in &mut fill_q {
        light.color = th.fill_color;
        light.illuminance = th.fill_illuminance;
    }
}

// ---------------------------------------------------------------------------
// Animation du décor
// ---------------------------------------------------------------------------

pub fn animate_backdrop(
    time: Res<Time>,
    cam_q: Query<
        &Transform,
        (
            With<GameCamera>,
            Without<Asteroid>,
            Without<Star>,
            Without<SkySphere>,
        ),
    >,
    mut stars: Query<
        (&mut Transform, &Star),
        (Without<Asteroid>, Without<SkySphere>, Without<GameCamera>),
    >,
    mut asteroids: Query<
        (&mut Transform, &Asteroid),
        (Without<Star>, Without<SkySphere>, Without<GameCamera>),
    >,
    mut sky: Query<
        &mut Transform,
        (
            With<SkySphere>,
            Without<Star>,
            Without<Asteroid>,
            Without<GameCamera>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let cam_x = cam_q.single().map(|tf| tf.translation.x).unwrap_or(0.0);

    for (mut tf, star) in &mut stars {
        let tw = 0.75 + 0.35 * (t * star.twinkle + star.phase).sin();
        tf.scale = Vec3::splat(star.base_scale * tw);
        tf.translation.x -= star.speed * dt;
        tf.translation.y += (t * 0.3 + star.phase).sin() * 0.05 * dt;
        if tf.translation.x < cam_x - 85.0 {
            tf.translation.x += 170.0;
        }
    }

    for (mut tf, ast) in &mut asteroids {
        tf.translation += ast.vel * dt;
        tf.translation.y += (t * 0.2 + ast.phase).sin() * ast.amp * dt;
        tf.rotate_local_x(ast.spin.x * dt);
        tf.rotate_local_y(ast.spin.y * dt);
        tf.rotate_local_z(ast.spin.z * dt);
        if tf.translation.x < cam_x - ast.wrap_span * 0.6 {
            tf.translation.x += ast.wrap_span * 1.2;
            tf.translation.y = ((t * 0.17 + ast.phase * 3.7).sin()) * 15.0;
        } else if tf.translation.x > cam_x + ast.wrap_span * 0.6 {
            tf.translation.x -= ast.wrap_span * 1.2;
        }
    }

    if let Ok(mut tf) = sky.single_mut() {
        tf.rotate_y(0.004 * dt);
    }
}

pub fn update_game_camera(
    time: Res<Time>,
    shake: Res<CameraShake>,
    player_q: Query<&Transform, (With<crate::player::Player>, Without<GameCamera>)>,
    mut cam_q: Query<(&mut Transform, &mut CameraRig), With<GameCamera>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut tf, mut rig)) = cam_q.single_mut() else {
        return;
    };
    let mut sum = Vec3::ZERO;
    let mut count = 0.0;
    for tf in &player_q {
        sum += tf.translation;
        count += 1.0;
    }
    let (px, py) = if count > 0.0 {
        (sum.x / count, sum.y / count)
    } else {
        (-9.0, 0.0)
    };
    let target = Vec3::new(px * 0.22 + 0.8, py * 0.32, 0.0);
    let lerp = 1.0 - (-dt * 7.0).exp();
    rig.focus = rig.focus.lerp(target, lerp);

    let t = time.elapsed_secs();
    let amt = shake.trauma * shake.trauma;
    let sx = (t * 57.3).sin() * 0.55 * amt + (t * 91.7).cos() * 0.25 * amt;
    let sy = (t * 63.1).cos() * 0.45 * amt + (t * 83.3).sin() * 0.2 * amt;
    let roll = (t * 47.9).sin() * 0.035 * amt;

    let pos = Vec3::new(rig.focus.x + sx, rig.focus.y + sy, 25.5);
    *tf = Transform::from_translation(pos)
        .looking_at(
            Vec3::new(rig.focus.x * 0.75, rig.focus.y * 0.85, 0.0),
            Vec3::Y,
        )
        .with_rotation(
            Transform::from_translation(pos)
                .looking_at(
                    Vec3::new(rig.focus.x * 0.75, rig.focus.y * 0.85, 0.0),
                    Vec3::Y,
                )
                .rotation
                * Quat::from_rotation_z(roll),
        );
}

pub fn decay_camera_shake(time: Res<Time>, mut shake: ResMut<CameraShake>) {
    let dt = time.delta_secs();
    shake.trauma = (shake.trauma - dt * 1.35).max(0.0);
}

// ---------------------------------------------------------------------------
// Scène de menu
// ---------------------------------------------------------------------------

#[derive(Component)]
pub struct MenuHero;

pub fn spawn_menu_scene(
    mut commands: Commands,
    assets: Res<GameAssets>,
    quality: Res<Quality>,
    rt: Res<RtEnabled>,
) {
    spawn_game_camera(&mut commands, *quality, rt.0);
    spawn_lights(&mut commands, 0, quality.level);
    spawn_environment(&mut commands, &assets, 0, quality.level, rt.0);

    let hero = crate::models::spawn_player_ship(
        &mut commands,
        &assets,
        rt.0,
        0,
        Transform::from_xyz(11.0, 3.2, 0.0).with_scale(Vec3::splat(1.65)),
    );
    commands.entity(hero).insert((MenuHero, MenuRoot));
}

pub fn animate_menu_camera(
    time: Res<Time>,
    mut cam_q: Query<&mut Transform, (With<GameCamera>, Without<MenuHero>)>,
    mut hero_q: Query<(&mut Transform, &MenuHero)>,
) {
    let t = time.elapsed_secs();
    if let Ok(mut tf) = cam_q.single_mut() {
        let x = 0.2 + (t * 0.16).sin() * 1.6;
        let y = 1.2 + (t * 0.23).sin() * 0.6;
        *tf = Transform::from_xyz(x, y, 24.5).looking_at(Vec3::new(5.4, 0.4, 0.0), Vec3::Y);
    }
    if let Ok((mut tf, _)) = hero_q.single_mut() {
        tf.translation.y = 3.2 + (t * 1.1).sin() * 0.4;
        tf.rotation = Quat::from_rotation_y(-0.42 + (t * 0.35).sin() * 0.28)
            * Quat::from_rotation_z((t * 0.8).sin() * 0.12);
    }
}

/// Ajoute automatiquement les maillages à la scène ray-tracée (Solari) quand le RT est actif.
#[cfg(not(target_os = "freebsd"))]
pub fn sync_raytracing_meshes(
    mut commands: Commands,
    rt: Res<RtEnabled>,
    meshes: Query<
        (Entity, &Mesh3d),
        (
            Without<bevy::solari::prelude::RaytracingMesh3d>,
            Without<NoRaytrace>,
        ),
    >,
) {
    if !rt.0 {
        return;
    }
    for (entity, mesh) in &meshes {
        commands
            .entity(entity)
            .insert(bevy::solari::prelude::RaytracingMesh3d(mesh.0.clone()));
    }
}

/// Pas de ray tracing sur PS5 : système no-op qui garde le même point d'ancrage.
#[cfg(target_os = "freebsd")]
pub fn sync_raytracing_meshes() {}
