use bevy::{
    audio::{AudioSink, AudioSinkPlayback, PlaybackMode, PlaybackSettings, Volume},
    prelude::*,
};

use crate::core::{ChapterPhase, GameState, Run, WeaponKind};

#[derive(Resource, Clone)]
pub struct AudioAssets {
    pub music_menu: Handle<AudioSource>,
    pub music_chapters: [Handle<AudioSource>; 3],
    pub music_boss: Handle<AudioSource>,
    pub shoot: [Handle<AudioSource>; 5],
    pub hit: Handle<AudioSource>,
    pub explode_small: Handle<AudioSource>,
    pub explode_big: Handle<AudioSource>,
    pub powerup: Handle<AudioSource>,
    pub repair: Handle<AudioSource>,
    pub player_hit: Handle<AudioSource>,
    pub player_death: Handle<AudioSource>,
    pub boss_alarm: Handle<AudioSource>,
    pub boss_phase: Handle<AudioSource>,
    pub boss_explode: Handle<AudioSource>,
    pub chapter_clear: Handle<AudioSource>,
    pub game_over: Handle<AudioSource>,
    pub victory: Handle<AudioSource>,
    pub ui_start: Handle<AudioSource>,
}

pub fn setup_audio(mut commands: Commands, asset_server: Res<AssetServer>) {
    let load = |p: &'static str| asset_server.load::<AudioSource>(p);
    commands.insert_resource(AudioAssets {
        music_menu: load("audio/music_intro.ogg"),
        music_chapters: [
            load("audio/music_ch1.ogg"),
            load("audio/music_ch2.ogg"),
            load("audio/music_ch3.ogg"),
        ],
        music_boss: load("audio/music_boss.ogg"),
        shoot: [
            load("audio/shoot_pulse.wav"),
            load("audio/shoot_spread.wav"),
            load("audio/shoot_laser.wav"),
            load("audio/shoot_homing.wav"),
            load("audio/shoot_force.wav"),
        ],
        hit: load("audio/hit.wav"),
        explode_small: load("audio/explode_small.wav"),
        explode_big: load("audio/explode_big.wav"),
        powerup: load("audio/powerup.wav"),
        repair: load("audio/repair.wav"),
        player_hit: load("audio/player_hit.wav"),
        player_death: load("audio/player_death.wav"),
        boss_alarm: load("audio/boss_alarm.wav"),
        boss_phase: load("audio/boss_phase.wav"),
        boss_explode: load("audio/boss_explode.wav"),
        chapter_clear: load("audio/chapter_clear.wav"),
        game_over: load("audio/game_over.wav"),
        victory: load("audio/victory.wav"),
        ui_start: load("audio/ui_start.wav"),
    });
}

impl AudioAssets {
    pub fn play(&self, commands: &mut Commands, handle: &Handle<AudioSource>, volume: f32) {
        commands.spawn((
            AudioPlayer::new(handle.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(volume),
                ..default()
            },
        ));
    }

    pub fn play_shoot(&self, commands: &mut Commands, kind: WeaponKind) {
        let idx = WeaponKind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
        let vol = match kind {
            WeaponKind::Pulse => 0.14,
            WeaponKind::Spread => 0.16,
            WeaponKind::Laser => 0.18,
            WeaponKind::Homing => 0.2,
            WeaponKind::Force => 0.12,
        };
        self.play(commands, &self.shoot[idx], vol);
    }
}

#[derive(Component)]
pub struct MusicEntity;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TrackId {
    #[default]
    None,
    Menu,
    Chapter(usize),
    Boss,
}

#[derive(Resource, Default)]
pub struct CurrentMusic(pub TrackId);

pub fn update_music(
    mut commands: Commands,
    audio: Res<AudioAssets>,
    state: Res<State<GameState>>,
    run: Res<Run>,
    mut current: ResMut<CurrentMusic>,
    music_q: Query<Entity, With<MusicEntity>>,
) {
    let desired = match state.get() {
        GameState::Boot | GameState::GameOver | GameState::Victory => TrackId::None,
        GameState::Paused | GameState::Controls => return,
        GameState::Menu => TrackId::Menu,
        GameState::Playing => {
            if matches!(run.phase, ChapterPhase::Boss) {
                TrackId::Boss
            } else {
                TrackId::Chapter(run.chapter.min(2))
            }
        }
    };
    if current.0 == desired {
        return;
    }
    for e in &music_q {
        commands.entity(e).despawn();
    }
    let handle = match desired {
        TrackId::None => None,
        TrackId::Menu => Some(audio.music_menu.clone()),
        TrackId::Chapter(i) => Some(audio.music_chapters[i].clone()),
        TrackId::Boss => Some(audio.music_boss.clone()),
    };
    if let Some(h) = handle {
        commands.spawn((
            AudioPlayer::new(h),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.30),
                ..default()
            },
            MusicEntity,
        ));
    }
    current.0 = desired;
}

pub fn pause_music(music_q: Query<&AudioSink, With<MusicEntity>>) {
    for sink in &music_q {
        sink.pause();
    }
}

pub fn resume_music(music_q: Query<&AudioSink, With<MusicEntity>>) {
    for sink in &music_q {
        sink.play();
    }
}

pub fn on_enter_game_over(mut commands: Commands, audio: Res<AudioAssets>) {
    audio.play(&mut commands, &audio.game_over, 0.5);
}

pub fn on_enter_victory(mut commands: Commands, audio: Res<AudioAssets>) {
    audio.play(&mut commands, &audio.victory, 0.6);
}
