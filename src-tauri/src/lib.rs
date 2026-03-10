use std::sync::Mutex;
use tauri::State;
mod audio_manager;

use audio_manager::{AudioChannel, AudioManager, TrackStatus};

pub struct AppState {
    audio_manager: Mutex<AudioManager>,
}

fn map_channel(channel: &str) -> Option<AudioChannel> {
    match channel {
        "music" => Some(AudioChannel::Music),
        "ambience" | "ambient" => Some(AudioChannel::Ambience),
        "sfx" => Some(AudioChannel::Sfx),
        _ => None,
    }
}

#[tauri::command]
fn play_audio(state: State<AppState>, path: String, channel: String) -> Result<(), String> {
    let mut manager = state.audio_manager.lock().unwrap();
    let audio_channel = map_channel(&channel).ok_or("Invalid channel")?;
    manager
        .play_audio(&path, audio_channel)
        .map_err(|e| format!("{:?}", e))
}

#[tauri::command]
fn pause_audio(state: State<AppState>, path: String, channel: String) {
    let manager = state.audio_manager.lock().unwrap();
    if let Some(audio_channel) = map_channel(&channel) {
        manager.pause_audio(&path, audio_channel);
    }
}

#[tauri::command]
fn stop_audio(state: State<AppState>, path: String, channel: String) {
    let mut manager = state.audio_manager.lock().unwrap();
    if let Some(audio_channel) = map_channel(&channel) {
        manager.stop_audio(&path, audio_channel);
    }
}

#[tauri::command]
fn set_volume(state: State<AppState>, path: String, channel: String, volume: f32) {
    let mut manager = state.audio_manager.lock().unwrap();
    if let Some(audio_channel) = map_channel(&channel) {
        manager.set_volume(&path, audio_channel, volume);
    }
}

#[tauri::command]
fn get_track_status(state: State<AppState>, path: String, channel: String) -> Option<TrackStatus> {
    let manager = state.audio_manager.lock().unwrap();
    let audio_channel = map_channel(&channel)?;
    manager.get_track_status(&path, audio_channel)
}

#[tauri::command]
fn seek_audio(state: State<AppState>, path: String, channel: String, position_ms: u64) {
    let manager = state.audio_manager.lock().unwrap();
    if let Some(audio_channel) = map_channel(&channel) {
        manager.seek_audio(&path, audio_channel, position_ms);
    }
}

#[tauri::command]
fn set_loop(state: State<AppState>, path: String, channel: String, enabled: bool) {
    let mut manager = state.audio_manager.lock().unwrap();
    if let Some(audio_channel) = map_channel(&channel) {
        manager.set_loop(&path, audio_channel, enabled);
    }
}

#[tauri::command]
fn set_master_volume(state: State<AppState>, volume: f32) {
    let mut manager = state.audio_manager.lock().unwrap();
    manager.set_master_volume(volume);
}

#[tauri::command]
fn set_channel_volume(state: State<AppState>, channel: String, volume: f32) {
    let mut manager = state.audio_manager.lock().unwrap();
    if let Some(audio_channel) = map_channel(&channel) {
        manager.set_channel_volume(audio_channel, volume);
    }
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
            get_track_status,
            seek_audio,
            set_loop,
            set_master_volume,
            set_channel_volume,
            check_path_exists
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
