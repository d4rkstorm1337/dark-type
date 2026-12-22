use bevy::prelude::*;

// ---------------------------------------------------------------------------
// Etats du jeu
// ---------------------------------------------------------------------------

#[derive(States, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
pub enum GameState {
    #[default]
    Boot,
    Menu,
    Controls,
    Playing,
    Paused,
    GameOver,
    Victory,
}

// ---------------------------------------------------------------------------
// Chapitres
// ---------------------------------------------------------------------------

pub const CHAPTER_COUNT: usize = 10;

pub struct ChapterInfo {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub boss_name: &'static str,
}

pub const CHAPTERS: [ChapterInfo; CHAPTER_COUNT] = [
    ChapterInfo {
        name: "ORBITAL DAWN",
        subtitle: "Aube orbitale - secteur Kepler-9",
        boss_name: "GOLIATH CRUISER",
    },
    ChapterInfo {
        name: "CRIMSON BELT",
        subtitle: "Ceinture écarlate - champs d'astéroïdes",
        boss_name: "HYDRA SENTINEL",
    },
    ChapterInfo {
        name: "VOID CITADEL",
        subtitle: "Citadelle du vide - forteresse Nova",
        boss_name: "NOVA TYRANT",
    },
    ChapterInfo {
        name: "EMERALD NEBULA",
        subtitle: "Nébuleuse émeraude - vestiges xéno",
        boss_name: "VERDANT LEVIATHAN",
    },
    ChapterInfo {
        name: "SOLAR FOUNDRY",
        subtitle: "Fonderie solaire - cœur de forge",
        boss_name: "HELIOS FORGE",
    },
    ChapterInfo {
        name: "CRYONIC ABYSS",
        subtitle: "Abysse cryogénique - serment de glace",
        boss_name: "FROST SERAPH",
    },
    ChapterInfo {
        name: "AMETHYST RIFT",
        subtitle: "Faille améthyste - tempête prismatique",
        boss_name: "PRISM ARCHON",
    },
    ChapterInfo {
        name: "OBSIDIAN FLEET",
        subtitle: "Flotte obsidienne - rempart noir",
        boss_name: "OBSIDIAN WARLORD",
    },
    ChapterInfo {
        name: "GOLDEN SPIRAL",
        subtitle: "Spirale dorée - portail stellaire",
        boss_name: "AURELIA COLOSSUS",
    },
    ChapterInfo {
        name: "OMEGA THRONE",
        subtitle: "Trône oméga - origine du vide",
        boss_name: "OMEGA OVERLORD",
    },
];

// ---------------------------------------------------------------------------
// Qualité graphique
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum QualityLevel {
    Low,
    Medium,
    #[default]
    High,
    Ultra,
}

impl QualityLevel {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "low" | "bas" | "0" => Some(Self::Low),
            "medium" | "moyen" | "1" => Some(Self::Medium),
            "high" | "eleve" | "élevé" | "2" => Some(Self::High),
            "ultra" | "3" => Some(Self::Ultra),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Ultra,
            Self::Ultra => Self::Low,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "BAS",
            Self::Medium => "MOYEN",
            Self::High => "ELEVE",
            Self::Ultra => "ULTRA",
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Quality {
    pub level: QualityLevel,
}

#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct RtEnabled(pub bool);

// ---------------------------------------------------------------------------
// Arguments de lancement
// ---------------------------------------------------------------------------

#[derive(Resource, Clone, Debug)]
pub struct Args {
    pub width: u32,
    pub height: u32,
    pub quality: QualityLevel,
    pub rt: bool,
    pub chapter: usize,
    pub autostart: bool,
    pub autoplay: bool,
    pub god: bool,
    pub benchmark: Option<f32>,
    pub screenshot: Option<String>,
    pub shot_delay: f32,
    pub exit_after: Option<f32>,
    pub seed: u64,
    pub start_boss: bool,
    pub weak: bool,
    pub speed: f32,
    pub weapon: Option<WeaponKind>,
    pub weapon_level: u8,
    pub players: Option<usize>,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            quality: QualityLevel::High,
            rt: false,
            chapter: 1,
            autostart: false,
            autoplay: false,
            god: false,
            benchmark: None,
            screenshot: None,
            shot_delay: 6.0,
            exit_after: None,
            seed: 0x5EED_CAFE,
            start_boss: false,
            weak: false,
            speed: 1.0,
            weapon: None,
            weapon_level: 1,
            players: None,
        }
    }
}

impl Args {
    pub fn parse() -> Self {
        let mut args = Args::default();
        let raw: Vec<String> = std::env::args().collect();
        let mut i = 1;
        while i < raw.len() {
            let a = raw[i].as_str();
            let next_val = |i: &mut usize| -> Option<String> {
                if *i + 1 < raw.len() {
                    *i += 1;
                    Some(raw[*i].clone())
                } else {
                    None
                }
            };
            match a {
                "--width" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse().ok()) {
                        args.width = v;
                    }
                }
                "--height" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse().ok()) {
                        args.height = v;
                    }
                }
                "--quality" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| QualityLevel::from_str(&v)) {
                        args.quality = v;
                    }
                }
                "--rt" => args.rt = true,
                "--chapter" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse::<usize>().ok()) {
                        args.chapter = v.clamp(1, CHAPTER_COUNT);
                    }
                }
                "--autostart" => args.autostart = true,
                "--cheat" => args.god = true,
                "--players" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse::<usize>().ok()) {
                        args.players = Some(if v >= 2 { 2 } else { 1 });
                    }
                }
                "--boss" => {
                    args.start_boss = true;
                    args.autostart = true;
                }
                "--weak" => args.weak = true,
                "--speed" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse::<f32>().ok()) {
                        args.speed = v.clamp(0.1, 20.0);
                    }
                }
                "--weapon" => {
                    if let Some(v) = next_val(&mut i) {
                        args.weapon = match v.to_ascii_lowercase().as_str() {
                            "pulse" => Some(WeaponKind::Pulse),
                            "spread" | "eventail" => Some(WeaponKind::Spread),
                            "laser" => Some(WeaponKind::Laser),
                            "homing" | "missile" => Some(WeaponKind::Homing),
                            "force" | "drone" => Some(WeaponKind::Force),
                            _ => None,
                        };
                    }
                }
                "--level" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse::<u8>().ok()) {
                        args.weapon_level = v.clamp(1, 4);
                    }
                }
                "--autoplay" => args.autoplay = true,
                "--god" => args.god = true,
                "--benchmark" => {
                    args.benchmark = Some(10.0);
                    args.autostart = true;
                    args.autoplay = true;
                    args.god = true;
                    // valeur optionnelle : --benchmark 15
                    if let Some(v) = raw.get(i + 1).and_then(|v| v.parse::<f32>().ok()) {
                        i += 1;
                        args.benchmark = Some(v);
                    }
                }
                "--screenshot" => {
                    if let Some(v) = next_val(&mut i) {
                        args.screenshot = Some(v);
                    }
                }
                "--shot-delay" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse().ok()) {
                        args.shot_delay = v;
                    }
                }
                "--exit-after" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse().ok()) {
                        args.exit_after = Some(v);
                    }
                }
                "--seed" => {
                    if let Some(v) = next_val(&mut i).and_then(|v| v.parse().ok()) {
                        args.seed = v;
                    }
                }
                "--menu" => {
                    args.autostart = false;
                }
                _ => {}
            }
            i += 1;
        }
        args
    }
}

// ---------------------------------------------------------------------------
// Armes
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponKind {
    Pulse,
    Spread,
    Laser,
    Homing,
    Force,
}

impl WeaponKind {
    pub const ALL: [WeaponKind; 5] = [
        WeaponKind::Pulse,
        WeaponKind::Spread,
        WeaponKind::Laser,
        WeaponKind::Homing,
        WeaponKind::Force,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Pulse => "CANON PULSE",
            Self::Spread => "TIR EN EVENTAIL",
            Self::Laser => "LASER PERFORANT",
            Self::Homing => "MISSILES AUTO-GUIDES",
            Self::Force => "DRONES FORCE",
        }
    }

    pub fn ui_color(self) -> Color {
        match self {
            Self::Pulse => Color::srgb(0.35, 0.9, 1.0),
            Self::Spread => Color::srgb(0.4, 0.6, 1.0),
            Self::Laser => Color::srgb(1.0, 0.3, 0.3),
            Self::Homing => Color::srgb(0.35, 1.0, 0.5),
            Self::Force => Color::srgb(1.0, 0.8, 0.3),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponState {
    pub kind: WeaponKind,
    pub level: u8,
}

impl Default for WeaponState {
    fn default() -> Self {
        Self {
            kind: WeaponKind::Pulse,
            level: 1,
        }
    }
}

impl WeaponState {}

// ---------------------------------------------------------------------------
// Etat d'une partie
// ---------------------------------------------------------------------------

pub const HULL_MAX: f32 = 20.0;

#[derive(Clone, Copy, Debug)]
pub struct PlayerRun {
    pub lives: u32,
    pub hull: f32,
    pub max_hull: f32,
    pub out: bool,
}

impl Default for PlayerRun {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayerRun {
    pub fn new() -> Self {
        Self {
            lives: 5,
            hull: HULL_MAX,
            max_hull: HULL_MAX,
            out: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChapterPhase {
    Briefing(f32),
    Assault,
    Boss,
    Cleared(f32),
}

#[derive(Resource, Clone, Debug)]
pub struct Run {
    pub score: u32,
    pub player_count: usize,
    pub players: [PlayerRun; 2],
    pub chapter: usize,
    pub chapter_time: f32,
    pub phase: ChapterPhase,
    pub kills: u32,
    pub combo: u32,
    pub combo_timer: f32,
    pub weapons: [WeaponState; 2],
    pub boss_entity: Option<Entity>,
    pub play_time: f32,
    pub shots: u32,
    pub damage_taken: u32,
}

impl Default for Run {
    fn default() -> Self {
        Self::new(0, 1)
    }
}

impl Run {
    pub fn new(chapter: usize, player_count: usize) -> Self {
        Self {
            score: 0,
            player_count: player_count.clamp(1, 2),
            players: [PlayerRun::new(), PlayerRun::new()],
            chapter: chapter.min(CHAPTER_COUNT - 1),
            chapter_time: 0.0,
            phase: ChapterPhase::Briefing(2.8),
            kills: 0,
            combo: 0,
            combo_timer: 0.0,
            weapons: [WeaponState::default(), WeaponState::default()],
            boss_entity: None,
            play_time: 0.0,
            shots: 0,
            damage_taken: 0,
        }
    }

    pub fn weapon(&self, player: usize) -> WeaponState {
        self.weapons[player.min(1)]
    }

    #[allow(dead_code)]
    pub fn weapon_mut(&mut self, player: usize) -> &mut WeaponState {
        &mut self.weapons[player.min(1)]
    }

    #[allow(dead_code)]
    pub fn active_players(&self) -> usize {
        (0..self.player_count)
            .filter(|i| !self.players[*i].out)
            .count()
    }

    pub fn add_score(&mut self, base: u32) -> u32 {
        let mult = 1.0 + (self.combo.min(50) as f32) * 0.05;
        let gained = (base as f32 * mult) as u32;
        self.score = self.score.saturating_add(gained);
        gained
    }

    pub fn combo_multiplier(&self) -> f32 {
        1.0 + (self.combo.min(50) as f32) * 0.05
    }
}

// ---------------------------------------------------------------------------
// Divers ressources
// ---------------------------------------------------------------------------

#[derive(Resource, Default)]
pub struct Notice {
    pub text: String,
    pub timer: f32,
    pub color: Color,
    pub big: bool,
}

impl Notice {
    pub fn show(&mut self, text: impl Into<String>, color: Color, secs: f32) {
        self.text = text.into();
        self.timer = secs;
        self.color = color;
        self.big = true;
    }
    pub fn small(&mut self, text: impl Into<String>, color: Color, secs: f32) {
        self.text = text.into();
        self.timer = secs;
        self.color = color;
        self.big = false;
    }
}

#[derive(Resource)]
pub struct ScreenFlash {
    pub timer: f32,
    pub duration: f32,
    pub color: Color,
}

impl Default for ScreenFlash {
    fn default() -> Self {
        Self {
            timer: 0.0,
            duration: 0.0,
            color: Color::srgba(1.0, 0.1, 0.1, 0.0),
        }
    }
}

impl ScreenFlash {
    pub fn trigger(&mut self, color: Color, secs: f32) {
        self.timer = secs;
        self.duration = secs;
        self.color = color;
    }
    pub fn alpha(&self) -> f32 {
        if self.timer > 0.0 && self.duration > 0.0 {
            (self.timer / self.duration).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Resource, Default)]
pub struct CameraShake {
    pub trauma: f32,
}

impl CameraShake {
    pub fn add(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }
}

#[derive(Resource, Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    pub fn next_u32(&mut self) -> u32 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545F4914F6CDD1D) >> 32) as u32
    }
    pub fn f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }
}

#[derive(Resource, Default)]
#[allow(dead_code)]
pub struct PerfStats {
    pub fps: f32,
    pub frame_ms: f32,
    pub elapsed: f32,
    pub frames: u64,
    pub bench_warmup: f32,
    pub bench_duration: f32,
    pub bench_elapsed: f32,
    pub bench_active: bool,
    pub bench_started: bool,
    pub bench_samples: Vec<f32>,
    pub bench_done: bool,
    pub screenshot_delay: f32,
    pub screenshot_elapsed: f32,
    pub screenshot_requested: bool,
    pub screenshot_path: Option<String>,
    pub screenshot_wait: f32,
    pub exit_after: Option<f32>,
    pub started: bool,
    pub start_delay: f32,
}

// ---------------------------------------------------------------------------
// Marqueurs d'entités (nettoyage par état)
// ---------------------------------------------------------------------------

/// Décor persistant d'une scène de jeu (caméra, lumières, ciel, planètes...).
#[derive(Component)]
pub struct SceneRoot;

/// Entités dynamiques d'une partie (vaisseau, ennemis, balles, particules...).
#[derive(Component)]
pub struct InGame;

/// Interface de jeu.
#[derive(Component)]
pub struct HudRoot;

/// Overlays d'état (pause, game over, victoire).
#[derive(Component)]
pub struct OverlayRoot;

/// Scène et interface du menu.
#[derive(Component)]
pub struct MenuRoot;
