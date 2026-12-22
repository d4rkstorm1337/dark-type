use bevy::{
    prelude::*,
    render::view::screenshot::{Capturing, Screenshot, save_to_disk},
};

use crate::{
    assets::GameAssets,
    combat::BulletClear,
    core::{
        Args, CHAPTER_COUNT, CameraShake, GameState, HudRoot, InGame, MenuRoot, Notice,
        OverlayRoot, PerfStats, Quality, Rng, RtEnabled, Run, SceneRoot, ScreenFlash,
    },
    hud, player,
    waves::{self, WaveState},
    world::{self, WorldTheme},
};

#[derive(Resource, Default)]
pub struct FpsAccum {
    pub acc: f32,
    pub frames: u32,
}

pub fn boot_to_game(
    args: Res<Args>,
    mut next: ResMut<NextState<GameState>>,
    mut time: ResMut<Time<Virtual>>,
) {
    if (args.speed - 1.0).abs() > 0.001 {
        time.set_relative_speed(args.speed);
    }
    if args.autostart || args.benchmark.is_some() {
        next.set(GameState::Playing);
    } else {
        next.set(GameState::Menu);
    }
}

pub fn cleanup_all_for_playing(
    mut commands: Commands,
    q: Query<
        Entity,
        Or<(
            With<SceneRoot>,
            With<InGame>,
            With<HudRoot>,
            With<OverlayRoot>,
            With<MenuRoot>,
        )>,
    >,
) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

pub fn cleanup_for_menu(
    mut commands: Commands,
    q: Query<
        Entity,
        Or<(
            With<SceneRoot>,
            With<InGame>,
            With<HudRoot>,
            With<OverlayRoot>,
            With<MenuRoot>,
        )>,
    >,
) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn setup_playing(
    mut commands: Commands,
    assets: Res<GameAssets>,
    settings: Res<crate::settings::Settings>,
    quality: Res<Quality>,
    rt: Res<RtEnabled>,
    args: Res<Args>,
    mut run: ResMut<Run>,
    mut wave_state: ResMut<WaveState>,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<CameraShake>,
    mut flash: ResMut<ScreenFlash>,
    mut notice: ResMut<Notice>,
    mut clear: ResMut<BulletClear>,
    mut world_theme: ResMut<WorldTheme>,
) {
    let chapter = args.chapter.saturating_sub(1).min(CHAPTER_COUNT - 1);
    *run = Run::new(chapter, settings.players);
    if let Some(kind) = args.weapon {
        for i in 0..run.player_count {
            run.weapons[i].kind = kind;
            run.weapons[i].level = args.weapon_level;
        }
    }
    *rng = Rng::new(args.seed);
    waves::load_waves(&mut wave_state, chapter);
    if args.start_boss {
        run.phase = crate::core::ChapterPhase::Assault;
        run.chapter_time = waves::boss_time(chapter);
        wave_state.next = wave_state.events.len();
    }
    shake.trauma = 0.0;
    flash.timer = 0.0;
    notice.timer = 0.0;
    notice.text.clear();
    clear.0 = false;
    world_theme.chapter = chapter;
    world_theme.speed = world::theme(chapter).bg_speed;

    world::spawn_game_camera(&mut commands, *quality, rt.0);
    world::spawn_lights(&mut commands, chapter, quality.level);
    world::spawn_environment(&mut commands, &assets, chapter, quality.level, rt.0);
    for i in 0..run.player_count {
        let pos = player::player_start_pos(i, run.player_count);
        player::spawn_player(&mut commands, &assets, rt.0, i, pos);
    }
    hud::spawn_hud(commands);
}

pub fn cleanup_gameplay(
    mut commands: Commands,
    q: Query<Entity, Or<(With<InGame>, With<HudRoot>)>>,
) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

pub fn pause_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

pub fn unpause_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

#[allow(clippy::too_many_arguments)]
pub fn global_input(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mut quality: ResMut<Quality>,
    mut notice: ResMut<Notice>,
    mut args: ResMut<Args>,
) {
    if keys.just_pressed(KeyCode::F8) {
        args.god = !args.god;
        if matches!(state.get(), GameState::Playing | GameState::Paused) {
            notice.show(
                if args.god {
                    "MODE CHEAT ACTIVE - VAISSEAU INVINCIBLE"
                } else {
                    "MODE CHEAT DESACTIVE"
                },
                Color::srgb(1.0, 0.85, 0.35),
                1.8,
            );
        }
    }
    if keys.just_pressed(KeyCode::F1) {
        quality.level = quality.level.next();
        if matches!(state.get(), GameState::Playing) {
            notice.small(
                format!("QUALITE GRAPHIQUE : {}", quality.level.label()),
                Color::srgb(0.55, 0.95, 1.0),
                1.4,
            );
        }
    }
    match state.get() {
        GameState::Boot => {}
        GameState::Controls => {}
        GameState::Menu => {}
        GameState::Playing => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
                next.set(GameState::Paused);
            }
        }
        GameState::Paused => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
                next.set(GameState::Playing);
            } else if keys.just_pressed(KeyCode::KeyM) {
                next.set(GameState::Menu);
            }
        }
        GameState::GameOver | GameState::Victory => {
            if keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::NumpadEnter)
                || keys.just_pressed(KeyCode::Space)
            {
                next.set(GameState::Playing);
            } else if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyM) {
                next.set(GameState::Menu);
            }
        }
    }
}

pub fn tick_perf(real: Res<Time<Real>>, mut perf: ResMut<PerfStats>, mut acc: ResMut<FpsAccum>) {
    let dt = real.delta_secs();
    perf.elapsed += dt;
    acc.acc += dt;
    acc.frames += 1;
    if acc.acc >= 0.25 {
        let fps = acc.frames as f32 / acc.acc;
        perf.fps = fps;
        perf.frame_ms = 1000.0 / fps.max(0.001);
        acc.acc = 0.0;
        acc.frames = 0;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn tooling_tick(
    mut commands: Commands,
    real: Res<Time<Real>>,
    args: Res<Args>,
    state: Res<State<GameState>>,
    mut perf: ResMut<PerfStats>,
    window_q: Query<&Window>,
    capturing: Query<(), With<Capturing>>,
    mut exit: MessageWriter<AppExit>,
) {
    let dt = real.delta_secs();
    perf.frames += 1;

    // Sortie programmée
    if let Some(limit) = args.exit_after {
        if perf.elapsed >= limit {
            exit.write(AppExit::Success);
            return;
        }
    }

    // Capture d'écran automatique
    if let Some(path) = &args.screenshot {
        if !perf.screenshot_requested {
            perf.screenshot_elapsed += dt;
            if perf.screenshot_elapsed >= args.shot_delay {
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path.clone()));
                perf.screenshot_requested = true;
                perf.screenshot_path = Some(path.clone());
                perf.screenshot_wait = 0.0;
            }
        } else {
            perf.screenshot_wait += dt;
            if perf.screenshot_wait >= 1.4 && capturing.is_empty() {
                exit.write(AppExit::Success);
                return;
            }
        }
    }

    // Benchmark
    if let Some(duration) = args.benchmark {
        if matches!(state.get(), GameState::Playing) && !perf.bench_done {
            if !perf.bench_started {
                perf.bench_warmup += dt;
                if perf.bench_warmup >= 3.5 {
                    perf.bench_started = true;
                    perf.bench_active = true;
                    perf.bench_samples.clear();
                    perf.bench_elapsed = 0.0;
                }
            } else if perf.bench_active {
                perf.bench_elapsed += dt;
                perf.bench_samples.push(dt);
                if perf.bench_elapsed >= duration {
                    perf.bench_active = false;
                    perf.bench_done = true;
                    let n = perf.bench_samples.len();
                    if n > 0 {
                        let total: f32 = perf.bench_samples.iter().sum();
                        let avg = total / n as f32;
                        let avg_fps = 1.0 / avg.max(0.00001);
                        let mut sorted = perf.bench_samples.clone();
                        sorted
                            .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                        let p99 = sorted[((n as f32 * 0.99) as usize).min(n - 1)];
                        let p1_low_fps = 1.0 / p99.max(0.00001);
                        let worst = *sorted.last().unwrap_or(&0.0);
                        let best = *sorted.first().unwrap_or(&0.0);
                        let (aw, ah) = window_q
                            .single()
                            .map(|w| {
                                (
                                    w.resolution.physical_width(),
                                    w.resolution.physical_height(),
                                )
                            })
                            .unwrap_or((0, 0));
                        println!(
                            "BENCHMARK resolution={}x{} actual={}x{} quality={} rt={} chapter={} boss={} weapon={:?} frames={} duration={:.2}s avg_fps={:.1} p99_frame_ms={:.2} p1_low_fps={:.1} min_ms={:.2} max_ms={:.2}",
                            args.width,
                            args.height,
                            aw,
                            ah,
                            args.quality.label(),
                            args.rt,
                            args.chapter,
                            args.start_boss,
                            args.weapon,
                            n,
                            perf.bench_elapsed,
                            avg_fps,
                            1000.0 * p99,
                            p1_low_fps,
                            1000.0 * best,
                            1000.0 * worst,
                        );
                    }
                    exit.write(AppExit::Success);
                }
            }
        }
    }

    // Rien à faire avec l'état : silence
    let _ = &mut perf;
}

#[allow(dead_code)]
pub fn unused_markers(_: Res<Args>) {}
