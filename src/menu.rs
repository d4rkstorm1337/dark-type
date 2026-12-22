use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::FontSize,
    ui_widgets::{Activate, Button, observe},
};

use crate::{
    audio::AudioAssets,
    core::{Args, GameState, MenuRoot, Quality, RtEnabled},
    settings::Settings,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuAction {
    Play,
    TogglePlayers,
    Options,
    Credits,
    Quit,
}

impl MenuAction {
    pub fn index(self) -> usize {
        match self {
            Self::Play => 0,
            Self::TogglePlayers => 1,
            Self::Options => 2,
            Self::Credits => 3,
            Self::Quit => 4,
        }
    }
}

pub const MENU_ACTIONS: [MenuAction; 5] = [
    MenuAction::Play,
    MenuAction::TogglePlayers,
    MenuAction::Options,
    MenuAction::Credits,
    MenuAction::Quit,
];

#[derive(Resource, Default)]
pub struct MenuUiState {
    pub selected: usize,
    pub credits_open: bool,
}

#[derive(Resource, Default)]
pub struct MenuClicks(pub Option<MenuAction>);

#[derive(Resource, Clone)]
pub struct MenuArt {
    pub bg: Handle<Image>,
    pub main: Handle<Image>,
    pub main_hover: Handle<Image>,
    pub small: Handle<Image>,
    pub small_hover: Handle<Image>,
    pub font: Handle<Font>,
}

pub fn setup_menu_art(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(MenuArt {
        bg: asset_server.load("ui/menu_bg.png"),
        main: asset_server.load("ui/btn_main.png"),
        main_hover: asset_server.load("ui/btn_main_hover.png"),
        small: asset_server.load("ui/btn_small.png"),
        small_hover: asset_server.load("ui/btn_small_hover.png"),
        font: asset_server.load("fonts/Rajdhani-Bold.ttf"),
    });
}

#[derive(Component)]
pub struct MenuButton {
    pub action: MenuAction,
}

#[derive(Component)]
pub struct MenuButtonText {
    pub action: MenuAction,
}

#[derive(Component)]
pub struct MainMenuButton;

#[derive(Component)]
pub struct CreditsOverlay;

#[derive(Component)]
pub struct MenuFooter;

#[derive(Component)]
pub struct MenuStar {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub phase: f32,
    pub twinkle: f32,
    pub base_alpha: f32,
    pub size: f32,
}

fn rng_f32(state: &mut u64) -> f32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*state >> 33) as u32) as f32 / (1u32 << 31) as f32
}

fn text_shadow() -> TextShadow {
    TextShadow::default()
}

pub fn spawn_menu_ui(
    mut commands: Commands,
    art: Res<MenuArt>,
    settings: Res<Settings>,
    mut ui_state: ResMut<MenuUiState>,
    mut clicks: ResMut<MenuClicks>,
) {
    *ui_state = MenuUiState::default();
    clicks.0 = None;

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.006, 0.01, 0.022)),
            MenuRoot,
        ))
        .with_children(|root| {
            // Illustration d'accueil fournie par le joueur, centrée en 16:9
            // (sur écran ultra-large, les côtés restent dans le champ d'étoiles).
            root.spawn((
                Node {
                    height: percent(100),
                    aspect_ratio: Some(16.0 / 9.0),
                    ..default()
                },
                ImageNode {
                    image: art.bg.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
            ));

            // Champ d'étoiles animé par-dessus l'image
            let mut seed = 0x5EED_1234_ABCD_9876u64;
            for i in 0..80 {
                let x = rng_f32(&mut seed) * 100.0;
                let y = rng_f32(&mut seed) * 100.0;
                let size = 1.2 + rng_f32(&mut seed).powi(3) * 3.0;
                let speed = 0.25 + rng_f32(&mut seed) * 1.1;
                let alpha = 0.45 + rng_f32(&mut seed) * 0.5;
                let warm = i % 7 == 0;
                let blue = i % 3 == 0;
                let color = if warm {
                    Color::srgba(1.0, 0.88, 0.72, alpha)
                } else if blue {
                    Color::srgba(0.62, 0.86, 1.0, alpha)
                } else {
                    Color::srgba(0.95, 0.97, 1.0, alpha)
                };
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(x),
                        top: percent(y),
                        width: px(size),
                        height: px(size),
                        ..default()
                    },
                    BackgroundColor(color),
                    MenuStar {
                        x,
                        y,
                        vx: -speed,
                        vy: (rng_f32(&mut seed) - 0.5) * 0.25,
                        phase: rng_f32(&mut seed) * std::f32::consts::TAU,
                        twinkle: 1.5 + rng_f32(&mut seed) * 3.5,
                        base_alpha: alpha,
                        size,
                    },
                ));
            }

            // Bouton principal « PRESS START TO PLAY »
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(26.0),
                    top: percent(76.8),
                    width: percent(48.0),
                    height: vh(8.4),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ImageNode::new(art.main.clone()),
                Button,
                Hovered::default(),
                MainMenuButton,
                MenuButton {
                    action: MenuAction::Play,
                },
                observe(|_ev: On<Activate>, mut clicks: ResMut<MenuClicks>| {
                    clicks.0 = Some(MenuAction::Play);
                }),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("PRESS START TO PLAY"),
                    TextFont {
                        font: art.font.clone().into(),
                        font_size: FontSize::Vh(4.15),
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.985, 1.0)),
                    text_shadow(),
                ));
            });

            // Rangée de boutons secondaires (même style que PRESS START)
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: percent(0),
                top: percent(86.8),
                width: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: vw(1.3),
                ..default()
            })
            .with_children(|row| {
                let small_actions = [
                    (MenuAction::TogglePlayers, "MODE : 1 JOUEUR"),
                    (MenuAction::Options, "OPTIONS"),
                    (MenuAction::Credits, "CREDITS"),
                    (MenuAction::Quit, "QUITTER"),
                ];
                for (action, label) in small_actions {
                    let act = action;
                    row.spawn((
                        Node {
                            width: percent(19.6),
                            height: vh(5.8),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        ImageNode::new(art.small.clone()),
                        Button,
                        Hovered::default(),
                        MainMenuButton,
                        MenuButton { action: act },
                        observe(move |_ev: On<Activate>, mut clicks: ResMut<MenuClicks>| {
                            clicks.0 = Some(act);
                        }),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(label),
                            TextFont {
                                font: art.font.clone().into(),
                                font_size: FontSize::Vh(2.55),
                                ..default()
                            },
                            TextColor(Color::srgb(0.88, 0.975, 1.0)),
                            text_shadow(),
                            MenuButtonText { action: act },
                        ));
                    });
                }
            });

            // Pied de page : aide clavier / état qualité & cheat
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    bottom: vh(1.2),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                MainMenuButton,
            ))
            .with_children(|f| {
                f.spawn((
                    Text::new(""),
                    TextFont {
                        font: art.font.clone().into(),
                        font_size: FontSize::Vh(1.55),
                        ..default()
                    },
                    TextColor(Color::srgb(0.68, 0.84, 0.96)),
                    MenuFooter,
                ));
            });

            // Fenêtre CREDITS (masquée par défaut)
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: vh(1.6),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.005, 0.012, 0.03, 0.93)),
                CreditsOverlay,
            ))
            .with_children(|c| {
                c.spawn((
                    Text::new("CREDITS"),
                    TextFont {
                        font: art.font.clone().into(),
                        font_size: FontSize::Vh(6.2),
                        ..default()
                    },
                    TextColor(Color::srgb(0.66, 0.94, 1.0)),
                    text_shadow(),
                ));
                c.spawn((
                    Text::new(
                        "DARK-TYPE - VOID LANCE\n\n\
                         Illustration d'accueil : graphique DARK-TYPE fourni par le joueur\n\
                         Vaisseaux, ennemis et boss : modelises dans Blender 5.2 (tools/blender_build_assets.py)\n\
                         Textures de coque : generation procedurale PIL/numpy (tools/gen_textures.py)\n\
                         Musiques chiptune & effets sonores : composition originale (tools/gen_audio.py)\n\
                         Moteur : Rust + Bevy 0.20 - rendu wgpu / Vulkan (ray tracing Solari optionnel)\n\
                         Police : Rajdhani Bold (SIL Open Font License)\n\n\
                         Merci d'avoir joue !",
                    ),
                    TextFont {
                        font: art.font.clone().into(),
                        font_size: FontSize::Vh(2.15),
                        ..default()
                    },
                    TextColor(Color::srgb(0.86, 0.94, 1.0)),
                    TextLayout::justify(Justify::Center),
                ));
                c.spawn((
                    Node {
                        width: percent(19.6),
                        height: vh(5.8),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(vh(1.0)),
                        ..default()
                    },
                    ImageNode::new(art.small.clone()),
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
                            font: art.font.clone().into(),
                            font_size: FontSize::Vh(2.6),
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.985, 1.0)),
                        text_shadow(),
                    ));
                });
            });
        });
    let _ = settings;
}

pub fn menu_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    audio: Res<AudioAssets>,
    mut ui_state: ResMut<MenuUiState>,
    mut clicks: ResMut<MenuClicks>,
    mut settings: ResMut<Settings>,
    mut next: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
) {
    if ui_state.credits_open {
        if keys.just_pressed(KeyCode::Escape)
            || keys.just_pressed(KeyCode::Enter)
            || keys.just_pressed(KeyCode::NumpadEnter)
            || keys.just_pressed(KeyCode::Space)
            || keys.just_pressed(KeyCode::KeyC)
        {
            ui_state.credits_open = false;
            clicks.0 = None;
            return;
        }
        if let Some(action) = clicks.0.take() {
            if action == MenuAction::Credits {
                ui_state.credits_open = false;
            }
        }
        return;
    }

    if keys.just_pressed(KeyCode::KeyC) {
        clicks.0 = None;
        next.set(GameState::Controls);
        return;
    }
    if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::Numpad2) {
        settings.players = if settings.players >= 2 { 1 } else { 2 };
        settings.save();
        clicks.0 = None;
    }

    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::ArrowLeft) {
        ui_state.selected = (ui_state.selected + MENU_ACTIONS.len() - 1) % MENU_ACTIONS.len();
    }
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::ArrowRight) {
        ui_state.selected = (ui_state.selected + 1) % MENU_ACTIONS.len();
    }
    if keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::NumpadEnter)
        || keys.just_pressed(KeyCode::Space)
    {
        clicks.0 = Some(MENU_ACTIONS[ui_state.selected]);
    }

    if let Some(action) = clicks.0.take() {
        match action {
            MenuAction::Play => {
                audio.play(&mut commands, &audio.ui_start, 0.5);
                next.set(GameState::Playing);
            }
            MenuAction::TogglePlayers => {
                settings.players = if settings.players >= 2 { 1 } else { 2 };
                settings.save();
            }
            MenuAction::Options => {
                next.set(GameState::Controls);
            }
            MenuAction::Credits => {
                ui_state.credits_open = true;
            }
            MenuAction::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}

pub fn update_menu_buttons(
    art: Res<MenuArt>,
    ui_state: Res<MenuUiState>,
    mut buttons: Query<(&MenuButton, &Hovered, &mut ImageNode, &Children)>,
    mut colors: Query<&mut TextColor>,
) {
    for (button, hovered, mut image, children) in &mut buttons {
        let selected = !ui_state.credits_open && ui_state.selected == button.action.index();
        let hot = hovered.get() || selected;
        let is_main = button.action == MenuAction::Play;
        image.image = match (is_main, hot) {
            (true, true) => art.main_hover.clone(),
            (true, false) => art.main.clone(),
            (false, true) => art.small_hover.clone(),
            (false, false) => art.small.clone(),
        };
        for child in children.iter() {
            if let Ok(mut color) = colors.get_mut(child) {
                color.0 = if hot {
                    Color::srgb(1.0, 1.0, 1.0)
                } else {
                    Color::srgb(0.86, 0.96, 1.0)
                };
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_menu_texts(
    settings: Res<Settings>,
    args: Res<Args>,
    quality: Res<Quality>,
    rt: Res<RtEnabled>,
    ui_state: Res<MenuUiState>,
    art: Res<MenuArt>,
    mut labels: Query<(&MenuButtonText, &mut Text)>,
    mut footer: Query<&mut Text, (With<MenuFooter>, Without<MenuButtonText>)>,
    mut credits_q: Query<&mut Node, With<CreditsOverlay>>,
    mut main_buttons: Query<&mut Node, (With<MainMenuButton>, Without<CreditsOverlay>)>,
) {
    for (label, mut text) in &mut labels {
        if label.action == MenuAction::TogglePlayers {
            text.0 = if settings.players >= 2 {
                "MODE : 2 JOUEURS".to_string()
            } else {
                "MODE : 1 JOUEUR".to_string()
            };
        }
    }
    if let Ok(mut text) = footer.single_mut() {
        text.0 = format!(
            "FLECHES : NAVIGUER   -   ENTREE : VALIDER   -   C : TOUCHES   -   2 : 1/2 JOUEURS   -   F1 : QUALITE ({})   -   RT : {}   -   F8 : CHEAT {}",
            quality.level.label(),
            if rt.0 { "ON" } else { "OFF" },
            if args.god { "ACTIF" } else { "INACTIF" }
        );
    }
    if let Ok(mut node) = credits_q.single_mut() {
        node.display = if ui_state.credits_open {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut node in &mut main_buttons {
        node.display = if ui_state.credits_open {
            Display::None
        } else {
            Display::Flex
        };
    }
    let _ = &art;
}

pub fn animate_menu_stars(
    time: Res<Time>,
    mut stars: Query<(&mut MenuStar, &mut Node, &mut BackgroundColor)>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    for (mut star, mut node, mut bg) in &mut stars {
        star.x += star.vx * dt;
        star.y += star.vy * dt;
        if star.x < -1.0 {
            star.x += 102.0;
        }
        if star.y < -1.0 {
            star.y += 102.0;
        } else if star.y > 101.0 {
            star.y -= 102.0;
        }
        node.left = percent(star.x);
        node.top = percent(star.y);
        let tw = 0.5 + 0.5 * (t * star.twinkle + star.phase).sin();
        let a = star.base_alpha * (0.35 + 0.65 * tw);
        let c = bg.0;
        bg.0 = if let Color::Srgba(s) = c {
            Color::Srgba(Srgba {
                red: s.red,
                green: s.green,
                blue: s.blue,
                alpha: a,
            })
        } else {
            Color::srgba(1.0, 1.0, 1.0, a)
        };
        let _ = star.size;
    }
}
