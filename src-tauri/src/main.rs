// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use acc_pitwall::*;

#[cfg(windows)]
mod window_frame;

fn main() {
    run();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let (builder, context) = {
        let mut context = context;
        (window_frame::configure(builder, &mut context), context)
    };
    builder
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            agent_ssh_identity,
            agent_ssh_keys,
            agent_bootstrap,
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
        .run(context)
        .expect("error while running tauri application");
}
