// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use acc_pitwall::*;

fn main() {
    run();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            agent_ssh_identity,
            agent_bootstrap,
            agent_upgrade,
            agent_pair,
            agent_request,
            agent_disconnect,
            get_preset_list,
            save_preset_cmd,
            load_preset_cmd,
            update_preset_cmd,
            delete_preset_cmd,
            rename_preset_cmd,
            get_lfm_bop_cached,
            get_lfm_bop_cache_status,
            clear_lfm_bop_cache,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
