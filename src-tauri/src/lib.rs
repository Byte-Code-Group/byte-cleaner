mod info;
mod memory;
mod monitor;
mod storage;
mod tray;

use monitor::Monitor;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State, WindowEvent};

/// Runs blocking work off the main thread so the UI never freezes.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn live_stats(mon: State<'_, Monitor>) -> monitor::Live {
    mon.live()
}

#[tauri::command]
async fn system_info(app: AppHandle) -> Result<info::SystemInfo, String> {
    blocking(move || info::system_info(&app.state::<Monitor>())).await
}

#[tauri::command]
async fn disks() -> Result<Vec<info::DiskInfo>, String> {
    blocking(info::disks).await
}

#[tauri::command]
async fn optimize_memory() -> Result<memory::OptimizeResult, String> {
    blocking(memory::optimize).await?
}

#[tauri::command]
async fn processes(limit: Option<usize>) -> Result<Vec<memory::ProcInfo>, String> {
    blocking(move || memory::processes(limit.unwrap_or(150))).await
}

#[tauri::command]
fn kill_process(pid: u32) -> Result<(), String> {
    memory::kill(pid)
}

#[tauri::command]
async fn scan_junk() -> Result<Vec<storage::JunkCategory>, String> {
    blocking(storage::scan_junk).await
}

#[tauri::command]
async fn clean_junk(ids: Vec<String>) -> Result<storage::CleanResult, String> {
    blocking(move || storage::clean_junk(&ids)).await
}

#[tauri::command]
async fn analyze_folder(path: Option<String>) -> Result<storage::Analysis, String> {
    let path = path.map(PathBuf::from).or_else(dirs::home_dir).ok_or("Pasta inicial não encontrada.")?;
    blocking(move || storage::analyze(&path)).await?
}

#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.is_absolute() || !p.exists() {
        return Err("Caminho inválido.".into());
    }
    let target = if p.is_dir() { p } else { p.parent().map(PathBuf::from).ok_or("Caminho inválido.")? };
    #[cfg(target_os = "linux")]
    let cmd = "xdg-open";
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(windows)]
    let cmd = "explorer";
    std::process::Command::new(cmd).arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn show_main(app: AppHandle) {
    tray::show_main(&app);
}

#[tauri::command]
fn hide_mini(app: AppHandle) {
    if let Some(w) = app.get_webview_window("mini") {
        let _ = w.hide();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| tray::show_main(app)))
        .plugin(tauri_plugin_dialog::init())
        .manage(Monitor::new())
        .setup(|app| {
            tray::create(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing the main window keeps the app running in the tray.
            WindowEvent::CloseRequested { api, .. } if window.label() == "main" => {
                api.prevent_close();
                let _ = window.hide();
            }
            // The mini window behaves like a popover: hide on focus loss.
            WindowEvent::Focused(false) if window.label() == "mini" => {
                let _ = window.hide();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            live_stats,
            system_info,
            disks,
            optimize_memory,
            processes,
            kill_process,
            scan_junk,
            clean_junk,
            analyze_folder,
            reveal_path,
            show_main,
            hide_mini,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Byte Cleaner");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read-only smoke test against the real machine: nothing here may panic.
    #[test]
    fn telemetry_smoke() {
        let mon = Monitor::new();
        mon.live();
        let l = mon.live();
        assert!(l.mem_total > 0 && l.mem_used <= l.mem_total);
        assert!(!l.cores.is_empty());
        let s = info::system_info(&mon);
        assert!(s.cpu.logical_cores > 0);
        assert!(!memory::processes(5).is_empty());
        eprintln!("cpu={} gpus={:?} disks={}", s.cpu.brand, l.gpus.iter().map(|g| &g.name).collect::<Vec<_>>(), s.disks.len());
    }
}
