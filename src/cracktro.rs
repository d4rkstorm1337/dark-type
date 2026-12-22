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
    window::Window,
};

use crate::menu::{MenuAction, MenuButton, MenuClicks};

const BOUNCE_TEXT: &str =
    "   Greeting to the old school scene : CORE, RAZOR1911 we know who you are :)   ";
const TICKER_TEXT: &str = "  DARK-TYPE PRESENTS ... HOMEMADE CODE & GFX - CODE : RUST + BEVY 0.20 ... GFX : BLENDER 5.2 + PROCEDURAL PANELS ... MENU TUNE : MAK.XM / CLASS05 ... CHIPTUNE SYNTH FOR CHAPTERS & SFX ... RAY TRACING : SOLARI ... GREETINGS TO ALL SCENERS AND RETRO PILOTS ... PRESS ESC OR CLICK RETOUR TO EXIT THE DEMO ...   ";

const CREDIT_LINES: &[&str] = &[
    "DARK-TYPE  //  3D SHOOT'EM UP",
    "",
    "ACCUEIL : ILLUSTRATION DARK-TYPE FOURNIE PAR LE JOUEUR",
    "VAISSEAUX, ENNEMIS & BOSS : MODELISES DANS BLENDER 5.2 - EXPORT GLB",
    "TEXTURES DE COQUE : GENERATION PROCEDURALE PIL / NUMPY",
    "MUSIQUE DU MENU : MAK.XM (CLASS05) FOURNIE PAR LE JOUEUR - OPENMPT",
    "MUSIQUES CHAPITRES/BOSS & SFX : SYNTHESE ORIGINALE NUMPY / SCIPY",
    "MOTEUR : RUST + BEVY 0.20 - WGPU / VULKAN",
    "RAY TRACING MATERIEL OPTIONNEL : SOLARI (VK_KHR_RAY_QUERY)",
    "POLICES : RAJDHANI BOLD + PRESS START 2P (SIL OFL)",
    "CRACKTRO / EFFETS : SHADER WGSL + UI + VECTORBALLS + VU-METRES",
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
    pub ball: Handle<Image>,
    pub vu_panel: Handle<Image>,
    pub vu_led: Handle<Image>,
    pub vu_peak: Handle<Image>,
    pub idiot_logo: Handle<Image>,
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
        ball: asset_server.load("ui/vectorball.png"),
        vu_panel: asset_server.load("ui/vu_panel.png"),
        vu_led: asset_server.load("ui/vu_led.png"),
        vu_peak: asset_server.load("ui/vu_peak.png"),
        idiot_logo: asset_server.load("ui/idiot_squad_logo.png"),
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
pub struct CracktroTickerChar {
    pub index: usize,
}

#[derive(Component)]
pub struct CracktroPresents;

#[derive(Component)]
pub struct CracktroTagline;

#[derive(Component)]
pub struct CracktroHint;

#[derive(Component)]
pub struct VectorBall {
    pub cluster: u8,
    pub index: usize,
    pub total: usize,
}

#[derive(Component)]
pub struct VuSegment {
    pub panel: u8,
    pub seg: u8,
}

#[derive(Component)]
pub struct VuPeak {
    pub panel: u8,
}

#[derive(Component)]
pub struct CracktroBandStar {
    pub index: usize,
}

#[derive(Component)]
pub struct CracktroBounceChar {
    pub index: usize,
}

#[derive(Component)]
pub struct CracktroSpinLogo {
    pub side: u8,
}

const VU_SEGS: usize = 12;
/// Six grappes de vectorballs (positions, tailles) et 13 formes qui défilent toutes les 30 s.
const NUM_SHAPES: usize = 13;
const VECTORBALL_COUNTS: [usize; 6] = [32, 30, 36, 30, 28, 40];
const VB_CLUSTERS: [(f32, f32, f32, f32); 6] = [
    (0.185, 23.0, 5.2, 0.72), // haut gauche
    (0.145, 40.0, 7.0, 0.90), // milieu gauche
    (0.18, 56.9, 5.2, 0.72),  // bas gauche
    (0.815, 23.0, 5.2, 0.72), // haut droite
    (0.855, 40.0, 7.0, 0.90), // milieu droite
    (0.82, 56.9, 5.3, 0.72),  // bas droite
];
const VB_INITIAL: [usize; 6] = [2, 0, 4, 3, 1, 5];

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

    // 1b) Vectorballs 3D : six formes différentes réparties sur les côtés
    for (cluster, &total) in VECTORBALL_COUNTS.iter().enumerate() {
        for i in 0..total {
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: vh(2.65),
                    height: vh(2.65),
                    ..default()
                },
                ImageNode {
                    image: assets.ball.clone(),
                    color: Color::WHITE,
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                UiTransform::default(),
                VectorBall {
                    cluster: cluster as u8,
                    index: i,
                    total,
                },
            ));
        }
    }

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
                top: percent(19.9 + i as f32 * 2.78),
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
            Text::new("100% HOMEMADE CODE & GFX - MENU TUNE : MAK.XM (CLASS05)"),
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

    // 6) Sine scroller en bas : un noeud texte par caractère, ondulation sinusoïdale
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
    ))
    .with_children(|view| {
        // Starfield horizontal : traînées lumineuses derrière le texte
        for i in 0..64usize {
            let f = i as f32;
            let r2 = (f * 0.7548776 + 0.41).fract();
            let r3 = (f * 0.5698403 + 0.27).fract();
            view.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: vh(0.35 + r2 * 5.3),
                    width: vh(1.2 + r3 * 2.4),
                    height: vh(if r3 > 0.72 { 0.22 } else { 0.13 }),
                    border_radius: BorderRadius::all(px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.55, 0.9, 1.0, 0.5)),
                CracktroBandStar { index: i },
            ));
        }
        for (i, ch) in TICKER_TEXT.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            view.spawn((
                Text::new(ch.to_string()),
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
                    top: px(0),
                    ..default()
                },
                UiTransform::default(),
                CracktroTickerChar { index: i },
            ));
        }
    });

    // 6b) Bouncing scroller par-dessus les copper bars du bas
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(0),
            top: percent(88.8),
            width: percent(100),
            height: vh(10.4),
            overflow: Overflow::clip(),
            border: UiRect::vertical(px(1.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.18)),
        BorderColor::all(Color::srgba(0.3, 0.85, 1.0, 0.22)),
    ))
    .with_children(|view| {
        for (i, ch) in BOUNCE_TEXT.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            view.spawn((
                Text::new(ch.to_string()),
                TextFont {
                    font: assets.font_pixel.clone().into(),
                    font_size: FontSize::Vh(2.9),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.5)),
                shadow(),
                TextLayout::no_wrap(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    ..default()
                },
                UiTransform::default(),
                CracktroBounceChar { index: i },
            ));
        }
    });

    // 6c) Logos « IDIOT-SQUAD » avec drapeau pirate, en rotation dans les coins hauts
    for (side, right_side) in [(0u8, false), (1u8, true)] {
        let mut node = Node {
            position_type: PositionType::Absolute,
            left: Val::Auto,
            right: Val::Auto,
            top: vh(9.6),
            width: vh(24.0),
            height: vh(7.2),
            ..default()
        };
        if right_side {
            node.right = vh(1.8);
        } else {
            node.left = vh(1.8);
        }
        c.spawn((
            node,
            ImageNode {
                image: assets.idiot_logo.clone(),
                color: Color::WHITE,
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            UiTransform::default(),
            CracktroSpinLogo { side },
        ));
    }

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

    // 9) VU-mètres stéréo habillés : panneau verre/métal, LED arrondies, ligne de crête
    for (panel, left) in [(0u8, 4.0f32), (1u8, 79.0f32)] {
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(left),
                top: percent(70.3),
                width: percent(17.0),
                height: vh(15.2),
                ..default()
            },
            ImageNode::new(assets.vu_panel.clone()),
        ))
        .with_children(|p| {
            p.spawn((Node {
                position_type: PositionType::Absolute,
                left: percent(24.2),
                top: percent(10.5),
                width: percent(51.6),
                height: percent(79.0),
                flex_direction: FlexDirection::ColumnReverse,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },))
                .with_children(|col| {
                    for seg in 0..VU_SEGS {
                        col.spawn((
                            Node {
                                width: percent(100),
                                height: vh(0.76),
                                ..default()
                            },
                            ImageNode::new(assets.vu_led.clone()),
                            VuSegment {
                                panel,
                                seg: seg as u8,
                            },
                        ));
                    }
                });
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(24.2),
                    top: percent(10.5),
                    width: percent(51.6),
                    height: vh(0.26),
                    ..default()
                },
                ImageNode {
                    image: assets.vu_peak.clone(),
                    color: Color::srgba(1.0, 0.95, 0.78, 0.92),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                UiTransform::default(),
                VuPeak { panel },
            ));
        });
    }
}

fn vu_level(t: f32, ch: f32) -> f32 {
    // Les crédits tournent sur la musique de menu MAK.XM (125 BPM).
    let beat = (t / 0.48).fract();
    let kick = (-beat * 6.5).exp();
    let s = 0.10
        + 0.27 * (t * 2.1 + ch * 1.3 + 0.4).sin().abs()
        + 0.17 * (t * 4.7 + ch * 0.9 + 1.1).sin().abs()
        + 0.10 * (t * 9.3 + ch * 2.1).sin().abs()
        + 0.30 * kick
        + 0.05 * (t * 0.37 + ch * 1.7).sin();
    s.clamp(0.03, 1.0)
}

struct VbPose {
    x: f32,
    y: f32,
    z: f32,
    hue: f32,
    sat: f32,
    light: f32,
    size: f32,
}

fn rotate_3d(x: f32, y: f32, z: f32, rx: f32, ry: f32) -> (f32, f32, f32) {
    let (sy, cy) = ry.sin_cos();
    let x1 = x * cy + z * sy;
    let z1 = -x * sy + z * cy;
    let (sx, cx) = rx.sin_cos();
    let y1 = y * cx - z1 * sx;
    let z2 = y * sx + z1 * cx;
    (x1, y1, z2)
}

fn sample_edges(
    verts: &[(f32, f32, f32)],
    edges: &[(usize, usize)],
    idx: usize,
    total: usize,
) -> (f32, f32, f32) {
    let ec = edges.len().max(1) as f32;
    let u = (idx as f32 + 0.5) / total.max(1) as f32 * ec;
    let e = (u.floor() as usize) % edges.len().max(1);
    let f = u - u.floor();
    let (a, b) = edges[e];
    let (x0, y0, z0) = verts[a];
    let (x1, y1, z1) = verts[b];
    (x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, z0 + (z1 - z0) * f)
}

fn shape_point(shape: u8, idx: usize, total: usize, t: f32) -> VbPose {
    let i = idx as f32;
    let n = total.max(1) as f32;
    match shape % NUM_SHAPES as u8 {
        0 => {
            // 0) Tore noué (2,3)
            let a = i / n * std::f32::consts::TAU;
            let r = 2.02 + 0.85 * (3.0 * a + t * 0.7).cos();
            let x = r * (2.0 * a + t * 0.55).cos();
            let y = r * (2.0 * a + t * 0.55).sin();
            let z = 0.98 * (3.0 * a + t * 0.7).sin();
            let (x2, y2, z2) = rotate_3d(x, y, z, 0.45 * (t * 0.37).sin(), t * 0.62 + 0.35);
            VbPose {
                x: x2 / 2.95,
                y: y2 / 2.95,
                z: z2 / 1.25,
                hue: 172.0 + 76.0 * (t * 0.55 + i * 0.11).sin() + i * 7.0,
                sat: 0.82,
                light: 0.55,
                size: 1.0,
            }
        }
        1 => {
            // 1) Double hélice ADN or / magenta
            let strand = (idx % 2) as f32;
            let k = (idx / 2) as f32;
            let per = (n * 0.5 - 1.0).max(1.0);
            let u = (k / per) * 2.0 - 1.0;
            let a = u * 7.4 + t * 1.55 + strand * std::f32::consts::PI;
            let x = a.cos();
            let z = a.sin();
            let y = u * 2.7;
            let tilt = 0.25 * (t * 0.4).sin();
            let x2 = x * tilt.cos() - y * tilt.sin();
            let y2 = x * tilt.sin() + y * tilt.cos();
            let hue = if idx % 2 == 0 {
                42.0 + 30.0 * (t * 0.8 + k * 0.3).sin()
            } else {
                305.0 + 36.0 * (t * 0.7 + k * 0.28).sin()
            };
            VbPose {
                x: x2 / 1.55,
                y: y2 / 2.85,
                z: z / 1.2,
                hue,
                sat: 0.86,
                light: 0.58,
                size: 1.0,
            }
        }
        2 => {
            // 2) Cube filaire néon
            let h = 0.64f32;
            let verts = [
                (-h, -h, -h),
                (h, -h, -h),
                (-h, h, -h),
                (h, h, -h),
                (-h, -h, h),
                (h, -h, h),
                (-h, h, h),
                (h, h, h),
            ];
            let edges = [
                (0, 1),
                (2, 3),
                (0, 2),
                (1, 3),
                (4, 5),
                (6, 7),
                (4, 6),
                (5, 7),
                (0, 4),
                (1, 5),
                (2, 6),
                (3, 7),
            ];
            let (bx, by, bz) = sample_edges(&verts, &edges, idx, total);
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.47 + 0.35, t * 0.78 + 0.4);
            let hue = if idx % 4 == 0 {
                46.0 + 10.0 * (t * 1.3).sin()
            } else {
                190.0 + 34.0 * (t * 0.8 + i * 0.23).sin()
            };
            VbPose {
                x,
                y,
                z,
                hue,
                sat: 0.86,
                light: 0.58,
                size: 0.9,
            }
        }
        3 => {
            // 3) Octaèdre filaire or / magenta
            let r = 1.0f32;
            let verts = [
                (r, 0.0, 0.0),
                (-r, 0.0, 0.0),
                (0.0, r, 0.0),
                (0.0, -r, 0.0),
                (0.0, 0.0, r),
                (0.0, 0.0, -r),
            ];
            let edges = [
                (0, 2),
                (0, 3),
                (0, 4),
                (0, 5),
                (1, 2),
                (1, 3),
                (1, 4),
                (1, 5),
                (2, 4),
                (2, 5),
                (3, 4),
                (3, 5),
            ];
            let (bx, by, bz) = sample_edges(&verts, &edges, idx, total);
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.52 + 0.2, t * 0.83);
            let hue = if idx % 5 == 0 {
                46.0 + 12.0 * (t * 1.2).sin()
            } else {
                326.0 + 26.0 * (t * 0.9 + i * 0.21).sin()
            };
            VbPose {
                x,
                y,
                z,
                hue,
                sat: 0.86,
                light: 0.58,
                size: 0.9,
            }
        }
        4 => {
            // 4) Gyroscope : trois anneaux orthogonaux
            let ring = idx % 3;
            let rank = (idx / 3) as f32;
            let count = (n / 3.0).max(1.0);
            let a = rank / count * std::f32::consts::TAU;
            let (bx, by, bz) = match ring {
                0 => (a.cos(), a.sin(), 0.0),
                1 => (a.cos(), 0.0, a.sin()),
                _ => (0.0, a.cos(), a.sin()),
            };
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.43 + 0.15, t * 0.66);
            let base = [188.0, 304.0, 50.0][ring];
            VbPose {
                x,
                y,
                z,
                hue: base + 16.0 * (t * 1.1 + rank * 0.5).sin(),
                sat: 0.86,
                light: 0.58,
                size: 0.95,
            }
        }
        5 => {
            // 5) Saturne : noyau sphérique cyan + anneau doré incliné
            let core_n = ((n * 0.4).round() as usize).clamp(2, total.saturating_sub(2));
            let core = idx < core_n;
            let (bx, by, bz, size, hue) = if core {
                let k = i;
                let y = 1.0 - 2.0 * (k + 0.5) / core_n as f32;
                let rad = (1.0 - y * y).max(0.0).sqrt();
                let th = k * 2.399963 + t * 0.5;
                let rc = 0.40;
                (
                    rad * th.cos() * rc,
                    y * rc,
                    rad * th.sin() * rc,
                    1.15,
                    200.0 + 28.0 * (t * 1.2 + i * 0.2).sin(),
                )
            } else {
                let ring_n = (total - core_n).max(1) as f32;
                let j = (idx - core_n) as f32;
                let a = j / ring_n * std::f32::consts::TAU + t * 0.55;
                let rr = 0.92 + 0.06 * (2.0 * a).sin();
                (
                    rr * a.cos(),
                    0.0,
                    rr * a.sin(),
                    0.84,
                    40.0 + 22.0 * (t * 0.9 + i * 0.25).sin(),
                )
            };
            let (x, y, z) = rotate_3d(bx, by, bz, 0.48 + t * 0.33, t * 0.58);
            VbPose {
                x,
                y,
                z,
                hue,
                sat: 0.86,
                light: 0.58,
                size,
            }
        }
        6 => {
            // 6) Sphère / globe en spirale de Fibonacci
            let y0 = 1.0 - 2.0 * (i + 0.5) / n;
            let rad = (1.0 - y0 * y0).max(0.0).sqrt();
            let th = i * 2.399963 + t * 0.45;
            let (bx, by, bz) = (rad * th.cos(), y0, rad * th.sin());
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.21 + 0.3, t * 0.55);
            let band = 0.5 + 0.5 * y0;
            VbPose {
                x,
                y,
                z,
                hue: 168.0 + 62.0 * band + 16.0 * (t * 0.9 + i * 0.3).sin(),
                sat: 0.82,
                light: 0.58,
                size: 0.95,
            }
        }
        7 => {
            // 7) Étoile à 5 branches extrudée en 3D
            let mut verts = [(0.0f32, 0.0f32, 0.0f32); 20];
            for k in 0..10usize {
                let a = std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
                let rad = if k % 2 == 0 { 1.05 } else { 0.44 };
                let px = rad * a.cos();
                let py = -rad * a.sin();
                verts[k] = (px, py, 0.22);
                verts[10 + k] = (px, py, -0.22);
            }
            let mut edges = [(0usize, 0usize); 30];
            for k in 0..10usize {
                edges[k] = (k, (k + 1) % 10);
                edges[10 + k] = (10 + k, 10 + (k + 1) % 10);
                edges[20 + k] = (k, 10 + k);
            }
            let (bx, by, bz) = sample_edges(&verts, &edges, idx, total);
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.45 + 0.25, t * 0.7);
            let hue = if idx % 3 == 0 {
                334.0 + 14.0 * (t * 1.1).sin()
            } else {
                45.0 + 18.0 * (t * 1.3 + i * 0.2).sin()
            };
            VbPose {
                x,
                y,
                z,
                hue,
                sat: 0.88,
                light: 0.62,
                size: 0.95,
            }
        }
        8 => {
            // 8) Pyramide à base carrée
            let h = 0.78f32;
            let verts = [
                (0.0, -0.95, 0.0),
                (-h, 0.72, -h),
                (h, 0.72, -h),
                (h, 0.72, h),
                (-h, 0.72, h),
            ];
            let edges = [
                (0, 1),
                (0, 2),
                (0, 3),
                (0, 4),
                (1, 2),
                (2, 3),
                (3, 4),
                (4, 1),
            ];
            let (bx, by, bz) = sample_edges(&verts, &edges, idx, total);
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.38 + 0.15, t * 0.65);
            let hue = if idx % 4 == 0 {
                48.0 + 12.0 * (t * 1.2).sin()
            } else {
                182.0 + 36.0 * (t * 0.8 + i * 0.24).sin()
            };
            VbPose {
                x,
                y,
                z,
                hue,
                sat: 0.86,
                light: 0.58,
                size: 0.95,
            }
        }
        9 => {
            // 9) Galaxie spirale à 3 bras
            let arm = idx % 3;
            let rank = (idx / 3) as f32;
            let per = (n / 3.0).max(1.0);
            let u = (rank + 0.5) / per;
            let rad = 0.12 + 0.95 * u;
            let a = arm as f32 * std::f32::consts::TAU / 3.0 + u * 4.6 + t * 0.55;
            let (bx, by, bz) = (
                rad * a.cos(),
                0.18 * (a * 2.0 + t * 0.8).sin() * u,
                rad * a.sin(),
            );
            let (x, y, z) = rotate_3d(bx, by, bz, 0.95 + 0.18 * (t * 0.3).sin(), t * 0.55);
            VbPose {
                x,
                y,
                z,
                hue: (42.0 + 270.0 * u + 12.0 * (t + i * 0.2).sin()).rem_euclid(360.0),
                sat: 0.86,
                light: 0.62 - 0.10 * u,
                size: 1.15 - 0.35 * u,
            }
        }
        10 => {
            // 10) Cœur 3D
            let a = i / n * std::f32::consts::TAU + t * 0.35;
            let bx = 16.0 * a.sin().powi(3) / 17.0;
            let by =
                -(13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos())
                    / 17.0
                    - 0.35;
            let bz = 0.26 * (2.0 * a + t * 0.7).sin();
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.34 + 0.12, t * 0.52);
            let hue = if idx % 7 == 0 {
                45.0
            } else {
                340.0 + 18.0 * (t * 1.2 + i * 0.2).sin()
            };
            VbPose {
                x,
                y,
                z,
                hue,
                sat: 0.88,
                light: 0.62,
                size: 1.05,
            }
        }
        11 => {
            // 11) Ruban de Möbius arc-en-ciel
            let row = idx % 2;
            let rank = (idx / 2) as f32;
            let per = (n * 0.5).max(1.0);
            let u = (rank + 0.5) / per * std::f32::consts::TAU + t * 0.4;
            let v = if row == 0 { -0.36 } else { 0.36 };
            let r = 1.0 + v * (u * 0.5).cos();
            let (bx, by, bz) = (r * u.cos() / 1.28, r * u.sin() / 1.28, v * (u * 0.5).sin());
            let (x, y, z) = rotate_3d(bx, by, bz, 0.72 + 0.22 * (t * 0.4).sin(), t * 0.5);
            VbPose {
                x,
                y,
                z,
                hue: (u * 70.0 + t * 30.0 + row as f32 * 20.0).rem_euclid(360.0),
                sat: 0.86,
                light: 0.6,
                size: 0.95,
            }
        }
        _ => {
            // 12) Cristal / bipyramide hexagonale
            let mut verts = [(0.0f32, 0.0f32, 0.0f32); 8];
            verts[0] = (0.0, -1.12, 0.0);
            verts[1] = (0.0, 1.12, 0.0);
            for k in 0..6usize {
                let a = k as f32 * std::f32::consts::TAU / 6.0 + t * 0.25;
                verts[2 + k] = (0.72 * a.cos(), 0.0, 0.72 * a.sin());
            }
            let mut edges = [(0usize, 0usize); 18];
            for k in 0..6usize {
                edges[k] = (0, 2 + k);
                edges[6 + k] = (1, 2 + k);
                edges[12 + k] = (2 + k, 2 + (k + 1) % 6);
            }
            let (bx, by, bz) = sample_edges(&verts, &edges, idx, total);
            let (x, y, z) = rotate_3d(bx, by, bz, t * 0.42 + 0.18, t * 0.72);
            let hue = if idx % 6 == 0 {
                190.0
            } else {
                204.0 + 36.0 * (t + i * 0.25).sin()
            };
            VbPose {
                x,
                y,
                z,
                hue,
                sat: 0.74,
                light: 0.66,
                size: 0.92,
            }
        }
    }
}

/// Anime tous les éléments de la mini-cracktro (shader, logo, crédits, scroller).
pub fn animate_cracktro(
    time: Res<Time>,
    ui_state: Res<crate::menu::MenuUiState>,
    assets: Res<CracktroAssets>,
    mut clock: ResMut<CracktroClock>,
    mut materials: ResMut<Assets<CracktroMaterial>>,
    window_q: Query<&Window>,
    mut logo_q: Query<
        (&CracktroLogoLetter, &mut UiTransform, &mut TextColor),
        (
            Without<VectorBall>,
            Without<CracktroTickerChar>,
            Without<CracktroCreditLine>,
            Without<VuPeak>,
        ),
    >,
    mut lines_q: Query<
        (&CracktroCreditLine, &mut UiTransform, &mut TextColor),
        (
            Without<CracktroLogoLetter>,
            Without<VectorBall>,
            Without<CracktroTickerChar>,
            Without<VuPeak>,
        ),
    >,
    mut ticker_q: Query<
        (&CracktroTickerChar, &mut UiTransform, &mut TextColor),
        (
            Without<CracktroLogoLetter>,
            Without<CracktroCreditLine>,
            Without<VectorBall>,
            Without<CracktroPresents>,
            Without<CracktroTagline>,
            Without<CracktroHint>,
            Without<VuPeak>,
        ),
    >,
    mut balls_q: Query<
        (&VectorBall, &mut UiTransform, &mut ImageNode),
        (
            Without<CracktroLogoLetter>,
            Without<CracktroCreditLine>,
            Without<CracktroTickerChar>,
            Without<VuPeak>,
        ),
    >,
    mut vu_q: Query<(&VuSegment, &mut ImageNode), Without<VectorBall>>,
    mut peak_q: Query<(&VuPeak, &mut UiTransform)>,
    mut star_q: Query<(&CracktroBandStar, &mut Node, &mut BackgroundColor)>,
    mut presents_q: Query<
        &mut TextColor,
        (
            With<CracktroPresents>,
            Without<CracktroLogoLetter>,
            Without<CracktroCreditLine>,
            Without<CracktroTickerChar>,
        ),
    >,
    mut tagline_q: Query<
        &mut TextColor,
        (
            With<CracktroTagline>,
            Without<CracktroPresents>,
            Without<CracktroLogoLetter>,
            Without<CracktroCreditLine>,
            Without<CracktroTickerChar>,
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
            Without<CracktroTickerChar>,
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

    // Vectorballs 3D : 13 formes qui morphient toutes les 30 s (transition 1,8 s)
    if let Ok(window) = window_q.single() {
        let aspect = window.width() / window.height().max(1.0);
        let cycle_f = clock.open_age.max(0.0) / 30.0;
        let cycle = cycle_f.floor() as usize;
        let cycle_frac = cycle_f - cycle_f.floor();
        let morph = (cycle_frac / (1.8 / 30.0)).clamp(0.0, 1.0);
        let mix = morph * morph * (3.0 - 2.0 * morph);
        for (ball, mut tf, mut img) in &mut balls_q {
            let ci = (ball.cluster as usize).min(VB_CLUSTERS.len() - 1);
            let (cx_frac, cy, spread, base_size) = VB_CLUSTERS[ci];
            let now_shape = (VB_INITIAL[ci] + cycle) % NUM_SHAPES;
            let mut p = shape_point(now_shape as u8, ball.index, ball.total, t);
            if cycle > 0 && mix < 0.9999 {
                let prev_shape = (VB_INITIAL[ci] + cycle - 1) % NUM_SHAPES;
                let q = shape_point(prev_shape as u8, ball.index, ball.total, t);
                p.x = q.x + (p.x - q.x) * mix;
                p.y = q.y + (p.y - q.y) * mix;
                p.z = q.z + (p.z - q.z) * mix;
                let dh = ((p.hue - q.hue + 540.0) % 360.0) - 180.0;
                p.hue = q.hue + dh * mix;
                p.sat = q.sat + (p.sat - q.sat) * mix;
                p.light = q.light + (p.light - q.light) * mix;
                p.size = q.size + (p.size - q.size) * mix;
            }
            let persp = (1.0 + p.z * 0.28).clamp(0.68, 1.36);
            let center_x_vh = cx_frac * aspect * 100.0;
            let tx = center_x_vh + p.x * spread * persp;
            let ty = cy + p.y * spread * persp;
            tf.translation = Val2::new(vh(tx - 1.32), vh(ty - 1.32));
            tf.scale = Vec2::splat(persp * base_size * p.size);
            let depth01 = ((p.z + 1.0) * 0.5).clamp(0.0, 1.0);
            let alpha = 0.40 + 0.60 * depth01 * depth01;
            let final_hue = (p.hue + t * 26.0).rem_euclid(360.0);
            let l = (p.light - 0.10 + 0.20 * depth01).clamp(0.3, 0.8);
            img.color = Color::hsl(final_hue, p.sat, l).with_alpha(alpha);
        }
    }

    // VU-mètres stéréo (LED arrondies teintées + ligne de crête, tempo 125 BPM de MAK.XM)
    for (seg, mut img) in &mut vu_q {
        let level = vu_level(t, if seg.panel == 0 { 0.0 } else { 1.0 });
        let segf = seg.seg as f32;
        let lit_f = level * VU_SEGS as f32;
        let lit = segf + 0.25 <= lit_f;
        img.color = if lit {
            let (r, g, b) = if seg.seg < 6 {
                (0.20, 1.0, 0.52)
            } else if seg.seg < 9 {
                (1.0, 0.84, 0.22)
            } else {
                (1.0, 0.24, 0.28)
            };
            let near_top = (1.0 - (lit_f - segf).clamp(0.0, 1.0)) * 0.32;
            Color::srgba(
                (r + near_top).min(1.0),
                (g + near_top).min(1.0),
                (b + near_top).min(1.0),
                1.0,
            )
        } else if seg.seg < 6 {
            Color::srgba(0.10, 0.24, 0.16, 0.62)
        } else if seg.seg < 9 {
            Color::srgba(0.22, 0.19, 0.08, 0.62)
        } else {
            Color::srgba(0.22, 0.09, 0.10, 0.62)
        };
    }
    for (peak, mut tf) in &mut peak_q {
        let ch = if peak.panel == 0 { 0.0 } else { 1.0 };
        let held = vu_level(t - 0.10, ch).max(vu_level(t - 0.22, ch) * 0.94);
        tf.translation = Val2::new(Val::Px(0.0), vh((1.0 - held) * 12.0 - 0.15));
    }

    // Starfield horizontal dans le bandeau du scroller (traînées filantes)
    let star_aspect = window_q
        .single()
        .map(|w| w.width() / w.height().max(1.0))
        .unwrap_or(16.0 / 9.0);
    let star_view_vh = star_aspect * 100.0;
    let star_span = star_view_vh + 16.0;
    for (star, mut node, mut bg) in &mut star_q {
        let f = star.index as f32;
        let r1 = (f * 0.6180339 + 0.13).fract();
        let r2 = (f * 0.7548776 + 0.41).fract();
        let r3 = (f * 0.5698403 + 0.27).fract();
        let speed = 38.0 + r1 * 92.0;
        let dist = (r2 * star_span + t * speed) % star_span;
        let x = star_span - dist - 6.0;
        let twinkle = 0.35 + 0.55 * (t * (1.4 + r3 * 3.2) + r1 * 6.283).sin().abs();
        let long = if speed > 95.0 { 1.7 } else { 1.0 };
        node.left = vh(x);
        node.width = vh((0.55 + speed * 0.030 + r3 * 0.5) * long);
        let hue = 188.0 + r3 * 86.0;
        bg.0 = Color::hsl(hue, 0.55 + 0.35 * r1, 0.72 + 0.18 * r3).with_alpha(twinkle * 0.85);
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

    // Sine scroller : défilement lent + ondulation sinusoïdale par caractère
    let ticker_aspect = window_q
        .single()
        .map(|w| w.width() / w.height().max(1.0))
        .unwrap_or(16.0 / 9.0);
    let view_vh = ticker_aspect * 100.0;
    let advance_vh = 2.42;
    let total_vh = TICKER_TEXT.chars().count() as f32 * advance_vh;
    let gap_vh = 24.0;
    let span_vh = total_vh + view_vh + gap_vh + 12.0;
    let speed_vh = 16.0;
    let progress = clock.open_age * speed_vh + (view_vh - 14.0);
    let phase = progress - (progress / span_vh).floor() * span_vh;
    let x_start = view_vh + 12.0 - phase;
    let baseline_vh = (6.1 - 2.15) * 0.5;
    for (tc, mut tf, mut color) in &mut ticker_q {
        let idx = tc.index as f32;
        let x = x_start + idx * advance_vh;
        let wave_phase = x * 0.37 + t * 2.15;
        // translation = offset relatif au parent clippé (top 63.6%), unités viewport
        let y = baseline_vh + 1.15 * wave_phase.sin();
        tf.translation = Val2::new(vh(x), vh(y));
        tf.rotation = Rot2::radians(0.10 * wave_phase.cos());
        let hue = (190.0 + 105.0 * (x * 0.045 + t * 1.15).sin()).rem_euclid(360.0);
        let light = 0.64 + 0.12 * (wave_phase * 1.6 + 0.7).sin();
        color.0 = Color::hsl(hue, 0.78, light);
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

/// Anime les équipements de la cracktro : bouncing scroller sur les rasters du bas
/// et logos « IDIOTSQUAD » qui tournoient dans les coins supérieurs.
pub fn animate_cracktro_overlays(
    time: Res<Time>,
    ui_state: Res<crate::menu::MenuUiState>,
    clock: Res<CracktroClock>,
    window_q: Query<&Window>,
    mut bounce_q: Query<
        (&CracktroBounceChar, &mut UiTransform, &mut TextColor),
        Without<CracktroSpinLogo>,
    >,
    mut spin_q: Query<(&CracktroSpinLogo, &mut UiTransform), Without<CracktroBounceChar>>,
) {
    if !ui_state.credits_open {
        return;
    }
    let t = time.elapsed_secs();
    // Bouncing scroller par-dessus les rasters du bas : sauts paraboliques décalés
    let bounce_aspect = window_q
        .single()
        .map(|w| w.width() / w.height().max(1.0))
        .unwrap_or(16.0 / 9.0);
    let bounce_view_vh = bounce_aspect * 100.0;
    let bounce_advance = 3.16;
    let bounce_total = BOUNCE_TEXT.chars().count() as f32 * bounce_advance;
    let bounce_span = bounce_total + bounce_view_vh + 34.0;
    let bounce_speed = 30.0;
    let bounce_progress = clock.open_age * bounce_speed + (bounce_view_vh - 16.0);
    let bounce_phase = bounce_progress - (bounce_progress / bounce_span).floor() * bounce_span;
    let bounce_x_start = bounce_view_vh + 12.0 - bounce_phase;
    let bounce_ground_vh = 10.4 - 2.9 - 0.4;
    for (ch, mut tf, mut color) in &mut bounce_q {
        let idx = ch.index as f32;
        let x = bounce_x_start + idx * bounce_advance;
        let hop = (t * 2.3 + idx * 0.085).fract();
        let arc = 1.0 - (2.0 * hop - 1.0).powi(2);
        let y = bounce_ground_vh - 3.65 * arc;
        tf.translation = Val2::new(vh(x), vh(y));
        tf.rotation = Rot2::radians(0.14 * (2.0 * hop - 1.0));
        let hue = (48.0 + 110.0 * (idx * 0.11 + t * 2.6).sin()).rem_euclid(360.0);
        color.0 = Color::hsl(hue, 0.9, 0.62 + 0.10 * arc);
    }

    // Logos « IDIOT-SQUAD » avec drapeau pirate qui tournoient en haut à gauche/droite
    for (logo, mut tf) in &mut spin_q {
        let dir = if logo.side == 0 { 1.0 } else { -1.0 };
        tf.rotation = Rot2::radians(clock.open_age * 1.25 * dir);
        let pulse = 1.0 + 0.07 * (clock.open_age * 3.4 + logo.side as f32 * 1.7).sin();
        tf.scale = Vec2::splat(pulse);
        tf.translation = Val2::new(
            Val::Px(0.0),
            vh(0.35 * (clock.open_age * 1.7 + logo.side as f32 * 2.1).sin()),
        );
    }
}
