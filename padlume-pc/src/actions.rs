use crate::layout::WidgetConfig;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::process::Command;

pub fn execute_widget_action(widget: &WidgetConfig) {
    match widget.widget_type.as_str() {
        "shortcut_app" => {
            if let Some(path) = widget.config.get("path").and_then(|v| v.as_str()) {
                if !path.trim().is_empty() {
                    launch_app(path.trim());
                }
            }
        }
        "hotkey" => {
            if let Some(keys) = widget.config.get("keys").and_then(|v| v.as_str()) {
                if !keys.trim().is_empty() {
                    send_hotkey(keys.trim());
                }
            }
        }
        "audio_switch" => {
            if let Some(device) = widget.config.get("device").and_then(|v| v.as_str()) {
                if !device.trim().is_empty() {
                    switch_audio_device(device.trim());
                }
            }
        }
        "audio_mute" => {
            let _ = crate::audio::toggle_master_mute();
        }
        "media_play_pause" => send_hotkey("mediaplaypause"),
        "media_next" => send_hotkey("medianext"),
        "media_prev" => send_hotkey("mediaprev"),
        "power_lock" => {
            let _ = Command::new("rundll32.exe")
                .args(["user32.dll,LockWorkStation"])
                .spawn();
        }
        "power_sleep" => {
            let _ = Command::new("rundll32.exe")
                .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                .spawn();
        }
        "snippet" => {
            if let Some(text) = widget.config.get("text").and_then(|v| v.as_str()) {
                if let Ok(mut enigo) = Enigo::new(&Settings::default()) {
                    let _ = enigo.text(text);
                }
            }
        }
        other => {
            println!("No PC action required for widget type: {}", other);
        }
    }
}

fn launch_app(path: &str) {
    println!("Launching app: {}", path);
    let res = Command::new("cmd").args(["/C", "start", "", path]).spawn();
    if let Err(e) = res {
        eprintln!("Failed to launch '{}': {}", path, e);
    }
}

fn send_hotkey(combo: &str) {
    println!("Sending hotkey: {}", combo);
    let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
        eprintln!("Failed to initialize Enigo");
        return;
    };

    let parts: Vec<&str> = combo.split('+').map(|s| s.trim()).collect();
    let mut held_keys: Vec<Key> = Vec::new();

    for part in parts {
        if let Some(key) = parse_key(part) {
            let _ = enigo.key(key, Direction::Press);
            held_keys.push(key);
        }
    }

    for key in held_keys.into_iter().rev() {
        let _ = enigo.key(key, Direction::Release);
    }
}

fn parse_key(token: &str) -> Option<Key> {
    match token.to_lowercase().as_str() {
        "ctrl" | "control" => Some(Key::Control),
        "shift" => Some(Key::Shift),
        "alt" => Some(Key::Alt),
        "win" | "meta" | "super" => Some(Key::Meta),
        "enter" | "return" => Some(Key::Return),
        "tab" => Some(Key::Tab),
        "space" => Some(Key::Space),
        "esc" | "escape" => Some(Key::Escape),
        "mediaplaypause" | "playpause" => Some(Key::MediaPlayPause),
        "medianext" | "next" => Some(Key::MediaNextTrack),
        "mediaprev" | "prev" => Some(Key::MediaPrevTrack),
        "volup" | "volumeup" => Some(Key::VolumeUp),
        "voldown" | "volumedown" => Some(Key::VolumeDown),
        "volmute" | "mute" => Some(Key::VolumeMute),
        s if s.len() == 1 => s.chars().next().map(Key::Unicode),
        _ => None,
    }
}

fn switch_audio_device(device_name: &str) {
    if let Err(e) = crate::audio::set_default_audio_device(device_name) {
        eprintln!("Audio switch failed: {}", e);
    }
}
