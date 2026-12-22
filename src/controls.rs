use bevy::{prelude::*, text::FontSize};

use crate::{
    core::{GameState, OverlayRoot},
    settings::{ACTIONS, PlayerAction, Settings, key_label},
};

const ROW_COUNT: usize = 11; // 0 = joueurs, 1..=5 P1, 6..=10 P2

#[derive(Resource, Default)]
pub struct ControlsEdit {
    pub selected: usize,
    pub capturing: bool,
    pub message: String,
}

#[derive(Component)]
pub struct ControlsText;

fn row_action(row: usize) -> Option<(usize, usize)> {
    if row == 0 {
        None
    } else {
        let r = row - 1;
        Some((r / 5, r % 5))
    }
}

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

pub fn spawn_controls_ui(
    mut commands: Commands,
    settings: Res<Settings>,
    mut edit: ResMut<ControlsEdit>,
) {
    *edit = ControlsEdit::default();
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
            BackgroundColor(Color::srgba(0.008, 0.015, 0.035, 0.96)),
            OverlayRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: px(1000),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(14),
                    padding: UiRect::all(px(26)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.05, 0.1, 0.92)),
            ))
            .with_children(|panel| {
                panel.spawn(label(
                    "CONFIGURATION DES TOUCHES",
                    44.0,
                    Color::srgb(0.7, 0.94, 1.0),
                ));
                panel.spawn((
                    label("", 23.0, Color::srgb(0.92, 0.95, 1.0)),
                    ControlsText,
                ));
                panel.spawn(label(
                    "FLECHES HAUT/BAS : naviguer   -   ENTREE/ESPACE : modifier   -   GAUCHE/DROITE : nombre de joueurs",
                    16.0,
                    Color::srgb(0.6, 0.72, 0.86),
                ));
                panel.spawn(label(
                    "R : restaurer les touches par defaut   -   ECHAP : sauvegarder et retour au menu",
                    16.0,
                    Color::srgb(0.6, 0.72, 0.86),
                ));
                panel.spawn(label(
                    "Touches physiques : sur AZERTY, W/A/S/D correspondent aux touches Z/Q/S/D.",
                    15.0,
                    Color::srgb(0.48, 0.58, 0.72),
                ));
            });
        });
    let _ = settings;
}

fn build_text(settings: &Settings, edit: &ControlsEdit) -> String {
    let mut lines: Vec<String> = Vec::new();
    let cursor = |row: usize| if edit.selected == row { ">" } else { " " };

    let mode = if settings.players >= 2 {
        "2 JOUEURS  (cooperative)"
    } else {
        "1 JOUEUR"
    };
    lines.push(format!("{} JOUEURS ............ < {} >", cursor(0), mode));
    lines.push(String::new());

    for player in 0..2 {
        lines.push(format!(
            "  JOUEUR {} {}",
            player + 1,
            if player == 1 && settings.players < 2 {
                "(desactive - passez a 2 JOUEURS)"
            } else {
                ""
            }
        ));
        for (a, action) in ACTIONS.iter().enumerate() {
            let row = 1 + player * 5 + a;
            let value = if edit.capturing && edit.selected == row {
                "[ APPUYEZ SUR UNE TOUCHE... ]".to_string()
            } else {
                key_label(settings.bindings[player][a])
            };
            lines.push(format!(
                "{}   P{} {:<7} ............ {}",
                cursor(row),
                player + 1,
                action.label(),
                value
            ));
        }
        lines.push(String::new());
    }
    if !edit.message.is_empty() {
        lines.push(format!("  {}", edit.message));
    }
    lines.join("\n")
}

pub fn controls_update_text(
    settings: Res<Settings>,
    edit: Res<ControlsEdit>,
    mut q: Query<&mut Text, With<ControlsText>>,
) {
    if let Ok(mut text) = q.single_mut() {
        text.0 = build_text(&settings, &edit);
    }
}

pub fn controls_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<Settings>,
    mut edit: ResMut<ControlsEdit>,
    mut next: ResMut<NextState<GameState>>,
) {
    if edit.capturing {
        for key in keys.get_just_pressed() {
            let key = *key;
            if key == KeyCode::Escape {
                edit.capturing = false;
                edit.message = "Modification annulee.".to_string();
                return;
            }
            if matches!(key, KeyCode::F1 | KeyCode::F8) {
                edit.message = "Touche reservee (F1/F8/ECHAP).".to_string();
                return;
            }
            let Some((player, action_idx)) = row_action(edit.selected) else {
                edit.capturing = false;
                return;
            };
            if let Some((op, oa)) = settings.find_binding(key, player, action_idx) {
                edit.message = format!("Touche deja utilisee par P{} - {}.", op + 1, oa.label());
                return;
            }
            settings.bindings[player][action_idx] = key;
            settings.save();
            edit.capturing = false;
            edit.message = format!(
                "P{} {} assigne a {}.",
                player + 1,
                PlayerAction::from_index(action_idx).label(),
                key_label(key)
            );
            return;
        }
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        settings.save();
        next.set(GameState::Menu);
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        settings.reset_defaults();
        settings.save();
        edit.message = "Touches par defaut restaurees.".to_string();
    }
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::PageUp) {
        edit.selected = (edit.selected + ROW_COUNT - 1) % ROW_COUNT;
    }
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::PageDown) {
        edit.selected = (edit.selected + 1) % ROW_COUNT;
    }
    if edit.selected == 0 {
        if keys.just_pressed(KeyCode::ArrowLeft)
            || keys.just_pressed(KeyCode::ArrowRight)
            || keys.just_pressed(KeyCode::Enter)
            || keys.just_pressed(KeyCode::NumpadEnter)
            || keys.just_pressed(KeyCode::Space)
        {
            settings.players = if settings.players >= 2 { 1 } else { 2 };
            settings.save();
            edit.message = if settings.players >= 2 {
                "Mode 2 JOUEURS active.".to_string()
            } else {
                "Mode 1 JOUEUR active.".to_string()
            };
        }
    } else if keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::NumpadEnter)
        || keys.just_pressed(KeyCode::Space)
    {
        edit.capturing = true;
        edit.message = "Appuyez sur la touche a assigner (ECHAP pour annuler).".to_string();
    }
}
