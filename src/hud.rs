use bevy::{prelude::*, text::FontSize};

use crate::{
    core::{
        Args, CHAPTER_COUNT, CHAPTERS, ChapterPhase, HudRoot, Notice, OverlayRoot, PerfStats,
        Quality, QualityLevel, RtEnabled, Run, ScreenFlash,
    },
    enemies::Boss,
};

#[derive(Component)]
pub struct ScoreValue;
#[derive(Component)]
pub struct ComboRoot;
#[derive(Component)]
pub struct ComboValue;
#[derive(Component)]
pub struct PlayerPanel(pub usize);
#[derive(Component)]
pub struct HudHeader(pub usize);
#[derive(Component)]
pub struct HudHullFill(pub usize);
#[derive(Component)]
pub struct HudHullText(pub usize);
#[derive(Component)]
pub struct HudWeaponText(pub usize);
#[derive(Component)]
pub struct ChapterTitle;
#[derive(Component)]
pub struct BossRoot;
#[derive(Component)]
pub struct BossFill;
#[derive(Component)]
pub struct BossName;
#[derive(Component)]
pub struct ToastRoot;
#[derive(Component)]
pub struct ToastValue;
#[derive(Component)]
pub struct IntroRoot;
#[derive(Component)]
pub struct IntroBig;
#[derive(Component)]
pub struct IntroSub;
#[derive(Component)]
pub struct FpsText;
#[derive(Component)]
pub struct QualityText;
#[derive(Component)]
pub struct FlashOverlay;

fn label(text: &str, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

pub fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            HudRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 0.1, 0.1, 0.0)),
                FlashOverlay,
            ));

            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(30),
                top: px(22),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                ..default()
            })
            .with_children(|c| {
                c.spawn(label("SCORE", 15.0, Color::srgb(0.55, 0.68, 0.8)));
                c.spawn((label("000000000", 42.0, Color::WHITE), ScoreValue));
                c.spawn((
                    Node {
                        display: Display::None,
                        ..default()
                    },
                    ComboRoot,
                ))
                .with_children(|cc| {
                    cc.spawn((label("", 22.0, Color::srgb(1.0, 0.82, 0.3)), ComboValue));
                });
            });

            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: percent(24),
                width: percent(52),
                top: px(18),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                ..default()
            })
            .with_children(|c| {
                c.spawn((
                    label("CHAPITRE 1 / 10 - ORBITAL DAWN", 20.0, Color::srgb(0.62, 0.9, 1.0)),
                    ChapterTitle,
                ));
                c.spawn((
                    Node {
                        display: Display::None,
                        width: percent(100),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4),
                        ..default()
                    },
                    BossRoot,
                ))
                .with_children(|b| {
                    b.spawn((label("BOSS", 18.0, Color::srgb(1.0, 0.7, 0.35)), BossName));
                    b.spawn((
                        Node {
                            width: percent(100),
                            height: px(14),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.85)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Node {
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.42, 0.2)),
                            BossFill,
                        ));
                    });
                });
            });

            root.spawn(Node {
                position_type: PositionType::Absolute,
                right: px(30),
                top: px(22),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(2),
                ..default()
            })
            .with_children(|c| {
                for pidx in 0..2 {
                    let accent = if pidx == 0 {
                        Color::srgb(0.35, 0.9, 1.0)
                    } else {
                        Color::srgb(1.0, 0.72, 0.28)
                    };
                    c.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::FlexEnd,
                            row_gap: px(2),
                            margin: UiRect::bottom(px(8)),
                            display: if pidx == 0 {
                                Display::Flex
                            } else {
                                Display::None
                            },
                            ..default()
                        },
                        PlayerPanel(pidx),
                    ))
                    .with_children(|panel| {
                        panel.spawn((
                            label(if pidx == 0 { "JOUEUR 1" } else { "JOUEUR 2" }, 22.0, accent),
                            HudHeader(pidx),
                        ));
                        panel
                            .spawn((
                                Node {
                                    width: px(230),
                                    height: px(15),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.9)),
                            ))
                            .with_children(|bar| {
                                bar.spawn((
                                    Node {
                                        width: percent(100),
                                        height: percent(100),
                                        ..default()
                                    },
                                    BackgroundColor(if pidx == 0 {
                                        Color::srgb(0.3, 0.82, 1.0)
                                    } else {
                                        Color::srgb(1.0, 0.7, 0.25)
                                    }),
                                    HudHullFill(pidx),
                                ));
                            });
                        panel.spawn((
                            label("COQUE 15 / 15 - VIES x3", 15.0, Color::WHITE),
                            HudHullText(pidx),
                        ));
                        panel.spawn((
                            label("CANON PULSE - NIV. 1", 16.0, accent),
                            HudWeaponText(pidx),
                        ));
                    });
                }
                c.spawn((label("", 14.0, Color::srgb(0.55, 0.65, 0.75)), FpsText));
                c.spawn((
                    label("", 14.0, Color::srgb(0.45, 0.55, 0.65)),
                    QualityText,
                ));
            });

            root.spawn((
                label(
                    "TIRER : TOUCHES CONFIGURABLES (C AU MENU)    ECHAP : PAUSE    F1 : QUALITE    F8 : CHEAT",
                    15.0,
                    Color::srgba(0.7, 0.8, 0.9, 0.65),
                ),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(30),
                    bottom: px(20),
                    ..default()
                },
            ));

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(18),
                    width: percent(64),
                    top: percent(21),
                    justify_content: JustifyContent::Center,
                    display: Display::None,
                    ..default()
                },
                ToastRoot,
            ))
            .with_children(|c| {
                c.spawn((label("", 32.0, Color::WHITE), ToastValue));
            });

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(0),
                    top: percent(29),
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10),
                    display: Display::None,
                    ..default()
                },
                IntroRoot,
            ))
            .with_children(|c| {
                c.spawn((label("CHAPITRE 1 / 10", 76.0, Color::WHITE), IntroBig));
                c.spawn((
                    label("ORBITAL DAWN", 30.0, Color::srgb(0.62, 0.9, 1.0)),
                    IntroSub,
                ));
            });
        });
}

pub fn tick_ui_timers(time: Res<Time>, mut notice: ResMut<Notice>, mut flash: ResMut<ScreenFlash>) {
    let dt = time.delta_secs();
    if notice.timer > 0.0 {
        notice.timer = (notice.timer - dt).max(0.0);
    }
    if flash.timer > 0.0 {
        flash.timer = (flash.timer - dt).max(0.0);
    }
}

pub fn update_score(run: Res<Run>, mut q: Query<&mut Text, With<ScoreValue>>) {
    if let Ok(mut t) = q.single_mut() {
        t.0 = format!("{:09}", run.score);
    }
}

pub fn update_combo(
    run: Res<Run>,
    mut text_q: Query<&mut Text, With<ComboValue>>,
    mut root_q: Query<&mut Node, With<ComboRoot>>,
) {
    if let Ok(mut root) = root_q.single_mut() {
        if run.combo >= 2 && run.combo_timer > 0.0 {
            root.display = Display::Flex;
            if let Ok(mut t) = text_q.single_mut() {
                t.0 = format!(
                    "COMBO x{}  (+{}%)",
                    run.combo,
                    ((run.combo_multiplier() - 1.0) * 100.0).round() as u32
                );
            }
        } else {
            root.display = Display::None;
        }
    }
}

pub fn update_player_panels(
    run: Res<Run>,
    mut panels: Query<(&PlayerPanel, &mut Node), Without<HudHullFill>>,
    mut fills: Query<(&HudHullFill, &mut Node, &mut BackgroundColor), Without<PlayerPanel>>,
    mut headers: Query<(&HudHeader, &mut Text), (Without<HudHullText>, Without<HudWeaponText>)>,
    mut hull_texts: Query<
        (&HudHullText, &mut Text, &mut TextColor),
        (Without<HudHeader>, Without<HudWeaponText>),
    >,
    mut weapon_texts: Query<
        (&HudWeaponText, &mut Text, &mut TextColor),
        (Without<HudHeader>, Without<HudHullText>),
    >,
) {
    for (panel, mut node) in &mut panels {
        node.display = if panel.0 < run.player_count {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (header, mut t) in &mut headers {
        let id = header.0;
        if id >= run.player_count {
            continue;
        }
        let pr = run.players[id];
        t.0 = if pr.out {
            format!("JOUEUR {} - HORS JEU", id + 1)
        } else {
            format!("JOUEUR {}", id + 1)
        };
    }
    for (fill, mut node, mut bg) in &mut fills {
        let id = fill.0;
        if id >= run.player_count {
            node.width = percent(0.0);
            continue;
        }
        let pr = run.players[id];
        let frac = if pr.out {
            0.0
        } else {
            (pr.hull / pr.max_hull).clamp(0.0, 1.0)
        };
        node.width = percent(frac * 100.0);
        bg.0 = if pr.out || pr.hull <= 5.0 {
            Color::srgb(1.0, 0.28, 0.24)
        } else if id == 0 {
            Color::srgb(0.3, 0.82, 1.0)
        } else {
            Color::srgb(1.0, 0.7, 0.25)
        };
    }
    for (ht, mut t, mut color) in &mut hull_texts {
        let id = ht.0;
        if id >= run.player_count {
            continue;
        }
        let pr = run.players[id];
        if pr.out {
            t.0 = "HORS JEU - VIES x0".to_string();
            color.0 = Color::srgb(1.0, 0.38, 0.34);
        } else {
            t.0 = format!(
                "COQUE {:.0} / {:.0} - VIES x{}",
                pr.hull, pr.max_hull, pr.lives
            );
            color.0 = if pr.hull <= 5.0 {
                Color::srgb(1.0, 0.45, 0.38)
            } else {
                Color::WHITE
            };
        }
    }
    for (wt, mut t, mut color) in &mut weapon_texts {
        let id = wt.0;
        if id >= run.player_count {
            continue;
        }
        if run.players[id].out {
            t.0 = "---".to_string();
            color.0 = Color::srgb(0.5, 0.55, 0.62);
        } else {
            let w = run.weapons[id];
            t.0 = format!("{} - NIV. {}", w.kind.name(), w.level);
            color.0 = w.kind.ui_color();
        }
    }
}

pub fn update_chapter_title(run: Res<Run>, mut q: Query<&mut Text, With<ChapterTitle>>) {
    if let Ok(mut t) = q.single_mut() {
        t.0 = format!(
            "CHAPITRE {} - {}",
            run.chapter + 1,
            CHAPTERS[run.chapter].name
        );
    }
}

pub fn update_boss_bar(
    run: Res<Run>,
    boss_q: Query<&Boss>,
    mut root_q: Query<&mut Node, (With<BossRoot>, Without<BossFill>)>,
    mut fill_q: Query<(&mut Node, &mut BackgroundColor), (With<BossFill>, Without<BossRoot>)>,
    mut name_q: Query<(&mut Text, &mut TextColor), With<BossName>>,
) {
    let boss = boss_q.single().ok();
    if let Ok(mut root) = root_q.single_mut() {
        match boss {
            Some(b) if matches!(run.phase, ChapterPhase::Boss) => {
                root.display = Display::Flex;
                if let Ok((mut fill, mut bg)) = fill_q.single_mut() {
                    let pct = (b.hp / b.max_hp).clamp(0.0, 1.0);
                    fill.width = percent(pct * 100.0);
                    bg.0 = match b.phase {
                        1 => Color::srgb(0.3, 0.72, 1.0),
                        2 => Color::srgb(1.0, 0.62, 0.2),
                        _ => Color::srgb(1.0, 0.25, 0.22),
                    };
                }
                if let Ok((mut name, mut color)) = name_q.single_mut() {
                    name.0 = format!(
                        "{} - PHASE {}",
                        crate::enemies::BOSS_NAMES[b.stage],
                        b.phase
                    );
                    color.0 = Color::srgb(1.0, 0.72, 0.35);
                }
            }
            _ => {
                root.display = Display::None;
            }
        }
    }
}

pub fn update_toast(
    notice: Res<Notice>,
    mut root_q: Query<&mut Node, (With<ToastRoot>, Without<IntroRoot>)>,
    mut text_q: Query<(&mut Text, &mut TextColor), With<ToastValue>>,
) {
    if let Ok(mut root) = root_q.single_mut() {
        if notice.timer > 0.0 && !notice.text.is_empty() {
            root.display = Display::Flex;
            if let Ok((mut t, mut c)) = text_q.single_mut() {
                t.0 = notice.text.clone();
                c.0 = notice.color;
            }
        } else {
            root.display = Display::None;
        }
    }
}

pub fn update_intro(
    run: Res<Run>,
    mut root_q: Query<&mut Node, (With<IntroRoot>, Without<ToastRoot>)>,
    mut big_q: Query<(&mut Text, &mut TextColor), (With<IntroBig>, Without<IntroSub>)>,
    mut sub_q: Query<(&mut Text, &mut TextColor), (With<IntroSub>, Without<IntroBig>)>,
) {
    let Ok(mut root) = root_q.single_mut() else {
        return;
    };
    match run.phase {
        ChapterPhase::Briefing(t) => {
            root.display = Display::Flex;
            if let Ok((mut t, mut c)) = big_q.single_mut() {
                t.0 = format!("CHAPITRE {} / {}", run.chapter + 1, CHAPTER_COUNT);
                let a = (t.0.len() as f32 * 0.0 + 1.0).min(1.0);
                c.0 = Color::srgba(
                    1.0,
                    1.0,
                    1.0,
                    a * (0.65 + 0.35 * (t.0.len() as f32 * 0.0 + 1.0)),
                );
            }
            if let Ok((mut t, mut c)) = sub_q.single_mut() {
                let cl = &CHAPTERS[run.chapter];
                t.0 = format!("{} - {}", cl.name, cl.subtitle);
                c.0 = Color::srgb(0.62, 0.9, 1.0);
                let _ = t;
            }
            let _ = t;
        }
        ChapterPhase::Cleared(_) => {
            root.display = Display::Flex;
            if let Ok((mut t, mut c)) = big_q.single_mut() {
                t.0 = "SECTEUR SECURISE".to_string();
                c.0 = Color::srgb(0.55, 1.0, 0.75);
            }
            if let Ok((mut t, mut c)) = sub_q.single_mut() {
                t.0 = "Bonus de chapitre credite - saut vers le secteur suivant".to_string();
                c.0 = Color::srgb(0.8, 0.92, 1.0);
            }
        }
        _ => {
            root.display = Display::None;
        }
    }
}

pub fn update_perf_text(
    perf: Res<PerfStats>,
    quality: Res<Quality>,
    rt: Res<RtEnabled>,
    args: Res<Args>,
    mut fps_q: Query<&mut Text, (With<FpsText>, Without<QualityText>)>,
    mut quality_q: Query<&mut Text, (With<QualityText>, Without<FpsText>)>,
) {
    if let Ok(mut t) = fps_q.single_mut() {
        t.0 = format!("{:.0} IPS  {:.1} ms", perf.fps, perf.frame_ms);
    }
    if let Ok(mut t) = quality_q.single_mut() {
        let rt_txt = if rt.0 { "RAY TRACING" } else { "RASTER" };
        let extra = if args.god {
            "  [CHEAT: INVINCIBLE]"
        } else {
            ""
        };
        t.0 = format!("QUALITE {} - {}{}", quality.level.label(), rt_txt, extra);
    }
}

pub fn update_flash(
    flash: Res<ScreenFlash>,
    mut q: Query<&mut BackgroundColor, With<FlashOverlay>>,
) {
    if let Ok(mut bg) = q.single_mut() {
        let c = flash.color;
        let a = flash.alpha();
        bg.0 = Color::srgba(
            match c {
                Color::Srgba(s) => s.red,
                _ => 1.0,
            },
            match c {
                Color::Srgba(s) => s.green,
                _ => 0.2,
            },
            match c {
                Color::Srgba(s) => s.blue,
                _ => 0.2,
            },
            a * match c {
                Color::Srgba(s) => s.alpha,
                _ => 1.0,
            },
        );
    }
}

// ---------------------------------------------------------------------------
// Overlays d'état
// ---------------------------------------------------------------------------

pub fn cleanup_overlays(mut commands: Commands, q: Query<Entity, With<OverlayRoot>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

fn overlay_text(c: &mut ChildSpawnerCommands, text: impl Into<String>, size: f32, color: Color) {
    c.spawn(label(&text.into(), size, color));
}

pub fn spawn_pause_overlay(
    mut commands: Commands,
    run: Res<Run>,
    quality: Res<Quality>,
    rt: Res<RtEnabled>,
) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.02, 0.05, 0.72)),
            OverlayRoot,
        ))
        .with_children(|c| {
            overlay_text(c, "PAUSE", 84.0, Color::WHITE);
            overlay_text(
                c,
                format!("Chapitre {} - Score {}", run.chapter + 1, run.score),
                24.0,
                Color::srgb(0.65, 0.85, 1.0),
            );
            for i in 0..run.player_count {
                let pr = run.players[i];
                let line = if pr.out {
                    format!("J{} : HORS JEU", i + 1)
                } else {
                    format!(
                        "J{} : COQUE {:.0}/{:.0} - VIES x{}",
                        i + 1,
                        pr.hull,
                        pr.max_hull,
                        pr.lives
                    )
                };
                overlay_text(
                    c,
                    line,
                    if run.player_count > 1 { 20.0 } else { 18.0 },
                    if i == 0 {
                        Color::srgb(0.55, 0.9, 1.0)
                    } else {
                        Color::srgb(1.0, 0.78, 0.35)
                    },
                );
            }
            overlay_text(
                c,
                "ECHAP / P - REPRENDRE",
                26.0,
                Color::srgb(0.4, 1.0, 0.75),
            );
            overlay_text(
                c,
                "M - RETOUR AU MENU PRINCIPAL",
                22.0,
                Color::srgb(0.85, 0.9, 1.0),
            );
            overlay_text(
                c,
                format!(
                    "F1 - QUALITE ({})    RAY TRACING : {}",
                    quality.level.label(),
                    if rt.0 { "ACTIF" } else { "INACTIF" }
                ),
                18.0,
                Color::srgb(0.6, 0.68, 0.8),
            );
        });
}

pub fn spawn_gameover_overlay(mut commands: Commands, run: Res<Run>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.0, 0.01, 0.72)),
            OverlayRoot,
        ))
        .with_children(|c| {
            overlay_text(c, "GAME OVER", 88.0, Color::srgb(1.0, 0.32, 0.3));
            overlay_text(
                c,
                format!(
                    "Chapitre {} - Score {} - {} ennemis detruits",
                    run.chapter + 1,
                    run.score,
                    run.kills
                ),
                24.0,
                Color::srgb(0.9, 0.9, 1.0),
            );
            overlay_text(c, "ENTREE - REESSAYER", 26.0, Color::srgb(0.5, 0.95, 1.0));
            overlay_text(
                c,
                "ECHAP - MENU PRINCIPAL",
                20.0,
                Color::srgb(0.75, 0.82, 0.92),
            );
        });
}

pub fn spawn_victory_overlay(mut commands: Commands, run: Res<Run>) {
    let rank = if run.score >= 350_000 {
        "S"
    } else if run.score >= 220_000 {
        "A"
    } else if run.score >= 120_000 {
        "B"
    } else {
        "C"
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(8),
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.03, 0.08, 0.74)),
            OverlayRoot,
        ))
        .with_children(|c| {
            overlay_text(c, "MISSION ACCOMPLIE", 76.0, Color::srgb(1.0, 0.85, 0.35));
            overlay_text(
                c,
                "Les trois secteurs sont liberes.",
                26.0,
                Color::srgb(0.7, 0.92, 1.0),
            );
            overlay_text(c, format!("RANG  {rank}"), 54.0, Color::srgb(0.5, 1.0, 0.8));
            overlay_text(
                c,
                format!(
                    "SCORE {}  -  {} ennemis detruits  -  {:02}:{:02} de vol",
                    run.score,
                    run.kills,
                    (run.play_time / 60.0) as u32,
                    (run.play_time % 60.0) as u32
                ),
                24.0,
                Color::WHITE,
            );
            overlay_text(c, "ENTREE - REJOUER", 26.0, Color::srgb(0.5, 0.95, 1.0));
            overlay_text(
                c,
                "ECHAP - MENU PRINCIPAL",
                20.0,
                Color::srgb(0.75, 0.82, 0.92),
            );
        });
}

#[allow(dead_code)]
pub fn unused_quality(level: QualityLevel) -> &'static str {
    level.label()
}
