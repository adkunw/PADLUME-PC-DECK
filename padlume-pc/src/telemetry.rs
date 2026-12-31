use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use sysinfo::{Disks, Networks, System};
use tokio::sync::broadcast;
use windows::core::PCWSTR;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Memory::{
    MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_READ,
};

#[derive(Serialize)]
pub struct TelemetryPayload {
    #[serde(rename = "type")]
    pub msg_type: &'static str,
    pub cpu_usage: f32,
    pub cpu_temp: Option<f32>,
    pub cpu_clock_mhz: u64,
    pub ram_usage_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub gpu_temp: Option<f32>,
    pub gpu_usage: Option<f32>,
    pub disk_read_mb: f32,
    pub disk_write_mb: f32,
    pub net_down_mb: f32,
    pub net_up_mb: f32,
    pub master_volume: Option<u8>,
}

#[derive(Default, Clone, Deserialize)]
struct HwInfoSensors {
    cpu_temp: Option<f32>,
    gpu_temp: Option<f32>,
    gpu_usage: Option<f32>,
}

fn spawn_builtin_sensors() -> Arc<Mutex<HwInfoSensors>> {
    let shared = Arc::new(Mutex::new(HwInfoSensors::default()));
    let shared_clone = Arc::clone(&shared);

    std::thread::spawn(move || {
        let Ok(mut child) = Command::new("padlume-sensors.exe")
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if let Ok(parsed) = serde_json::from_str::<HwInfoSensors>(&line) {
                    if let Ok(mut guard) = shared_clone.lock() {
                        *guard = parsed;
                    }
                }
            }
        }
    });

    shared
}

pub fn spawn_telemetry_broadcaster(tx: broadcast::Sender<String>) {
    let builtin_sensors = spawn_builtin_sensors();
    tokio::spawn(async move {
        let mut sys = System::new_all();
        let mut disks = Disks::new_with_refreshed_list();
        let mut networks = Networks::new_with_refreshed_list();
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(1000));

        let mut prev_read: u64 = 0;
        let mut prev_write: u64 = 0;
        let mut first_tick = true;

        loop {
            interval.tick().await;
            sys.refresh_cpu_all();
            sys.refresh_memory();
            sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            disks.refresh();
            networks.refresh();

            let cpu_usage = (sys.global_cpu_usage() * 10.0).round() / 10.0;
            let cpu_clock_mhz = sys.cpus().first().map(|c| c.frequency()).unwrap_or(0);

            let total_mem = sys.total_memory() as f32;
            let used_mem = sys.used_memory() as f32;
            let ram_usage_pct = if total_mem > 0.0 {
                ((used_mem / total_mem) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            let ram_used_gb = ((used_mem / 1_073_741_824.0) * 10.0).round() / 10.0;
            let ram_total_gb = ((total_mem / 1_073_741_824.0) * 10.0).round() / 10.0;

            let mut hw = builtin_sensors
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            if hw.cpu_temp.is_none() && hw.gpu_temp.is_none() {
                hw = read_hwinfo_sensors();
            }

            let (total_read, total_write): (u64, u64) = sys
                .processes()
                .values()
                .map(|p| {
                    let u = p.disk_usage();
                    (u.total_read_bytes, u.total_written_bytes)
                })
                .fold((0, 0), |(ar, aw), (r, w)| (ar + r, aw + w));

            let (delta_read, delta_write) = if first_tick {
                first_tick = false;
                (0, 0)
            } else {
                (
                    total_read.saturating_sub(prev_read),
                    total_write.saturating_sub(prev_write),
                )
            };
            prev_read = total_read;
            prev_write = total_write;

            let (net_rx, net_tx): (u64, u64) = networks
                .values()
                .map(|n| (n.received(), n.transmitted()))
                .fold((0, 0), |(ar, at), (r, t)| (ar + r, at + t));

            let payload = TelemetryPayload {
                msg_type: "telemetry",
                cpu_usage,
                cpu_temp: hw.cpu_temp,
                cpu_clock_mhz,
                ram_usage_pct,
                ram_used_gb,
                ram_total_gb,
                gpu_temp: hw.gpu_temp,
                gpu_usage: hw.gpu_usage,
                disk_read_mb: ((delta_read as f32 / 1_048_576.0) * 10.0).round() / 10.0,
                disk_write_mb: ((delta_write as f32 / 1_048_576.0) * 10.0).round() / 10.0,
                net_down_mb: ((net_rx as f32 / 1_048_576.0) * 100.0).round() / 100.0,
                net_up_mb: ((net_tx as f32 / 1_048_576.0) * 100.0).round() / 100.0,
                master_volume: crate::audio::get_master_volume(),
            };

            if let Ok(json) = serde_json::to_string(&payload) {
                let _ = tx.send(json);
            }
        }
    });
}

fn read_hwinfo_sensors() -> HwInfoSensors {
    let mut result = HwInfoSensors::default();
    let name: Vec<u16> = "Global\\HWiNFO_SENS_SM2\0".encode_utf16().collect();
    unsafe {
        let Ok(handle) = OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())) else {
            return result;
        };
        if handle.is_invalid() {
            return result;
        }

        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            let _ = CloseHandle(handle);
            return result;
        }

        let base = view.Value as *const u8;
        let sig = *(base as *const u32);

        if sig == 0x53695748 {
            let reading_offset = *(base.add(32) as *const u32) as usize;
            let reading_size = *(base.add(36) as *const u32) as usize;
            let reading_count = *(base.add(40) as *const u32) as usize;

            for i in 0..reading_count.min(300) {
                let elem = base.add(reading_offset + i * reading_size);
                let reading_type = *(elem as *const u32); // 1 = Temp, 7 = Usage
                let label_bytes = std::slice::from_raw_parts(elem.add(12), 128);
                let label = String::from_utf8_lossy(label_bytes);
                let val = *(elem.add(284) as *const f64);
                let rounded = (val as f32 * 10.0).round() / 10.0;

                if reading_type == 1 {
                    if result.cpu_temp.is_none()
                        && (label.contains("CPU") || label.contains("Package") || label.contains("Tctl"))
                    {
                        result.cpu_temp = Some(rounded);
                    } else if result.gpu_temp.is_none() && label.contains("GPU") {
                        result.gpu_temp = Some(rounded);
                    }
                } else if reading_type == 7
                    && result.gpu_usage.is_none()
                    && (label.contains("GPU Core Load") || label.contains("GPU Utilization"))
                {
                    result.gpu_usage = Some(rounded);
                }
            }
        }

        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(handle);
    }
    result
}
