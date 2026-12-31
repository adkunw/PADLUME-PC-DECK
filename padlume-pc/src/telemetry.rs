use serde::Serialize;
use sysinfo::{Disks, System};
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
    pub disk_read_mb: f32,
    pub disk_write_mb: f32,
}

pub fn spawn_telemetry_broadcaster(tx: broadcast::Sender<String>) {
    tokio::spawn(async move {
        let mut sys = System::new_all();
        let mut disks = Disks::new_with_refreshed_list();
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(1000));

        loop {
            interval.tick().await;
            sys.refresh_cpu_usage();
            disks.refresh();

            let cpu_usage = (sys.global_cpu_usage() * 10.0).round() / 10.0;
            let cpu_temp = read_hwinfo_cpu_temp();

            // Sum disk usage bytes if available, otherwise 0.0
            let (read_bytes, write_bytes): (u64, u64) = sys
                .processes()
                .values()
                .map(|p| {
                    let u = p.disk_usage();
                    (u.read_bytes, u.written_bytes)
                })
                .fold((0, 0), |(ar, aw), (r, w)| (ar + r, aw + w));

            let payload = TelemetryPayload {
                msg_type: "telemetry",
                cpu_usage,
                cpu_temp,
                disk_read_mb: ((read_bytes as f32 / 1_048_576.0) * 10.0).round() / 10.0,
                disk_write_mb: ((write_bytes as f32 / 1_048_576.0) * 10.0).round() / 10.0,
            };

            if let Ok(json) = serde_json::to_string(&payload) {
                let _ = tx.send(json);
            }
        }
    });
}

/// Reads HWiNFO Shared Memory ("Global\\HWiNFO_SENS_SM2") if HWiNFO is running
/// with Shared Memory Support enabled.
pub fn read_hwinfo_cpu_temp() -> Option<f32> {
    let name: Vec<u16> = "Global\\HWiNFO_SENS_SM2\0".encode_utf16().collect();
    unsafe {
        let handle = OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())).ok()?;
        if handle.is_invalid() {
            return None;
        }

        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            let _ = CloseHandle(handle);
            return None;
        }

        // HWiNFO shared memory header:
        // offset 0: signature (u32, "HWiS" = 0x53695748)
        // offset 20: offset_reading_section (u32)
        // offset 24: size_reading_element (u32)
        // offset 28: num_reading_elements (u32)
        let base = view.Value as *const u8;
        let sig = *(base as *const u32);
        let mut found_temp: Option<f32> = None;

        if sig == 0x53695748 {
            let reading_offset = *(base.add(20) as *const u32) as usize;
            let reading_size = *(base.add(24) as *const u32) as usize;
            let reading_count = *(base.add(28) as *const u32) as usize;

            for i in 0..reading_count.min(256) {
                let elem = base.add(reading_offset + i * reading_size);
                let reading_type = *(elem as *const u32); // 1 = Temp
                if reading_type == 1 {
                    // Label is at offset 12 (128 bytes), value (f64) is at offset 268
                    let label_bytes = std::slice::from_raw_parts(elem.add(12), 128);
                    let label = String::from_utf8_lossy(label_bytes);
                    if label.contains("CPU") || label.contains("Package") || label.contains("Tctl") {
                        let val = *(elem.add(268) as *const f64);
                        found_temp = Some((val as f32 * 10.0).round() / 10.0);
                        break;
                    }
                }
            }
        }

        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(handle);
        found_temp
    }
}
