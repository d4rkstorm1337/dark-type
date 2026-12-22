use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*, world_serialization::WorldAssetRoot};

use crate::{
    assets::{GameAssets, add_part},
    core::WeaponKind,
    enemies::EnemyKind,
    pickups::PickupKind,
};

#[derive(Component)]
pub struct Thruster {
    pub phase: f32,
    pub base: Vec3,
    pub speed: f32,
}

#[derive(Component)]
pub struct ShieldBubble {
    pub owner: u8,
}

#[derive(Component)]
pub struct BossSpinner {
    pub speed: f32,
}

/// Vaisseau du joueur : modèle Blender (GLB) + flammes procédurales animées,
/// bouclier, lumière d'appoint et marqueur doré pour le joueur 2.
pub fn spawn_player_ship(
    commands: &mut Commands,
    a: &GameAssets,
    rt: bool,
    owner: u8,
    tf: Transform,
) -> Entity {
    let root = commands
        .spawn((
            WorldAssetRoot(a.model_player.clone()),
            tf,
            Visibility::default(),
        ))
        .id();
    commands.entity(root).with_children(|p| {
        // Flammes des moteurs, alignées sur les tuyères du modèle Blender
        let (m_primary, m_secondary) = if owner == 0 {
            (a.glow_cyan.clone(), a.glow_blue.clone())
        } else {
            (a.glow_gold.clone(), a.glow_orange.clone())
        };
        let engines: [(Vec3, Vec3, f32, Handle<StandardMaterial>); 4] = [
            (
                Vec3::new(-2.32, 0.42, -0.05),
                Vec3::new(0.3, 1.35, 0.3),
                0.0,
                m_primary.clone(),
            ),
            (
                Vec3::new(-2.32, -0.42, -0.05),
                Vec3::new(0.3, 1.35, 0.3),
                1.7,
                m_secondary.clone(),
            ),
            (
                Vec3::new(-2.42, 0.0, -0.09),
                Vec3::new(0.38, 1.7, 0.38),
                2.6,
                m_primary.clone(),
            ),
            (
                Vec3::new(-2.2, 0.0, -0.06),
                Vec3::new(0.18, 0.8, 0.18),
                3.4,
                a.glow_white.clone(),
            ),
        ];
        for (i, (pos, base, phase, mat)) in engines.into_iter().enumerate() {
            let mut e = p.spawn((
                Mesh3d(a.cone.clone()),
                MeshMaterial3d(mat),
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                    .with_scale(base),
                Thruster {
                    phase: phase + i as f32 * 0.3,
                    base,
                    speed: 36.0 + i as f32 * 4.0,
                },
            ));
            if rt {
                #[cfg(not(target_os = "freebsd"))]
                e.insert(bevy::solari::prelude::RaytracingMesh3d(a.cone.clone()));
            }
        }
        // Bouclier d'invulnérabilité (invisible par défaut, non tracé en RT)
        let mut e = p.spawn((
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.shield_mat.clone()),
            Transform::default().with_scale(Vec3::splat(4.6)),
            ShieldBubble { owner },
            Visibility::Hidden,
            crate::world::NoRaytrace,
        ));
        if rt {
            #[cfg(not(target_os = "freebsd"))]
            e.insert(bevy::solari::prelude::RaytracingMesh3d(a.sphere.clone()));
        }
        // Lumière d'appoint (cyan pour P1, dorée pour P2)
        let light_color = if owner == 0 {
            Color::srgb(0.35, 0.75, 1.0)
        } else {
            Color::srgb(1.0, 0.62, 0.22)
        };
        p.spawn((
            PointLight {
                color: light_color,
                intensity: 34_000.0,
                range: 14.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-1.6, 0.0, 1.4),
        ));
        // Marqueur doré pour le joueur 2
        if owner == 1 {
            for sy in [-1.0f32, 1.0] {
                let mut e = p.spawn((
                    Mesh3d(a.ico.clone()),
                    MeshMaterial3d(a.glow_gold.clone()),
                    Transform::from_xyz(-1.55, 0.9 * sy, 1.2).with_scale(Vec3::splat(0.3)),
                ));
                if rt {
                    #[cfg(not(target_os = "freebsd"))]
                    e.insert(bevy::solari::prelude::RaytracingMesh3d(a.ico.clone()));
                }
            }
        }
    });
    root
}

pub fn animate_thrusters(time: Res<Time>, mut q: Query<(&mut Transform, &Thruster)>) {
    let t = time.elapsed_secs();
    for (mut tf, th) in &mut q {
        let flicker = 0.8
            + 0.28 * (t * th.speed + th.phase).sin()
            + 0.1 * (t * th.speed * 2.7 + th.phase).sin();
        tf.scale = Vec3::new(th.base.x, (th.base.y * flicker).max(0.1), th.base.z);
    }
}

pub fn spawn_enemy_visual(
    commands: &mut Commands,
    a: &GameAssets,
    _rt: bool,
    kind: EnemyKind,
    tf: Transform,
) -> Entity {
    let handle = match kind {
        EnemyKind::Drone => a.model_drone.clone(),
        EnemyKind::Interceptor => a.model_interceptor.clone(),
        EnemyKind::Gunner => a.model_gunner.clone(),
        EnemyKind::Bomber => a.model_bomber.clone(),
        EnemyKind::Splitter => a.model_splitter.clone(),
        EnemyKind::Asteroid => {
            let h = (tf.translation.x * 13.0 + tf.translation.y * 7.0).abs() as usize;
            a.model_asteroids[h % 3].clone()
        }
    };
    commands
        .spawn((WorldAssetRoot(handle), tf, Visibility::default()))
        .id()
}

fn boss_orbit(
    p: &mut ChildSpawnerCommands,
    speed: f32,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    p.spawn((
        Transform::default(),
        Visibility::default(),
        BossSpinner { speed },
    ))
    .with_children(build);
}

pub fn spawn_boss_visual(
    commands: &mut Commands,
    a: &GameAssets,
    rt: bool,
    stage: usize,
) -> Entity {
    let stage = stage.min(9);
    if stage <= 2 {
        return commands
            .spawn((
                WorldAssetRoot(a.model_bosses[stage].clone()),
                Transform::default(),
                Visibility::default(),
            ))
            .id();
    }
    let root = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    commands.entity(root).with_children(|p| match stage {
        3 => {
            // VERDANT LEVIATHAN : serpent cosmique segmenté, anneaux et spores orbitales
            let hull = &a.boss_mats[0];
            let glow = &a.glow_green;
            let gold = &a.glow_gold;
            for k in 0..7 {
                let kf = k as f32;
                let x = -1.2 + kf * 0.86;
                let y = (kf * 0.85).sin() * 0.55 * (1.0 - kf / 9.0);
                let s = 2.8 - kf * 0.24;
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    hull,
                    Transform::from_xyz(x, y, 0.0).with_scale(Vec3::splat(s)),
                );
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    glow,
                    Transform::from_xyz(x, y, s * 0.30).with_scale(Vec3::splat(s * 0.40)),
                );
            }
            add_part(
                p,
                rt,
                &a.ico,
                hull,
                Transform::from_xyz(-3.2, 0.0, 0.0).with_scale(Vec3::new(3.4, 2.5, 2.5)),
            );
            for s in [-1.0f32, 1.0] {
                add_part(
                    p,
                    rt,
                    &a.sphere,
                    glow,
                    Transform::from_xyz(-3.9, s * 0.70, 1.15).with_scale(Vec3::splat(0.55)),
                );
                add_part(
                    p,
                    rt,
                    &a.cone,
                    gold,
                    Transform::from_xyz(-2.3, s * 2.0, 0.0)
                        .with_rotation(Quat::from_rotation_z(s * 0.85))
                        .with_scale(Vec3::new(0.85, 3.2, 0.85)),
                );
                add_part(
                    p,
                    rt,
                    &a.cone,
                    hull,
                    Transform::from_xyz(1.0, s * 2.2, -0.2)
                        .with_rotation(Quat::from_rotation_z(s * 1.15))
                        .with_scale(Vec3::new(1.15, 3.6, 1.15)),
                );
            }
            add_part(
                p,
                rt,
                &a.torus,
                gold,
                Transform::from_xyz(0.6, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                    .with_scale(Vec3::new(6.6, 1.0, 6.6)),
            );
            boss_orbit(p, 1.1, |g| {
                for k in 0..6 {
                    let ang = k as f32 * TAU / 6.0;
                    add_part(
                        g,
                        rt,
                        &a.sphere_lo,
                        glow,
                        Transform::from_xyz(
                            ang.cos() * 4.8,
                            (k as f32 * 1.3).sin() * 0.4,
                            ang.sin() * 4.8,
                        )
                        .with_scale(Vec3::splat(0.8)),
                    );
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(0.3, 1.0, 0.55),
                    intensity: 70_000.0,
                    range: 26.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.0, 0.0, 3.0),
            ));
        }
        4 => {
            // HELIOS FORGE : sphère solaire, anneaux croisés et piliers de forge
            let hull = &a.boss_mats[1];
            let gold = &a.boss_trim;
            let orange = &a.glow_orange;
            let red = &a.glow_red;
            add_part(
                p,
                rt,
                &a.sphere,
                hull,
                Transform::default().with_scale(Vec3::splat(5.0)),
            );
            add_part(
                p,
                rt,
                &a.sphere,
                orange,
                Transform::from_xyz(-0.5, 0.0, 0.0).with_scale(Vec3::splat(2.7)),
            );
            add_part(
                p,
                rt,
                &a.sphere_lo,
                &a.glow_white,
                Transform::from_xyz(-0.7, 0.0, 0.0).with_scale(Vec3::splat(1.2)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                gold,
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(8.8, 1.5, 8.8)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                orange,
                Transform::from_rotation(Quat::from_rotation_z(1.05))
                    .with_scale(Vec3::new(7.7, 0.8, 7.7)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                gold,
                Transform::from_rotation(Quat::from_rotation_z(-0.72))
                    .with_scale(Vec3::new(6.2, 0.55, 6.2)),
            );
            for k in 0..6 {
                let ang = k as f32 * TAU / 6.0;
                add_part(
                    p,
                    rt,
                    &a.cone,
                    hull,
                    Transform::from_xyz(ang.cos() * 4.4, ang.sin() * 4.4, 0.0)
                        .with_rotation(Quat::from_rotation_z(ang - FRAC_PI_2))
                        .with_scale(Vec3::new(1.5, 2.8, 1.5)),
                );
                add_part(
                    p,
                    rt,
                    &a.cube,
                    red,
                    Transform::from_xyz(ang.cos() * 5.7, ang.sin() * 5.7, 0.0)
                        .with_rotation(Quat::from_rotation_z(ang))
                        .with_scale(Vec3::new(0.55, 0.9, 0.55)),
                );
            }
            for s in [-1.0f32, 1.0] {
                add_part(
                    p,
                    rt,
                    &a.cube,
                    gold,
                    Transform::from_xyz(-3.6, s * 1.4, 1.2).with_scale(Vec3::new(1.8, 1.0, 1.2)),
                );
                add_part(
                    p,
                    rt,
                    &a.cube,
                    orange,
                    Transform::from_xyz(-4.5, s * 1.4, 1.2).with_scale(Vec3::new(0.25, 0.7, 0.7)),
                );
            }
            boss_orbit(p, -1.3, |g| {
                for k in 0..8 {
                    let ang = k as f32 * TAU / 8.0;
                    add_part(
                        g,
                        rt,
                        &a.sphere_lo,
                        if k % 2 == 0 { orange } else { &a.glow_gold },
                        Transform::from_xyz(ang.cos() * 5.8, 0.5, ang.sin() * 5.8)
                            .with_scale(Vec3::splat(0.85)),
                    );
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.45, 0.12),
                    intensity: 78_000.0,
                    range: 28.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.0, 0.0, 3.5),
            ));
        }
        5 => {
            // FROST SERAPH : cristal de glace, ailes d'anges et halo
            let hull = &a.boss_mats[2];
            let ice = &a.glow_cyan;
            let white = &a.glow_white;
            add_part(
                p,
                rt,
                &a.ico,
                hull,
                Transform::from_scale(Vec3::new(3.1, 4.0, 3.1)),
            );
            add_part(
                p,
                rt,
                &a.sphere,
                ice,
                Transform::from_scale(Vec3::splat(1.75)),
            );
            add_part(
                p,
                rt,
                &a.sphere_lo,
                white,
                Transform::from_scale(Vec3::splat(0.85)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                ice,
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(7.2, 0.5, 7.2)),
            );
            for s in [-1.0f32, 1.0] {
                for k in 0..5 {
                    let len = 4.4 - k as f32 * 0.52;
                    let ang = s * (0.38 + k as f32 * 0.11);
                    add_part(
                        p,
                        rt,
                        &a.cube,
                        hull,
                        Transform::from_xyz(
                            -0.4 - k as f32 * 0.45,
                            s * (1.7 + k as f32 * 0.56),
                            -0.35 * k as f32,
                        )
                        .with_rotation(Quat::from_rotation_z(ang))
                        .with_scale(Vec3::new(len, 0.36, 0.55)),
                    );
                    add_part(
                        p,
                        rt,
                        &a.cube,
                        white,
                        Transform::from_xyz(
                            -0.8 - k as f32 * 0.45,
                            s * (1.45 + k as f32 * 0.56),
                            0.1 - 0.35 * k as f32,
                        )
                        .with_rotation(Quat::from_rotation_z(ang))
                        .with_scale(Vec3::new(len * 0.72, 0.16, 0.22)),
                    );
                }
            }
            for s in [-1.0f32, 1.0] {
                add_part(
                    p,
                    rt,
                    &a.cone,
                    white,
                    Transform::from_xyz(-0.3, s * 1.4, 0.0)
                        .with_rotation(Quat::from_rotation_z(s * 0.35))
                        .with_scale(Vec3::new(0.8, 4.2, 0.8)),
                );
            }
            boss_orbit(p, 1.35, |g| {
                for k in 0..8 {
                    let ang = k as f32 * TAU / 8.0;
                    add_part(
                        g,
                        rt,
                        &a.ico,
                        if k % 2 == 0 { ice } else { white },
                        Transform::from_xyz(ang.cos() * 5.4, 0.0, ang.sin() * 5.4)
                            .with_rotation(Quat::from_rotation_y(ang))
                            .with_scale(Vec3::new(0.65, 1.2, 0.65)),
                    );
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(0.42, 0.82, 1.0),
                    intensity: 72_000.0,
                    range: 26.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.0, 0.0, 3.0),
            ));
        }
        6 => {
            // PRISM ARCHON : cœur géométrique, anneaux prismatiques et éclats orbitaux
            let hull = &a.boss_mats[3];
            let magenta = &a.glow_magenta;
            let cyan = &a.glow_cyan;
            let gold = &a.glow_gold;
            add_part(
                p,
                rt,
                &a.ico,
                hull,
                Transform::from_rotation(Quat::from_rotation_y(0.5)).with_scale(Vec3::splat(3.4)),
            );
            add_part(
                p,
                rt,
                &a.sphere,
                magenta,
                Transform::from_scale(Vec3::splat(1.9)),
            );
            add_part(
                p,
                rt,
                &a.ico,
                &a.glow_white,
                Transform::from_scale(Vec3::splat(0.95)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                magenta,
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(9.2, 0.7, 9.2)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                cyan,
                Transform::from_rotation(Quat::from_rotation_x(1.05) * Quat::from_rotation_z(0.85))
                    .with_scale(Vec3::new(7.8, 0.6, 7.8)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                gold,
                Transform::from_rotation(
                    Quat::from_rotation_x(0.52) * Quat::from_rotation_z(-0.95),
                )
                .with_scale(Vec3::new(6.4, 0.5, 6.4)),
            );
            boss_orbit(p, 0.8, |g| {
                for k in 0..6 {
                    let ang = k as f32 * TAU / 6.0;
                    add_part(
                        g,
                        rt,
                        &a.cone,
                        hull,
                        Transform::from_xyz(ang.cos() * 5.0, 0.0, ang.sin() * 5.0)
                            .with_rotation(Quat::from_rotation_y(-ang))
                            .with_scale(Vec3::new(0.9, 2.4, 0.9)),
                    );
                    add_part(
                        g,
                        rt,
                        &a.sphere_lo,
                        if k % 2 == 0 { cyan } else { gold },
                        Transform::from_xyz(ang.cos() * 6.2, 0.0, ang.sin() * 6.2)
                            .with_scale(Vec3::splat(0.55)),
                    );
                }
            });
            boss_orbit(p, -1.15, |g| {
                for k in 0..5 {
                    let ang = k as f32 * TAU / 5.0 + 0.4;
                    add_part(
                        g,
                        rt,
                        &a.ico,
                        magenta,
                        Transform::from_xyz(ang.cos() * 4.4, 1.6, ang.sin() * 4.4)
                            .with_scale(Vec3::new(0.6, 1.0, 0.6)),
                    );
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.22, 0.86),
                    intensity: 72_000.0,
                    range: 28.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.0, 0.0, 3.2),
            ));
        }
        7 => {
            // OBSIDIAN WARLORD : dreadnought blindé, canons jumeaux et ailes noires
            let hull = &a.boss_mats[4];
            let trim = &a.boss_trim;
            let red = &a.glow_red;
            let orange = &a.glow_orange;
            add_part(
                p,
                rt,
                &a.cube,
                hull,
                Transform::from_xyz(0.0, 0.0, -0.2).with_scale(Vec3::new(5.2, 2.8, 2.4)),
            );
            add_part(
                p,
                rt,
                &a.cube,
                &a.boss_mats[6],
                Transform::from_xyz(0.3, 0.0, 0.9).with_scale(Vec3::new(3.4, 1.6, 0.9)),
            );
            for s in [-1.0f32, 1.0] {
                add_part(
                    p,
                    rt,
                    &a.cube,
                    hull,
                    Transform::from_xyz(0.2, s * 2.1, -0.2)
                        .with_rotation(Quat::from_rotation_z(s * 0.22))
                        .with_scale(Vec3::new(4.2, 1.1, 2.0)),
                );
                add_part(
                    p,
                    rt,
                    &a.cylinder,
                    &a.enemy_dark,
                    Transform::from_xyz(-2.6, s * 1.35, 1.0)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                        .with_scale(Vec3::new(0.8, 3.8, 0.8)),
                );
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    red,
                    Transform::from_xyz(-4.35, s * 1.35, 1.0).with_scale(Vec3::splat(0.55)),
                );
                add_part(
                    p,
                    rt,
                    &a.cube,
                    hull,
                    Transform::from_xyz(0.8, s * 4.0, -0.2)
                        .with_rotation(Quat::from_rotation_z(s * 0.28))
                        .with_scale(Vec3::new(4.2, 0.6, 1.8)),
                );
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    orange,
                    Transform::from_xyz(2.6, s * 4.0, -0.4).with_scale(Vec3::splat(0.7)),
                );
            }
            add_part(
                p,
                rt,
                &a.cone,
                hull,
                Transform::from_xyz(-3.2, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                    .with_scale(Vec3::new(2.4, 3.2, 2.4)),
            );
            add_part(
                p,
                rt,
                &a.sphere,
                red,
                Transform::from_xyz(-2.95, 0.0, 1.35).with_scale(Vec3::splat(0.95)),
            );
            add_part(
                p,
                rt,
                &a.cube,
                trim,
                Transform::from_xyz(-1.0, 0.0, -1.45).with_scale(Vec3::new(3.0, 1.2, 0.35)),
            );
            boss_orbit(p, 1.25, |g| {
                for k in 0..6 {
                    let ang = k as f32 * TAU / 6.0;
                    add_part(
                        g,
                        rt,
                        &a.cube,
                        hull,
                        Transform::from_xyz(ang.cos() * 5.2, 0.0, ang.sin() * 5.2)
                            .with_rotation(Quat::from_rotation_y(ang))
                            .with_scale(Vec3::new(1.0, 0.7, 1.5)),
                    );
                    add_part(
                        g,
                        rt,
                        &a.sphere_lo,
                        red,
                        Transform::from_xyz(ang.cos() * 5.9, 0.0, ang.sin() * 5.9)
                            .with_scale(Vec3::splat(0.4)),
                    );
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.2, 0.16),
                    intensity: 68_000.0,
                    range: 26.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.5, 0.0, 3.0),
            ));
        }
        8 => {
            // AURELIA COLOSSUS : gardien solaire, anneaux d'or et couronne d'étoiles
            let hull = &a.boss_mats[5];
            let gold = &a.glow_gold;
            let white = &a.glow_white;
            let trim = &a.boss_trim;
            add_part(
                p,
                rt,
                &a.sphere,
                hull,
                Transform::from_scale(Vec3::splat(4.2)),
            );
            add_part(
                p,
                rt,
                &a.sphere,
                gold,
                Transform::from_scale(Vec3::splat(2.3)),
            );
            add_part(
                p,
                rt,
                &a.sphere_lo,
                white,
                Transform::from_scale(Vec3::splat(1.15)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                hull,
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(10.0, 1.5, 10.0)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                gold,
                Transform::from_rotation(Quat::from_rotation_x(1.2) * Quat::from_rotation_z(0.45))
                    .with_scale(Vec3::new(8.4, 0.8, 8.4)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                trim,
                Transform::from_rotation(Quat::from_rotation_x(0.5) * Quat::from_rotation_z(-0.7))
                    .with_scale(Vec3::new(6.8, 0.5, 6.8)),
            );
            for k in 0..8 {
                let ang = k as f32 * TAU / 8.0;
                add_part(
                    p,
                    rt,
                    &a.cone,
                    if k % 2 == 0 { hull } else { gold },
                    Transform::from_xyz(ang.cos() * 4.0, ang.sin() * 4.0, 0.0)
                        .with_rotation(Quat::from_rotation_z(ang - FRAC_PI_2))
                        .with_scale(Vec3::new(0.8, 2.8, 0.8)),
                );
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    white,
                    Transform::from_xyz(ang.cos() * 5.6, ang.sin() * 5.6, 0.0)
                        .with_scale(Vec3::splat(0.45)),
                );
            }
            boss_orbit(p, 0.85, |g| {
                for k in 0..6 {
                    let ang = k as f32 * TAU / 6.0;
                    add_part(
                        g,
                        rt,
                        &a.ico,
                        gold,
                        Transform::from_xyz(ang.cos() * 6.0, 0.0, ang.sin() * 6.0)
                            .with_rotation(Quat::from_rotation_y(ang))
                            .with_scale(Vec3::new(0.7, 1.1, 0.7)),
                    );
                }
            });
            boss_orbit(p, -1.05, |g| {
                for k in 0..5 {
                    let ang = k as f32 * TAU / 5.0 + 0.3;
                    add_part(
                        g,
                        rt,
                        &a.sphere_lo,
                        white,
                        Transform::from_xyz(ang.cos() * 4.9, 0.0, ang.sin() * 4.9)
                            .with_scale(Vec3::splat(0.55)),
                    );
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.78, 0.3),
                    intensity: 80_000.0,
                    range: 28.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.0, 0.0, 3.5),
            ));
        }
        _ => {
            // OMEGA OVERLORD : trône noir, couronne d'épines, anneaux et orbes jumeaux
            let hull = &a.boss_mats[4];
            let crimson = &a.boss_mats[6];
            let magenta = &a.glow_magenta;
            let red = &a.glow_red;
            let cyan = &a.glow_cyan;
            let white = &a.glow_white;
            add_part(
                p,
                rt,
                &a.sphere_planet,
                hull,
                Transform::from_scale(Vec3::splat(5.0)),
            );
            add_part(
                p,
                rt,
                &a.sphere,
                magenta,
                Transform::from_scale(Vec3::splat(2.6)),
            );
            add_part(
                p,
                rt,
                &a.sphere_lo,
                white,
                Transform::from_scale(Vec3::splat(1.25)),
            );
            add_part(
                p,
                rt,
                &a.cube,
                crimson,
                Transform::from_xyz(1.9, 0.0, -0.8).with_scale(Vec3::new(2.6, 6.2, 2.4)),
            );
            for k in 0..10 {
                let ang = k as f32 * TAU / 10.0;
                add_part(
                    p,
                    rt,
                    &a.cone,
                    if k % 2 == 0 { crimson } else { hull },
                    Transform::from_xyz(ang.cos() * 4.2, ang.sin() * 4.2, 0.0)
                        .with_rotation(Quat::from_rotation_z(ang - FRAC_PI_2))
                        .with_scale(Vec3::new(0.9, 3.2, 0.9)),
                );
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    if k % 3 == 0 { cyan } else { red },
                    Transform::from_xyz(ang.cos() * 6.0, ang.sin() * 6.0, 0.0)
                        .with_scale(Vec3::splat(0.48)),
                );
            }
            add_part(
                p,
                rt,
                &a.torus,
                magenta,
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(11.0, 1.0, 11.0)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                red,
                Transform::from_rotation(Quat::from_rotation_x(1.1) * Quat::from_rotation_z(0.6))
                    .with_scale(Vec3::new(9.2, 0.7, 9.2)),
            );
            add_part(
                p,
                rt,
                &a.torus,
                cyan,
                Transform::from_rotation(Quat::from_rotation_x(0.5) * Quat::from_rotation_z(-0.85))
                    .with_scale(Vec3::new(7.8, 0.5, 7.8)),
            );
            for s in [-1.0f32, 1.0] {
                add_part(
                    p,
                    rt,
                    &a.cube,
                    hull,
                    Transform::from_xyz(0.8, s * 4.4, -0.2)
                        .with_rotation(Quat::from_rotation_z(s * 0.3))
                        .with_scale(Vec3::new(5.0, 0.8, 2.0)),
                );
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    magenta,
                    Transform::from_xyz(3.2, s * 4.4, -0.4).with_scale(Vec3::splat(0.8)),
                );
            }
            boss_orbit(p, 1.2, |g| {
                for k in 0..7 {
                    let ang = k as f32 * TAU / 7.0;
                    add_part(
                        g,
                        rt,
                        &a.sphere_lo,
                        if k % 2 == 0 { magenta } else { red },
                        Transform::from_xyz(ang.cos() * 6.2, 0.0, ang.sin() * 6.2)
                            .with_scale(Vec3::splat(0.75)),
                    );
                }
            });
            boss_orbit(p, -1.55, |g| {
                for k in 0..6 {
                    let ang = k as f32 * TAU / 6.0 + 0.35;
                    add_part(
                        g,
                        rt,
                        &a.ico,
                        cyan,
                        Transform::from_xyz(ang.cos() * 5.2, 0.9, ang.sin() * 5.2)
                            .with_rotation(Quat::from_rotation_y(ang))
                            .with_scale(Vec3::new(0.55, 0.9, 0.55)),
                    );
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.12, 0.45),
                    intensity: 84_000.0,
                    range: 30.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(-1.5, 0.0, 3.5),
            ));
            p.spawn((
                PointLight {
                    color: Color::srgb(0.25, 0.65, 1.0),
                    intensity: 55_000.0,
                    range: 28.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(1.5, 2.0, 2.5),
            ));
        }
    });
    root
}

pub fn spawn_pickup_visual(
    commands: &mut Commands,
    a: &GameAssets,
    rt: bool,
    kind: PickupKind,
    tf: Transform,
) -> Entity {
    let mat = match kind {
        PickupKind::Weapon(k) => {
            let idx = WeaponKind::ALL.iter().position(|x| *x == k).unwrap_or(0);
            a.pickup_mats[idx].clone()
        }
        PickupKind::Energy => a.pickup_repair.clone(),
        PickupKind::Life => a.glow_gold.clone(),
    };
    let root = commands.spawn((tf, Visibility::default())).id();
    commands.entity(root).with_children(|p| {
        match kind {
            PickupKind::Weapon(_) => {
                add_part(
                    p,
                    rt,
                    &a.ico,
                    &mat,
                    Transform::default().with_scale(Vec3::new(0.85, 1.05, 0.85)),
                );
                add_part(
                    p,
                    rt,
                    &a.torus,
                    &mat,
                    Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                        .with_scale(Vec3::new(1.35, 0.35, 1.35)),
                );
                add_part(
                    p,
                    rt,
                    &a.torus,
                    &a.glow_white,
                    Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2))
                        .with_scale(Vec3::new(1.1, 0.22, 1.1)),
                );
            }
            PickupKind::Energy => {
                // Cellule d'énergie : cristal vert + croix lumineuse
                add_part(
                    p,
                    rt,
                    &a.capsule,
                    &mat,
                    Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2))
                        .with_scale(Vec3::new(0.62, 1.15, 0.62)),
                );
                add_part(
                    p,
                    rt,
                    &a.cube,
                    &mat,
                    Transform::default().with_scale(Vec3::new(0.95, 0.26, 0.26)),
                );
                add_part(
                    p,
                    rt,
                    &a.cube,
                    &mat,
                    Transform::default().with_scale(Vec3::new(0.26, 0.95, 0.26)),
                );
                add_part(
                    p,
                    rt,
                    &a.torus,
                    &a.glow_cyan,
                    Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                        .with_scale(Vec3::new(1.45, 0.28, 1.45)),
                );
                add_part(
                    p,
                    rt,
                    &a.sphere_lo,
                    &a.glow_white,
                    Transform::default().with_scale(Vec3::splat(0.32)),
                );
            }
            PickupKind::Life => {
                // Coeur / étoile de vie dorée
                add_part(
                    p,
                    rt,
                    &a.ico,
                    &mat,
                    Transform::from_scale(Vec3::new(0.95, 1.05, 0.85)),
                );
                add_part(
                    p,
                    rt,
                    &a.torus,
                    &a.glow_white,
                    Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                        .with_scale(Vec3::new(1.45, 0.28, 1.45)),
                );
                add_part(
                    p,
                    rt,
                    &a.ico,
                    &a.glow_red,
                    Transform::from_scale(Vec3::splat(0.36)),
                );
            }
        }
        // éclats orbitaux
        for i in 0..4 {
            let ang = i as f32 * TAU / 4.0;
            add_part(
                p,
                rt,
                &a.ico,
                &a.glow_white,
                Transform::from_xyz(ang.cos() * 0.9, ang.sin() * 0.9, 0.0)
                    .with_scale(Vec3::splat(0.16)),
            );
        }
    });
    root
}

pub fn spawn_pod_visual(
    commands: &mut Commands,
    a: &GameAssets,
    _rt: bool,
    tf: Transform,
) -> Entity {
    commands
        .spawn((
            WorldAssetRoot(a.model_pod.clone()),
            tf,
            Visibility::default(),
        ))
        .id()
}
