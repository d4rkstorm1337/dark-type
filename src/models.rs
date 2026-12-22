use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::{prelude::*, world_serialization::WorldAssetRoot};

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

pub fn spawn_boss_visual(
    commands: &mut Commands,
    a: &GameAssets,
    _rt: bool,
    stage: usize,
) -> Entity {
    commands
        .spawn((
            WorldAssetRoot(a.model_bosses[stage.min(2)].clone()),
            Transform::default(),
            Visibility::default(),
        ))
        .id()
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
