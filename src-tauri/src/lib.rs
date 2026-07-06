pub mod awards;
pub mod classifier;
pub mod everything;
pub mod models;

use crate::everything::{
    check_everything_status, collect_debug_report, collect_honor_report, export_debug_report_file,
};
use crate::models::{DebugReport, EverythingStatus, HonorReport};

#[tauri::command]
fn check_everything() -> EverythingStatus {
    check_everything_status()
}

#[tauri::command]
fn scan_honors() -> Result<HonorReport, String> {
    collect_honor_report().map_err(|error| error.to_string())
}

#[tauri::command]
fn export_debug_report() -> Result<DebugReport, String> {
    collect_debug_report().map_err(|error| error.to_string())
}

#[tauri::command]
fn export_debug_report_file_command() -> Result<String, String> {
    export_debug_report_file()
        .map(|path| path.display().to_string())
        .map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            check_everything,
            scan_honors,
            export_debug_report,
            export_debug_report_file_command
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
