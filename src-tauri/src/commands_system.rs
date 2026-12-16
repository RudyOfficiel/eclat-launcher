use core_system::{
    detect_hardware, recommend, usage_snapshot, HardwareInfo, Recommendation, UsageSnapshot,
};
use eclat_core::error::CommandError;
use serde::Serialize;
use tauri::State;

use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareReport {
    pub hardware: HardwareInfo,
    pub recommendation: Recommendation,
}

fn build_hardware_report(root: &std::path::Path) -> HardwareReport {
    let hardware = detect_hardware(root);
    let recommendation = recommend(&hardware);
    HardwareReport {
        hardware,
        recommendation,
    }
}

#[tauri::command]
pub async fn get_hardware(
    state: State<'_, AppState>,
) -> Result<HardwareReport, CommandError> {
    let fallback_root = state.paths.root().to_path_buf();
    let root = fallback_root.clone();
    match tauri::async_runtime::spawn_blocking(move || build_hardware_report(&root)).await {
        Ok(report) => Ok(report),
        Err(_) => Ok(build_hardware_report(&fallback_root)),
    }
}

#[tauri::command]
pub async fn get_usage() -> UsageSnapshot {
    tauri::async_runtime::spawn_blocking(usage_snapshot)
        .await
        .unwrap_or_else(|_| usage_snapshot())
}
