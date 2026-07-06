pub mod awards;
pub mod classifier;
pub mod everything;
pub mod models;

use crate::everything::{check_everything_status, collect_honor_report};
use crate::models::{EverythingStatus, HonorReport};

#[tauri::command]
fn check_everything() -> EverythingStatus {
    check_everything_status()
}

#[tauri::command]
fn scan_honors() -> Result<HonorReport, String> {
    collect_honor_report().map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![check_everything, scan_honors])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
