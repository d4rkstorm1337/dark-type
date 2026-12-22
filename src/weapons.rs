use bevy::prelude::*;

use crate::{
    assets::GameAssets,
    core::{InGame, Run, WeaponKind},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BulletVisual {
    PlayerBolt,
    PlayerOrb,
    PlayerMissile,
    PlayerLaser,
    EnemyOrb,
    EnemyLance,
}

impl BulletVisual {
    pub fn aligns(self) -> bool {
        matches!(
            self,
            Self::PlayerBolt | Self::PlayerMissile | Self::PlayerLaser | Self::EnemyLance
        )
    }
}

#[derive(Component)]
pub struct Bullet {
    pub vel: Vec3,
    pub damage: f32,
    pub radius: f32,
    pub hostile: bool,
    pub life: f32,
    pub pierce: u32,
    pub homing: f32,
    pub target: Option<Entity>,
    pub visual: BulletVisual,
    pub age: f32,
    pub hit_lock: f32,
}

pub struct BulletSpawn {
    pub pos: Vec3,
    pub vel: Vec3,
    pub damage: f32,
    pub radius: f32,
    pub mat: Handle<StandardMaterial>,
    pub visual: BulletVisual,
    pub hostile: bool,
    pub pierce: u32,
    pub homing: f32,
    pub life: f32,
}

pub fn spawn_bullet(commands: &mut Commands, a: &GameAssets, s: BulletSpawn) {
    let (mesh, scale) = match s.visual {
        BulletVisual::PlayerBolt => (a.capsule.clone(), Vec3::new(0.42, 0.85, 0.42)),
        BulletVisual::PlayerOrb => (a.sphere_lo.clone(), Vec3::splat(s.radius * 2.2)),
        BulletVisual::PlayerMissile => (a.capsule.clone(), Vec3::new(0.32, 0.9, 0.32)),
        BulletVisual::PlayerLaser => (a.capsule.clone(), Vec3::new(0.55, 2.8, 0.55)),
        BulletVisual::EnemyOrb => (a.sphere_lo.clone(), Vec3::splat(s.radius * 2.3)),
        BulletVisual::EnemyLance => (a.capsule.clone(), Vec3::new(0.34, 1.9, 0.34)),
    };
    let rot = if s.visual.aligns() {
        Quat::from_rotation_arc(Vec3::Y, s.vel.normalize_or_zero())
    } else {
        Quat::IDENTITY
    };
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(s.mat),
        Transform::from_translation(s.pos)
            .with_rotation(rot)
            .with_scale(scale),
        Bullet {
            vel: s.vel,
            damage: s.damage,
            radius: s.radius,
            hostile: s.hostile,
            life: s.life,
            pierce: s.pierce,
            homing: s.homing,
            target: None,
            visual: s.visual,
            age: 0.0,
            hit_lock: 0.0,
        },
        InGame,
    ));
}

pub fn weapon_cooldown(kind: WeaponKind, level: u8) -> f32 {
    let l = (level.max(1) - 1) as f32;
    match kind {
        WeaponKind::Pulse => 0.135 - 0.012 * l,
        WeaponKind::Spread => 0.21 - 0.018 * l,
        WeaponKind::Laser => 0.27 - 0.03 * l,
        WeaponKind::Homing => 0.36 - 0.035 * l,
        WeaponKind::Force => 0.14 - 0.01 * l,
    }
}

/// Tire l'arme courante du joueur.
pub fn player_fire(
    commands: &mut Commands,
    a: &GameAssets,
    run: &mut Run,
    player: usize,
    pos: Vec3,
    targets: &[(Entity, Vec3)],
) {
    let w = run.weapon(player);
    let kind = w.kind;
    let level = w.level.clamp(1, 4);
    let l = (level - 1) as f32;
    let muzzle = pos + Vec3::new(1.7, 0.0, 0.15);
    run.shots += 1;

    match kind {
        WeaponKind::Pulse => {
            let streams = match level {
                1 => 1,
                2 => 2,
                3 => 3,
                _ => 3,
            };
            let dmg = 15.0 + 4.0 * l;
            for i in 0..streams {
                let off = if streams == 1 {
                    0.0
                } else {
                    -0.36 + 0.72 * (i as f32 / (streams - 1) as f32)
                };
                spawn_bullet(
                    commands,
                    a,
                    BulletSpawn {
                        pos: muzzle + Vec3::new(0.0, off, 0.0),
                        vel: Vec3::new(40.0, 0.0, 0.0),
                        damage: dmg,
                        radius: 0.24,
                        mat: a.glow_cyan.clone(),
                        visual: BulletVisual::PlayerBolt,
                        hostile: false,
                        pierce: 0,
                        homing: 0.0,
                        life: 2.2,
                    },
                );
            }
        }
        WeaponKind::Spread => {
            let count = match level {
                1 => 3,
                2 => 4,
                3 => 5,
                _ => 7,
            };
            let total_angle = (16.0 + 4.0 * l).to_radians();
            let dmg = 11.0 + 2.5 * l;
            for i in 0..count {
                let t = if count == 1 {
                    0.5
                } else {
                    i as f32 / (count - 1) as f32
                };
                let ang = -total_angle * 0.5 + total_angle * t;
                let vel = Vec3::new(ang.cos(), ang.sin(), 0.0) * 31.0;
                spawn_bullet(
                    commands,
                    a,
                    BulletSpawn {
                        pos: muzzle,
                        vel,
                        damage: dmg,
                        radius: 0.22,
                        mat: a.glow_blue.clone(),
                        visual: BulletVisual::PlayerOrb,
                        hostile: false,
                        pierce: 0,
                        homing: 0.0,
                        life: 2.4,
                    },
                );
            }
        }
        WeaponKind::Laser => {
            let beams = if level >= 4 { 2 } else { 1 };
            let dmg = 30.0 + 12.0 * l;
            let pierce = 2 + level as u32;
            for i in 0..beams {
                let off = if beams == 1 {
                    0.0
                } else {
                    -0.32 + 0.64 * i as f32
                };
                spawn_bullet(
                    commands,
                    a,
                    BulletSpawn {
                        pos: muzzle + Vec3::new(0.0, off, 0.0),
                        vel: Vec3::new(62.0, 0.0, 0.0),
                        damage: dmg,
                        radius: 0.34,
                        mat: a.glow_red.clone(),
                        visual: BulletVisual::PlayerLaser,
                        hostile: false,
                        pierce,
                        homing: 0.0,
                        life: 1.6,
                    },
                );
            }
        }
        WeaponKind::Homing => {
            let count = (1 + level) as usize;
            let dmg = 16.0 + 6.0 * l;
            for i in 0..count {
                let t = if count == 1 {
                    0.5
                } else {
                    i as f32 / (count - 1) as f32
                };
                let ang = (-0.42 + 0.84 * t) * 0.5;
                let vel = Vec3::new(ang.cos(), ang.sin(), 0.0) * 22.0;
                let _target = nearest_target(muzzle, targets, None).map(|(e, _)| e);
                spawn_bullet(
                    commands,
                    a,
                    BulletSpawn {
                        pos: muzzle + Vec3::new(0.0, (t - 0.5) * 0.5, 0.0),
                        vel,
                        damage: dmg,
                        radius: 0.26,
                        mat: a.glow_green.clone(),
                        visual: BulletVisual::PlayerMissile,
                        hostile: false,
                        pierce: 0,
                        homing: 6.0,
                        life: 3.8,
                    },
                );
            }
        }
        WeaponKind::Force => {
            let streams = if level >= 3 { 2 } else { 1 };
            let dmg = 8.0 + 2.0 * l;
            for i in 0..streams {
                let off = if streams == 1 {
                    0.0
                } else if i == 0 {
                    -0.22
                } else {
                    0.22
                };
                spawn_bullet(
                    commands,
                    a,
                    BulletSpawn {
                        pos: muzzle + Vec3::new(0.0, off, 0.0),
                        vel: Vec3::new(40.0, 0.0, 0.0),
                        damage: dmg,
                        radius: 0.2,
                        mat: a.glow_gold.clone(),
                        visual: BulletVisual::PlayerBolt,
                        hostile: false,
                        pierce: 0,
                        homing: 0.0,
                        life: 2.2,
                    },
                );
            }
        }
    }
}

/// Tire depuis un drone Force vers la cible la plus proche.
pub fn pod_fire(
    commands: &mut Commands,
    a: &GameAssets,
    pos: Vec3,
    level: u8,
    targets: &[(Entity, Vec3)],
) {
    let l = (level.saturating_sub(1)) as f32;
    let target = nearest_target(pos, targets, None);
    let dir = match target {
        Some((_, tp)) => (tp - pos).normalize_or_zero(),
        None => Vec3::X,
    };
    let vel = if dir == Vec3::ZERO {
        Vec3::new(26.0, 0.0, 0.0)
    } else {
        dir * 26.0
    };
    spawn_bullet(
        commands,
        a,
        BulletSpawn {
            pos,
            vel,
            damage: 12.0 + 4.0 * l,
            radius: 0.22,
            mat: a.glow_gold.clone(),
            visual: BulletVisual::PlayerMissile,
            hostile: false,
            pierce: 0,
            homing: 7.5,
            life: 2.6,
        },
    );
    if let Some((e, _)) = target {
        let _ = e;
    }
}

pub fn nearest_target(
    pos: Vec3,
    targets: &[(Entity, Vec3)],
    exclude: Option<Entity>,
) -> Option<(Entity, Vec3)> {
    let mut best: Option<(Entity, Vec3, f32)> = None;
    for &(e, p) in targets {
        if Some(e) == exclude {
            continue;
        }
        let d = p.distance_squared(pos);
        if best.map(|(_, _, bd)| d < bd).unwrap_or(true) {
            best = Some((e, p, d));
        }
    }
    best.map(|(e, p, _)| (e, p))
}
