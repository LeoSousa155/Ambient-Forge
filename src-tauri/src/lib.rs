use local_ip_address::local_ip;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};
use tokio::sync::broadcast;

pub mod audio_manager;
pub mod server;

use audio_manager::AudioChannel;
use rodio::Source;

pub struct AppState {
    pub audio_manager: Arc<Mutex<audio_manager::AudioManager>>,
    pub server_port: Arc<Mutex<Option<u16>>>,
    pub server_ip: String,
    pub broadcast_mode: Arc<Mutex<bool>>,
    pub tx: broadcast::Sender<SfxMessage>,
    pub track_paths: Arc<Mutex<HashMap<String, String>>>,
    pub path_to_id: Arc<Mutex<HashMap<String, String>>>,
    pub online_characters: Arc<Mutex<HashSet<String>>>,
    pub pcm_tx: broadcast::Sender<(u32, Vec<f32>)>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SfxMessage {
    pub character_id: String,
    pub sfx_id: String,
    pub action: String, // "play", "pause", "stop", "sync", "join", "seek", "stream_start"
    pub emitter_id: Option<String>,
    pub position_ms: Option<u64>,
}

fn parse_channel(s: &str) -> AudioChannel {
    match s.to_lowercase().as_str() {
        "music" => AudioChannel::Music,
        "ambience" => AudioChannel::Ambience,
        _ => AudioChannel::Sfx,
    }
}

#[tauri::command]
async fn play_audio(
    state: State<'_, AppState>,
    path: String,
    channel: String,
) -> Result<(), String> {
    let chan = parse_channel(&channel);
    {
        let mut manager = state.audio_manager.lock().unwrap();
        manager
            .play_audio(&path, chan)
            .map_err(|e| format!("{:?}", e))?;
    }

    let broadcast_on = { *state.broadcast_mode.lock().unwrap() };
    if broadcast_on && chan != AudioChannel::Sfx {
        let pos_ms = {
            let mut manager = state.audio_manager.lock().unwrap();
            manager.get_track_status(&path, chan).map(|s| s.position_ms)
        };

        let sfx_id = {
            let p2i = state.path_to_id.lock().unwrap();
            let norm = path.replace("\\", "/").to_lowercase();
            p2i.get(&norm).cloned().unwrap_or(path)
        };

        let _ = state.tx.send(SfxMessage {
            character_id: "master".into(),
            sfx_id,
            action: "play".into(),
            emitter_id: Some("master".into()),
            position_ms: pos_ms,
        });
    }

    Ok(())
}

#[tauri::command]
fn pause_audio(state: State<AppState>, path: String, channel: String) -> Result<(), String> {
    let chan = parse_channel(&channel);
    let mut manager = state.audio_manager.lock().unwrap();
    manager.pause_audio(&path, chan);

    let broadcast_on = { *state.broadcast_mode.lock().unwrap() };
    if broadcast_on && chan != AudioChannel::Sfx {
        let sfx_id = {
            let p2i = state.path_to_id.lock().unwrap();
            let norm = path.replace("\\", "/").to_lowercase();
            p2i.get(&norm).cloned().unwrap_or(path)
        };
        let _ = state.tx.send(SfxMessage {
            character_id: "master".into(),
            sfx_id,
            action: "pause".into(),
            emitter_id: Some("master".into()),
            position_ms: None,
        });
    }
    Ok(())
}

#[tauri::command]
fn stop_audio(state: State<AppState>, path: String, channel: String) -> Result<(), String> {
    let chan = parse_channel(&channel);
    let mut manager = state.audio_manager.lock().unwrap();
    manager.stop_audio(&path, chan);

    let broadcast_on = { *state.broadcast_mode.lock().unwrap() };
    if broadcast_on && chan != AudioChannel::Sfx {
        let sfx_id = {
            let p2i = state.path_to_id.lock().unwrap();
            let norm = path.replace("\\", "/").to_lowercase();
            p2i.get(&norm).cloned().unwrap_or(path)
        };
        let _ = state.tx.send(SfxMessage {
            character_id: "master".into(),
            sfx_id,
            action: "stop".into(),
            emitter_id: Some("master".into()),
            position_ms: None,
        });
    }
    Ok(())
}

#[tauri::command]
async fn seek_audio(
    state: State<'_, AppState>,
    path: String,
    channel: String,
    position_ms: u64,
) -> Result<(), String> {
    eprintln!(
        "\n[TAURI_SEEK] Request received: path={} channel={} pos={}ms",
        path, channel, position_ms
    );
    let chan = parse_channel(&channel);

    // Perform local seek
    {
        let mut manager = state.audio_manager.lock().unwrap();
        if let Err(e) = manager.seek_audio(&path, chan, position_ms) {
            eprintln!("[TAURI_SEEK] Local manager ERROR: {}", e);
            return Err(e);
        }
    }

    // Broadcast if mode enabled
    let broadcast_on = { *state.broadcast_mode.lock().unwrap() };
    if broadcast_on && chan != AudioChannel::Sfx {
        let sfx_id = {
            let p2i = state.path_to_id.lock().unwrap();
            let norm = path.replace("\\", "/").to_lowercase();
            p2i.get(&norm).cloned().unwrap_or(path)
        };

        let _ = state.tx.send(SfxMessage {
            character_id: "master".into(),
            sfx_id,
            action: "seek".into(),
            emitter_id: Some("master".into()),
            position_ms: Some(position_ms),
        });
    }

    Ok(())
}

#[tauri::command]
fn set_volume(
    state: State<AppState>,
    path: String,
    channel: String,
    volume: f32,
) -> Result<(), String> {
    let chan = parse_channel(&channel);
    let mut manager = state.audio_manager.lock().unwrap();
    manager.set_volume(&path, chan, volume);
    Ok(())
}

#[tauri::command]
fn set_channel_volume(state: State<AppState>, channel: String, volume: f32) -> Result<(), String> {
    let chan = parse_channel(&channel);
    let mut manager = state.audio_manager.lock().unwrap();
    manager.set_channel_volume(chan, volume);
    Ok(())
}

#[tauri::command]
fn set_master_volume(state: State<AppState>, volume: f32) -> Result<(), String> {
    let mut manager = state.audio_manager.lock().unwrap();
    manager.set_master_volume(volume);
    Ok(())
}

#[tauri::command]
fn set_loop(
    state: State<AppState>,
    path: String,
    channel: String,
    enabled: bool,
) -> Result<(), String> {
    let chan = parse_channel(&channel);
    let mut manager = state.audio_manager.lock().unwrap();
    manager.set_loop(&path, chan, enabled);
    Ok(())
}

#[tauri::command]
fn get_track_status(
    state: State<AppState>,
    path: String,
    channel: String,
) -> Result<serde_json::Value, String> {
    let chan = parse_channel(&channel);
    let mut manager = state.audio_manager.lock().unwrap();
    if let Some(status) = manager.get_track_status(&path, chan) {
        Ok(serde_json::json!({
            "is_playing": status.is_playing,
            "position_ms": status.position_ms,
            "duration_ms": status.duration_ms,
            "spectrum": status.spectrum
        }))
    } else {
        Ok(serde_json::json!({
            "is_playing": false,
            "position_ms": 0,
            "duration_ms": 0
        }))
    }
}

#[tauri::command]
fn check_path_exists(path: String) -> bool {
    std::path::Path::new(&path).exists()
}

#[tauri::command]
fn get_global_spectrum(state: State<AppState>) -> serde_json::Value {
    let mut manager = state.audio_manager.lock().unwrap();
    let spectrums = manager.get_global_spectrum();

    serde_json::json!({
        "music": spectrums.get(&AudioChannel::Music).cloned().unwrap_or_default(),
        "ambience": spectrums.get(&AudioChannel::Ambience).cloned().unwrap_or_default(),
        "sfx": spectrums.get(&AudioChannel::Sfx).cloned().unwrap_or_default()
    })
}

#[tauri::command]
fn get_server_info(state: State<AppState>) -> (String, u16, bool) {
    let port = *state.server_port.lock().unwrap();
    let broadcast = *state.broadcast_mode.lock().unwrap();
    (state.server_ip.clone(), port.unwrap_or(0), broadcast)
}

#[tauri::command]
fn open_firewall_settings() {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let _ = Command::new("control")
            .arg("firewall.cpl")
            .spawn();
    }
    
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let _ = Command::new("open")
            .arg("/System/Library/PreferencePanes/Security.prefPane")
            .spawn();
    }
}

#[tauri::command]
fn get_audio_duration(path: String) -> Result<u64, String> {
    use rodio::Decoder;
    use std::fs::File;
    use std::io::BufReader;
    use std::time::Duration;

    let file = File::open(&path).map_err(|e| e.to_string())?;
    let decoder = Decoder::try_from(BufReader::new(file)).map_err(|_| "Failed to decode audio")?;
    let duration = decoder.total_duration().unwrap_or(Duration::from_secs(0));
    Ok(duration.as_millis() as u64)
}

#[tauri::command]
fn toggle_server_broadcast(state: State<AppState>) -> bool {
    let mut broadcast = state.broadcast_mode.lock().unwrap();
    *broadcast = !*broadcast;
    println!("[SERVER] Broadcast Toggle: {}", *broadcast);
    *broadcast
}

#[tauri::command]
fn get_online_characters(state: State<AppState>) -> Vec<String> {
    let online = state.online_characters.lock().unwrap();
    online.iter().cloned().collect()
}

#[tauri::command]
fn get_character_qr(state: State<AppState>, character_id: String) -> Result<String, String> {
    let port = state
        .server_port
        .lock()
        .unwrap()
        .ok_or("Porta do servidor não disponível")?;
    let url = format!(
        "http://{}:{}/player/{}",
        state.server_ip, port, character_id
    );

    use qrcode::render::svg;
    use qrcode::QrCode;

    let code = QrCode::new(url.as_bytes()).map_err(|e| e.to_string())?;
    let svg_data = code.render::<svg::Color>().min_dimensions(200, 200).build();
    Ok(svg_data)
}

#[tauri::command]
fn sync_tracks_to_server(state: State<AppState>, paths: HashMap<String, String>) {
    let mut tp = state.track_paths.lock().unwrap();
    let mut p2i = state.path_to_id.lock().unwrap();
    *tp = paths.clone();

    p2i.clear();
    for (id, path) in paths {
        let norm = path.replace("\\", "/").to_lowercase();
        p2i.insert(norm, id);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (tx, _rx) = broadcast::channel(100);
    let (pcm_tx, _pcm_rx) = broadcast::channel(2048);

    let ip = get_best_local_ip();
    println!("[NETWORK] Detected Preferred IP: {}", ip);

    let audio_manager = audio_manager::AudioManager::new(Some(pcm_tx.clone()))
        .expect("Failed to initialize AudioManager");

    let app_state = AppState {
        audio_manager: Arc::new(Mutex::new(audio_manager)),
        server_port: Arc::new(Mutex::new(None)),
        server_ip: ip,
        broadcast_mode: Arc::new(Mutex::new(false)),
        tx,
        track_paths: Arc::new(Mutex::new(HashMap::new())),
        path_to_id: Arc::new(Mutex::new(HashMap::new())),
        online_characters: Arc::new(Mutex::new(HashSet::new())),
        pcm_tx,
    };

    tauri::Builder::default()
        .manage(app_state)
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let state = app.state::<AppState>();
            let port_mutex = Arc::clone(&state.server_port);

            tauri::async_runtime::spawn(async move {
                match server::start_server(handle).await {
                    Ok(port) => {
                        *port_mutex.lock().unwrap() = Some(port);
                        println!("[SERVER] Started on port {}", port);
                    }
                    Err(e) => eprintln!("[SERVER] ERROR: {}", e),
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            play_audio,
            pause_audio,
            stop_audio,
            seek_audio,
            set_volume,
            set_channel_volume,
            set_master_volume,
            set_loop,
            get_track_status,
            check_path_exists,
            get_global_spectrum,
            get_server_info,
            toggle_server_broadcast,
            open_firewall_settings,
            sync_tracks_to_server,
            get_character_qr,
            get_audio_duration,
            get_online_characters
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn get_best_local_ip() -> String {
    use local_ip_address::list_afinet_netifas;

    let default_fallback = "127.0.0.1".to_string();
    
    match list_afinet_netifas() {
        Ok(ifaces) => {
            println!("[NETWORK] Available interfaces:");
            let mut candidates = Vec::new();

            for (name, ip) in ifaces {
                let ip_str = ip.to_string();
                println!("  - {}: {}", name, ip_str);

                // Ignorar loopback
                if ip.is_loopback() { continue; }

                // Ignorar interfaces virtuais comuns do Windows (WSL, VirtualBox, vEthernet)
                let name_low = name.to_lowercase();
                if name_low.contains("vbox") || 
                   name_low.contains("virtual") || 
                   name_low.contains("wsl") || 
                   name_low.contains("vethernet") ||
                   name_low.contains("pseudo") {
                    continue;
                }

                // Preferir IPv4 privado (192.168.x.x, 10.x.x.x, 172.16-31.x.x)
                if let std::net::IpAddr::V4(ipv4) = ip {
                    let octets = ipv4.octets();
                    if octets[0] == 192 && octets[1] == 168 { candidates.push((10, ip_str)); }
                    else if octets[0] == 10 { candidates.push((9, ip_str)); }
                    else if octets[0] == 172 && (octets[1] >= 16 && octets[1] <= 31) { candidates.push((8, ip_str)); }
                    else { candidates.push((5, ip_str)); }
                }
            }

            // Ordenar por prioridade (mais alta primeiro)
            candidates.sort_by(|a, b| b.0.cmp(&a.0));
            
            if let Some((_, best_ip)) = candidates.first() {
                return best_ip.clone();
            }
            
            default_fallback
        }
        Err(e) => {
            eprintln!("[NETWORK] Error listing interfaces: {}", e);
            local_ip().map(|i| i.to_string()).unwrap_or(default_fallback)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ip_priority_logic() {
        use std::net::IpAddr;
        // Teste manual de lógica sem depender da rede real
        let mock_ifaces = vec![
            ("vEthernet".to_string(), "172.20.1.1".parse::<IpAddr>().unwrap()),
            ("Wi-Fi".to_string(), "192.168.1.15".parse::<IpAddr>().unwrap()),
            ("Loopback".to_string(), "127.0.0.1".parse::<IpAddr>().unwrap()),
        ];
        
        let mut candidates = Vec::new();
        for (name, ip) in &mock_ifaces {
            if ip.is_loopback() { continue; }
            let name_low = name.to_lowercase();
            if name_low.contains("vethernet") { continue; }
            
            if let IpAddr::V4(ipv4) = ip {
                let octets = ipv4.octets();
                if octets[0] == 192 && octets[1] == 168 { candidates.push((10, ipv4.to_string())); }
            }
        }
        
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].1, "192.168.1.15");
    }
}
