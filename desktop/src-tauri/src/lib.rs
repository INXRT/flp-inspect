use flp_inspect::{
    audit_external_samples, diff_inspections, filter_by_bpm, filter_by_external_only,
    filter_by_plugin, format_scan_csv, format_scan_markdown, inspect_project, scan_directory,
    sort_scanned_projects, summarize_bpm, summarize_fl_versions, summarize_plugins, BpmSummary,
    ExternalSampleAuditItem, FlVersionStat, FlpDiff, FlpInspection, PluginUsageStat,
    ScannedProject,
};
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryReport {
    pub total_found: usize,
    pub projects: Vec<ScannedProject>,
    pub plugins: Vec<PluginUsageStat>,
    pub bpm_summary: BpmSummary,
    pub fl_versions: Vec<FlVersionStat>,
    pub external_audit: Vec<ExternalSampleAuditItem>,
}

#[tauri::command]
fn inspect_file(path: String) -> Result<FlpInspection, String> {
    inspect_project(Path::new(&path), None)
}

#[tauri::command]
fn diff_files(old_path: String, new_path: String) -> Result<FlpDiff, String> {
    let old = inspect_project(Path::new(&old_path), None)?;
    let new = inspect_project(Path::new(&new_path), None)?;
    Ok(diff_inspections(&old, &new))
}

#[tauri::command]
fn scan_library(
    dir: String,
    min_bpm: Option<f64>,
    max_bpm: Option<f64>,
    plugin_query: Option<String>,
    ext_only: Option<bool>,
    sort_by: Option<String>,
) -> Result<LibraryReport, String> {
    let all_items = scan_directory(Path::new(&dir))?;
    let total_found = all_items.len();

    let plugins = summarize_plugins(&all_items);
    let bpm_summary = summarize_bpm(&all_items);
    let fl_versions = summarize_fl_versions(&all_items);
    let external_audit = audit_external_samples(&all_items);

    let filtered = filter_by_bpm(all_items, min_bpm, max_bpm);
    let filtered = filter_by_plugin(filtered, plugin_query.as_deref());
    let mut filtered = filter_by_external_only(filtered, ext_only.unwrap_or(false));
    sort_scanned_projects(&mut filtered, sort_by.as_deref().unwrap_or("name"));

    Ok(LibraryReport {
        total_found,
        projects: filtered,
        plugins,
        bpm_summary,
        fl_versions,
        external_audit,
    })
}

#[tauri::command]
fn export_scan_report(
    output_path: String,
    format: String,
    items: Vec<ScannedProject>,
) -> Result<(), String> {
    let body = match format.as_str() {
        "csv" => format_scan_csv(&items),
        "md" => format_scan_markdown(&items),
        _ => serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?,
    };
    fs::write(&output_path, body).map_err(|e| e.to_string())
}

#[tauri::command]
fn reveal_path(target_path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let p = Path::new(&target_path);
        let arg = if p.is_file() {
            format!("/select,{}", target_path)
        } else {
            target_path
        };
        std::process::Command::new("explorer")
            .arg(arg)
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = target_path;
        Ok(())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            inspect_file,
            diff_files,
            scan_library,
            export_scan_report,
            reveal_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running flp-inspect desktop");
}
