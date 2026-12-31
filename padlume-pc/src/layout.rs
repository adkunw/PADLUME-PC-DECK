use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const LAYOUT_FILE: &str = "layout.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridConfig {
    pub columns: u32,
    pub rows: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub id: String,
    #[serde(rename = "type")]
    pub widget_type: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub grid: GridConfig,
    pub widgets: Vec<WidgetConfig>,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            grid: GridConfig {
                columns: 6,
                rows: 4,
            },
            widgets: vec![
                WidgetConfig {
                    id: "w1".to_string(),
                    widget_type: "clock".to_string(),
                    x: 0,
                    y: 0,
                    w: 2,
                    h: 1,
                    config: serde_json::json!({ "format": "24h", "label": "CLOCK" }),
                },
                WidgetConfig {
                    id: "w2".to_string(),
                    widget_type: "sensor_cpu_usage".to_string(),
                    x: 2,
                    y: 0,
                    w: 1,
                    h: 1,
                    config: serde_json::json!({ "label": "CPU %", "accent": "#03F1D8" }),
                },
                WidgetConfig {
                    id: "w3".to_string(),
                    widget_type: "sensor_cpu_temp".to_string(),
                    x: 3,
                    y: 0,
                    w: 1,
                    h: 1,
                    config: serde_json::json!({ "label": "CPU TEMP", "unit": "C", "accent": "#0C85FC" }),
                },
                WidgetConfig {
                    id: "w4".to_string(),
                    widget_type: "shortcut_app".to_string(),
                    x: 0,
                    y: 1,
                    w: 1,
                    h: 1,
                    config: serde_json::json!({ "label": "Notepad", "path": "notepad.exe", "accent": "#451DEC" }),
                },
            ],
        }
    }
}

pub fn load_layout() -> LayoutConfig {
    if Path::new(LAYOUT_FILE).exists() {
        if let Ok(content) = fs::read_to_string(LAYOUT_FILE) {
            if let Ok(layout) = serde_json::from_str::<LayoutConfig>(&content) {
                return layout;
            }
        }
    }
    let default_layout = LayoutConfig::default();
    let _ = save_layout(&default_layout);
    default_layout
}

pub fn save_layout(layout: &LayoutConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(layout).map_err(|e| e.to_string())?;
    fs::write(LAYOUT_FILE, json).map_err(|e| e.to_string())
}
