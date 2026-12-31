#![windows_subsystem = "windows"]

mod actions;
mod adb;
mod audio;
mod layout;
mod server;
mod telemetry;
mod tray;

const DEFAULT_PORT: u16 = 9527;

fn main() {
    // Run Tokio HTTP/WebSocket server on a background thread
    std::thread::spawn(|| {
        let rt = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime");
        rt.block_on(server::start_server(DEFAULT_PORT));
    });

    // Run Windows System Tray event loop on the main thread
    tray::run_tray_loop(DEFAULT_PORT);
}
