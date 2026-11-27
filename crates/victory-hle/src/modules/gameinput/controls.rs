//! Dynamic, customizable control mapping for Victory PC controls.
//! Reads bindings from `victory-controls.ini` on startup and reloads
//! automatically whenever the file is edited and saved.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, RIGHT, RIGHT_SHOULDER, RIGHT_STICK, UP,
    VIEW, X, Y,
};

#[derive(Clone, Debug, PartialEq)]
pub struct ControlsConfig {
    // --- On-Foot Mode ---
    pub move_forward: u8,
    pub move_backward: u8,
    pub move_left: u8,
    pub move_right: u8,
    pub sprint: u8,
    pub sprint_button: u32,
    pub jump: u8,
    pub jump_button: u32,
    pub crouch: u8,
    pub crouch_button: u32,
    pub enter_vehicle: u8,
    pub reload: u8,
    pub cover: u8,
    pub action: u8,
    pub weapon_wheel: u8,
    pub look_behind: u8,
    pub change_camera: u8,
    pub pause_menu: u8,
    pub accept: u8,
    pub cancel: u8,
    pub aim: u8,
    pub fire: u8,
    pub dpad_up: u8,
    pub dpad_down: u8,
    pub dpad_left: u8,
    pub dpad_right: u8,

    // --- Driving Mode ---
    pub drive_accelerate: u8,
    pub drive_brake: u8,
    pub drive_steer_left: u8,
    pub drive_steer_right: u8,
    pub drive_handbrake: u8,
    pub drive_exit_vehicle: u8,
    pub drive_horn: u8,
    pub drive_radio: u8,
    pub drive_pitch_up: u8,
    pub drive_pitch_down: u8,
    pub drive_look_behind: u8,
    pub drive_aim: u8,
    pub drive_fire: u8,

    // --- General Options ---
    pub mouse_sens: f32,
    pub auto_drive_toggle: bool,
}

impl Default for ControlsConfig {
    fn default() -> Self {
        Self {
            // On-Foot:
            move_forward: b'W',
            move_backward: b'S',
            move_left: b'A',
            move_right: b'D',
            sprint: 0xA0,        // Left Shift
            sprint_button: A,    // In GTA console layout, A is Sprint (Hold/Tap A to sprint)!
            jump: 0x20,          // Space
            jump_button: X,      // In GTA console layout, X is Jump / Climb / Vault!
            crouch: 0xA2,        // Left Ctrl
            crouch_button: LEFT_STICK, // In GTA console layout, L3 is Stealth / Crouch!
            enter_vehicle: b'F', // F -> Y
            reload: b'R',        // R -> B (Reload / Melee)
            cover: b'Q',         // Q -> RB (Take Cover)
            action: b'E',        // E -> D-Pad Right / Context
            weapon_wheel: 0x09,  // Tab -> LB (Weapon Wheel)
            look_behind: 0x04,   // Middle Mouse (MMB) / C -> R3 (Look Behind)
            change_camera: b'V', // V -> VIEW
            pause_menu: 0x1B,    // Esc -> MENU
            accept: 0x0D,        // Enter -> A
            cancel: 0x08,        // Backspace -> B
            aim: 0x02,           // RMB or Z -> LT (Aim)
            fire: 0x01,          // LMB or C -> RT (Fire / Punch)
            dpad_up: 0x26,       // Arrow Up (Phone)
            dpad_down: 0x28,     // Arrow Down (Radar)
            dpad_left: 0x25,     // Arrow Left
            dpad_right: 0x27,    // Arrow Right

            // Driving:
            drive_accelerate: b'W', // W -> Gas (RT)
            drive_brake: b'S',      // S -> Brake / Reverse (LT)
            drive_steer_left: b'A', // A -> Steer Left
            drive_steer_right: b'D',// D -> Steer Right
            drive_handbrake: 0x20,  // Space -> Handbrake (RB)
            drive_exit_vehicle: b'F',// F -> Exit (Y)
            drive_horn: b'E',       // E -> Horn (L3)
            drive_radio: 0x09,      // Tab -> Radio (LB)
            drive_pitch_up: 0xA0,   // Shift -> Pitch Forward (Stick Y+)
            drive_pitch_down: 0xA2, // Ctrl -> Pitch Backward (Stick Y-)
            drive_look_behind: 0x04,// MMB / C -> Look Behind (R3)
            drive_aim: 0x02,        // RMB -> Aim driveby (LT)
            drive_fire: 0x01,       // LMB -> Fire driveby (LB)

            // General:
            mouse_sens: 16.0,
            auto_drive_toggle: false, // Default false: Caps Lock toggle is used, eliminating accidental F desyncs!
        }
    }
}

pub fn parse_vk(s: &str) -> Option<u8> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    match s.to_ascii_uppercase().as_str() {
        "SPACE" => Some(0x20),
        "SHIFT" | "LSHIFT" => Some(0xA0),
        "RSHIFT" => Some(0xA1),
        "CTRL" | "LCTRL" => Some(0xA2),
        "RCTRL" => Some(0xA3),
        "ALT" | "LALT" => Some(0xA4),
        "RALT" => Some(0xA5),
        "TAB" => Some(0x09),
        "ESC" | "ESCAPE" => Some(0x1B),
        "ENTER" | "RETURN" => Some(0x0D),
        "BACK" | "BACKSPACE" => Some(0x08),
        "CAPS" | "CAPSLOCK" => Some(0x14),
        "UP" => Some(0x26),
        "DOWN" => Some(0x28),
        "LEFT" => Some(0x25),
        "RIGHT" => Some(0x27),
        "LMB" | "MOUSE1" | "LEFTCLICK" => Some(0x01),
        "RMB" | "MOUSE2" | "RIGHTCLICK" => Some(0x02),
        "MMB" | "MOUSE3" | "MIDDLECLICK" => Some(0x04),
        "MOUSE4" | "XBUTTON1" => Some(0x05),
        "MOUSE5" | "XBUTTON2" => Some(0x06),
        "F1" => Some(0x70),
        "F2" => Some(0x71),
        "F3" => Some(0x72),
        "F4" => Some(0x73),
        "F5" => Some(0x74),
        "F6" => Some(0x75),
        "F7" => Some(0x76),
        "F8" => Some(0x77),
        "F9" => Some(0x78),
        "F10" => Some(0x79),
        "F11" => Some(0x7A),
        "F12" => Some(0x7B),
        k if k.len() == 1 => {
            let b = k.as_bytes()[0];
            if b.is_ascii_alphanumeric() {
                Some(b.to_ascii_uppercase())
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn parse_button(s: &str) -> Option<u32> {
    match s.trim().to_ascii_uppercase().as_str() {
        "A" => Some(A),
        "B" => Some(B),
        "X" => Some(X),
        "Y" => Some(Y),
        "LB" | "LEFTSHOULDER" => Some(LEFT_SHOULDER),
        "RB" | "RIGHTSHOULDER" => Some(RIGHT_SHOULDER),
        "L3" | "LEFTSTICK" => Some(LEFT_STICK),
        "R3" | "RIGHTSTICK" => Some(RIGHT_STICK),
        "VIEW" | "SELECT" | "BACK" => Some(VIEW),
        "MENU" | "START" => Some(MENU),
        "UP" | "DPADUP" => Some(UP),
        "DOWN" | "DPADDOWN" => Some(DOWN),
        "LEFT" | "DPADLEFT" => Some(LEFT),
        "RIGHT" | "DPADRIGHT" => Some(RIGHT),
        "NONE" => Some(0),
        _ => None,
    }
}

fn find_ini_path() -> Option<PathBuf> {
    if let Some(custom) = std::env::var_os("VICTORY_CONTROLS_FILE") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return Some(p);
        }
    }
    let local = Path::new("victory-controls.ini");
    if local.exists() {
        return Some(local.to_path_buf());
    }
    let standard = Path::new("D:\\gta\\Victory-Fusion-4070\\victory-controls.ini");
    if standard.exists() {
        return Some(standard.to_path_buf());
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let p = parent.join("victory-controls.ini");
            if p.exists() {
                return Some(p);
            }
            if let Some(grandparent) = parent.parent() {
                let p = grandparent.join("victory-controls.ini");
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    None
}

impl ControlsConfig {
    pub fn load_from_ini(content: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') || line.starts_with('[') {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim().to_ascii_lowercase();
            let val = val.trim();
            match key.as_str() {
                "move_forward" => if let Some(vk) = parse_vk(val) { cfg.move_forward = vk; },
                "move_backward" => if let Some(vk) = parse_vk(val) { cfg.move_backward = vk; },
                "move_left" => if let Some(vk) = parse_vk(val) { cfg.move_left = vk; },
                "move_right" => if let Some(vk) = parse_vk(val) { cfg.move_right = vk; },
                "sprint" => if let Some(vk) = parse_vk(val) { cfg.sprint = vk; },
                "sprint_button" => if let Some(btn) = parse_button(val) { cfg.sprint_button = btn; },
                "jump" => if let Some(vk) = parse_vk(val) { cfg.jump = vk; },
                "jump_button" => if let Some(btn) = parse_button(val) { cfg.jump_button = btn; },
                "crouch" => if let Some(vk) = parse_vk(val) { cfg.crouch = vk; },
                "crouch_button" => if let Some(btn) = parse_button(val) { cfg.crouch_button = btn; },
                "enter_vehicle" => if let Some(vk) = parse_vk(val) { cfg.enter_vehicle = vk; },
                "reload" => if let Some(vk) = parse_vk(val) { cfg.reload = vk; },
                "cover" => if let Some(vk) = parse_vk(val) { cfg.cover = vk; },
                "action" => if let Some(vk) = parse_vk(val) { cfg.action = vk; },
                "weapon_wheel" => if let Some(vk) = parse_vk(val) { cfg.weapon_wheel = vk; },
                "look_behind" => if let Some(vk) = parse_vk(val) { cfg.look_behind = vk; },
                "change_camera" => if let Some(vk) = parse_vk(val) { cfg.change_camera = vk; },
                "pause_menu" => if let Some(vk) = parse_vk(val) { cfg.pause_menu = vk; },
                "accept" => if let Some(vk) = parse_vk(val) { cfg.accept = vk; },
                "cancel" => if let Some(vk) = parse_vk(val) { cfg.cancel = vk; },
                "aim" => if let Some(vk) = parse_vk(val) { cfg.aim = vk; },
                "fire" => if let Some(vk) = parse_vk(val) { cfg.fire = vk; },
                "dpad_up" => if let Some(vk) = parse_vk(val) { cfg.dpad_up = vk; },
                "dpad_down" => if let Some(vk) = parse_vk(val) { cfg.dpad_down = vk; },
                "dpad_left" => if let Some(vk) = parse_vk(val) { cfg.dpad_left = vk; },
                "dpad_right" => if let Some(vk) = parse_vk(val) { cfg.dpad_right = vk; },

                "drive_accelerate" => if let Some(vk) = parse_vk(val) { cfg.drive_accelerate = vk; },
                "drive_brake" => if let Some(vk) = parse_vk(val) { cfg.drive_brake = vk; },
                "drive_steer_left" => if let Some(vk) = parse_vk(val) { cfg.drive_steer_left = vk; },
                "drive_steer_right" => if let Some(vk) = parse_vk(val) { cfg.drive_steer_right = vk; },
                "drive_handbrake" => if let Some(vk) = parse_vk(val) { cfg.drive_handbrake = vk; },
                "drive_exit_vehicle" => if let Some(vk) = parse_vk(val) { cfg.drive_exit_vehicle = vk; },
                "drive_horn" => if let Some(vk) = parse_vk(val) { cfg.drive_horn = vk; },
                "drive_radio" => if let Some(vk) = parse_vk(val) { cfg.drive_radio = vk; },
                "drive_pitch_up" => if let Some(vk) = parse_vk(val) { cfg.drive_pitch_up = vk; },
                "drive_pitch_down" => if let Some(vk) = parse_vk(val) { cfg.drive_pitch_down = vk; },
                "drive_look_behind" => if let Some(vk) = parse_vk(val) { cfg.drive_look_behind = vk; },
                "drive_aim" => if let Some(vk) = parse_vk(val) { cfg.drive_aim = vk; },
                "drive_fire" => if let Some(vk) = parse_vk(val) { cfg.drive_fire = vk; },

                "mouse_sens" => if let Ok(s) = val.parse::<f32>() { cfg.mouse_sens = s.clamp(1.0, 100.0); },
                "auto_drive_toggle" => cfg.auto_drive_toggle = val != "0" && val.to_ascii_lowercase() != "false",
                _ => {}
            }
        }
        cfg
    }
}

struct Cache {
    last_check: Instant,
    last_modified: Option<SystemTime>,
    config: ControlsConfig,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

pub fn get() -> ControlsConfig {
    let now = Instant::now();
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(cache) = guard.as_mut() {
        if now.duration_since(cache.last_check) < Duration::from_millis(500) {
            return cache.config.clone();
        }
        cache.last_check = now;
        if let Some(path) = find_ini_path() {
            if let Ok(meta) = fs::metadata(&path) {
                if let Ok(mtime) = meta.modified() {
                    if cache.last_modified != Some(mtime) {
                        if let Ok(content) = fs::read_to_string(&path) {
                            cache.config = ControlsConfig::load_from_ini(&content);
                            cache.last_modified = Some(mtime);
                            tracing::info!(path = %path.display(), "Reloaded custom control bindings from victory-controls.ini");
                        }
                    }
                }
            }
        }
        return cache.config.clone();
    }

    let mut config = ControlsConfig::default();
    let mut last_modified = None;
    if let Some(path) = find_ini_path() {
        if let Ok(meta) = fs::metadata(&path) {
            last_modified = meta.modified().ok();
        }
        if let Ok(content) = fs::read_to_string(&path) {
            config = ControlsConfig::load_from_ini(&content);
            tracing::info!(path = %path.display(), "Loaded control bindings from victory-controls.ini");
        }
    }
    *guard = Some(Cache {
        last_check: now,
        last_modified,
        config: config.clone(),
    });
    config
}
