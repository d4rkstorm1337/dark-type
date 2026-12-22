use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::{
    assets::GameAssets,
    combat::BulletClear,
    core::{CameraShake, InGame, Notice, Rng, Run, ScreenFlash},
    fx,
    models::{BossSpinner, spawn_boss_visual, spawn_enemy_visual},
    weapons::{BulletSpawn, BulletVisual, spawn_bullet},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Drone,
    Interceptor,
    Gunner,
    Bomber,
    Splitter,
    Asteroid,
}

impl EnemyKind {
    pub fn base_hp(self) -> f32 {
        match self {
            Self::Drone => 28.0,
            Self::Interceptor => 38.0,
            Self::Gunner => 95.0,
            Self::Bomber => 230.0,
            Self::Splitter => 90.0,
            Self::Asteroid => 55.0,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Self::Drone => 0.62,
            Self::Interceptor => 0.72,
            Self::Gunner => 1.05,
            Self::Bomber => 1.55,
            Self::Splitter => 0.95,
            Self::Asteroid => 1.05,
        }
    }
    pub fn score(self) -> u32 {
        match self {
            Self::Drone => 100,
            Self::Interceptor => 150,
            Self::Gunner => 260,
            Self::Bomber => 480,
            Self::Splitter => 220,
            Self::Asteroid => 60,
        }
    }
    pub fn drop_chance(self) -> f32 {
        match self {
            Self::Drone => 0.12,
            Self::Interceptor => 0.14,
            Self::Gunner => 0.24,
            Self::Bomber => 1.0,
            Self::Splitter => 0.34,
            Self::Asteroid => 0.07,
        }
    }
    pub fn fire_interval(self) -> f32 {
        match self {
            Self::Drone => 2.6,
            Self::Interceptor => 2.2,
            Self::Gunner => 2.0,
            Self::Bomber => 2.7,
            Self::Splitter => 3.3,
            Self::Asteroid => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum EnemyPattern {
    Straight {
        speed: f32,
    },
    Sine {
        speed: f32,
        amp: f32,
        freq: f32,
        phase: f32,
    },
    Hover {
        from: Vec3,
        target: Vec3,
        enter_time: f32,
        hold: f32,
        leave_speed: f32,
    },
    Dive {
        speed: f32,
        target_y: f32,
        delay: f32,
    },
}

#[derive(Component)]
#[allow(dead_code)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub score: u32,
    pub pattern: EnemyPattern,
    pub age: f32,
    pub base_y: f32,
    pub fire_cd: f32,
    pub fire_interval: f32,
    pub flash: f32,
    pub drop_roll: f32,
    pub base_scale: Vec3,
    pub seed: f32,
}

pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    rt: bool,
    rng: &mut Rng,
    kind: EnemyKind,
    pos: Vec3,
    pattern: EnemyPattern,
    chapter: usize,
    weak: bool,
) -> Entity {
    let scale_hp = (1.0 + chapter as f32 * 0.10) * if weak { 0.02 } else { 1.0 };
    let hp = kind.base_hp() * scale_hp;
    let tf = if kind == EnemyKind::Asteroid {
        let s = rng.range(0.75, 1.55);
        Transform::from_translation(pos)
            .with_rotation(Quat::from_euler(
                EulerRot::XYZ,
                rng.range(0.0, 6.0),
                rng.range(0.0, 6.0),
                0.0,
            ))
            .with_scale(Vec3::new(
                s,
                s * rng.range(0.75, 1.0),
                s * rng.range(0.7, 0.95),
            ))
    } else {
        Transform::from_translation(pos)
    };
    let base_scale = tf.scale;
    let root = spawn_enemy_visual(commands, assets, rt, kind, tf);
    let interval = kind.fire_interval();
    let fire_cd = if interval > 0.0 {
        rng.range(0.7, 1.8)
            + if kind == EnemyKind::Asteroid {
                100.0
            } else {
                0.0
            }
    } else {
        999.0
    };
    commands.entity(root).insert((
        Enemy {
            kind,
            hp,
            max_hp: hp,
            radius: kind.radius()
                * if kind == EnemyKind::Asteroid {
                    base_scale.x.max(0.8)
                } else {
                    1.0
                },
            score: kind.score(),
            pattern,
            age: 0.0,
            base_y: pos.y,
            fire_cd,
            fire_interval: interval,
            flash: 0.0,
            drop_roll: rng.f32(),
            base_scale,
            seed: rng.f32() * 10.0,
        },
        InGame,
    ));
    root
}

pub fn spawn_enemy_shot(
    commands: &mut Commands,
    a: &GameAssets,
    pos: Vec3,
    vel: Vec3,
    radius: f32,
    mat: Handle<StandardMaterial>,
    visual: BulletVisual,
    homing: f32,
) {
    spawn_bullet(
        commands,
        a,
        BulletSpawn {
            pos,
            vel: vel * 0.82,
            damage: 1.0,
            radius: radius * 0.88,
            mat,
            visual,
            hostile: true,
            pierce: 0,
            homing,
            life: 12.0,
        },
    );
}

fn aimed_dir(from: Vec3, player: Vec3) -> Vec3 {
    let d = Vec3::new(player.x - from.x, player.y - from.y, 0.0);
    if d.length_squared() < 0.0001 {
        Vec3::NEG_X
    } else {
        d.normalize()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_enemies(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    run: Res<Run>,
    player_q: Query<&Transform, (With<crate::player::Player>, Without<Enemy>)>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Transform), With<Enemy>>,
) {
    let dt = time.delta_secs().min(0.05);
    let player_positions: Vec<Vec3> = player_q.iter().map(|t| t.translation).collect();
    let fallback_pos = Vec3::new(-9.0, 0.0, 0.0);
    let chapter = run.chapter;

    for (entity, mut e, mut tf) in &mut enemies {
        let player_pos = player_positions
            .iter()
            .copied()
            .min_by(|a, b| {
                a.distance_squared(tf.translation)
                    .partial_cmp(&b.distance_squared(tf.translation))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(fallback_pos);
        e.age += dt;
        if e.flash > 0.0 {
            e.flash = (e.flash - dt * 7.0).max(0.0);
        }
        let pulse = 1.0 + e.flash * 0.35;
        tf.scale = e.base_scale * pulse;

        match e.pattern {
            EnemyPattern::Straight { speed } => {
                tf.translation.x -= speed * dt;
                if e.kind == EnemyKind::Asteroid {
                    tf.rotate_local_x(dt * 0.7);
                    tf.rotate_local_y(dt * 0.5);
                } else {
                    tf.rotation = Quat::from_rotation_z((e.age * 4.0 + e.seed).sin() * 0.08);
                }
            }
            EnemyPattern::Sine {
                speed,
                amp,
                freq,
                phase,
            } => {
                tf.translation.x -= speed * dt;
                tf.translation.y = e.base_y + amp * (e.age * freq + phase).sin();
                tf.rotation = Quat::from_rotation_z((e.age * freq + phase).cos() * 0.28);
            }
            EnemyPattern::Hover {
                from,
                target,
                enter_time,
                hold,
                leave_speed,
            } => {
                if e.age < enter_time {
                    let t = (e.age / enter_time).clamp(0.0, 1.0);
                    let smooth = t * t * (3.0 - 2.0 * t);
                    tf.translation = from.lerp(target, smooth);
                } else if e.age < enter_time + hold {
                    tf.translation.x = target.x;
                    tf.translation.y = target.y + (e.age * 1.6 + e.seed).sin() * 0.25;
                } else {
                    tf.translation.x -= leave_speed * dt;
                    tf.translation.y += (e.age * 1.2 + e.seed).sin() * 0.5 * dt;
                }
                tf.rotation = Quat::from_rotation_z((e.age * 1.4 + e.seed).sin() * 0.1);
            }
            EnemyPattern::Dive {
                speed,
                target_y,
                delay,
            } => {
                tf.translation.x -= speed * dt;
                if e.age > delay {
                    let k = 1.0 - (-dt * 2.4).exp();
                    tf.translation.y += (target_y - tf.translation.y) * k;
                    tf.rotation = Quat::from_rotation_z(-(target_y - tf.translation.y) * 0.08);
                } else {
                    tf.rotation = Quat::IDENTITY;
                }
            }
        }

        // Hors écran
        if tf.translation.x < -27.0 || tf.translation.y.abs() > 17.0 {
            commands.entity(entity).despawn();
            continue;
        }

        // Tir ennemi
        if e.fire_interval > 0.0 && tf.translation.x < 18.5 && tf.translation.x > player_pos.x + 1.0
        {
            e.fire_cd -= dt;
            if e.fire_cd <= 0.0 {
                e.fire_cd =
                    e.fire_interval * (0.82 + 0.36 * ((e.age * 7.31 + e.seed).sin() * 0.5 + 0.5));
                let origin = tf.translation + Vec3::new(-0.7, 0.0, 0.3);
                let dir = aimed_dir(origin, player_pos);
                let ch = chapter as f32;
                match e.kind {
                    EnemyKind::Drone => {
                        let vel = dir * (7.4 + ch * 0.26);
                        spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            origin,
                            vel,
                            0.27,
                            assets.glow_magenta.clone(),
                            BulletVisual::EnemyOrb,
                            0.0,
                        );
                    }
                    EnemyKind::Interceptor => {
                        let ang = 0.14;
                        for s in [-1.0f32, 1.0] {
                            let v = Quat::from_rotation_z(ang * s) * dir * (8.4 + ch * 0.30);
                            spawn_enemy_shot(
                                &mut commands,
                                &assets,
                                origin,
                                v,
                                0.26,
                                assets.glow_orange.clone(),
                                BulletVisual::EnemyOrb,
                                0.0,
                            );
                        }
                    }
                    EnemyKind::Gunner => {
                        for s in [-1.0f32, 0.0, 1.0] {
                            let v = Quat::from_rotation_z(0.16 * s) * dir * (8.8 + ch * 0.30);
                            spawn_enemy_shot(
                                &mut commands,
                                &assets,
                                origin,
                                v,
                                0.28,
                                assets.glow_magenta.clone(),
                                BulletVisual::EnemyOrb,
                                0.0,
                            );
                        }
                    }
                    EnemyKind::Bomber => {
                        for i in 0..5 {
                            let a = -0.42 + 0.84 * i as f32 / 4.0;
                            let base = if dir.x > 0.0 { dir } else { Vec3::NEG_X };
                            let v = Quat::from_rotation_z(a) * base * (5.4 + ch * 0.22);
                            spawn_enemy_shot(
                                &mut commands,
                                &assets,
                                origin,
                                v,
                                0.38,
                                assets.glow_orange.clone(),
                                BulletVisual::EnemyOrb,
                                0.0,
                            );
                        }
                    }
                    EnemyKind::Splitter => {
                        for i in 0..8 {
                            let a = i as f32 * TAU / 8.0 + e.age;
                            let v = Vec3::new(a.cos(), a.sin(), 0.0) * (6.0 + ch * 0.4);
                            spawn_enemy_shot(
                                &mut commands,
                                &assets,
                                origin,
                                v,
                                0.26,
                                assets.glow_green.clone(),
                                BulletVisual::EnemyOrb,
                                0.0,
                            );
                        }
                    }
                    EnemyKind::Asteroid => {}
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// BOSS
// ---------------------------------------------------------------------------

#[derive(Component)]
pub struct Boss {
    pub stage: usize,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub age: f32,
    pub phase: u8,
    pub attack_cd: f32,
    pub combo: u32,
    pub burst_left: u32,
    pub burst_cd: f32,
    pub burst_interval: f32,
    pub burst_arms: u32,
    pub burst_twist: f32,
    pub burst_speed: f32,
    pub burst_mode: u8,
    pub spiral_angle: f32,
    pub ring_offset: f32,
    pub hover_phase: f32,
    pub death_flash: f32,
}

pub const BOSS_NAMES: [&str; 10] = [
    "GOLIATH CRUISER",
    "HYDRA SENTINEL",
    "NOVA TYRANT",
    "VERDANT LEVIATHAN",
    "HELIOS FORGE",
    "FROST SERAPH",
    "PRISM ARCHON",
    "OBSIDIAN WARLORD",
    "AURELIA COLOSSUS",
    "OMEGA OVERLORD",
];

pub fn spawn_boss(
    commands: &mut Commands,
    assets: &GameAssets,
    rt: bool,
    stage: usize,
    weak: bool,
) -> Entity {
    let stage = stage.min(9);
    let root = spawn_boss_visual(commands, assets, rt, stage);
    let hp = [
        1200.0, 1400.0, 1550.0, 1650.0, 1800.0, 1950.0, 2100.0, 2250.0, 2400.0, 2700.0,
    ][stage]
        * if weak { 0.02 } else { 1.0 };
    commands.entity(root).insert((
        Boss {
            stage,
            hp,
            max_hp: hp,
            radius: 5.2,
            age: 0.0,
            phase: 1,
            attack_cd: 2.4,
            combo: 0,
            burst_left: 0,
            burst_cd: 0.0,
            burst_interval: 0.1,
            burst_arms: 3,
            burst_twist: 0.25,
            burst_speed: 7.5,
            burst_mode: 0,
            spiral_angle: 0.0,
            ring_offset: 0.0,
            hover_phase: 0.0,
            death_flash: 0.0,
        },
        Transform::from_xyz(27.0, 0.0, 0.0),
        InGame,
    ));
    root
}

pub fn animate_boss_spinners(time: Res<Time>, mut q: Query<(&mut Transform, &BossSpinner)>) {
    let dt = time.delta_secs();
    for (mut tf, sp) in &mut q {
        tf.rotate_local_y(sp.speed * dt);
    }
}

fn emit_ring(
    commands: &mut Commands,
    a: &GameAssets,
    pos: Vec3,
    count: u32,
    speed: f32,
    offset: f32,
    radius: f32,
    mat: Handle<StandardMaterial>,
) {
    for i in 0..count {
        let ang = offset + i as f32 * TAU / count as f32;
        let v = Vec3::new(ang.cos(), ang.sin(), 0.0) * speed;
        spawn_enemy_shot(
            commands,
            a,
            pos,
            v,
            radius,
            mat.clone(),
            BulletVisual::EnemyOrb,
            0.0,
        );
    }
}

fn emit_aimed(
    commands: &mut Commands,
    a: &GameAssets,
    pos: Vec3,
    player: Vec3,
    count: u32,
    spread: f32,
    speed: f32,
    radius: f32,
    mat: Handle<StandardMaterial>,
    visual: BulletVisual,
) {
    let dir = aimed_dir(pos, player);
    for i in 0..count {
        let t = if count == 1 {
            0.5
        } else {
            i as f32 / (count - 1) as f32
        };
        let ang = (t - 0.5) * spread;
        let v = Quat::from_rotation_z(ang) * dir * speed;
        spawn_enemy_shot(commands, a, pos, v, radius, mat.clone(), visual, 0.0);
    }
}

fn emit_wall(
    commands: &mut Commands,
    a: &GameAssets,
    x: f32,
    gap_y: f32,
    gap_half: f32,
    speed: f32,
    spacing: f32,
    radius: f32,
    mat: Handle<StandardMaterial>,
) {
    let mut y = -11.0;
    while y <= 11.0 {
        if (y - gap_y).abs() > gap_half {
            spawn_enemy_shot(
                commands,
                a,
                Vec3::new(x, y, 0.3),
                Vec3::new(-speed, 0.0, 0.0),
                radius,
                mat.clone(),
                BulletVisual::EnemyOrb,
                0.0,
            );
        }
        y += spacing;
    }
}

fn emit_homing_orbs(
    commands: &mut Commands,
    a: &GameAssets,
    pos: Vec3,
    count: u32,
    speed: f32,
    mat: Handle<StandardMaterial>,
) {
    for i in 0..count {
        let ang = -0.5
            + 1.0
                * if count == 1 {
                    0.5
                } else {
                    i as f32 / (count - 1) as f32
                };
        let v = Vec3::new(-ang.sin() * speed, ang.cos() * speed, 0.0);
        spawn_enemy_shot(
            commands,
            a,
            pos,
            v,
            0.34,
            mat.clone(),
            BulletVisual::EnemyOrb,
            1.35,
        );
    }
}

pub fn update_boss(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut notice: ResMut<Notice>,
    mut shake: ResMut<CameraShake>,
    mut flash: ResMut<ScreenFlash>,
    mut clear: ResMut<BulletClear>,
    audio: Res<crate::audio::AudioAssets>,
    player_q: Query<&Transform, (With<crate::player::Player>, Without<Boss>)>,
    mut boss_q: Query<(Entity, &mut Boss, &mut Transform), With<Boss>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((_entity, mut boss, mut tf)) = boss_q.single_mut() else {
        return;
    };
    boss.age += dt;
    let player_positions: Vec<Vec3> = player_q.iter().map(|t| t.translation).collect();
    let player_pos = player_positions
        .iter()
        .copied()
        .min_by(|a, b| {
            a.distance_squared(tf.translation)
                .partial_cmp(&b.distance_squared(tf.translation))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(Vec3::new(-9.0, 0.0, 0.0));

    // Entrée puis vol stationnaire
    if boss.age < 2.2 {
        let t = (boss.age / 2.2).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t) * (1.0 - t);
        tf.translation.x = 27.0 - (27.0 - 10.5) * ease;
        tf.translation.y = 0.0;
        tf.rotation = Quat::from_rotation_z((1.0 - t) * 0.12);
        return;
    }
    tf.translation.x = 10.5 + (boss.age * 0.45).sin() * 0.5;
    tf.translation.y = (boss.age * 0.8 + boss.hover_phase).sin() * 1.15;
    tf.rotation = Quat::from_rotation_z((boss.age * 0.6).sin() * 0.035);

    // Phase selon les PV
    let frac = (boss.hp / boss.max_hp).clamp(0.0, 1.0);
    let new_phase = if frac > 0.66 {
        1
    } else if frac > 0.33 {
        2
    } else {
        3
    };
    if new_phase > boss.phase {
        boss.phase = new_phase;
        boss.burst_left = 0;
        boss.attack_cd = 0.8;
        boss.combo = 0;
        clear.0 = true;
        shake.add(0.65);
        audio.play(&mut commands, &audio.boss_phase, 0.55);
        flash.trigger(Color::srgba(1.0, 0.55, 0.2, 0.35), 0.35);
        notice.show(
            format!("PHASE {} - {}", boss.phase, BOSS_NAMES[boss.stage]),
            Color::srgb(1.0, 0.7, 0.25),
            1.8,
        );
    }

    let center = tf.translation + Vec3::new(-1.5, 0.0, 0.4);
    let mat_mag = assets.glow_magenta.clone();
    let mat_org = assets.glow_orange.clone();
    let mat_red = assets.glow_red.clone();
    let mat_green = assets.glow_green.clone();
    let spd_base = 0.82 + (boss.phase as f32 - 1.0) * 0.09;
    let stage = boss.stage;
    let phase = boss.phase;

    // Rafales en cours
    if boss.burst_left > 0 {
        boss.burst_cd -= dt;
        if boss.burst_cd <= 0.0 {
            boss.burst_cd = boss.burst_interval;
            boss.burst_left -= 1;
            let arms = boss.burst_arms;
            let speed = boss.burst_speed * spd_base;
            match boss.burst_mode {
                0 => {
                    for i in 0..arms {
                        let ang = boss.spiral_angle + i as f32 * TAU / arms as f32;
                        let v = Vec3::new(ang.cos(), ang.sin(), 0.0) * speed;
                        spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            center,
                            v,
                            0.29,
                            if i % 2 == 0 {
                                mat_mag.clone()
                            } else {
                                mat_org.clone()
                            },
                            BulletVisual::EnemyOrb,
                            0.0,
                        );
                    }
                    boss.spiral_angle += boss.burst_twist;
                }
                1 => {
                    // pétales : alternance d'anneaux partiels
                    let n = arms * 3;
                    for i in 0..n {
                        let ang = boss.spiral_angle + i as f32 * TAU / n as f32;
                        let v = Vec3::new(ang.cos(), ang.sin(), 0.0) * speed * 0.92;
                        spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            center,
                            v,
                            0.27,
                            mat_red.clone(),
                            BulletVisual::EnemyOrb,
                            0.0,
                        );
                    }
                    boss.spiral_angle += boss.burst_twist * 1.4;
                    boss.burst_arms = boss.burst_arms.max(1);
                    let _ = arms;
                }
                _ => {
                    for i in 0..arms {
                        let ang = boss.spiral_angle + i as f32 * TAU / arms as f32;
                        let v = Vec3::new(ang.cos(), ang.sin(), 0.0) * speed;
                        spawn_enemy_shot(
                            &mut commands,
                            &assets,
                            center,
                            v,
                            0.25,
                            mat_green.clone(),
                            BulletVisual::EnemyOrb,
                            0.0,
                        );
                    }
                    boss.spiral_angle -= boss.burst_twist * 1.2;
                }
            }
        }
        return;
    }

    boss.attack_cd -= dt;
    if boss.attack_cd > 0.0 {
        return;
    }
    boss.ring_offset += 0.31;
    let c = boss.combo;
    boss.combo = boss.combo.wrapping_add(1);

    match (stage, phase) {
        (0, 1) => match c % 3 {
            0 => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    5,
                    0.5,
                    9.0,
                    0.3,
                    mat_org.clone(),
                    BulletVisual::EnemyOrb,
                );
                boss.attack_cd = 1.35;
            }
            1 => {
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    16,
                    5.8,
                    boss.ring_offset,
                    0.32,
                    mat_mag.clone(),
                );
                boss.attack_cd = 1.75;
            }
            _ => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    3,
                    0.22,
                    11.0,
                    0.24,
                    mat_red.clone(),
                    BulletVisual::EnemyLance,
                );
                boss.attack_cd = 1.15;
            }
        },
        (0, 2) => match c % 4 {
            0 => {
                boss.burst_left = 16;
                boss.burst_cd = 0.0;
                boss.burst_interval = 0.105;
                boss.burst_arms = 2;
                boss.burst_twist = 0.27;
                boss.burst_speed = 8.2;
                boss.burst_mode = 0;
                boss.attack_cd = 2.7;
            }
            1 => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    7,
                    0.7,
                    9.5,
                    0.28,
                    mat_org.clone(),
                    BulletVisual::EnemyOrb,
                );
                boss.attack_cd = 1.25;
            }
            2 => {
                emit_wall(
                    &mut commands,
                    &assets,
                    15.5,
                    player_pos.y,
                    1.9,
                    7.0,
                    1.15,
                    0.3,
                    mat_mag.clone(),
                );
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    3,
                    0.2,
                    11.5,
                    0.24,
                    mat_red.clone(),
                    BulletVisual::EnemyLance,
                );
                boss.attack_cd = 1.6;
            }
            _ => {
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    20,
                    6.2,
                    boss.ring_offset,
                    0.3,
                    mat_org.clone(),
                );
                boss.attack_cd = 1.5;
            }
        },
        (0, 3) => match c % 4 {
            0 => {
                boss.burst_left = 26;
                boss.burst_cd = 0.0;
                boss.burst_interval = 0.085;
                boss.burst_arms = 3;
                boss.burst_twist = 0.31;
                boss.burst_speed = 8.8;
                boss.burst_mode = 0;
                boss.attack_cd = 2.9;
            }
            1 => {
                emit_wall(
                    &mut commands,
                    &assets,
                    15.5,
                    player_pos.y,
                    1.8,
                    7.6,
                    1.05,
                    0.3,
                    mat_mag.clone(),
                );
                boss.attack_cd = 1.4;
            }
            2 => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    9,
                    0.85,
                    10.5,
                    0.27,
                    mat_org.clone(),
                    BulletVisual::EnemyOrb,
                );
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    18,
                    6.6,
                    -boss.ring_offset,
                    0.3,
                    mat_red.clone(),
                );
                boss.attack_cd = 1.5;
            }
            _ => {
                emit_wall(
                    &mut commands,
                    &assets,
                    14.5,
                    -player_pos.y * 0.5,
                    2.2,
                    7.8,
                    1.0,
                    0.29,
                    mat_org.clone(),
                );
                boss.attack_cd = 1.35;
            }
        },
        (1, 1) => match c % 3 {
            0 => {
                boss.burst_left = 24;
                boss.burst_cd = 0.0;
                boss.burst_interval = 0.115;
                boss.burst_arms = 3;
                boss.burst_twist = 0.2;
                boss.burst_speed = 7.2;
                boss.burst_mode = 0;
                boss.attack_cd = 3.2;
            }
            1 => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    7,
                    0.65,
                    9.6,
                    0.28,
                    mat_org.clone(),
                    BulletVisual::EnemyOrb,
                );
                boss.attack_cd = 1.25;
            }
            _ => {
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    18,
                    5.9,
                    boss.ring_offset,
                    0.32,
                    mat_mag.clone(),
                );
                boss.attack_cd = 1.7;
            }
        },
        (1, 2) => match c % 4 {
            0 => {
                boss.burst_left = 26;
                boss.burst_cd = 0.0;
                boss.burst_interval = 0.1;
                boss.burst_arms = 4;
                boss.burst_twist = 0.23;
                boss.burst_speed = 8.0;
                boss.burst_mode = 1;
                boss.attack_cd = 2.8;
            }
            1 => {
                emit_homing_orbs(&mut commands, &assets, center, 3, 6.0, mat_red.clone());
                emit_wall(
                    &mut commands,
                    &assets,
                    15.5,
                    player_pos.y,
                    2.1,
                    7.2,
                    1.1,
                    0.3,
                    mat_mag.clone(),
                );
                boss.attack_cd = 1.7;
            }
            2 => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    5,
                    0.55,
                    10.4,
                    0.27,
                    mat_org.clone(),
                    BulletVisual::EnemyOrb,
                );
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    20,
                    6.2,
                    -boss.ring_offset,
                    0.3,
                    mat_org.clone(),
                );
                boss.attack_cd = 1.5;
            }
            _ => {
                emit_wall(
                    &mut commands,
                    &assets,
                    16.0,
                    player_pos.y,
                    2.0,
                    7.4,
                    1.05,
                    0.29,
                    mat_org.clone(),
                );
                emit_wall(
                    &mut commands,
                    &assets,
                    13.5,
                    player_pos.y,
                    2.4,
                    7.0,
                    1.1,
                    0.29,
                    mat_mag.clone(),
                );
                boss.attack_cd = 1.5;
            }
        },
        (1, 3) => match c % 4 {
            0 => {
                boss.burst_left = 32;
                boss.burst_cd = 0.0;
                boss.burst_interval = 0.082;
                boss.burst_arms = 5;
                boss.burst_twist = 0.26;
                boss.burst_speed = 8.6;
                boss.burst_mode = 0;
                boss.attack_cd = 2.9;
            }
            1 => {
                emit_homing_orbs(&mut commands, &assets, center, 4, 6.4, mat_red.clone());
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    22,
                    6.6,
                    boss.ring_offset,
                    0.29,
                    mat_org.clone(),
                );
                boss.attack_cd = 1.5;
            }
            2 => {
                emit_wall(
                    &mut commands,
                    &assets,
                    15.5,
                    player_pos.y,
                    1.9,
                    7.8,
                    0.98,
                    0.3,
                    mat_mag.clone(),
                );
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    7,
                    0.6,
                    10.8,
                    0.26,
                    mat_org.clone(),
                    BulletVisual::EnemyOrb,
                );
                boss.attack_cd = 1.35;
            }
            _ => {
                emit_wall(
                    &mut commands,
                    &assets,
                    14.0,
                    -player_pos.y * 0.4,
                    2.3,
                    7.4,
                    1.05,
                    0.29,
                    mat_red.clone(),
                );
                boss.attack_cd = 1.25;
            }
        },
        (2, 1) => match c % 4 {
            0 => {
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    24,
                    6.0,
                    boss.ring_offset,
                    0.3,
                    mat_org.clone(),
                );
                boss.attack_cd = 1.45;
            }
            1 => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    3,
                    0.12,
                    14.0,
                    0.23,
                    mat_red.clone(),
                    BulletVisual::EnemyLance,
                );
                boss.attack_cd = 1.0;
            }
            2 => {
                boss.burst_left = 20;
                boss.burst_cd = 0.0;
                boss.burst_interval = 0.11;
                boss.burst_arms = 4;
                boss.burst_twist = 0.24;
                boss.burst_speed = 7.8;
                boss.burst_mode = 0;
                boss.attack_cd = 2.6;
            }
            _ => {
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    9,
                    0.8,
                    9.8,
                    0.28,
                    mat_mag.clone(),
                    BulletVisual::EnemyOrb,
                );
                boss.attack_cd = 1.4;
            }
        },
        (2, 2) => match c % 4 {
            0 => {
                boss.burst_left = 28;
                boss.burst_cd = 0.0;
                boss.burst_interval = 0.09;
                boss.burst_arms = 4;
                boss.burst_twist = 0.27;
                boss.burst_speed = 8.6;
                boss.burst_mode = 0;
                boss.attack_cd = 2.8;
            }
            1 => {
                emit_wall(
                    &mut commands,
                    &assets,
                    16.0,
                    player_pos.y,
                    1.9,
                    7.8,
                    0.95,
                    0.29,
                    mat_mag.clone(),
                );
                emit_wall(
                    &mut commands,
                    &assets,
                    13.5,
                    player_pos.y,
                    2.2,
                    7.3,
                    1.0,
                    0.29,
                    mat_org.clone(),
                );
                boss.attack_cd = 1.5;
            }
            2 => {
                emit_ring(
                    &mut commands,
                    &assets,
                    center,
                    28,
                    6.8,
                    boss.ring_offset,
                    0.29,
                    mat_red.clone(),
                );
                emit_aimed(
                    &mut commands,
                    &assets,
                    center,
                    player_pos,
                    5,
                    0.42,
                    11.0,
                    0.26,
                    mat_org.clone(),
                    BulletVisual::EnemyOrb,
                );
                boss.attack_cd = 1.45;
            }
            _ => {
                emit_homing_orbs(&mut commands, &assets, center, 4, 6.4, mat_green.clone());
                boss.attack_cd = 1.6;
            }
        },
        _ => {
            let tier = stage.min(9) as u32;
            let style = (stage + phase as usize) % 4;
            match style {
                0 => match c % 4 {
                    0 => {
                        emit_ring(
                            &mut commands,
                            &assets,
                            center,
                            14 + tier,
                            4.8 + tier as f32 * 0.08,
                            boss.ring_offset,
                            0.30,
                            if tier % 2 == 0 {
                                mat_mag.clone()
                            } else {
                                mat_org.clone()
                            },
                        );
                        boss.attack_cd = 1.65;
                    }
                    1 => {
                        emit_aimed(
                            &mut commands,
                            &assets,
                            center,
                            player_pos,
                            5 + tier / 2,
                            0.55,
                            8.2 + tier as f32 * 0.12,
                            0.27,
                            mat_org.clone(),
                            BulletVisual::EnemyOrb,
                        );
                        boss.attack_cd = 1.25;
                    }
                    2 => {
                        emit_wall(
                            &mut commands,
                            &assets,
                            15.5,
                            player_pos.y,
                            2.5,
                            6.4,
                            1.2,
                            0.29,
                            mat_mag.clone(),
                        );
                        boss.attack_cd = 1.55;
                    }
                    _ => {
                        emit_homing_orbs(
                            &mut commands,
                            &assets,
                            center,
                            2 + tier / 4,
                            5.2,
                            mat_red.clone(),
                        );
                        emit_ring(
                            &mut commands,
                            &assets,
                            center,
                            12 + tier / 2,
                            5.2,
                            -boss.ring_offset,
                            0.29,
                            mat_green.clone(),
                        );
                        boss.attack_cd = 1.6;
                    }
                },
                1 => match c % 4 {
                    0 => {
                        boss.burst_left = 14 + tier;
                        boss.burst_cd = 0.0;
                        boss.burst_interval = 0.105;
                        boss.burst_arms = 2 + (tier % 3);
                        boss.burst_twist = 0.24;
                        boss.burst_speed = 7.0 + tier as f32 * 0.12;
                        boss.burst_mode = 0;
                        boss.attack_cd = 2.4;
                    }
                    1 => {
                        emit_wall(
                            &mut commands,
                            &assets,
                            15.5,
                            player_pos.y,
                            2.3,
                            6.6,
                            1.15,
                            0.29,
                            mat_org.clone(),
                        );
                        emit_aimed(
                            &mut commands,
                            &assets,
                            center,
                            player_pos,
                            3,
                            0.22,
                            9.6 + tier as f32 * 0.1,
                            0.24,
                            mat_red.clone(),
                            BulletVisual::EnemyLance,
                        );
                        boss.attack_cd = 1.55;
                    }
                    2 => {
                        emit_ring(
                            &mut commands,
                            &assets,
                            center,
                            16 + tier / 2,
                            5.4,
                            boss.ring_offset,
                            0.30,
                            mat_mag.clone(),
                        );
                        emit_aimed(
                            &mut commands,
                            &assets,
                            center,
                            player_pos,
                            5,
                            0.5,
                            8.6 + tier as f32 * 0.1,
                            0.27,
                            mat_org.clone(),
                            BulletVisual::EnemyOrb,
                        );
                        boss.attack_cd = 1.5;
                    }
                    _ => {
                        emit_homing_orbs(&mut commands, &assets, center, 2, 5.4, mat_green.clone());
                        boss.attack_cd = 1.35;
                    }
                },
                2 => match c % 4 {
                    0 => {
                        emit_aimed(
                            &mut commands,
                            &assets,
                            center,
                            player_pos,
                            7,
                            0.8,
                            8.8 + tier as f32 * 0.1,
                            0.27,
                            mat_mag.clone(),
                            BulletVisual::EnemyOrb,
                        );
                        boss.attack_cd = 1.3;
                    }
                    1 => {
                        emit_wall(
                            &mut commands,
                            &assets,
                            16.0,
                            player_pos.y,
                            2.4,
                            6.5,
                            1.2,
                            0.29,
                            mat_mag.clone(),
                        );
                        emit_wall(
                            &mut commands,
                            &assets,
                            13.2,
                            -player_pos.y * 0.6,
                            2.7,
                            6.0,
                            1.25,
                            0.29,
                            mat_org.clone(),
                        );
                        boss.attack_cd = 1.6;
                    }
                    2 => {
                        emit_ring(
                            &mut commands,
                            &assets,
                            center,
                            18 + tier / 2,
                            5.5,
                            boss.ring_offset,
                            0.29,
                            mat_red.clone(),
                        );
                        emit_homing_orbs(
                            &mut commands,
                            &assets,
                            center,
                            2 + tier / 5,
                            5.3,
                            mat_green.clone(),
                        );
                        boss.attack_cd = 1.55;
                    }
                    _ => {
                        emit_aimed(
                            &mut commands,
                            &assets,
                            center,
                            player_pos,
                            3,
                            0.16,
                            10.2 + tier as f32 * 0.1,
                            0.23,
                            mat_red.clone(),
                            BulletVisual::EnemyLance,
                        );
                        emit_ring(
                            &mut commands,
                            &assets,
                            center,
                            14 + tier / 2,
                            5.2,
                            -boss.ring_offset,
                            0.29,
                            mat_org.clone(),
                        );
                        boss.attack_cd = 1.45;
                    }
                },
                _ => match c % 4 {
                    0 => {
                        boss.burst_left = 18 + tier / 2;
                        boss.burst_cd = 0.0;
                        boss.burst_interval = 0.10;
                        boss.burst_arms = 3;
                        boss.burst_twist = 0.25;
                        boss.burst_speed = 7.4 + tier as f32 * 0.1;
                        boss.burst_mode = if tier % 3 == 0 { 1 } else { 0 };
                        boss.attack_cd = 2.5;
                    }
                    1 => {
                        emit_ring(
                            &mut commands,
                            &assets,
                            center,
                            20 + tier / 2,
                            5.4,
                            boss.ring_offset,
                            0.29,
                            mat_green.clone(),
                        );
                        emit_aimed(
                            &mut commands,
                            &assets,
                            center,
                            player_pos,
                            5,
                            0.55,
                            9.0 + tier as f32 * 0.1,
                            0.26,
                            mat_org.clone(),
                            BulletVisual::EnemyOrb,
                        );
                        boss.attack_cd = 1.55;
                    }
                    2 => {
                        emit_wall(
                            &mut commands,
                            &assets,
                            15.5,
                            player_pos.y,
                            2.4,
                            6.8,
                            1.15,
                            0.29,
                            mat_mag.clone(),
                        );
                        emit_homing_orbs(&mut commands, &assets, center, 3, 5.4, mat_red.clone());
                        boss.attack_cd = 1.6;
                    }
                    _ => {
                        emit_aimed(
                            &mut commands,
                            &assets,
                            center,
                            player_pos,
                            3,
                            0.18,
                            10.4 + tier as f32 * 0.1,
                            0.24,
                            mat_red.clone(),
                            BulletVisual::EnemyLance,
                        );
                        emit_wall(
                            &mut commands,
                            &assets,
                            14.0,
                            -player_pos.y * 0.5,
                            2.6,
                            6.4,
                            1.2,
                            0.29,
                            mat_org.clone(),
                        );
                        boss.attack_cd = 1.5;
                    }
                },
            }
        }
    }
}

#[allow(dead_code)]
pub fn boss_burst_default(boss: &mut Boss) {
    let _ = PI;
    let _ = fx::palette_mats;
    boss.burst_mode = 0;
}
