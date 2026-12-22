use bevy::prelude::*;

use crate::{
    assets::GameAssets,
    core::{CameraShake, Rng},
};

#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub start_scale: f32,
    pub end_scale: f32,
    pub drag: f32,
    pub gravity: f32,
    pub spin: Vec3,
}

#[derive(Component)]
pub struct Shockwave {
    pub age: f32,
    pub life: f32,
    pub start_scale: f32,
    pub end_scale: f32,
}

#[derive(Component)]
pub struct DelayedBlast {
    pub timer: f32,
    pub pos: Vec3,
    pub radius: f32,
    pub palette: u8,
    pub shake: f32,
}

pub fn palette_mats(assets: &GameAssets, pal: u8) -> [Handle<StandardMaterial>; 3] {
    match pal {
        0 => [
            assets.glow_orange.clone(),
            assets.glow_gold.clone(),
            assets.glow_white.clone(),
        ],
        1 => [
            assets.glow_cyan.clone(),
            assets.glow_blue.clone(),
            assets.glow_white.clone(),
        ],
        2 => [
            assets.glow_magenta.clone(),
            assets.glow_red.clone(),
            assets.glow_orange.clone(),
        ],
        3 => [
            assets.glow_green.clone(),
            assets.glow_cyan.clone(),
            assets.glow_white.clone(),
        ],
        _ => [
            assets.glow_red.clone(),
            assets.glow_orange.clone(),
            assets.glow_gold.clone(),
        ],
    }
}

pub fn spawn_particle_raw(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    pos: Vec3,
    scale: f32,
    particle: Particle,
) {
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::from_translation(pos).with_scale(Vec3::splat(scale)),
        particle,
        crate::core::InGame,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_particle(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    vel: Vec3,
    mat: Handle<StandardMaterial>,
    start_scale: f32,
    life: f32,
    drag: f32,
    gravity: f32,
) {
    let mesh = if start_scale < 0.16 {
        assets.ico.clone()
    } else {
        assets.sphere_lo.clone()
    };
    spawn_particle_raw(
        commands,
        mesh,
        mat,
        pos,
        start_scale,
        Particle {
            vel,
            life,
            max_life: life,
            start_scale,
            end_scale: 0.0,
            drag,
            gravity,
            spin: Vec3::new(1.0, 2.0, 3.0),
        },
    );
}

pub fn spawn_ring(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec3,
    mat: Handle<StandardMaterial>,
    start_scale: f32,
    end_scale: f32,
    life: f32,
) {
    commands.spawn((
        Mesh3d(assets.torus.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::splat(start_scale)),
        Shockwave {
            age: 0.0,
            life,
            start_scale,
            end_scale,
        },
        crate::core::InGame,
    ));
}

/// Explosion générique : éclairs, particules, débris et anneau de choc.
pub fn explosion(
    commands: &mut Commands,
    assets: &GameAssets,
    rng: &mut Rng,
    pos: Vec3,
    radius: f32,
    palette: u8,
) {
    let mats = palette_mats(assets, palette);
    let power = (radius * 1.4).clamp(0.5, 4.0);

    // Onde de choc
    spawn_ring(
        commands,
        assets,
        pos,
        mats[1].clone(),
        0.25 * radius,
        2.2 * radius,
        0.45,
    );
    if radius > 1.0 {
        spawn_ring(
            commands,
            assets,
            pos,
            mats[2].clone(),
            0.15 * radius,
            1.5 * radius,
            0.32,
        );
    }

    // Éclair central
    let flash_mat = mats[2].clone();
    commands.spawn((
        Mesh3d(assets.sphere_lo.clone()),
        MeshMaterial3d(flash_mat),
        Transform::from_translation(pos).with_scale(Vec3::splat(radius * 0.35)),
        Shockwave {
            age: 0.0,
            life: 0.16,
            start_scale: radius * 0.35,
            end_scale: radius * 1.25,
        },
        crate::core::InGame,
    ));

    // Particules
    let count = ((radius * 9.0) as usize).clamp(6, 44);
    for _ in 0..count {
        let dir = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-0.6, 0.6),
        )
        .normalize_or_zero();
        let speed = rng.range(1.5, 7.0) * power;
        let mat = mats[(rng.next_u32() as usize) % 3].clone();
        let scale = rng.range(0.1, 0.28) * (0.6 + radius * 0.35).min(2.0);
        let life = rng.range(0.25, 0.75) + radius * 0.04;
        let mesh = assets.ico.clone();
        spawn_particle_raw(
            commands,
            mesh,
            mat,
            pos + dir * rng.range(0.0, radius * 0.4),
            scale,
            Particle {
                vel: dir * speed,
                life,
                max_life: life,
                start_scale: scale,
                end_scale: 0.0,
                drag: rng.range(1.2, 2.8),
                gravity: rng.range(-1.0, 1.0),
                spin: Vec3::new(
                    rng.range(-6.0, 6.0),
                    rng.range(-6.0, 6.0),
                    rng.range(-6.0, 6.0),
                ),
            },
        );
    }

    // Débris métalliques
    if radius > 0.7 {
        let count = ((radius * 1.6) as usize).clamp(2, 12);
        for _ in 0..count {
            let dir = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-0.5, 0.5),
            )
            .normalize_or_zero();
            let speed = rng.range(2.0, 5.5) * power * 0.7;
            let scale = rng.range(0.12, 0.32) * (0.6 + radius * 0.2).min(1.7);
            let mat = if rng.next_u32() & 1 == 0 {
                assets.enemy_dark.clone()
            } else {
                assets.boss_hull.clone()
            };
            spawn_particle_raw(
                commands,
                assets.cube.clone(),
                mat,
                pos,
                scale,
                Particle {
                    vel: dir * speed,
                    life: rng.range(0.5, 1.1),
                    max_life: 1.1,
                    start_scale: scale,
                    end_scale: scale * 0.4,
                    drag: 0.6,
                    gravity: -2.0,
                    spin: Vec3::new(
                        rng.range(-8.0, 8.0),
                        rng.range(-8.0, 8.0),
                        rng.range(-8.0, 8.0),
                    ),
                },
            );
        }
    }
}

/// Petite gerbe d'étincelles (impact de balle, tir...).
pub fn sparks(
    commands: &mut Commands,
    assets: &GameAssets,
    rng: &mut Rng,
    pos: Vec3,
    mat: &Handle<StandardMaterial>,
    count: usize,
    speed: f32,
) {
    for _ in 0..count {
        let dir = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-0.5, 0.5),
        )
        .normalize_or_zero();
        let scale = rng.range(0.06, 0.15);
        let life = rng.range(0.12, 0.32);
        spawn_particle_raw(
            commands,
            assets.ico.clone(),
            mat.clone(),
            pos,
            scale,
            Particle {
                vel: dir * rng.range(0.4, 1.0) * speed,
                life,
                max_life: life,
                start_scale: scale,
                end_scale: 0.0,
                drag: 2.5,
                gravity: 0.0,
                spin: Vec3::splat(0.0),
            },
        );
    }
}

pub fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut tf, mut p) in &mut particles {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let t = 1.0 - (p.life / p.max_life.max(0.001)).clamp(0.0, 1.0);
        tf.translation += p.vel * dt;
        let drag = p.drag;
        p.vel *= 1.0 / (1.0 + drag * dt);
        p.vel.y -= p.gravity * dt;
        if p.spin != Vec3::ZERO {
            tf.rotate_local_x(p.spin.x * dt);
            tf.rotate_local_y(p.spin.y * dt);
            tf.rotate_local_z(p.spin.z * dt);
        }
        let s = p.start_scale + (p.end_scale - p.start_scale) * t;
        tf.scale = Vec3::splat(s.max(0.001));
    }
}

pub fn update_shockwaves(
    mut commands: Commands,
    time: Res<Time>,
    mut waves: Query<(Entity, &mut Transform, &mut Shockwave)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut tf, mut w) in &mut waves {
        w.age += dt;
        if w.age >= w.life {
            commands.entity(entity).despawn();
            continue;
        }
        let t = (w.age / w.life).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t) * (1.0 - t);
        let s = w.start_scale + (w.end_scale - w.start_scale) * ease;
        tf.scale = Vec3::splat(s.max(0.001));
    }
}

pub fn update_delayed_blasts(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<CameraShake>,
    mut blasts: Query<(Entity, &mut DelayedBlast)>,
) {
    let dt = time.delta_secs();
    for (entity, mut b) in &mut blasts {
        b.timer -= dt;
        if b.timer <= 0.0 {
            explosion(&mut commands, &assets, &mut rng, b.pos, b.radius, b.palette);
            shake.add(b.shake);
            commands.entity(entity).despawn();
        }
    }
}
