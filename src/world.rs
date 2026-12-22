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
    pub station: bool,
}

pub fn theme(index: usize) -> Theme {
    match index % 3 {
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
            station: false,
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
            station: false,
        },
        _ => Theme {
            sky: 2,
            ambient_color: Color::srgb(0.55, 0.72, 0.7),
            ambient_brightness: 120.0,
            sun_color: Color::srgb(0.85, 1.0, 0.93),
            sun_illuminance: 34_000.0,
            fill_color: Color::srgb(0.7, 0.3, 1.0),
            fill_illuminance: 3_000.0,
            bg_speed: 1.1,
            planets: PLANETS_2,
            station: true,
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

    if th.station {
        // Mégastructure de la citadelle du vide
        commands.spawn((
            Mesh3d(assets.torus.clone()),
            MeshMaterial3d(assets.station_mat.clone()),
            Transform::from_xyz(-16.0, 6.0, -74.0)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(50.0, 2.4, 50.0)),
            ThemeProp,
            SceneRoot,
        ));
        commands.spawn((
            Mesh3d(assets.torus.clone()),
            MeshMaterial3d(assets.boss_trim.clone()),
            Transform::from_xyz(-16.0, 6.0, -73.0)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(35.0, 1.0, 35.0)),
            ThemeProp,
            SceneRoot,
        ));
        // Tours / pylônes
        let towers = [
            (-28.0, -17.0, -62.0, 1.7, 12.0, 1.7),
            (-22.0, 22.0, -66.0, 2.0, 9.0, 2.0),
            (11.0, -21.0, -64.0, 1.8, 10.0, 1.8),
            (26.0, 10.0, -68.0, 2.2, 13.0, 2.2),
            (-42.0, 9.0, -72.0, 2.0, 15.0, 2.0),
        ];
        for (x, y, z, sx, sy, sz) in towers {
            commands.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.station_mat.clone()),
                Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz)),
                ThemeProp,
                SceneRoot,
            ));
            commands.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(assets.glow_green.clone()),
                Transform::from_xyz(x, y, z + 1.5).with_scale(Vec3::new(sx * 0.25, sy * 0.8, 0.12)),
                ThemeProp,
                SceneRoot,
            ));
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
