//! Audio PS5 : stub de compilation.
//!
//! `bevy_audio`/`cpal` ne compilent pas pour la PS5 (pas d'ALSA).
//! La lecture réelle passera par SDL2 (ou libSceAudioOut) dans la couche plateforme.

use bevy::prelude::*;

use crate::core::WeaponKind;

/// Type d'asset factice en attendant le backend audio PS5.
#[derive(Asset, TypePath, Default)]
pub struct AudioSource;

#[derive(Resource, Clone, Default)]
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

impl AudioAssets {
    pub fn play(&self, _commands: &mut Commands, _handle: &Handle<AudioSource>, _volume: f32) {}

    pub fn play_shoot(&self, commands: &mut Commands, kind: WeaponKind) {
        let idx = WeaponKind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
        self.play(commands, &self.shoot[idx], 0.15);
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

pub fn setup_audio(mut commands: Commands) {
    commands.insert_resource(AudioAssets::default());
}

pub fn update_music() {}

pub fn pause_music() {}

pub fn resume_music() {}

pub fn on_enter_game_over() {}

pub fn on_enter_victory() {}
