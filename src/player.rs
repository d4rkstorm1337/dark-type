use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use crate::{
    assets::GameAssets,
    core::{Args, InGame, Rng, Run, WeaponKind},
    enemies::{Boss, Enemy},
    fx,
    models::{ShieldBubble, spawn_player_ship, spawn_pod_visual},
    pickups::Pickup,
    settings::{PlayerAction, Settings},
    weapons::{Bullet, player_fire, pod_fire, weapon_cooldown},
};

#[derive(Component)]
pub struct Player {
    pub id: u8,
    pub vel: Vec3,
    pub fire_cd: f32,
    pub invuln: f32,
    pub bank: f32,
    pub age: f32,
    pub trail_cd: f32,
}

#[derive(Component)]
pub struct ForcePod {
    pub owner: u8,
    pub angle: f32,
    pub idx: usize,
    pub fire_cd: f32,
}

pub fn player_start_pos(id: usize, player_count: usize) -> Vec3 {
    if player_count >= 2 {
        if id == 0 {
            Vec3::new(-9.0, 1.9, 0.0)
        } else {
            Vec3::new(-9.0, -1.9, 0.0)
        }
    } else {
        Vec3::new(-9.0, 0.0, 0.0)
    }
}

pub fn spawn_player(
    commands: &mut Commands,
    assets: &GameAssets,
    rt: bool,
    id: usize,
    pos: Vec3,
) -> Entity {
    let root = spawn_player_ship(
        commands,
        assets,
        rt,
        id as u8,
        Transform::from_translation(pos),
    );
    commands.entity(root).insert((
        Player {
            id: id as u8,
            vel: Vec3::ZERO,
            fire_cd: 0.0,
            invuln: 3.0,
            bank: 0.0,
            age: 0.0,
            trail_cd: 0.0,
        },
        InGame,
    ));
    root
}

#[allow(clippy::too_many_arguments)]
pub fn update_player(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<GameAssets>,
    args: Res<Args>,
    settings: Res<Settings>,
    mut rng: ResMut<Rng>,
    mut run: ResMut<Run>,
    audio: Res<crate::audio::AudioAssets>,
    mut player_q: Query<(&mut Player, &mut Transform), (With<Player>, Without<Bullet>)>,
    bullets: Query<(&Bullet, &Transform), (Without<Player>, Without<Pickup>)>,
    pickups: Query<&Transform, (With<Pickup>, Without<Player>, Without<Bullet>)>,
    enemy_q: Query<
        (Entity, &Transform),
        (
            With<Enemy>,
            Without<Player>,
            Without<Bullet>,
            Without<Pickup>,
        ),
    >,
    boss_q: Query<
        (Entity, &Transform),
        (
            With<Boss>,
            Without<Player>,
            Without<Bullet>,
            Without<Pickup>,
            Without<Enemy>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    if dt <= 0.0 {
        return;
    }

    for (mut player, mut tf) in &mut player_q {
        let id = player.id as usize;
        if id >= run.player_count || run.players[id].out {
            continue;
        }
        player.age += dt;
        player.invuln = (player.invuln - dt).max(0.0);
        player.fire_cd = (player.fire_cd - dt).max(0.0);
        player.trail_cd -= dt;

        let pos = tf.translation;
        let (mut dir_x, mut dir_y) = if args.autoplay {
            let mut steer = 0.0f32;
            let base = player_start_pos(id, run.player_count);
            let base_factor = if run.player_count > 1 { 1.15 } else { 0.55 };
            let mut target_y =
                base.y * base_factor + (player.age * 1.1 + id as f32 * 1.7).sin() * 0.9;
            // Evitement des projectiles hostiles
            for (b, btf) in &bullets {
                if !b.hostile {
                    continue;
                }
                let dx = btf.translation.x - pos.x;
                if dx < -2.0 || dx > 11.0 {
                    continue;
                }
                let t = if b.vel.x < -0.1 { dx / -b.vel.x } else { 0.0 };
                if t > 1.4 {
                    continue;
                }
                let py = btf.translation.y + b.vel.y * t;
                let dy = py - pos.y;
                if dy.abs() < 2.3 + b.radius {
                    let weight = 1.6 / (0.8 + dx.abs() * 0.25);
                    steer += if dy > 0.0 { -1.0 } else { 1.0 } * weight;
                    if dy.abs() < 0.5 {
                        steer += if pos.y > 0.0 { -1.0 } else { 1.0 } * weight;
                    }
                }
            }
            // Bonus à récupérer
            let mut enemy_y: Option<(f32, f32)> = None;
            for (_e, etf) in &enemy_q {
                let dx = etf.translation.x - pos.x;
                if dx > 0.5 && dx < 14.0 && enemy_y.map(|(_, d)| dx < d).unwrap_or(true) {
                    enemy_y = Some((etf.translation.y, dx));
                }
            }
            if let Some((ey, _)) = enemy_y {
                steer += (ey - pos.y).clamp(-0.6, 0.6) * 0.45;
            }
            let mut best_pickup: Option<(f32, f32)> = None;
            for ptf in &pickups {
                let dx = ptf.translation.x - pos.x;
                if dx > -1.0 && dx < 16.0 {
                    let score = dx.abs();
                    if best_pickup.map(|(_, s)| score < s).unwrap_or(true) {
                        best_pickup = Some((ptf.translation.y, score));
                    }
                }
            }
            if let Some((py, _)) = best_pickup {
                steer += (py - pos.y).clamp(-1.0, 1.0) * 1.4;
                if (py - pos.y).abs() < 0.4 {
                    steer += (pos.y * 0.5).clamp(-0.6, 0.6) * 0.4;
                }
            }
            target_y += steer * 1.7;
            let target_y = target_y.clamp(-6.2, 6.2);
            let dy = (target_y - pos.y) * 2.6 + (player.age * 2.3).sin() * 0.25;
            let lane_x = if run.player_count > 1 {
                if id == 0 { -10.4 } else { -8.0 }
            } else {
                -9.0
            };
            let desired_x = lane_x + (player.age * 0.45 + id as f32 * 2.1).sin() * 0.9;
            let dx = (desired_x - pos.x) * 1.2;
            (dx.clamp(-1.0, 1.0), dy.clamp(-1.0, 1.0))
        } else {
            let p = id.min(1);
            let mut x = 0.0;
            let mut y = 0.0;
            if keys.pressed(settings.key(p, PlayerAction::Left)) {
                x -= 1.0;
            }
            if keys.pressed(settings.key(p, PlayerAction::Right)) {
                x += 1.0;
            }
            if keys.pressed(settings.key(p, PlayerAction::Up)) {
                y += 1.0;
            }
            if keys.pressed(settings.key(p, PlayerAction::Down)) {
                y -= 1.0;
            }
            (x, y)
        };
        let len = (dir_x * dir_x + dir_y * dir_y).sqrt();
        if len > 1.0 {
            dir_x /= len;
            dir_y /= len;
        }

        let speed = 14.5;
        let desired = Vec3::new(dir_x, dir_y, 0.0) * speed;
        let k = 1.0 - (-dt * 13.0).exp();
        player.vel = player.vel.lerp(desired, k);
        tf.translation += player.vel * dt;
        tf.translation.x = tf.translation.x.clamp(-11.5, -4.0);
        tf.translation.y = tf.translation.y.clamp(-6.6, 6.6);
        tf.translation.z = 0.0;

        let bank_target = (player.vel.y / speed).clamp(-1.0, 1.0);
        player.bank += (bank_target - player.bank) * (1.0 - (-dt * 9.0).exp());
        tf.rotation =
            Quat::from_rotation_z(player.bank * 0.16) * Quat::from_rotation_x(player.bank * 0.34);

        // Trainée de réacteur (couleur distincte par joueur)
        if player.trail_cd <= 0.0 {
            player.trail_cd = 0.035;
            let back = tf.translation + Vec3::new(-2.25, 0.0, 0.1);
            for sy in [-0.32f32, 0.32] {
                let mat = if id == 0 {
                    if sy > 0.0 {
                        assets.glow_cyan.clone()
                    } else {
                        assets.glow_blue.clone()
                    }
                } else if sy > 0.0 {
                    assets.glow_gold.clone()
                } else {
                    assets.glow_orange.clone()
                };
                fx::spawn_particle(
                    &mut commands,
                    &assets,
                    back + Vec3::new(0.0, sy, 0.0),
                    Vec3::new(
                        rng.range(-11.0, -6.0) + player.vel.x * 0.25,
                        rng.range(-0.7, 0.7),
                        0.0,
                    ),
                    mat,
                    rng.range(0.12, 0.2),
                    rng.range(0.18, 0.36),
                    1.8,
                    0.0,
                );
            }
        }

        // Tir
        let want_fire = args.autoplay || keys.pressed(settings.key(id.min(1), PlayerAction::Fire));
        if want_fire && player.fire_cd <= 0.0 {
            let mut targets: Vec<(Entity, Vec3)> = Vec::new();
            for (e, etf) in &enemy_q {
                targets.push((e, etf.translation));
            }
            for (e, btf) in &boss_q {
                targets.push((e, btf.translation));
            }
            player_fire(
                &mut commands,
                &assets,
                &mut run,
                id,
                tf.translation,
                &targets,
            );
            let w = run.weapon(id);
            audio.play_shoot(&mut commands, w.kind);
            player.fire_cd = weapon_cooldown(w.kind, w.level);
            fx::sparks(
                &mut commands,
                &assets,
                &mut rng,
                tf.translation + Vec3::new(1.75, 0.0, 0.25),
                &assets.weapon_mat(w.kind),
                2,
                4.0,
            );
        }
    }
}

pub fn update_shield_visual(
    time: Res<Time>,
    player_q: Query<&Player>,
    mut shields: Query<(&mut Visibility, &mut Transform, &ShieldBubble)>,
) {
    let mut invuln = [0.0f32; 2];
    for p in &player_q {
        let idx = p.id as usize;
        if idx < 2 {
            invuln[idx] = p.invuln;
        }
    }
    let t = time.elapsed_secs();
    for (mut vis, mut tf, bubble) in &mut shields {
        let inv = invuln[bubble.owner as usize];
        if inv > 0.0 {
            *vis = Visibility::Visible;
            let pulse = 1.0 + (t * 14.0).sin() * 0.04;
            tf.scale = Vec3::splat(4.6 * pulse);
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_force_pods(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    rt: Res<crate::core::RtEnabled>,
    mut rng: ResMut<Rng>,
    run: Res<Run>,
    player_q: Query<(&Player, &Transform), (Without<ForcePod>, Without<Enemy>, Without<Boss>)>,
    enemy_q: Query<(Entity, &Transform), (With<Enemy>, Without<ForcePod>, Without<Player>)>,
    boss_q: Query<
        (Entity, &Transform),
        (
            With<Boss>,
            Without<ForcePod>,
            Without<Player>,
            Without<Enemy>,
        ),
    >,
    mut pods: Query<
        (Entity, &mut ForcePod, &mut Transform),
        (
            With<ForcePod>,
            Without<Player>,
            Without<Enemy>,
            Without<Boss>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let mut pos_by_owner: [Option<Vec3>; 2] = [None, None];
    for (p, tf) in &player_q {
        let idx = p.id as usize;
        if idx < 2 && idx < run.player_count && !run.players[idx].out {
            pos_by_owner[idx] = Some(tf.translation);
        }
    }

    let mut desired = [0usize; 2];
    for owner in 0..run.player_count.min(2) {
        if pos_by_owner[owner].is_none() {
            continue;
        }
        let w = run.weapons[owner];
        if w.kind == WeaponKind::Force {
            desired[owner] = if w.level >= 3 { 4 } else { 2 };
        }
    }

    // Compte et supprime les pods en trop / orphelins
    let mut counts = [0usize; 2];
    let mut to_despawn: Vec<Entity> = Vec::new();
    for (entity, pod, _) in &pods {
        let owner = pod.owner as usize;
        if owner >= 2 || counts[owner] >= desired[owner] {
            to_despawn.push(entity);
        } else {
            counts[owner] += 1;
        }
    }
    for e in to_despawn {
        commands.entity(e).despawn();
    }

    // Fait apparaître les pods manquants
    for owner in 0..2 {
        if counts[owner] >= desired[owner] {
            continue;
        }
        let Some(owner_pos) = pos_by_owner[owner] else {
            continue;
        };
        let n = desired[owner].max(1) as f32;
        for idx in counts[owner]..desired[owner] {
            let angle = idx as f32 * TAU / n;
            let pos = owner_pos + Vec3::new(angle.cos() * 1.5, angle.sin() * 1.8, 0.35);
            let root = spawn_pod_visual(
                &mut commands,
                &assets,
                rt.0,
                Transform::from_translation(pos),
            );
            commands.entity(root).insert((
                ForcePod {
                    owner: owner as u8,
                    angle,
                    idx,
                    fire_cd: rng.range(0.05, 0.25),
                },
                InGame,
            ));
        }
    }

    let mut target_list: Vec<(Entity, Vec3)> = Vec::new();
    for (e, tf) in &enemy_q {
        target_list.push((e, tf.translation));
    }
    for (e, tf) in &boss_q {
        target_list.push((e, tf.translation));
    }

    for (entity, mut pod, mut tf) in &mut pods {
        let owner = pod.owner as usize;
        let Some(owner_pos) = pos_by_owner.get(owner).and_then(|v| *v) else {
            commands.entity(entity).despawn();
            continue;
        };
        let n = desired[owner].max(1) as f32;
        pod.angle += dt * 2.1;
        pod.fire_cd -= dt;
        let idx = pod.idx as f32;
        let ang = pod.angle + idx * TAU / n;
        let local = Vec3::new(ang.cos() * 1.65, ang.sin() * 2.05, 0.4);
        tf.translation = owner_pos + local;
        tf.rotation = Quat::from_rotation_z(ang + FRAC_PI_2) * Quat::from_rotation_y(0.25);
        let w = run.weapons[owner];
        if w.kind == WeaponKind::Force && pod.fire_cd <= 0.0 {
            pod.fire_cd = 0.36 - 0.018 * w.level as f32;
            pod_fire(
                &mut commands,
                &assets,
                tf.translation,
                w.level,
                &target_list,
            );
        }
    }
}
