use bevy::prelude::*;

use crate::{
    assets::GameAssets,
    core::{
        CameraShake, ChapterPhase, GameState, InGame, Notice, Rng, RtEnabled, Run, ScreenFlash,
        WeaponKind,
    },
    enemies::{Boss, Enemy, EnemyKind, EnemyPattern, spawn_enemy},
    fx::{self, DelayedBlast},
    pickups::{PickupKind, spawn_pickup},
    player::{Player, player_start_pos},
    weapons::{Bullet, nearest_target},
};

#[derive(Resource, Default)]
pub struct BulletClear(pub bool);

fn steer_toward(vel: Vec3, desired: Vec3, max_turn: f32) -> Vec3 {
    let speed = vel.length();
    if speed < 0.0001 {
        return vel;
    }
    let cur = vel / speed;
    let des = desired.normalize_or_zero();
    if des == Vec3::ZERO {
        return vel;
    }
    let dot = cur.dot(des).clamp(-1.0, 1.0);
    let angle = dot.acos();
    if angle < 1e-4 {
        return des * speed;
    }
    let t = (max_turn / angle).clamp(0.0, 1.0);
    let q = Quat::from_rotation_arc(cur, des);
    let q = Quat::IDENTITY.slerp(q, t);
    (q * cur).normalize_or_zero() * speed
}

#[allow(clippy::too_many_arguments)]
pub fn update_bullets(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut rng: ResMut<Rng>,
    mut clear: ResMut<BulletClear>,
    player_q: Query<&Transform, (With<Player>, Without<Bullet>)>,
    enemy_q: Query<
        (Entity, &Transform),
        (With<Enemy>, Without<Bullet>, Without<Player>, Without<Boss>),
    >,
    boss_q: Query<
        (Entity, &Transform),
        (With<Boss>, Without<Bullet>, Without<Player>, Without<Enemy>),
    >,
    mut bullets: Query<
        (Entity, &mut Bullet, &mut Transform),
        (Without<Player>, Without<Enemy>, Without<Boss>),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let player_pos = player_q
        .single()
        .map(|t| t.translation)
        .unwrap_or(Vec3::new(-9.0, 0.0, 0.0));
    let mut targets: Vec<(Entity, Vec3)> = Vec::new();
    for (e, tf) in &enemy_q {
        targets.push((e, tf.translation));
    }
    for (e, tf) in &boss_q {
        targets.push((e, tf.translation));
    }
    let do_clear = clear.0;
    if do_clear {
        clear.0 = false;
    }

    for (entity, mut bullet, mut tf) in &mut bullets {
        if do_clear && bullet.hostile {
            fx::sparks(
                &mut commands,
                &assets,
                &mut rng,
                tf.translation,
                &assets.glow_cyan,
                2,
                4.0,
            );
            commands.entity(entity).despawn();
            continue;
        }
        bullet.age += dt;
        bullet.life -= dt;
        bullet.hit_lock = (bullet.hit_lock - dt).max(0.0);

        // Guidage
        if bullet.homing > 0.0 {
            if bullet.hostile {
                let desired = player_pos - tf.translation;
                bullet.vel = steer_toward(bullet.vel, desired, bullet.homing * dt);
            } else {
                let need_new = match bullet.target {
                    Some(t) => !targets.iter().any(|(e, _)| *e == t),
                    None => true,
                };
                if need_new || (bullet.age * 4.0) as u32 % 4 == 0 {
                    bullet.target = nearest_target(tf.translation, &targets, None).map(|(e, _)| e);
                }
                if let Some(t) = bullet.target
                    && let Some((_, p)) = targets.iter().find(|(e, _)| *e == t)
                {
                    let desired = *p - tf.translation;
                    bullet.vel = steer_toward(bullet.vel, desired, bullet.homing * dt);
                }
            }
        }

        tf.translation += bullet.vel * dt;
        if bullet.visual.aligns() {
            tf.rotation = Quat::from_rotation_arc(Vec3::Y, bullet.vel.normalize_or_zero());
        }

        let p = tf.translation;
        if bullet.life <= 0.0 || p.x < -32.0 || p.x > 36.0 || p.y.abs() > 20.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn friendly_bullet_impacts(
    mut commands: Commands,
    assets: Res<GameAssets>,
    rt: Res<RtEnabled>,
    args: Res<crate::core::Args>,
    mut rng: ResMut<Rng>,
    mut run: ResMut<Run>,
    mut notice: ResMut<Notice>,
    mut shake: ResMut<CameraShake>,
    mut flash: ResMut<ScreenFlash>,
    mut clear: ResMut<BulletClear>,
    audio: Res<crate::audio::AudioAssets>,
    mut bullets: Query<
        (Entity, &mut Bullet, &Transform),
        (With<Bullet>, Without<Enemy>, Without<Boss>, Without<Player>),
    >,
    mut enemies: Query<
        (Entity, &mut Enemy, &Transform),
        (With<Enemy>, Without<Bullet>, Without<Boss>, Without<Player>),
    >,
    mut bosses: Query<
        (Entity, &mut Boss, &Transform),
        (With<Boss>, Without<Bullet>, Without<Enemy>, Without<Player>),
    >,
) {
    for (b_entity, mut bullet, btf) in &mut bullets {
        if bullet.hostile || bullet.hit_lock > 0.0 {
            continue;
        }
        let bpos = btf.translation;
        let mut hit = false;
        let mut dead_enemy: Option<(Entity, EnemyKind, Vec3, f32, u32)> = None;
        let mut dead_boss: Option<(Entity, Vec3, usize)> = None;

        for (e_entity, mut enemy, etf) in &mut enemies {
            if enemy.hp <= 0.0 {
                continue;
            }
            let d = (etf.translation - bpos).truncate().length();
            if d <= enemy.radius + bullet.radius {
                enemy.hp -= bullet.damage;
                enemy.flash = 1.0;
                fx::sparks(
                    &mut commands,
                    &assets,
                    &mut rng,
                    bpos,
                    &assets.glow_orange,
                    3,
                    7.0,
                );
                if enemy.hp <= 0.0 {
                    enemy.hp = f32::NEG_INFINITY;
                    dead_enemy = Some((
                        e_entity,
                        enemy.kind,
                        etf.translation,
                        enemy.radius,
                        enemy.score,
                    ));
                }
                hit = true;
                break;
            }
        }

        if !hit {
            for (boss_entity, mut boss, bosstf) in &mut bosses {
                if boss.hp <= 0.0 {
                    continue;
                }
                let d = (bosstf.translation - bpos).truncate().length();
                if d <= boss.radius + bullet.radius {
                    boss.hp -= bullet.damage;
                    boss.death_flash = 1.0;
                    if rng.f32() < 0.07 {
                        audio.play(&mut commands, &audio.hit, 0.16);
                    }
                    fx::sparks(
                        &mut commands,
                        &assets,
                        &mut rng,
                        bpos,
                        &assets.glow_gold,
                        3,
                        8.0,
                    );
                    if boss.hp <= 0.0 {
                        boss.hp = f32::NEG_INFINITY;
                        dead_boss = Some((boss_entity, bosstf.translation, boss.stage));
                    }
                    hit = true;
                    break;
                }
            }
        }

        if hit {
            if bullet.pierce > 0 {
                bullet.pierce -= 1;
                bullet.hit_lock = 0.1;
            } else {
                commands.entity(b_entity).despawn();
            }
        }

        if let Some((e_entity, kind, pos, radius, score)) = dead_enemy {
            commands.entity(e_entity).despawn();
            run.kills += 1;
            run.combo = (run.combo + 1).min(50);
            run.combo_timer = 3.2;
            run.add_score(score);

            let palette = match kind {
                EnemyKind::Splitter => 3,
                EnemyKind::Asteroid => 2,
                _ => 0,
            };
            fx::explosion(&mut commands, &assets, &mut rng, pos, radius * 1.7, palette);
            if radius > 1.2 {
                audio.play(&mut commands, &audio.explode_big, 0.42);
            } else {
                audio.play(&mut commands, &audio.explode_small, 0.36);
            }
            shake.add((0.12 + radius * 0.07).min(0.45));

            if kind == EnemyKind::Splitter {
                for (dx, dy) in [(0.55, 0.45), (0.55, -0.45)] {
                    spawn_enemy(
                        &mut commands,
                        &assets,
                        rt.0,
                        &mut rng,
                        EnemyKind::Drone,
                        pos + Vec3::new(dx, dy, 0.0),
                        EnemyPattern::Sine {
                            speed: 7.2,
                            amp: 1.6,
                            freq: 2.0,
                            phase: if dy > 0.0 { 0.0 } else { std::f32::consts::PI },
                        },
                        run.chapter,
                        args.weak,
                    );
                }
            }

            // Bonus arme : garanti sur bombardier, au 2e kill et tous les 9 kills
            let weapon_guaranteed =
                kind == EnemyKind::Bomber || run.kills == 2 || run.kills % 9 == 0;
            if weapon_guaranteed || rng.f32() < kind.drop_chance() {
                let idx = (rng.next_u32() as usize) % WeaponKind::ALL.len();
                spawn_pickup(
                    &mut commands,
                    &assets,
                    rt.0,
                    &mut rng,
                    pos,
                    PickupKind::Weapon(WeaponKind::ALL[idx]),
                );
            }
            // Bonus énergie : régénère +5 de coque, plus fréquent quand la coque est entamée
            let any_hurt = (0..run.player_count)
                .any(|i| !run.players[i].out && run.players[i].hull < run.players[i].max_hull);
            if any_hurt && (kind == EnemyKind::Splitter || run.kills % 4 == 0 || rng.f32() < 0.10) {
                spawn_pickup(
                    &mut commands,
                    &assets,
                    rt.0,
                    &mut rng,
                    pos + Vec3::new(0.0, 0.35, 0.0),
                    PickupKind::Energy,
                );
            } else if rng.f32() < 0.025 {
                let any_low_life =
                    (0..run.player_count).any(|i| !run.players[i].out && run.players[i].lives < 5);
                if any_low_life {
                    spawn_pickup(
                        &mut commands,
                        &assets,
                        rt.0,
                        &mut rng,
                        pos + Vec3::new(0.0, -0.35, 0.0),
                        PickupKind::Life,
                    );
                }
            }
        }

        if let Some((boss_entity, pos, stage)) = dead_boss {
            commands.entity(boss_entity).despawn();
            run.boss_entity = None;
            run.phase = ChapterPhase::Cleared(4.2);
            run.kills += 1;
            run.add_score(8_500 * (stage as u32 + 1));
            clear.0 = true;
            audio.play(&mut commands, &audio.boss_explode, 0.7);
            shake.add(1.0);
            flash.trigger(Color::srgba(1.0, 0.95, 0.8, 0.7), 0.55);
            notice.show(
                format!("{} DETRUIT", crate::core::CHAPTERS[run.chapter].boss_name),
                Color::srgb(1.0, 0.82, 0.35),
                2.8,
            );
            for i in 0..18 {
                let ang = rng.range(0.0, std::f32::consts::TAU);
                let rad = rng.range(0.0, 5.5);
                let offset =
                    Vec3::new(ang.cos() * rad, ang.sin() * rad * 0.7, rng.range(-1.0, 1.5));
                let timer = i as f32 * 0.085;
                commands.spawn((
                    DelayedBlast {
                        timer,
                        pos: pos + offset,
                        radius: rng.range(1.8, 3.6),
                        palette: if i % 3 == 0 { 0 } else { 4 },
                        shake: 0.16,
                    },
                    Transform::default(),
                    InGame,
                ));
            }
            // Annonce de fin de chapitre gérée par la progression
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_player_hit(
    commands: &mut Commands,
    assets: &GameAssets,
    rng: &mut Rng,
    run: &mut Run,
    notice: &mut Notice,
    shake: &mut CameraShake,
    flash: &mut ScreenFlash,
    clear: &mut BulletClear,
    audio: &crate::audio::AudioAssets,
    player_entity: Entity,
    player: &mut Player,
    ptf: &mut Transform,
) {
    let pid = player.id as usize;
    let pos = ptf.translation;
    run.combo = 0;
    run.combo_timer = 0.0;
    run.damage_taken += 1;

    let mut died_ship = false;
    let mut out_of_lives = false;
    let mut lives_left = 0;
    {
        let pr = &mut run.players[pid];
        pr.hull = (pr.hull - 1.0).max(0.0);
        if pr.hull <= 0.0 {
            died_ship = true;
            pr.lives = pr.lives.saturating_sub(1);
            lives_left = pr.lives;
            if pr.lives == 0 {
                pr.out = true;
                out_of_lives = true;
            } else {
                pr.hull = pr.max_hull;
            }
        }
    }

    if died_ship {
        fx::explosion(commands, assets, rng, pos, 2.2, 1);
        shake.add(0.85);
        flash.trigger(Color::srgba(1.0, 0.12, 0.12, 0.5), 0.45);
        if out_of_lives {
            commands.entity(player_entity).despawn();
            clear.0 = true;
            audio.play(commands, &audio.player_death, 0.7);
            let txt = if run.player_count > 1 {
                format!("JOUEUR {} DETRUIT - HORS JEU", pid + 1)
            } else {
                "VAISSEAU DETRUIT".to_string()
            };
            notice.show(txt, Color::srgb(1.0, 0.32, 0.3), 2.4);
        } else {
            {
                let w = &mut run.weapons[pid];
                w.level = w.level.saturating_sub(1).max(1);
            }
            ptf.translation = player_start_pos(pid, run.player_count);
            player.vel = Vec3::ZERO;
            player.invuln = 2.8;
            player.bank = 0.0;
            clear.0 = true;
            audio.play(commands, &audio.player_death, 0.45);
            let txt = if run.player_count > 1 {
                format!(
                    "P{} COQUE DETRUITE - {} VAISSEAU(X) RESTANT(S)",
                    pid + 1,
                    lives_left
                )
            } else {
                format!("COQUE DETRUITE - {} VIE(S) RESTANTE(S)", lives_left)
            };
            notice.show(txt, Color::srgb(1.0, 0.55, 0.25), 1.8);
        }
    } else {
        player.invuln = 0.32;
        shake.add(0.28);
        flash.trigger(Color::srgba(1.0, 0.15, 0.12, 0.28), 0.25);
        audio.play(commands, &audio.player_hit, 0.42);
        fx::explosion(commands, assets, rng, pos, 0.85, 1);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn hostile_hits_player(
    mut commands: Commands,
    assets: Res<GameAssets>,
    _rt: Res<RtEnabled>,
    args: Res<crate::core::Args>,
    mut rng: ResMut<Rng>,
    mut run: ResMut<Run>,
    mut notice: ResMut<Notice>,
    mut shake: ResMut<CameraShake>,
    mut flash: ResMut<ScreenFlash>,
    mut clear: ResMut<BulletClear>,
    mut next_state: ResMut<NextState<GameState>>,
    audio: Res<crate::audio::AudioAssets>,
    mut player_q: Query<
        (Entity, &mut Player, &mut Transform),
        (With<Player>, Without<Bullet>, Without<Enemy>, Without<Boss>),
    >,
    bullets: Query<
        (Entity, &Bullet, &Transform),
        (With<Bullet>, Without<Player>, Without<Enemy>, Without<Boss>),
    >,
    enemies: Query<
        (&Enemy, &Transform),
        (With<Enemy>, Without<Bullet>, Without<Player>, Without<Boss>),
    >,
    bosses: Query<
        (&Boss, &Transform),
        (With<Boss>, Without<Bullet>, Without<Player>, Without<Enemy>),
    >,
) {
    // Projectiles hostiles contre tous les joueurs
    let mut consumed: Vec<Entity> = Vec::new();
    for (b_entity, bullet, btf) in &bullets {
        if !bullet.hostile {
            continue;
        }
        for (p_entity, mut pcomp, mut ptf) in &mut player_q {
            let pid = pcomp.id as usize;
            if pid >= run.player_count || run.players[pid].out {
                continue;
            }
            let pos = ptf.translation;
            let d = (btf.translation - pos).truncate().length();
            if d <= bullet.radius + 0.42 {
                consumed.push(b_entity);
                fx::sparks(
                    &mut commands,
                    &assets,
                    &mut rng,
                    btf.translation,
                    &assets.glow_magenta,
                    4,
                    5.0,
                );
                if pcomp.invuln <= 0.0 && !args.god {
                    apply_player_hit(
                        &mut commands,
                        &assets,
                        &mut rng,
                        &mut run,
                        &mut notice,
                        &mut shake,
                        &mut flash,
                        &mut clear,
                        &audio,
                        p_entity,
                        &mut pcomp,
                        &mut ptf,
                    );
                }
                break;
            }
        }
    }
    for e in consumed {
        commands.entity(e).despawn();
    }

    // Collision directe avec les ennemis / le boss (1 impact)
    if !args.god {
        for (p_entity, mut pcomp, mut ptf) in &mut player_q {
            let pid = pcomp.id as usize;
            if pid >= run.player_count || run.players[pid].out || pcomp.invuln > 0.0 {
                continue;
            }
            let pos = ptf.translation;
            let mut body_hit = false;
            for (enemy, etf) in &enemies {
                if (etf.translation - pos).truncate().length() <= enemy.radius + 0.45 {
                    body_hit = true;
                    break;
                }
            }
            if !body_hit {
                for (boss, btf) in &bosses {
                    if (btf.translation - pos).truncate().length() <= boss.radius * 0.82 + 0.45 {
                        body_hit = true;
                        break;
                    }
                }
            }
            if body_hit {
                apply_player_hit(
                    &mut commands,
                    &assets,
                    &mut rng,
                    &mut run,
                    &mut notice,
                    &mut shake,
                    &mut flash,
                    &mut clear,
                    &audio,
                    p_entity,
                    &mut pcomp,
                    &mut ptf,
                );
            }
        }
    }

    if (0..run.player_count).all(|i| run.players[i].out) {
        clear.0 = true;
        next_state.set(GameState::GameOver);
    }
}
