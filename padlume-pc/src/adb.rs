use std::process::Command;

pub fn setup_adb_reverse(port: u16) -> Result<String, String> {
    let tcp_arg = format!("tcp:{}", port);
    let output = Command::new("adb")
        .args(["reverse", &tcp_arg, &tcp_arg])
        .output()
        .map_err(|e| format!("Failed to run adb (is Android Platform Tools installed?): {}", e))?;

    if output.status.success() {
        Ok(format!("ADB reverse active on port {}", port))
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("ADB reverse failed: {}", stderr.trim()))
    }
}
