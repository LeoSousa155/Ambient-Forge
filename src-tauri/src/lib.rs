use std::sync::Mutex;
use tauri::State;
mod audio_manager;

use audio_manager::{AudioChannel, AudioManager};

pub struct AppState {
    audio_manager: Mutex<AudioManager>,
}

#[tauri::command]
fn play_audio(state: State<AppState>, path: String, channel: String) -> Result<(), String> {
    let mut manager = state.audio_manager.lock().unwrap();
    let audio_channel = match channel.as_str() {
        "music" => AudioChannel::Music,
        "ambience" => AudioChannel::Ambience,
        "sfx" => AudioChannel::Sfx,
        _ => return Err("Invalid channel".to_string()),
    };
    manager.play_audio(&path, audio_channel).map_err(|e| format!("{:?}", e))
}

#[tauri::command]
fn pause_audio(state: State<AppState>, path: String, channel: String) {
    let manager = state.audio_manager.lock().unwrap();
    let audio_channel = match channel.as_str() {
        "music" => AudioChannel::Music,
        "ambience" => AudioChannel::Ambience,
        "sfx" => AudioChannel::Sfx,
        _ => return,
    };
    manager.pause_audio(&path, audio_channel);
}

#[tauri::command]
fn stop_audio(state: State<AppState>, path: String, mut channel: String) {
    let mut manager = state.audio_manager.lock().unwrap();
    let audio_channel = match channel.as_str() {
        "music" => AudioChannel::Music,
        "ambience" => AudioChannel::Ambience,
        "sfx" => AudioChannel::Sfx,
        _ => return,
    };
    manager.stop_audio(&path, audio_channel);
}

#[tauri::command]
fn set_volume(state: State<AppState>, path: String, channel: String, volume: f32) {
    let manager = state.audio_manager.lock().unwrap();
    let audio_channel = match channel.as_str() {
        "music" => AudioChannel::Music,
        "ambience" => AudioChannel::Ambience,
        "sfx" => AudioChannel::Sfx,
        _ => return,
    };
    manager.set_volume(&path, audio_channel, volume);
}

#[tauri::command]
fn play_test_sound(state: State<AppState>) -> Result<(), String> {
    let mut manager = state.audio_manager.lock().unwrap();
    manager.play_audio("test.mp3", AudioChannel::Sfx).map_err(|e| format!("{:?}", e))
}

#[tauri::command]
fn check_path_exists(path: String) -> bool {
    std::path::Path::new(&path).exists()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let audio_manager = AudioManager::new().expect("Failed to initialize AudioManager");
    let app_state = AppState {
        audio_manager: Mutex::new(audio_manager),
    };

    tauri::Builder::default()
        .manage(app_state)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            play_audio,
            pause_audio,
            stop_audio,
            set_volume,
            play_test_sound,
            check_path_exists
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
