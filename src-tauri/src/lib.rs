pub mod commands;
pub mod models;
pub mod services;

pub use commands::system::SystemState;
pub use services::shutdown_manager::ShutdownManager;

use commands::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let system_state = SystemState::new();
    let shutdown_manager = ShutdownManager::new();

    let is_cleaning_up = Arc::new(AtomicBool::new(false));
    let cleanup_done = Arc::new(AtomicBool::new(false));

    let is_cleaning_up_run = is_cleaning_up.clone();
    let cleanup_done_run = cleanup_done.clone();

    let app = tauri::Builder::default()
        .manage(system_state)
        .manage(shutdown_manager)
        .plugin(tauri_plugin_shell::init())
        .on_window_event(move |window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if is_cleaning_up.load(Ordering::SeqCst) {
                    api.prevent_close();
                    return;
                }
                is_cleaning_up.store(true, Ordering::SeqCst);
                api.prevent_close();

                let app_handle = window.app_handle().clone();
                let cleanup_done_clone = cleanup_done.clone();

                tokio::spawn(async move {
                    log::info!("Window close requested, starting graceful shutdown...");

                    let mgr = app_handle.state::<ShutdownManager>();
                    let count = mgr.managed_count().await;
                    if count > 0 {
                        log::info!(
                            "Cleaning up {} managed container(s) before exit",
                            count
                        );
                    }

                    if let Err(e) = mgr.graceful_shutdown().await {
                        log::error!("Graceful shutdown error: {}", e);
                    }

                    cleanup_done_clone.store(true, Ordering::SeqCst);
                    log::info!("Cleanup completed, exiting application");
                    app_handle.exit(0);
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            config::export_environment,
            config::import_environment,
            config::list_exports,
            config::delete_export,
            docker::check_docker_status,
            docker::list_containers,
            docker::start_container,
            docker::stop_container,
            docker::restart_container,
            docker::remove_container,
            docker::get_container_logs,
            docker::get_container_stats,
            docker::get_managed_container_count,
            node::check_node_manager,
            node::get_current_node_version,
            node::list_node_versions,
            node::switch_node_version,
            node::install_node_version,
            node::get_node_path,
            python::check_python_manager,
            python::get_current_python_version,
            python::list_python_versions,
            python::switch_python_version,
            python::install_python_version,
            python::get_python_path,
            system::get_system_stats,
            system::get_process_list,
            system::get_disk_info,
            system::kill_process,
            system::graceful_kill_process,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(move |app_handle, event| {
        if let tauri::RunEvent::ExitRequested { api, .. } = event {
            if cleanup_done_run.load(Ordering::SeqCst) {
                return;
            }

            if !is_cleaning_up_run.load(Ordering::SeqCst) {
                is_cleaning_up_run.store(true, Ordering::SeqCst);
                log::warn!("ExitRequested received, performing quick shutdown");

                let mgr = app_handle.state::<ShutdownManager>();
                let mgr_clone = mgr.inner().clone();
                let done_flag = cleanup_done_run.clone();
                let app_clone = app_handle.clone();

                tokio::spawn(async move {
                    if let Err(e) = mgr_clone.quick_shutdown().await {
                        log::error!("Quick shutdown error: {}", e);
                    }
                    done_flag.store(true, Ordering::SeqCst);
                    app_clone.exit(0);
                });
            }

            api.prevent_exit();
        }
    });
}
