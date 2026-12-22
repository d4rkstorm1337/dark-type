use bevy::prelude::*;

use crate::{
    assets::GameAssets,
    core::{CameraShake, InGame, Notice, Rng, Run, ScreenFlash, WeaponKind},
    fx,
    models::spawn_pickup_visual,
    player::Player,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickupKind {
    Weapon(WeaponKind),
    Energy,
    Life,
}

#[derive(Component)]
pub struct Pickup {
    pub kind: PickupKind,
    pub age: f32,
    pub base_y: f32,
    pub phase: f32,
}

pub fn spawn_pickup(
    commands: &mut Commands,
    assets: &GameAssets,
    rt: bool,
    rng: &mut Rng,
    pos: Vec3,
    kind: PickupKind,
) -> Entity {
    let root = spawn_pickup_visual(commands, assets, rt, kind, Transform::from_translation(pos));
    commands.entity(root).insert((
        Pickup {
            kind,
            age: 0.0,
            base_y: pos.y,
            phase: rng.range(0.0, std::f32::consts::TAU),
        },
        InGame,
    ));
    root
}

pub fn update_pickups(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Pickup, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut p, mut tf) in &mut q {
        p.age += dt;
        tf.translation.x -= 3.6 * dt;
        tf.translation.y = p.base_y + (p.age * 2.6 + p.phase).sin() * 0.35;
        tf.rotation =
            Quat::from_rotation_y(p.age * 2.2) * Quat::from_rotation_z((p.age * 1.3).sin() * 0.25);
        if tf.translation.x < -28.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn collect_pickups(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut rng: ResMut<Rng>,
    mut run: ResMut<Run>,
    mut notice: ResMut<Notice>,
    mut flash: ResMut<ScreenFlash>,
    mut shake: ResMut<CameraShake>,
    audio: Res<crate::audio::AudioAssets>,
    player_q: Query<(&Transform, &Player), (With<Player>, Without<Pickup>)>,
    mut pickups: Query<(Entity, &Pickup, &Transform)>,
) {
    for (entity, pickup, tf) in &mut pickups {
        let mut collector: Option<usize> = None;
        for (ptf, player) in &player_q {
            let id = player.id as usize;
            if id >= run.player_count || run.players[id].out {
                continue;
            }
            let d = (tf.translation - ptf.translation).truncate().length();
            if d <= 1.7 {
                collector = Some(id);
                break;
            }
        }
        let Some(pid) = collector else {
            continue;
        };
        let prefix = if run.player_count > 1 {
            format!("P{} - ", pid + 1)
        } else {
            String::new()
        };

        match pickup.kind {
            PickupKind::Weapon(kind) => {
                let w = &mut run.weapons[pid];
                let same = w.kind == kind;
                if same && w.level < 4 {
                    w.level += 1;
                    notice.show(
                        format!("{}{} - NIVEAU {}", prefix, kind.name(), w.level),
                        kind.ui_color(),
                        1.8,
                    );
                } else if same {
                    run.score = run.score.saturating_add(1500);
                    notice.show(
                        format!("{}{} MAX - +1500", prefix, kind.name()),
                        kind.ui_color(),
                        1.6,
                    );
                } else {
                    w.kind = kind;
                    w.level = 1;
                    notice.show(
                        format!("{}NOUVELLE ARME : {}", prefix, kind.name()),
                        kind.ui_color(),
                        1.8,
                    );
                }
                run.add_score(150);
                audio.play(&mut commands, &audio.powerup, 0.42);
                fx::explosion(&mut commands, &assets, &mut rng, tf.translation, 1.1, 1);
                flash.trigger(Color::srgba(0.3, 0.8, 1.0, 0.18), 0.25);
            }
            PickupKind::Energy => {
                let pr = &mut run.players[pid];
                let before = pr.hull;
                pr.hull = (pr.hull + 5.0).min(pr.max_hull);
                let gained = (pr.hull - before).max(0.0);
                if gained > 0.5 {
                    notice.show(
                        format!(
                            "{}ENERGIE +{}  (COQUE {:.0}/{:.0})",
                            prefix, gained as u32, pr.hull, pr.max_hull
                        ),
                        Color::srgb(0.35, 1.0, 0.72),
                        1.8,
                    );
                } else {
                    run.score = run.score.saturating_add(1000);
                    notice.show(
                        format!("{}COQUE PLEINE - +1000", prefix),
                        Color::srgb(0.35, 1.0, 0.72),
                        1.5,
                    );
                }
                run.add_score(80);
                audio.play(&mut commands, &audio.repair, 0.42);
                fx::explosion(&mut commands, &assets, &mut rng, tf.translation, 1.0, 3);
                flash.trigger(Color::srgba(0.3, 1.0, 0.7, 0.16), 0.25);
            }
            PickupKind::Life => {
                let pr = &mut run.players[pid];
                if pr.lives < 5 {
                    pr.lives += 1;
                    notice.show(
                        format!("{}VIE SUPPLEMENTAIRE (x{})", prefix, pr.lives),
                        Color::srgb(1.0, 0.82, 0.35),
                        1.8,
                    );
                } else {
                    run.score = run.score.saturating_add(1500);
                    notice.show(
                        format!("{}VIES MAX - +1500", prefix),
                        Color::srgb(1.0, 0.82, 0.35),
                        1.5,
                    );
                }
                run.add_score(150);
                audio.play(&mut commands, &audio.powerup, 0.45);
                fx::explosion(&mut commands, &assets, &mut rng, tf.translation, 1.2, 4);
                flash.trigger(Color::srgba(1.0, 0.8, 0.3, 0.18), 0.25);
            }
        }
        shake.add(0.1);
        commands.entity(entity).despawn();
    }
}
