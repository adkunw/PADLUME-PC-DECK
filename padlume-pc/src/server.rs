use crate::actions::execute_widget_action;
use crate::adb::setup_adb_reverse;
use crate::layout::{load_layout, save_layout, LayoutConfig};
use crate::telemetry::spawn_telemetry_broadcaster;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tokio::sync::{broadcast, RwLock};
use tower_http::{cors::CorsLayer, services::ServeDir};

pub struct AppState {
    pub port: u16,
    pub layout: RwLock<LayoutConfig>,
    pub tx: broadcast::Sender<String>,
    pub client_count: AtomicUsize,
}

#[derive(Serialize)]
struct InfoResponse {
    app: &'static str,
    version: &'static str,
    port: u16,
    lan_ip: String,
    connected_clients: usize,
}

#[derive(Deserialize)]
struct ClientMessage {
    #[serde(rename = "type")]
    msg_type: String,
    widget_id: Option<String>,
    value: Option<f32>,
}

pub async fn start_server(port: u16) {
    let initial_layout = load_layout();
    let (tx, _rx) = broadcast::channel::<String>(32);
    spawn_telemetry_broadcaster(tx.clone());

    let state = Arc::new(AppState {
        port,
        layout: RwLock::new(initial_layout),
        tx,
        client_count: AtomicUsize::new(0),
    });

    let app = Router::new()
        .route("/api/info", get(get_info))
        .route("/api/audio-devices", get(get_audio_devices))
        .route("/api/drives", get(get_drives))
        .route("/api/layout", get(get_layout).post(update_layout))
        .route("/api/adb-reverse", post(trigger_adb_reverse))
        .route("/ws", get(ws_handler))
        .fallback_service(ServeDir::new("web"))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("PADLUME PC Server listening on http://0.0.0.0:{}", port);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind server port");
    axum::serve(listener, app).await.expect("Server error");
}

async fn get_info(State(state): State<Arc<AppState>>) -> Json<InfoResponse> {
    let lan_ip = local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string());

    Json(InfoResponse {
        app: "PADLUME",
        version: "0.1.0",
        port: state.port,
        lan_ip,
        connected_clients: state.client_count.load(Ordering::Relaxed),
    })
}

async fn get_audio_devices() -> Json<Vec<crate::audio::AudioDevice>> {
    Json(crate::audio::list_audio_devices())
}

#[derive(Serialize)]
struct DriveInfo {
    mount: String,
    label: String,
}

async fn get_drives() -> Json<Vec<DriveInfo>> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let mut list = vec![DriveInfo {
        mount: "ALL".to_string(),
        label: "All Drives (Total R/W)".to_string(),
    }];
    for d in disks.list() {
        let mount = d.mount_point().to_string_lossy().to_string();
        let total_gb = d.total_space() / 1_073_741_824;
        let free_gb = d.available_space() / 1_073_741_824;
        list.push(DriveInfo {
            mount: mount.clone(),
            label: format!("{} ({} GB free / {} GB)", mount, free_gb, total_gb),
        });
    }
    Json(list)
}

async fn get_layout(State(state): State<Arc<AppState>>) -> Json<LayoutConfig> {
    let layout = state.layout.read().await.clone();
    Json(layout)
}

async fn update_layout(
    State(state): State<Arc<AppState>>,
    Json(new_layout): Json<LayoutConfig>,
) -> impl IntoResponse {
    if let Err(e) = save_layout(&new_layout) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
    }

    {
        let mut layout = state.layout.write().await;
        *layout = new_layout.clone();
    }

    let broadcast_msg = serde_json::json!({
        "type": "layout_update",
        "payload": new_layout
    });

    if let Ok(text) = serde_json::to_string(&broadcast_msg) {
        let _ = state.tx.send(text);
    }

    (StatusCode::OK, Json(serde_json::json!({ "status": "ok" }))).into_response()
}

async fn trigger_adb_reverse(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match setup_adb_reverse(state.port) {
        Ok(msg) => (StatusCode::OK, Json(serde_json::json!({ "status": "ok", "message": msg }))).into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "status": "error", "message": err }))).into_response(),
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    state.client_count.fetch_add(1, Ordering::Relaxed);
    let mut rx = state.tx.subscribe();

    // Send initial layout upon connection
    let current_layout = state.layout.read().await.clone();
    let init_msg = serde_json::json!({
        "type": "layout_update",
        "payload": current_layout
    });
    if let Ok(text) = serde_json::to_string(&init_msg) {
        let _ = socket.send(Message::Text(text)).await;
    }

    loop {
        tokio::select! {
            Ok(msg) = rx.recv() => {
                if socket.send(Message::Text(msg)).await.is_err() {
                    break;
                }
            }
            Some(Ok(msg)) = socket.recv() => {
                match msg {
                    Message::Text(text) => {
                        if let Ok(parsed) = serde_json::from_str::<ClientMessage>(&text) {
                            if parsed.msg_type == "action" {
                                if let Some(wid) = parsed.widget_id {
                                    let layout = state.layout.read().await;
                                    if let Some(widget) = layout.widgets.iter().find(|w| w.id == wid) {
                                        execute_widget_action(widget);
                                    }
                                }
                            } else if parsed.msg_type == "set_volume" {
                                if let Some(val) = parsed.value {
                                    let _ = crate::audio::set_master_volume(val / 100.0);
                                }
                            }
                        }
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
            else => break,
        }
    }

    state.client_count.fetch_sub(1, Ordering::Relaxed);
}
