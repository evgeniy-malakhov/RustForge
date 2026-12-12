#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod branches;
mod commands;
mod operations;
mod players;
mod plugin_manager;
mod remote;
mod scheduling;
mod server;
mod state;
mod world;

use commands::*;
use serde_json::json;
use state::App;
use tauri::{Emitter, Manager};

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|handle, _, _| {
            if let Some(window) = handle.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let data = app.path().app_local_data_dir()?;
            app.manage(App::open(data).map_err(std::io::Error::other)?);
            tauri::async_runtime::spawn(scheduling::run(app.handle().clone()));
            tauri::async_runtime::spawn(activity::run(app.handle().clone()));
            tauri::async_runtime::spawn(players::run(app.handle().clone()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            workspace,
            save_profile,
            remove_profile,
            server_status,
            console_logs,
            server_output,
            console_command,
            player_list,
            players::player_directory,
            players::player_detail,
            players::open_player_profile,
            players::analytics::player_analytics,
            players::player_fights,
            players::recent_game_events,
            players::player_telemetry_state,
            players::enable_player_telemetry,
            players::set_player_provider,
            players::enrich_player,
            players::moderation::moderation_action,
            players::moderation::moderation_history,
            players::moderation::player_loadouts,
            players::moderation::save_loadout,
            server_action,
            server::framework_status,
            server::install_framework,
            branches::branch_catalog,
            branches::build_status,
            plugin_manager::plugin_catalog,
            plugin_manager::plugin_release,
            plugin_manager::installed_plugins,
            plugin_manager::install_plugin,
            plugin_manager::import_plugin,
            plugin_manager::manage_plugin,
            plugin_manager::plugin_config,
            plugin_manager::apply_plugin_config,
            plugin_manager::open_plugin_config,
            list_files,
            read_file,
            download_file,
            write_file,
            manage_file,
            panel_request,
            save_note,
            add_schedule,
            remove_schedule,
            operations::operation_history,
            operations::decide_operation,
            open_console,
            open_server_window,
            activity::chat_lines,
            activity::world_activity,
            world::map_files,
            world::open_fight_map,
            world::render_world,
            world::world_backups,
            world::restore_world,
            world::verify_world_backup,
            world::interrupted_maintenance,
            world::recover_maintenance,
        ])
        .build(tauri::generate_context!())
        .expect("Could not initialize RustForge");
    app.run(|handle, event| {
        if let tauri::RunEvent::WindowEvent { label, event: tauri::WindowEvent::CloseRequested { api, .. }, .. } = event {
            if label != "main" { return; }
            let app = handle.state::<App>();
            if let Ok(mut runtime) = app.runtime.lock() {
                let ids: Vec<String> = runtime.servers.keys().cloned().collect();
                let running = ids.iter().any(|id| runtime.pid(id).ok().flatten().is_some());
                if running || !runtime.operations.is_empty() {
                    api.prevent_close();
                    let _ = handle.emit("close-blocked", json!("Stop local servers and let active jobs finish before closing RustForge."));
                }
            };
            activity::flush(&app);
        }
    });
}
