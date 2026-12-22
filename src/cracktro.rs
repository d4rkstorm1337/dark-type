//! Écran CREDITS / ABOUT façon mini-cracktro début 2000s :
//! shader UI procédural (starfield warp, plasma, copper bars, grille néon, CRT,
//! glitchs) + logo pixel animé, lignes de crédits ondulantes, sine scroller et
//! bouton RETOUR dans le style des boutons du menu.

use bevy::{
    ecs::hierarchy::ChildSpawnerCommands,
    picking::hover::Hovered,
    prelude::*,
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    text::FontSize,
    ui_widgets::{Activate, Button, observe},
};

use crate::menu::{MenuAction, MenuButton, MenuClicks};

const TICKER_TEXT: &str = "  DARK-TYPE / VOID LANCE PRESENTS ... 100% ORIGINAL - CODE : RUST + BEVY 0.20 ... GFX : BLENDER 5.2 + PROCEDURAL PANELS ... MUSIC : ORIGINAL CHIPTUNE SYNTH ... RAY TRACING : SOLARI ... GREETINGS TO ALL SCENERS AND RETRO PILOTS ... PRESS ESC OR CLICK RETOUR TO EXIT THE DEMO ...   ";

const CREDIT_LINES: &[&str] = &[
    "DARK-TYPE  //  VOID LANCE",
    "",
    "ACCUEIL : ILLUSTRATION DARK-TYPE FOURNIE PAR LE JOUEUR",
    "VAISSEAUX, ENNEMIS & BOSS : MODELISES DANS BLENDER 5.2 - EXPORT GLB",
    "TEXTURES DE COQUE : GENERATION PROCEDURALE PIL / NUMPY",
    "MUSIQUES CHIPTUNE & SFX : COMPOSITION ORIGINALE NUMPY / SCIPY",
    "MOTEUR : RUST + BEVY 0.20 - WGPU / VULKAN",
    "RAY TRACING MATERIEL OPTIONNEL : SOLARI (VK_KHR_RAY_QUERY)",
    "POLICES : RAJDHANI BOLD + PRESS START 2P (SIL OFL)",
    "CRACKTRO / EFFETS : SHADER WGSL PROCEDURAL + UI",
    "",
    "THANKS FOR PLAYING - GREETINGS TO ALL SCENERS !",
];

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone, Default)]
pub struct CracktroMaterial {
    /// x = temps global, y = âge d'ouverture (glitch d'intro), z/w réservés.
    #[uniform(0)]
    pub params: Vec4,
}

impl UiMaterial for CracktroMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/cracktro.wesl".into()
    }
}

#[derive(Resource, Clone)]
pub struct CracktroAssets {
    pub material: Handle<CracktroMaterial>,
    pub font_pixel: Handle<Font>,
    pub font_body: Handle<Font>,
}

pub fn setup_cracktro_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<CracktroMaterial>>,
) {
    commands.insert_resource(CracktroAssets {
        material: materials.add(CracktroMaterial {
            params: Vec4::new(0.0, 10.0, 0.0, 0.0),
        }),
        font_pixel: asset_server.load("fonts/PressStart2P-Regular.ttf"),
        font_body: asset_server.load("fonts/Rajdhani-Bold.ttf"),
    });
}

#[derive(Resource, Default)]
pub struct CracktroClock {
    pub open_age: f32,
    pub was_open: bool,
}

#[derive(Component)]
pub struct CracktroLogoLetter {
    pub index: usize,
}

#[derive(Component)]
pub struct CracktroCreditLine {
    pub index: usize,
}

#[derive(Component)]
pub struct CracktroTicker {
    pub span_vw: f32,
    pub speed: f32,
}

#[derive(Component)]
pub struct CracktroPresents;

#[derive(Component)]
pub struct CracktroTagline;

#[derive(Component)]
pub struct CracktroHint;

fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.0, 3.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.9),
    }
}

pub fn spawn_cracktro(
    c: &mut ChildSpawnerCommands,
    assets: &CracktroAssets,
    button_small: &Handle<Image>,
) {
    // 1) Fond shader cracktro plein écran
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        MaterialNode(assets.material.clone()),
    ));

    // 2) Logo pixel « DARK-TYPE » ondulant et arc-en-ciel
    c.spawn(Node {
        position_type: PositionType::Absolute,
        left: percent(0),
        top: percent(3.6),
        width: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: vw(0.32),
        ..default()
    })
    .with_children(|row| {
        for (i, ch) in "DARK-TYPE".chars().enumerate() {
            row.spawn((
                Text::new(ch.to_string()),
                TextFont {
                    font: assets.font_pixel.clone().into(),
                    font_size: FontSize::Vh(6.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                shadow(),
                UiTransform::default(),
                CracktroLogoLetter { index: i },
            ));
        }
    });

    // 3) « PRESENTS »
    c.spawn(Node {
        position_type: PositionType::Absolute,
        left: percent(0),
        top: percent(13.0),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new("P R E S E N T S"),
            TextFont {
                font: assets.font_pixel.clone().into(),
                font_size: FontSize::Vh(1.75),
                ..default()
            },
            TextColor(Color::srgb(0.55, 0.92, 1.0)),
            shadow(),
            CracktroPresents,
        ));
    });

    // 4) Lignes de crédits ondulantes (façon sine scroll vertical)
    for (i, line) in CREDIT_LINES.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(0),
                top: percent(20.4 + i as f32 * 2.95),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            UiTransform::default(),
            CracktroCreditLine { index: i },
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(*line),
                TextFont {
                    font: assets.font_body.clone().into(),
                    font_size: FontSize::Vh(2.2),
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.94, 1.0)),
                shadow(),
            ));
        });
    }

    // 5) Tagline « demo scene »
    c.spawn(Node {
        position_type: PositionType::Absolute,
        left: percent(0),
        top: percent(57.4),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new("100% ORIGINAL - NO ASSETS WERE STOLEN IN THE MAKING OF THIS CRACKTRO"),
            TextFont {
                font: assets.font_pixel.clone().into(),
                font_size: FontSize::Vh(1.32),
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.8, 0.35)),
            shadow(),
            CracktroTagline,
        ));
    });

    // 6) Sine scroller en bas (bandeau défilant, texte pixel)
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(0),
            top: percent(63.6),
            width: percent(100),
            height: vh(6.1),
            overflow: Overflow::clip(),
            border: UiRect::vertical(px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.008, 0.005, 0.03, 0.78)),
        BorderColor::all(Color::srgba(0.25, 0.85, 1.0, 0.85)),
        children![(
            Text::new(TICKER_TEXT),
            TextFont {
                font: assets.font_pixel.clone().into(),
                font_size: FontSize::Vh(2.15),
                ..default()
            },
            TextColor(Color::srgb(0.72, 0.97, 1.0)),
            shadow(),
            TextLayout::no_wrap(),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: vh(1.7),
                ..default()
            },
            UiTransform::default(),
            CracktroTicker {
                span_vw: TICKER_TEXT.len() as f32 * 1.27 + 28.0,
                speed: 32.0,
            },
        )],
    ));

    // 7) Bouton RETOUR (même style hexagonal que les boutons du menu)
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(41.0),
            top: percent(74.0),
            width: percent(18.0),
            height: vh(5.35),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ImageNode::new(button_small.clone()),
        Button,
        Hovered::default(),
        MenuButton {
            action: MenuAction::Credits,
        },
        observe(|_ev: On<Activate>, mut clicks: ResMut<MenuClicks>| {
            clicks.0 = Some(MenuAction::Credits);
        }),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new("RETOUR"),
            TextFont {
                font: assets.font_body.clone().into(),
                font_size: FontSize::Vh(2.55),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.985, 1.0)),
            shadow(),
        ));
    });

    // 8) Aide / invite clignotante
    c.spawn(Node {
        position_type: PositionType::Absolute,
        left: percent(0),
        top: percent(81.8),
        width: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new("ECHAP / ENTREE / CLIC SUR RETOUR : QUITTER LA DEMO"),
            TextFont {
                font: assets.font_pixel.clone().into(),
                font_size: FontSize::Vh(1.35),
                ..default()
            },
            TextColor(Color::srgb(0.55, 0.9, 1.0)),
            shadow(),
            CracktroHint,
        ));
    });
}

/// Anime tous les éléments de la mini-cracktro (shader, logo, crédits, scroller).
pub fn animate_cracktro(
    time: Res<Time>,
    ui_state: Res<crate::menu::MenuUiState>,
    assets: Res<CracktroAssets>,
    mut clock: ResMut<CracktroClock>,
    mut materials: ResMut<Assets<CracktroMaterial>>,
    mut logo_q: Query<(&CracktroLogoLetter, &mut UiTransform, &mut TextColor)>,
    mut lines_q: Query<
        (&CracktroCreditLine, &mut UiTransform, &mut TextColor),
        Without<CracktroLogoLetter>,
    >,
    mut ticker_q: Query<
        (&CracktroTicker, &mut UiTransform),
        (Without<CracktroLogoLetter>, Without<CracktroCreditLine>),
    >,
    mut presents_q: Query<
        &mut TextColor,
        (
            With<CracktroPresents>,
            Without<CracktroLogoLetter>,
            Without<CracktroCreditLine>,
        ),
    >,
    mut tagline_q: Query<
        &mut TextColor,
        (
            With<CracktroTagline>,
            Without<CracktroPresents>,
            Without<CracktroLogoLetter>,
            Without<CracktroCreditLine>,
        ),
    >,
    mut hint_q: Query<
        &mut TextColor,
        (
            With<CracktroHint>,
            Without<CracktroPresents>,
            Without<CracktroTagline>,
            Without<CracktroLogoLetter>,
            Without<CracktroCreditLine>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    if ui_state.credits_open {
        if !clock.was_open {
            clock.open_age = 0.0;
            clock.was_open = true;
        }
        clock.open_age += dt;
    } else {
        clock.was_open = false;
        clock.open_age = 0.0;
    }
    if let Some(mut mat) = materials.get_mut(&assets.material) {
        mat.params = Vec4::new(t, clock.open_age, 0.0, 0.0);
    }
    if !ui_state.credits_open {
        return;
    }

    // Logo pixel ondulant, chaque lettre saute et change de teinte
    for (letter, mut tf, mut color) in &mut logo_q {
        let i = letter.index as f32;
        let wave = (t * 3.1 + i * 0.62).sin();
        tf.translation = Val2::new(Val::Px(0.0), vh(wave * 1.15));
        tf.rotation = Rot2::radians(wave * 0.075);
        let hue = 200.0 + 130.0 * (t * 0.55 + i * 0.075).sin() + i * 9.0;
        color.0 = Color::hsl(hue.rem_euclid(360.0), 0.86, 0.66);
    }

    // Lignes de crédits : léger sine scroll horizontal + couleur cuivre/cyan
    for (line, mut tf, mut color) in &mut lines_q {
        let i = line.index as f32;
        let ph = t * 1.65 + i * 0.48;
        let amp = 1.35 + 0.25 * ((i * 1.7).sin());
        tf.translation = Val2::new(vw(ph.sin() * amp), vh((t * 2.3 + i * 0.6).cos() * 0.16));
        let hue = 192.0 + 36.0 * (t * 0.9 + i * 0.37).sin();
        color.0 = Color::hsl(hue.rem_euclid(360.0), 0.52, 0.82);
    }

    // Scroller : translation horizontale en boucle dans le viewport clippé
    for (ticker, mut tf) in &mut ticker_q {
        let span = ticker.span_vw.max(1.0);
        let prog = t * ticker.speed;
        let x = 100.0 - (prog - (prog / span).floor() * span);
        tf.translation = Val2::new(vw(x), Val::Px(0.0));
    }

    // Couleurs pulsées des textes secondaires
    for mut c in &mut presents_q {
        let h = 195.0 + 40.0 * (t * 0.7).sin();
        c.0 = Color::hsl(h.rem_euclid(360.0), 0.65, 0.68);
    }
    for mut c in &mut tagline_q {
        let h = 38.0 + 18.0 * (t * 1.6).sin();
        c.0 = Color::hsl(h.rem_euclid(360.0), 0.9, 0.62);
    }
    for mut c in &mut hint_q {
        let a = 0.55 + 0.45 * (t * 4.2).sin().abs();
        c.0 = Color::srgba(0.55, 0.9, 1.0, a);
    }
}
