use axum::{
    extract::{Path, State, ws::{WebSocket, WebSocketUpgrade, Message}},
    response::{IntoResponse, Response, Json},
    routing::{get, post},
    Router,
    body::Body,
    http::StatusCode,
};
use std::sync::{Arc, Mutex};
use std::collections::{HashSet, HashMap};
use tauri::{Emitter, Manager};
use futures::stream::StreamExt;
use futures::sink::SinkExt;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::cors::CorsLayer;
use local_ip_address::local_ip;
use serde::{Deserialize, Serialize};

use crate::{AppState, SfxMessage};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerSfx {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerInfo {
    pub id: String,
    pub name: String,
    pub sfx: Vec<PlayerSfx>,
}

#[derive(Deserialize)]
pub struct SyncPayload {
    pub characters: Vec<PlayerInfo>,
    pub language: String,
}

#[derive(Serialize)]
pub struct PlayerResponse {
    pub character: PlayerInfo,
    pub language: String,
}

pub struct SharedState {
    pub app_handle: tauri::AppHandle,
    pub online_characters: Mutex<HashSet<String>>,
    pub players: Mutex<HashMap<String, PlayerInfo>>,
    pub language: Mutex<String>,
}

pub async fn start_server(app_handle: tauri::AppHandle) -> Result<u16, String> {
    let _ip = local_ip().map(|i| i.to_string()).unwrap_or_else(|_| "127.0.0.1".into());
    let state = Arc::new(SharedState {
        app_handle: app_handle.clone(),
        online_characters: Mutex::new(HashSet::new()),
        players: Mutex::new(HashMap::new()),
        language: Mutex::new("pt".to_string()),
    });

    let build_dir = {
        let res_dir = app_handle.path().resource_dir().unwrap_or_default();
        let current_exe_dir = std::env::current_exe().ok()
            .and_then(|p| p.parent().map(|parent| parent.to_path_buf()))
            .unwrap_or_default();
        
        println!("[SERVER] Resource Dir: {:?}", res_dir);
        println!("[SERVER] Executable Dir: {:?}", current_exe_dir);

        // Tentativa 1: No diretório de recursos (Tauri 2 standard)
        if res_dir.join("index.html").exists() {
            println!("[SERVER] Found assets in resource root: {:?}", res_dir);
            res_dir
        } 
        // Tentativa 2: Subpasta 'build' dentro dos recursos (Comum se bundle mantiver estrutura)
        else if res_dir.join("build").join("index.html").exists() {
            let p = res_dir.join("build");
            println!("[SERVER] Found assets in resource/build subfolder: {:?}", p);
            p
        }
        // Tentativa 3: Mesma pasta do Executável + build (Fallback para portáteis manuais)
        else if current_exe_dir.join("build").join("index.html").exists() {
            let p = current_exe_dir.join("build");
            println!("[SERVER] Found assets in executable/build folder: {:?}", p);
            p
        }
        // Tentativa 4: Diretório _up_ dentro do resource dir (Tauri v2 com recursos relativos '../build')
        else if res_dir.join("_up_").join("build").join("index.html").exists() {
            let p = res_dir.join("_up_").join("build");
            println!("[SERVER] Found assets in resource/_up_/build folder: {:?}", p);
            p
        }
        // Tentativa 5: Diretório _up_ dentro do diretório do executável (Instaladores Windows)
        else if current_exe_dir.join("_up_").join("build").join("index.html").exists() {
            let p = current_exe_dir.join("_up_").join("build");
            println!("[SERVER] Found assets in executable/_up_/build folder: {:?}", p);
            p
        }
        else {
            // Última tentativa: Desenvolvimento
            let dev_dir = std::env::current_dir().unwrap_or_default().join("build");
            if dev_dir.join("index.html").exists() {
                println!("[SERVER] Using development build dir: {:?}", dev_dir);
                dev_dir
            } else {
                eprintln!("[SERVER] CRITICAL ERROR: Could not find index.html in any of the expected locations!");
                dev_dir // Retorna o último dev_dir mesmo que falhe, para evitar pânico
            }
        }
    };
    
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/sync", post(sync_handler))
        .route("/ws", get(ws_handler))
        .route("/api/player/{id}", get(get_player_info))
        .route("/api/audio/{id}", get(serve_audio))
        .fallback_service(
            ServeDir::new(&build_dir).fallback(ServeFile::new(build_dir.join("index.html")))
        )
        .layer(CorsLayer::permissive())
        .with_state(state.clone());

    let listener = match tokio::net::TcpListener::bind("0.0.0.0:3030").await {
        Ok(l) => l,
        Err(_) => tokio::net::TcpListener::bind("0.0.0.0:0").await.map_err(|e| e.to_string())?,
    };
    
    let port = listener.local_addr().unwrap().port();
    
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    Ok(port)
}

async fn sync_handler(
    State(state): State<Arc<SharedState>>,
    Json(payload): Json<SyncPayload>,
) -> impl IntoResponse {
    {
        let mut players = state.players.lock().unwrap();
        for player in payload.characters {
            players.insert(player.id.clone(), player);
        }
    }
    {
        let mut lang = state.language.lock().unwrap();
        *lang = payload.language;
    }
    StatusCode::OK
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<SharedState>>,
) -> impl IntoResponse {
    println!("[WS] Upgrade request received");
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<SharedState>) {
    let app_handle = state.app_handle.clone();
    let app_state = app_handle.state::<AppState>();
    
    let mut rx = app_state.tx.subscribe();
    let (mut sender, mut receiver) = socket.split();
    
    let mut active_char_id = String::new();

    // Loop de handshake inicial
    while let Some(Ok(Message::Text(text))) = receiver.next().await {
        if let Ok(msg) = serde_json::from_str::<SfxMessage>(&text) {
            if msg.action == "join" {
                active_char_id = msg.character_id.clone();
                let already_online = {
                    let online = app_state.online_characters.lock().unwrap();
                    online.contains(&active_char_id)
                };

                if already_online {
                    // Rejeitar: Personagem já está online
                    let err_json = serde_json::json!({
                        "action": "error",
                        "message": "Personagem já está em uso noutro dispositivo."
                    }).to_string();
                    let _ = sender.send(Message::Text(err_json.into())).await;
                    return;
                }

                {
                    let mut online = app_state.online_characters.lock().unwrap();
                    online.insert(active_char_id.clone());
                }
                let _ = app_handle.emit("player-joined", active_char_id.clone());
                break;
            }
        }
    }

    if active_char_id.is_empty() { return; }

    let char_id_clone = active_char_id.clone();
    let handle_for_recv = app_handle.clone();
    let handle_for_cleanup = app_handle.clone();

    // Envio (Master -> Player): Mensagens de comando e Fluxo Binário de Áudio
    let char_id_for_send = char_id_clone.clone();
    let broadcast_mode = app_state.broadcast_mode.clone();
    let pcm_tx = app_state.pcm_tx.clone();
    
    let mut send_task = tokio::spawn(async move {
        let mut pcm_rx = pcm_tx.subscribe();
        let mut pcm_chunk_count = 0;
        let mut total_frames_seen = 0;
        loop {
            tokio::select! {
                // 1. Comandos de SFX e Estado (JSON)
                Ok(msg) = rx.recv() => {
                    if msg.character_id == "master" {
                        let json = serde_json::to_string(&msg).unwrap();
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                }
                // 2. Fluxo de Áudio Misturado (Binary PCM 16-bit) com Header do Track ID
                pcm_res = pcm_rx.recv() => {
                    match pcm_res {
                        Ok((track_id, samples)) => {
                            total_frames_seen += 1;
                            let broadcast_on = { *broadcast_mode.lock().unwrap() };
                            
                            if !broadcast_on {
                                if total_frames_seen % 500 == 0 {
                                    println!("[DEBUG-PCM] Broadcast is OFF. Skipping frame #{} (track: {})", total_frames_seen, track_id);
                                }
                                continue;
                            }

                            if total_frames_seen % 500 == 0 {
                                println!("[DEBUG-PCM] Broadcast is ON. Sending frame #{} ({} samples) to {}", total_frames_seen, samples.len(), char_id_for_send);
                            }

                            let mut bytes = Vec::with_capacity(4 + samples.len() * 2);
                            bytes.extend_from_slice(&track_id.to_le_bytes());
                            for &s in &samples {
                                let s_clamped = s.clamp(-1.0, 1.0);
                                let s_int = (s_clamped * 32767.0) as i16;
                                bytes.extend_from_slice(&s_int.to_le_bytes());
                            }
                            if sender.send(Message::Binary(bytes.into())).await.is_err() {
                                println!("[WS] Failed to send PCM data to {}", char_id_for_send);
                                break;
                            }
                            pcm_chunk_count += 1;
                            if pcm_chunk_count % 100 == 1 {
                                println!("[WS] Sent {} PCM chunks to {} (latest chunk size: {} samples)", pcm_chunk_count, char_id_for_send, samples.len());
                            }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                            eprintln!("[WS] Player {} lagged behind, skipped {} audio frames", char_id_for_send, skipped);
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                            break;
                        }
                    }
                }
                else => break,
            }
        }
    });

    // Recepção (Player -> Master): Apenas sobe para o Tauri UI do Master
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            if let Ok(msg) = serde_json::from_str::<SfxMessage>(&text) {
                // Jogadores NUNCA re-broadcastam. Seus sinais vão apenas para o Master.
                let _ = handle_for_recv.emit("sfx-trigger", msg);
            }
        }
    });

    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    }

    // Cleanup
    {
        let mut online = app_state.online_characters.lock().unwrap();
        online.remove(&char_id_clone);
    }
    let _ = handle_for_cleanup.emit("player-left", char_id_clone);
}

async fn get_player_info(
    Path(id): Path<String>,
    State(state): State<Arc<SharedState>>,
) -> Result<Json<PlayerResponse>, StatusCode> {
    let players = state.players.lock().unwrap();
    let language = state.language.lock().unwrap().clone();
    
    if let Some(player) = players.get(&id) {
        Ok(Json(PlayerResponse {
            character: player.clone(),
            language,
        }))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

async fn serve_audio(
    Path(id): Path<String>,
    State(state): State<Arc<SharedState>>,
) -> Result<Response<Body>, StatusCode> {
    let app_state = state.app_handle.state::<AppState>();
    
    let final_path = {
        let tp = app_state.track_paths.lock().unwrap();
        tp.get(&id).cloned().unwrap_or(id)
    };

    if std::path::Path::new(&final_path).exists() {
        let file_res = tokio::fs::File::open(&final_path).await;
        if let Ok(file) = file_res {
            let metadata = file.metadata().await.unwrap();
            let file_size = metadata.len();
            
            let stream = tokio_util::io::ReaderStream::new(file);
            let body = Body::from_stream(stream);
            
            Ok(Response::builder()
                .header("Content-Type", "audio/mpeg")
                .header("Accept-Ranges", "bytes")
                .header("Content-Length", file_size.to_string())
                .body(body)
                .unwrap())
        } else {
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_sfx_serialization() {
        let sfx = PlayerSfx {
            id: "sfx_123".to_string(),
            name: "Sword Cling".to_string(),
        };
        let json = serde_json::to_string(&sfx).unwrap();
        assert_eq!(json, r#"{"id":"sfx_123","name":"Sword Cling"}"#);
        
        let deserialized: PlayerSfx = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, sfx);
    }

    #[test]
    fn test_player_info_serialization() {
        let player = PlayerInfo {
            id: "char_99".to_string(),
            name: "Aragorn".to_string(),
            sfx: vec![
                PlayerSfx { id: "sfx_1".to_string(), name: "Slash".to_string() }
            ],
        };
        let json = serde_json::to_string(&player).unwrap();
        assert!(json.contains("char_99"));
        assert!(json.contains("Aragorn"));
        assert!(json.contains("sfx_1"));
        
        let deserialized: PlayerInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, player);
    }

    #[test]
    fn test_sync_payload_deserialization() {
        let payload_json = r#"{
            "characters": [
                {
                    "id": "char_1",
                    "name": "Gandalf",
                    "sfx": [
                        { "id": "spell_1", "name": "Fireball" }
                    ]
                }
            ],
            "language": "pt"
        }"#;

        let payload: SyncPayload = serde_json::from_str(payload_json).unwrap();
        assert_eq!(payload.characters.len(), 1);
        assert_eq!(payload.characters[0].name, "Gandalf");
        assert_eq!(payload.characters[0].sfx[0].id, "spell_1");
    }
}
