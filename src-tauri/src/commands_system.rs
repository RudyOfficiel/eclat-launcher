use core_system::{
    detect_hardware, recommend, usage_snapshot, HardwareInfo, Recommendation, UsageSnapshot,
};
use serde::Serialize;
use tauri::State;

use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareReport {
    pub hardware: HardwareInfo,
    pub recommendation: Recommendation,
}

#[tauri::command]
pub fn get_hardware(state: State<'_, AppState>) -> HardwareReport {
    let hardware = detect_hardware(state.paths.root());
    let recommendation = recommend(&hardware);
    HardwareReport {
        hardware,
        recommendation,
    }
}

#[tauri::command]
pub fn get_usage() -> UsageSnapshot {
    usage_snapshot()
}
