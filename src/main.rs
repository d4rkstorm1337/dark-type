#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod assets;
#[cfg(not(target_os = "freebsd"))]
mod audio;
#[cfg(target_os = "freebsd")]
#[path = "audio_ps5.rs"]
mod audio;
mod combat;
mod controls;
mod core;
mod cracktro;
mod enemies;
mod fx;
mod hud;
mod menu;
mod models;
mod pickups;
mod player;
mod settings;
mod tooling;
mod waves;
mod weapons;
mod world;

#[cfg(not(target_os = "freebsd"))]
use bevy::solari::prelude::SolariPlugins;
use bevy::{
    asset::AssetPlugin,
    prelude::*,
    render::{RenderPlugin, render_resource::WgpuFeatures, settings::WgpuSettings},
    window::PresentMode,
};
#[cfg(target_os = "freebsd")]
use ps5_std_rt as _;

use crate::core::{
    Args, CameraShake, GameState, Notice, PerfStats, Quality, Rng, RtEnabled, Run, ScreenFlash,
};

fn main() {
    let args = Args::parse();
    let mut settings = settings::Settings::load();
    if let Some(p) = args.players {
        settings.players = p;
    }
    settings.save();
    let quality = Quality {
        level: args.quality,
    };
    let rt = RtEnabled(args.rt);
    let initial_state = GameState::Boot;

    let mut features = WgpuFeatures::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
    #[cfg(not(target_os = "freebsd"))]
    if args.rt {
        features |= SolariPlugins::required_wgpu_features();
    }

    let window = Window {
        title: "DARK-TYPE".to_string(),
        resolution: (args.width, args.height).into(),
        present_mode: if args.benchmark.is_some() {
            PresentMode::AutoNoVsync
        } else {
            PresentMode::AutoVsync
        },
        resizable: args.benchmark.is_none(),
        ..default()
    };

    let asset_path = resolve_asset_dir();
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window),
                ..default()
            })
            .set(AssetPlugin {
                file_path: asset_path,
                ..default()
            })
            .set(RenderPlugin {
                render_creation: WgpuSettings {
                    features,
                    ..default()
                }
                .into(),
                ..default()
            }),
    );
    #[cfg(target_os = "freebsd")]
    {
        // Pas de winit sur PS5 : la boucle est pilotée par la présentation vidéo.
        app.add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ));
    }
    #[cfg(not(target_os = "freebsd"))]
    if args.rt {
        app.add_plugins(SolariPlugins);
    }
    app.add_plugins(UiMaterialPlugin::<cracktro::CracktroMaterial>::default());

    let seed = args.seed;
    app.insert_resource(args)
        .insert_resource(settings)
        .insert_resource(quality)
        .insert_resource(rt)
        .insert_resource(Rng::new(seed))
        .insert_state(initial_state)
        .init_resource::<Run>()
        .init_resource::<waves::WaveState>()
        .init_resource::<Notice>()
        .init_resource::<ScreenFlash>()
        .init_resource::<CameraShake>()
        .init_resource::<combat::BulletClear>()
        .init_resource::<PerfStats>()
        .init_resource::<world::WorldTheme>()
        .init_resource::<tooling::FpsAccum>()
        .init_resource::<audio::CurrentMusic>()
        .init_resource::<controls::ControlsEdit>()
        .init_resource::<menu::MenuUiState>()
        .init_resource::<menu::MenuClicks>()
        .init_resource::<cracktro::CracktroClock>()
        .add_systems(
            PreStartup,
            (
                assets::setup_assets,
                audio::setup_audio,
                menu::setup_menu_art,
                cracktro::setup_cracktro_assets,
            ),
        )
        // Transitions d'état
        .add_systems(OnEnter(GameState::Boot), tooling::boot_to_game)
        .add_systems(OnEnter(GameState::Controls), controls::spawn_controls_ui)
        .add_systems(OnExit(GameState::Controls), hud::cleanup_overlays)
        .add_systems(
            OnEnter(GameState::Menu),
            (
                tooling::cleanup_for_menu,
                world::spawn_menu_scene,
                menu::spawn_menu_ui,
            )
                .chain(),
        )
        .add_systems(
            OnEnter(GameState::Playing),
            (tooling::cleanup_all_for_playing, tooling::setup_playing).chain(),
        )
        .add_systems(
            OnEnter(GameState::Paused),
            (
                hud::spawn_pause_overlay,
                tooling::pause_time,
                audio::pause_music,
            ),
        )
        .add_systems(
            OnExit(GameState::Paused),
            (
                hud::cleanup_overlays,
                tooling::unpause_time,
                audio::resume_music,
            ),
        )
        .add_systems(
            OnEnter(GameState::GameOver),
            (
                tooling::cleanup_gameplay,
                hud::spawn_gameover_overlay,
                audio::on_enter_game_over,
            )
                .chain(),
        )
        .add_systems(OnExit(GameState::GameOver), hud::cleanup_overlays)
        .add_systems(
            OnEnter(GameState::Victory),
            (
                tooling::cleanup_gameplay,
                hud::spawn_victory_overlay,
                audio::on_enter_victory,
            )
                .chain(),
        )
        .add_systems(OnExit(GameState::Victory), hud::cleanup_overlays)
        // Boucle globale
        .add_systems(
            Update,
            (
                tooling::global_input,
                audio::update_music,
                tooling::tick_perf,
                tooling::tooling_tick,
                world::apply_quality_to_cameras,
                world::animate_backdrop,
                world::sync_raytracing_meshes,
                models::animate_thrusters,
            ),
        )
        // Menu
        .add_systems(
            Update,
            (
                world::animate_menu_camera,
                menu::menu_input,
                menu::update_menu_buttons,
                menu::update_menu_texts,
                menu::animate_menu_stars,
                cracktro::animate_cracktro,
                cracktro::animate_cracktro_overlays,
            )
                .run_if(in_state(GameState::Menu)),
        )
        .add_systems(
            Update,
            (controls::controls_update_text, controls::controls_input)
                .run_if(in_state(GameState::Controls)),
        )
        // Gameplay
        .add_systems(
            Update,
            (
                waves::chapter_progression,
                player::update_player,
                player::update_force_pods,
                enemies::update_enemies,
                enemies::update_boss,
                combat::update_bullets,
                combat::friendly_bullet_impacts,
                combat::hostile_hits_player,
                pickups::update_pickups,
                pickups::collect_pickups,
                player::update_shield_visual,
                enemies::animate_boss_spinners,
                fx::update_particles,
                fx::update_shockwaves,
                fx::update_delayed_blasts,
                world::update_game_camera,
                world::decay_camera_shake,
            )
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(
            Update,
            world::apply_theme_change
                .after(waves::chapter_progression)
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(
            Update,
            (
                hud::tick_ui_timers,
                hud::update_score,
                hud::update_combo,
                hud::update_player_panels,
                hud::update_chapter_title,
                hud::update_boss_bar,
                hud::update_toast,
                hud::update_intro,
                hud::update_perf_text,
                hud::update_flash,
            )
                .run_if(in_state(GameState::Playing)),
        );

    app.run();
}

fn resolve_asset_dir() -> String {
    use std::path::PathBuf;
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(root) = std::env::var("BEVY_ASSET_ROOT") {
        candidates.push(PathBuf::from(root).join("assets"));
    }
    if let Ok(appdir) = std::env::var("APPDIR") {
        candidates.push(PathBuf::from(appdir).join("usr/share/dark-type/assets"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets"));
            candidates.push(dir.join("../share/dark-type/assets"));
            candidates.push(dir.join("../../assets"));
            candidates.push(dir.join("../../../assets"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets"));
    }
    for c in &candidates {
        if c.is_dir() {
            return c.to_string_lossy().to_string();
        }
    }
    "assets".to_string()
}
