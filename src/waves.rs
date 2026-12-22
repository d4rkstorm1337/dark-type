use bevy::prelude::*;

use crate::{
    assets::GameAssets,
    combat::BulletClear,
    core::{
        CHAPTER_COUNT, CHAPTERS, CameraShake, ChapterPhase, GameState, InGame, Notice, Rng,
        RtEnabled, Run, ScreenFlash,
    },
    enemies::{EnemyKind, EnemyPattern, spawn_boss, spawn_enemy},
    player::{player_start_pos, spawn_player},
};

#[derive(Clone, Copy, Debug)]
pub enum PatternPreset {
    Straight {
        speed: f32,
    },
    Sine {
        speed: f32,
        amp: f32,
        freq: f32,
    },
    Hover {
        target_x: f32,
        enter_time: f32,
        hold: f32,
        leave_speed: f32,
    },
    Dive {
        target_y: f32,
        delay: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct WaveDef {
    pub t: f32,
    pub kind: EnemyKind,
    pub preset: PatternPreset,
    pub count: u8,
    pub y: f32,
    pub spacing_y: f32,
    pub spacing_x: f32,
}

#[derive(Resource, Default)]
pub struct WaveState {
    pub events: Vec<WaveDef>,
    pub next: usize,
}

pub fn boss_time(chapter: usize) -> f32 {
    [46.5, 52.0, 56.0, 44.0, 46.0, 45.0, 47.0, 48.0, 50.0, 52.0][chapter.min(CHAPTER_COUNT - 1)]
}

fn waves_for(chapter: usize) -> Vec<WaveDef> {
    let mut v: Vec<WaveDef> = Vec::new();
    let mut push = |t: f32,
                    kind: EnemyKind,
                    preset: PatternPreset,
                    count: u8,
                    y: f32,
                    spacing_y: f32,
                    spacing_x: f32| {
        v.push(WaveDef {
            t,
            kind,
            preset,
            count,
            y,
            spacing_y,
            spacing_x,
        });
    };
    let drone_sine = |amp: f32| PatternPreset::Sine {
        speed: 7.5,
        amp,
        freq: 1.8,
    };
    let drone_fast_sine = |amp: f32| PatternPreset::Sine {
        speed: 9.0,
        amp,
        freq: 2.3,
    };
    match chapter {
        0 => {
            push(0.6, EnemyKind::Drone, drone_sine(1.4), 4, 0.0, 1.7, 1.2);
            push(
                2.6,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 9.0 },
                5,
                2.8,
                1.15,
                1.2,
            );
            push(
                4.4,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: 0.0,
                    delay: 0.25,
                },
                3,
                -2.5,
                3.0,
                1.8,
            );
            push(6.2, EnemyKind::Drone, drone_sine(1.9), 5, -2.0, 1.4, 1.0);
            push(
                8.2,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.0,
                    enter_time: 1.8,
                    hold: 6.5,
                    leave_speed: 4.0,
                },
                2,
                4.0,
                -8.0,
                3.5,
            );
            push(
                10.5,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 6.5 },
                4,
                0.0,
                2.5,
                1.5,
            );
            push(
                12.0,
                EnemyKind::Interceptor,
                drone_fast_sine(2.2),
                5,
                1.0,
                1.7,
                1.1,
            );
            push(
                14.5,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 10.0 },
                6,
                -3.5,
                1.25,
                1.0,
            );
            push(
                16.2,
                EnemyKind::Splitter,
                drone_sine(1.4),
                2,
                3.0,
                -6.0,
                3.0,
            );
            push(
                18.2,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 2.2,
                    hold: 5.5,
                    leave_speed: 3.2,
                },
                1,
                0.0,
                0.0,
                0.0,
            );
            push(20.4, EnemyKind::Drone, drone_sine(1.6), 6, 0.0, 1.5, 0.9);
            push(
                22.6,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 1.8,
                    hold: 5.5,
                    leave_speed: 4.0,
                },
                2,
                1.5,
                3.2,
                3.5,
            );
            push(
                24.4,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: -1.0,
                    delay: 0.3,
                },
                5,
                2.2,
                1.9,
                1.0,
            );
            push(
                26.4,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 7.0 },
                5,
                -1.0,
                2.3,
                1.4,
            );
            push(
                28.0,
                EnemyKind::Splitter,
                PatternPreset::Straight { speed: 6.8 },
                3,
                0.0,
                3.6,
                2.2,
            );
            push(30.0, EnemyKind::Drone, drone_sine(2.0), 7, -1.0, 1.3, 0.85);
            push(
                32.2,
                EnemyKind::Interceptor,
                drone_fast_sine(1.8),
                6,
                2.0,
                1.5,
                0.9,
            );
            push(
                34.2,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 2.2,
                    hold: 6.0,
                    leave_speed: 3.2,
                },
                2,
                2.5,
                -5.0,
                4.2,
            );
            push(
                36.6,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.0,
                    enter_time: 1.8,
                    hold: 5.0,
                    leave_speed: 4.0,
                },
                3,
                3.8,
                -3.8,
                2.4,
            );
            push(
                38.6,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 10.5 },
                8,
                0.0,
                1.15,
                0.8,
            );
            push(
                40.2,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: -2.0,
                    delay: 0.3,
                },
                6,
                -2.0,
                1.6,
                0.9,
            );
            push(
                41.8,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 7.5 },
                6,
                0.0,
                2.1,
                1.1,
            );
            push(43.0, EnemyKind::Splitter, drone_sine(1.8), 3, 0.0, 3.2, 2.0);
            push(44.2, EnemyKind::Drone, drone_sine(1.5), 8, 0.0, 1.25, 0.7);
        }
        1 => {
            push(
                0.6,
                EnemyKind::Interceptor,
                drone_fast_sine(2.0),
                4,
                0.0,
                1.8,
                1.3,
            );
            push(2.4, EnemyKind::Drone, drone_sine(1.8), 6, 2.5, 1.35, 1.0);
            push(
                4.2,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 7.0 },
                6,
                0.0,
                2.2,
                1.2,
            );
            push(
                5.8,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 1.7,
                    hold: 6.5,
                    leave_speed: 4.4,
                },
                3,
                4.0,
                -4.0,
                3.0,
            );
            push(8.0, EnemyKind::Splitter, drone_sine(1.6), 3, 0.0, 4.5, 2.2);
            push(
                10.0,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: 1.0,
                    delay: 0.25,
                },
                6,
                1.5,
                1.7,
                1.0,
            );
            push(
                11.8,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 10.5 },
                8,
                -2.0,
                1.2,
                0.85,
            );
            push(
                13.6,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 2.1,
                    hold: 6.0,
                    leave_speed: 3.4,
                },
                2,
                3.0,
                -6.0,
                4.0,
            );
            push(
                16.2,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 8.0 },
                7,
                0.0,
                1.8,
                1.0,
            );
            push(
                18.0,
                EnemyKind::Drone,
                drone_fast_sine(2.2),
                7,
                0.0,
                1.5,
                0.8,
            );
            push(
                20.0,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.0,
                    enter_time: 1.7,
                    hold: 6.0,
                    leave_speed: 4.4,
                },
                3,
                2.0,
                3.0,
                2.6,
            );
            push(
                22.0,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: -2.0,
                    delay: 0.2,
                },
                7,
                -2.0,
                1.5,
                0.9,
            );
            push(23.8, EnemyKind::Splitter, drone_sine(1.5), 4, 1.0, 3.2, 1.9);
            push(25.6, EnemyKind::Drone, drone_sine(2.1), 8, -1.0, 1.25, 0.75);
            push(
                27.4,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 8.5 },
                8,
                0.0,
                1.7,
                0.95,
            );
            push(
                29.2,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 2.0,
                    hold: 6.5,
                    leave_speed: 3.4,
                },
                2,
                -2.0,
                5.0,
                4.0,
            );
            push(
                31.6,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 1.7,
                    hold: 5.5,
                    leave_speed: 4.4,
                },
                4,
                3.8,
                -2.6,
                2.3,
            );
            push(
                33.6,
                EnemyKind::Interceptor,
                drone_fast_sine(2.4),
                8,
                0.0,
                1.4,
                0.8,
            );
            push(
                35.4,
                EnemyKind::Splitter,
                PatternPreset::Straight { speed: 7.4 },
                4,
                0.0,
                3.4,
                1.9,
            );
            push(
                37.2,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 11.0 },
                10,
                0.0,
                1.05,
                0.72,
            );
            push(
                39.0,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 9.0 },
                8,
                0.0,
                1.7,
                0.9,
            );
            push(
                40.8,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: 2.0,
                    delay: 0.2,
                },
                8,
                2.0,
                1.4,
                0.82,
            );
            push(
                42.6,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.8,
                    enter_time: 2.0,
                    hold: 6.0,
                    leave_speed: 3.4,
                },
                2,
                2.5,
                -5.0,
                4.2,
            );
            push(44.6, EnemyKind::Drone, drone_sine(1.9), 9, 0.0, 1.25, 0.7);
            push(
                46.0,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.0,
                    enter_time: 1.6,
                    hold: 4.5,
                    leave_speed: 4.8,
                },
                3,
                0.0,
                3.4,
                2.4,
            );
            push(47.4, EnemyKind::Splitter, drone_sine(1.7), 4, 0.0, 2.9, 1.8);
            push(
                48.6,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 11.5 },
                10,
                0.0,
                1.0,
                0.68,
            );
            push(
                49.8,
                EnemyKind::Interceptor,
                drone_fast_sine(2.2),
                8,
                0.0,
                1.3,
                0.78,
            );
        }
        2 => {
            push(
                0.6,
                EnemyKind::Drone,
                drone_fast_sine(2.0),
                7,
                0.0,
                1.4,
                1.0,
            );
            push(
                2.2,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: 1.0,
                    delay: 0.2,
                },
                5,
                1.5,
                1.7,
                1.2,
            );
            push(
                3.8,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 8.0 },
                7,
                0.0,
                2.0,
                1.1,
            );
            push(
                5.4,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 1.6,
                    hold: 6.5,
                    leave_speed: 4.6,
                },
                3,
                4.0,
                -4.0,
                2.9,
            );
            push(7.4, EnemyKind::Splitter, drone_sine(1.8), 4, 0.0, 3.4, 2.0);
            push(
                9.4,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 11.0 },
                9,
                -2.0,
                1.15,
                0.85,
            );
            push(
                11.2,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 2.0,
                    hold: 6.0,
                    leave_speed: 3.6,
                },
                2,
                2.5,
                -5.0,
                4.0,
            );
            push(
                13.6,
                EnemyKind::Interceptor,
                drone_fast_sine(2.4),
                8,
                0.0,
                1.4,
                0.86,
            );
            push(
                15.4,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 9.0 },
                8,
                0.0,
                1.7,
                0.95,
            );
            push(17.2, EnemyKind::Drone, drone_sine(2.2), 9, -1.0, 1.25, 0.75);
            push(
                19.2,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 1.6,
                    hold: 6.0,
                    leave_speed: 4.6,
                },
                4,
                4.0,
                -2.6,
                2.3,
            );
            push(
                21.2,
                EnemyKind::Splitter,
                PatternPreset::Straight { speed: 7.6 },
                4,
                0.0,
                3.4,
                1.9,
            );
            push(
                23.0,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: -2.0,
                    delay: 0.2,
                },
                8,
                -2.0,
                1.4,
                0.88,
            );
            push(
                24.8,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.8,
                    enter_time: 2.0,
                    hold: 6.5,
                    leave_speed: 3.6,
                },
                2,
                -2.0,
                5.0,
                4.0,
            );
            push(
                27.2,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 11.5 },
                11,
                0.0,
                1.05,
                0.72,
            );
            push(
                29.0,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 9.5 },
                9,
                0.0,
                1.7,
                0.9,
            );
            push(30.8, EnemyKind::Splitter, drone_sine(1.9), 5, 0.0, 2.8, 1.7);
            push(
                32.6,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.0,
                    enter_time: 1.6,
                    hold: 6.0,
                    leave_speed: 4.8,
                },
                4,
                2.0,
                2.8,
                2.4,
            );
            push(
                34.6,
                EnemyKind::Interceptor,
                drone_fast_sine(2.5),
                9,
                0.0,
                1.3,
                0.8,
            );
            push(36.4, EnemyKind::Drone, drone_sine(2.0), 10, -1.0, 1.2, 0.7);
            push(
                38.2,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 10.8,
                    enter_time: 2.0,
                    hold: 6.0,
                    leave_speed: 3.6,
                },
                2,
                2.5,
                -5.0,
                4.2,
            );
            push(
                40.4,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 10.0 },
                9,
                0.0,
                1.6,
                0.9,
            );
            push(
                42.2,
                EnemyKind::Interceptor,
                PatternPreset::Dive {
                    target_y: 2.0,
                    delay: 0.2,
                },
                9,
                2.0,
                1.35,
                0.82,
            );
            push(
                44.0,
                EnemyKind::Splitter,
                PatternPreset::Straight { speed: 8.0 },
                5,
                0.0,
                2.9,
                1.7,
            );
            push(
                45.8,
                EnemyKind::Gunner,
                PatternPreset::Hover {
                    target_x: 10.5,
                    enter_time: 1.5,
                    hold: 5.0,
                    leave_speed: 4.8,
                },
                4,
                3.8,
                -2.5,
                2.3,
            );
            push(
                47.2,
                EnemyKind::Drone,
                PatternPreset::Straight { speed: 12.0 },
                11,
                0.0,
                1.05,
                0.68,
            );
            push(
                48.8,
                EnemyKind::Bomber,
                PatternPreset::Hover {
                    target_x: 11.0,
                    enter_time: 1.9,
                    hold: 5.5,
                    leave_speed: 3.8,
                },
                2,
                -2.5,
                5.0,
                4.2,
            );
            push(
                50.4,
                EnemyKind::Interceptor,
                drone_fast_sine(2.6),
                9,
                0.0,
                1.3,
                0.76,
            );
            push(52.0, EnemyKind::Splitter, drone_sine(2.0), 5, 0.0, 2.7, 1.6);
            push(53.4, EnemyKind::Drone, drone_sine(2.2), 10, 0.0, 1.2, 0.68);
            push(
                54.4,
                EnemyKind::Asteroid,
                PatternPreset::Straight { speed: 10.5 },
                8,
                0.0,
                1.6,
                0.85,
            );
        }
        c => {
            let ch = c.min(CHAPTER_COUNT - 1);
            let end = boss_time(ch) - 1.8;
            let mut st =
                0x9E37_79B9_7F4A_7C15u64 ^ ((ch as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03));
            let mut rnd = move || {
                st ^= st << 13;
                st ^= st >> 7;
                st ^= st << 17;
                ((st >> 40) as f32) / 16_777_216.0
            };
            let mut t = 0.6f32;
            let mut slot = 0usize;
            while t < end {
                let late = (t / end).clamp(0.0, 1.0);
                let r1 = rnd();
                let r2 = rnd();
                let r3 = rnd();
                let r4 = rnd();
                let base_count = (3.0 + late * 2.5 + (ch as f32 - 3.0) * 0.12).round() as u8;
                let y = (r1 * 8.0) - 4.0;
                let role = (slot + ch * 3) % 7;
                match role {
                    0 => push(
                        t,
                        EnemyKind::Drone,
                        drone_sine(1.4 + r2 * 0.7),
                        base_count + 2,
                        y,
                        1.3,
                        1.05 - 0.2 * late,
                    ),
                    1 => push(
                        t,
                        EnemyKind::Asteroid,
                        PatternPreset::Straight {
                            speed: 6.4 + r2 * 1.6,
                        },
                        base_count,
                        y * 0.6,
                        2.0,
                        1.25,
                    ),
                    2 => push(
                        t,
                        EnemyKind::Interceptor,
                        if ch >= 6 {
                            drone_fast_sine(1.8 + r2 * 0.5)
                        } else {
                            PatternPreset::Dive {
                                target_y: y * 0.5,
                                delay: 0.25,
                            }
                        },
                        base_count,
                        y * 0.6,
                        1.6,
                        1.1,
                    ),
                    3 => {
                        if ch >= 4 && slot % 2 == 0 {
                            push(
                                t,
                                EnemyKind::Bomber,
                                PatternPreset::Hover {
                                    target_x: 10.3 + r2 * 0.6,
                                    enter_time: 2.0,
                                    hold: 4.6,
                                    leave_speed: 3.4,
                                },
                                if ch >= 7 { 2 } else { 1 },
                                (r3 * 5.0) - 2.5,
                                -4.0,
                                4.1,
                            );
                        } else {
                            push(
                                t,
                                EnemyKind::Gunner,
                                PatternPreset::Hover {
                                    target_x: 10.1 + r2 * 0.8,
                                    enter_time: 1.7,
                                    hold: 4.2,
                                    leave_speed: 4.2,
                                },
                                if ch >= 6 { 3 } else { 2 },
                                y * 0.7,
                                2.8,
                                2.8,
                            );
                        }
                    }
                    4 => push(
                        t,
                        EnemyKind::Splitter,
                        drone_sine(1.5 + r2 * 0.5),
                        if ch >= 5 { 2 } else { 1 },
                        y * 0.7,
                        3.2,
                        2.2,
                    ),
                    5 => push(
                        t,
                        EnemyKind::Drone,
                        PatternPreset::Straight {
                            speed: 8.4 + r2 * 1.8,
                        },
                        base_count + 3,
                        y * 0.7,
                        1.2,
                        0.9 - 0.15 * late,
                    ),
                    _ => push(
                        t,
                        EnemyKind::Interceptor,
                        drone_fast_sine(1.7 + r2 * 0.6),
                        base_count,
                        y * 0.8,
                        1.5,
                        0.95,
                    ),
                }
                if slot % 8 == 5 {
                    let tt = (t + 0.35).min(end);
                    if ch >= 7 {
                        push(
                            tt,
                            EnemyKind::Gunner,
                            PatternPreset::Hover {
                                target_x: 10.6,
                                enter_time: 1.8,
                                hold: 4.0,
                                leave_speed: 4.2,
                            },
                            2,
                            (r4 * 6.0) - 3.0,
                            3.0,
                            2.6,
                        );
                    } else {
                        push(
                            tt,
                            EnemyKind::Gunner,
                            PatternPreset::Hover {
                                target_x: 10.4,
                                enter_time: 1.8,
                                hold: 3.8,
                                leave_speed: 4.4,
                            },
                            1,
                            (r4 * 6.0) - 3.0,
                            2.0,
                            3.0,
                        );
                    }
                }
                t += 1.45 + r3 * 0.55 - late * 0.28;
                slot += 1;
            }
        }
    }
    v
}

pub fn load_waves(state: &mut WaveState, chapter: usize) {
    state.events = waves_for(chapter);
    state.next = 0;
}

#[allow(clippy::too_many_arguments)]
pub fn chapter_progression(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    rt: Res<RtEnabled>,
    mut rng: ResMut<Rng>,
    mut run: ResMut<Run>,
    mut wave_state: ResMut<WaveState>,
    mut notice: ResMut<Notice>,
    mut shake: ResMut<CameraShake>,
    mut flash: ResMut<ScreenFlash>,
    mut clear: ResMut<BulletClear>,
    args: Res<crate::core::Args>,
    audio: Res<crate::audio::AudioAssets>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let dt = time.delta_secs().min(0.05);
    run.play_time += dt;
    if run.combo_timer > 0.0 {
        run.combo_timer -= dt;
        if run.combo_timer <= 0.0 {
            run.combo = 0;
        }
    }

    match run.phase {
        ChapterPhase::Briefing(t) => {
            let t = t - dt;
            if t <= 0.0 {
                run.phase = ChapterPhase::Assault;
                run.chapter_time = 0.0;
                notice.small(
                    format!("CHAPITRE {} / {} - ENGAGEZ", run.chapter + 1, CHAPTER_COUNT),
                    Color::srgb(0.6, 0.9, 1.0),
                    1.8,
                );
            } else {
                run.phase = ChapterPhase::Briefing(t);
            }
        }
        ChapterPhase::Assault => {
            run.chapter_time += dt;
            loop {
                if wave_state.next >= wave_state.events.len() {
                    break;
                }
                let ev = wave_state.events[wave_state.next];
                if ev.t > run.chapter_time {
                    break;
                }
                wave_state.next += 1;
                for i in 0..ev.count {
                    let x = 23.0 + i as f32 * ev.spacing_x;
                    let y = (ev.y + (i as f32 - (ev.count as f32 - 1.0) * 0.5) * ev.spacing_y)
                        .clamp(-6.8, 6.8);
                    let pos = Vec3::new(x, y, 0.0);
                    let pattern = match ev.preset {
                        PatternPreset::Straight { speed } => EnemyPattern::Straight { speed },
                        PatternPreset::Sine { speed, amp, freq } => EnemyPattern::Sine {
                            speed,
                            amp,
                            freq,
                            phase: rng.range(0.0, 1.2) + i as f32 * 0.9,
                        },
                        PatternPreset::Hover {
                            target_x,
                            enter_time,
                            hold,
                            leave_speed,
                        } => EnemyPattern::Hover {
                            from: pos,
                            target: Vec3::new(target_x, y, 0.0),
                            enter_time,
                            hold,
                            leave_speed,
                        },
                        PatternPreset::Dive { target_y, delay } => EnemyPattern::Dive {
                            speed: 12.5,
                            target_y,
                            delay,
                        },
                    };
                    spawn_enemy(
                        &mut commands,
                        &assets,
                        rt.0,
                        &mut rng,
                        ev.kind,
                        pos,
                        pattern,
                        run.chapter,
                        args.weak,
                    );
                }
            }
            if run.chapter_time >= boss_time(run.chapter) && run.boss_entity.is_none() {
                let boss = spawn_boss(&mut commands, &assets, rt.0, run.chapter, args.weak);
                run.boss_entity = Some(boss);
                run.phase = ChapterPhase::Boss;
                audio.play(&mut commands, &audio.boss_alarm, 0.5);
                clear.0 = true;
                shake.add(0.35);
                flash.trigger(Color::srgba(1.0, 0.5, 0.2, 0.3), 0.4);
                notice.show(
                    format!("ALERTE - {}", CHAPTERS[run.chapter].boss_name),
                    Color::srgb(1.0, 0.45, 0.25),
                    2.6,
                );
            }
        }
        ChapterPhase::Boss => {}
        ChapterPhase::Cleared(t) => {
            run.chapter_time += dt;
            let t = t - dt;
            if t <= 0.0 {
                let total_lives: u32 = (0..run.player_count).map(|i| run.players[i].lives).sum();
                let bonus = 5_000 * (run.chapter as u32 + 1) + total_lives * 1_200;
                run.score = run.score.saturating_add(bonus);
                audio.play(&mut commands, &audio.chapter_clear, 0.45);
                if run.chapter + 1 >= CHAPTER_COUNT {
                    next_state.set(GameState::Victory);
                } else {
                    run.chapter += 1;
                    run.chapter_time = 0.0;
                    run.phase = ChapterPhase::Briefing(2.8);
                    run.boss_entity = None;
                    for i in 0..run.player_count {
                        let was_out = run.players[i].out;
                        let pr = &mut run.players[i];
                        pr.hull = pr.max_hull;
                        if was_out {
                            pr.out = false;
                            pr.lives = 1;
                        } else {
                            pr.lives = (pr.lives + 1).min(9);
                        }
                        if was_out {
                            let pos = player_start_pos(i, run.player_count);
                            spawn_player(&mut commands, &assets, rt.0, i, pos);
                        }
                    }
                    load_waves(&mut wave_state, run.chapter);
                    clear.0 = true;
                    notice.show(
                        format!(
                            "CHAPITRE {} - {}",
                            run.chapter + 1,
                            CHAPTERS[run.chapter].name
                        ),
                        Color::srgb(0.6, 0.92, 1.0),
                        2.4,
                    );
                }
            } else {
                run.phase = ChapterPhase::Cleared(t);
            }
        }
    }
}

#[allow(dead_code)]
pub fn spawn_marker(commands: &mut Commands) {
    commands.spawn(InGame);
}
