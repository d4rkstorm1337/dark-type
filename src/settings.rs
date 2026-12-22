use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerAction {
    Up,
    Down,
    Left,
    Right,
    Fire,
}

pub const ACTIONS: [PlayerAction; 5] = [
    PlayerAction::Up,
    PlayerAction::Down,
    PlayerAction::Left,
    PlayerAction::Right,
    PlayerAction::Fire,
];

impl PlayerAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Up => "HAUT",
            Self::Down => "BAS",
            Self::Left => "GAUCHE",
            Self::Right => "DROITE",
            Self::Fire => "TIR",
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::Up => 0,
            Self::Down => 1,
            Self::Left => 2,
            Self::Right => 3,
            Self::Fire => 4,
        }
    }
    pub fn from_index(i: usize) -> Self {
        match i {
            0 => Self::Up,
            1 => Self::Down,
            2 => Self::Left,
            3 => Self::Right,
            _ => Self::Fire,
        }
    }
}

pub const DEFAULT_BINDINGS: [[KeyCode; 5]; 2] = [
    [
        KeyCode::KeyW,
        KeyCode::KeyS,
        KeyCode::KeyA,
        KeyCode::KeyD,
        KeyCode::Space,
    ],
    [
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::KeyM,
    ],
];

#[derive(Resource, Clone, Debug)]
pub struct Settings {
    pub players: usize,
    pub bindings: [[KeyCode; 5]; 2],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            players: 1,
            bindings: DEFAULT_BINDINGS,
        }
    }
}

impl Settings {
    pub fn key(&self, player: usize, action: PlayerAction) -> KeyCode {
        self.bindings[player.min(1)][action.index()]
    }

    pub fn find_binding(
        &self,
        key: KeyCode,
        exclude_player: usize,
        exclude_action: usize,
    ) -> Option<(usize, PlayerAction)> {
        for p in 0..2 {
            for a in 0..5 {
                if p == exclude_player && a == exclude_action {
                    continue;
                }
                if self.bindings[p][a] == key {
                    return Some((p, PlayerAction::from_index(a)));
                }
            }
        }
        None
    }

    pub fn reset_defaults(&mut self) {
        self.bindings = DEFAULT_BINDINGS;
    }

    pub fn config_path() -> PathBuf {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("controls.cfg")
    }

    pub fn load() -> Self {
        let mut s = Settings::default();
        let Ok(text) = fs::read_to_string(Self::config_path()) else {
            return s;
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let k = k.trim();
            let v = v.trim();
            if k == "players" {
                if let Ok(n) = v.parse::<usize>() {
                    s.players = if n >= 2 { 2 } else { 1 };
                }
                continue;
            }
            // format simple : p<1|2>_<action>=<token>  ex: p1_up=KeyW
            let p = if k.starts_with("p1_") {
                0
            } else if k.starts_with("p2_") {
                1
            } else {
                continue;
            };
            let action = &k[3..];
            let idx = match action {
                "up" => 0,
                "down" => 1,
                "left" => 2,
                "right" => 3,
                "fire" => 4,
                _ => continue,
            };
            if let Some(code) = key_from_token(v) {
                s.bindings[p][idx] = code;
            }
        }
        s.players = s.players.clamp(1, 2);
        s
    }

    pub fn save(&self) {
        let mut out = String::new();
        out.push_str("# VOID LANCE - configuration des touches\n");
        out.push_str(&format!("players={}\n", self.players));
        let names = ["up", "down", "left", "right", "fire"];
        for p in 0..2 {
            for a in 0..5 {
                out.push_str(&format!(
                    "p{}_{}={}\n",
                    p + 1,
                    names[a],
                    key_token(self.bindings[p][a])
                ));
            }
        }
        let _ = fs::write(Self::config_path(), out);
    }
}

pub fn key_token(k: KeyCode) -> String {
    format!("{:?}", k)
}

pub fn key_from_token(t: &str) -> Option<KeyCode> {
    Some(match t {
        "KeyA" => KeyCode::KeyA,
        "KeyB" => KeyCode::KeyB,
        "KeyC" => KeyCode::KeyC,
        "KeyD" => KeyCode::KeyD,
        "KeyE" => KeyCode::KeyE,
        "KeyF" => KeyCode::KeyF,
        "KeyG" => KeyCode::KeyG,
        "KeyH" => KeyCode::KeyH,
        "KeyI" => KeyCode::KeyI,
        "KeyJ" => KeyCode::KeyJ,
        "KeyK" => KeyCode::KeyK,
        "KeyL" => KeyCode::KeyL,
        "KeyM" => KeyCode::KeyM,
        "KeyN" => KeyCode::KeyN,
        "KeyO" => KeyCode::KeyO,
        "KeyP" => KeyCode::KeyP,
        "KeyQ" => KeyCode::KeyQ,
        "KeyR" => KeyCode::KeyR,
        "KeyS" => KeyCode::KeyS,
        "KeyT" => KeyCode::KeyT,
        "KeyU" => KeyCode::KeyU,
        "KeyV" => KeyCode::KeyV,
        "KeyW" => KeyCode::KeyW,
        "KeyX" => KeyCode::KeyX,
        "KeyY" => KeyCode::KeyY,
        "KeyZ" => KeyCode::KeyZ,
        "Digit0" => KeyCode::Digit0,
        "Digit1" => KeyCode::Digit1,
        "Digit2" => KeyCode::Digit2,
        "Digit3" => KeyCode::Digit3,
        "Digit4" => KeyCode::Digit4,
        "Digit5" => KeyCode::Digit5,
        "Digit6" => KeyCode::Digit6,
        "Digit7" => KeyCode::Digit7,
        "Digit8" => KeyCode::Digit8,
        "Digit9" => KeyCode::Digit9,
        "F1" => KeyCode::F1,
        "F2" => KeyCode::F2,
        "F3" => KeyCode::F3,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "F9" => KeyCode::F9,
        "F10" => KeyCode::F10,
        "F11" => KeyCode::F11,
        "F12" => KeyCode::F12,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        "Space" => KeyCode::Space,
        "Enter" => KeyCode::Enter,
        "NumpadEnter" => KeyCode::NumpadEnter,
        "Tab" => KeyCode::Tab,
        "Backspace" => KeyCode::Backspace,
        "Escape" => KeyCode::Escape,
        "ShiftLeft" => KeyCode::ShiftLeft,
        "ShiftRight" => KeyCode::ShiftRight,
        "ControlLeft" => KeyCode::ControlLeft,
        "ControlRight" => KeyCode::ControlRight,
        "AltLeft" => KeyCode::AltLeft,
        "AltRight" => KeyCode::AltRight,
        "SuperLeft" => KeyCode::SuperLeft,
        "SuperRight" => KeyCode::SuperRight,
        "Insert" => KeyCode::Insert,
        "Delete" => KeyCode::Delete,
        "Home" => KeyCode::Home,
        "End" => KeyCode::End,
        "PageUp" => KeyCode::PageUp,
        "PageDown" => KeyCode::PageDown,
        "Minus" => KeyCode::Minus,
        "Equal" => KeyCode::Equal,
        "BracketLeft" => KeyCode::BracketLeft,
        "BracketRight" => KeyCode::BracketRight,
        "Backslash" => KeyCode::Backslash,
        "Semicolon" => KeyCode::Semicolon,
        "Quote" => KeyCode::Quote,
        "Backquote" => KeyCode::Backquote,
        "Comma" => KeyCode::Comma,
        "Period" => KeyCode::Period,
        "Slash" => KeyCode::Slash,
        "Numpad0" => KeyCode::Numpad0,
        "Numpad1" => KeyCode::Numpad1,
        "Numpad2" => KeyCode::Numpad2,
        "Numpad3" => KeyCode::Numpad3,
        "Numpad4" => KeyCode::Numpad4,
        "Numpad5" => KeyCode::Numpad5,
        "Numpad6" => KeyCode::Numpad6,
        "Numpad7" => KeyCode::Numpad7,
        "Numpad8" => KeyCode::Numpad8,
        "Numpad9" => KeyCode::Numpad9,
        "NumpadAdd" => KeyCode::NumpadAdd,
        "NumpadSubtract" => KeyCode::NumpadSubtract,
        "NumpadMultiply" => KeyCode::NumpadMultiply,
        "NumpadDivide" => KeyCode::NumpadDivide,
        "NumpadDecimal" => KeyCode::NumpadDecimal,
        _ => return None,
    })
}

pub fn key_label(k: KeyCode) -> String {
    match k {
        KeyCode::Space => "ESPACE".into(),
        KeyCode::Enter => "ENTREE".into(),
        KeyCode::NumpadEnter => "ENTREE PAVNUM".into(),
        KeyCode::Escape => "ECHAP".into(),
        KeyCode::Tab => "TAB".into(),
        KeyCode::ArrowUp => "FLECHE HAUT".into(),
        KeyCode::ArrowDown => "FLECHE BAS".into(),
        KeyCode::ArrowLeft => "FLECHE GAUCHE".into(),
        KeyCode::ArrowRight => "FLECHE DROITE".into(),
        KeyCode::ShiftLeft => "MAJ GAUCHE".into(),
        KeyCode::ShiftRight => "MAJ DROITE".into(),
        KeyCode::ControlLeft => "CTRL GAUCHE".into(),
        KeyCode::ControlRight => "CTRL DROITE".into(),
        KeyCode::AltLeft => "ALT GAUCHE".into(),
        KeyCode::AltRight => "ALT DROITE".into(),
        KeyCode::KeyW => "W (Z sur AZERTY)".into(),
        KeyCode::KeyA => "A (Q sur AZERTY)".into(),
        KeyCode::Semicolon => "POINT-VIRGULE".into(),
        KeyCode::Comma => "VIRGULE".into(),
        KeyCode::Period => "POINT".into(),
        KeyCode::Slash => "SLASH".into(),
        other => {
            let t = format!("{:?}", other);
            if let Some(c) = t.strip_prefix("Key").and_then(|s| s.chars().next()) {
                c.to_string()
            } else if let Some(c) = t.strip_prefix("Digit").and_then(|s| s.chars().next()) {
                c.to_string()
            } else if let Some(c) = t.strip_prefix("Numpad") {
                format!("PAVNUM {}", c)
            } else {
                t
            }
        }
    }
}

/// Libellé compact pour l'écran de menu / HUD.
#[allow(dead_code)]
pub fn key_short(k: KeyCode) -> String {
    match k {
        KeyCode::Space => "ESPACE".into(),
        KeyCode::ArrowUp => "HAUT".into(),
        KeyCode::ArrowDown => "BAS".into(),
        KeyCode::ArrowLeft => "GAUCHE".into(),
        KeyCode::ArrowRight => "DROITE".into(),
        KeyCode::KeyW => "W(Z)".into(),
        KeyCode::KeyA => "A(Q)".into(),
        KeyCode::ShiftLeft => "MAJ-G".into(),
        KeyCode::ShiftRight => "MAJ-D".into(),
        KeyCode::ControlLeft => "CTRL-G".into(),
        KeyCode::ControlRight => "CTRL-D".into(),
        other => {
            let t = format!("{:?}", other);
            if let Some(c) = t.strip_prefix("Key").and_then(|s| s.chars().next()) {
                c.to_string()
            } else if let Some(c) = t.strip_prefix("Digit").and_then(|s| s.chars().next()) {
                c.to_string()
            } else {
                key_label(other)
            }
        }
    }
}
