// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod audio_manager;
use audio_manager::{AudioState, play_test_sound};


#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // inicializa o estado de audio
    let audio_state = AudioState::new();

    // inicializa o aplicativo
    tauri::Builder::default()
        .manage(audio_state)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, play_test_sound])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
