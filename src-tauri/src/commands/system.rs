use crate::models::{DiskInfo, ProcessInfo, SystemStats};
use std::sync::{Arc, Mutex};
use sysinfo::{CpuExt, DiskExt, ProcessExt, System, SystemExt};
use tauri::{command, State};

pub struct SystemState {
    pub system: Arc<Mutex<System>>,
}

impl SystemState {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();
        Self {
            system: Arc::new(Mutex::new(system)),
        }
    }
}

#[command]
pub fn get_system_stats(state: State<SystemState>) -> Result<SystemStats, String> {
    let mut system = state
        .system
        .lock()
        .map_err(|e| format!("Failed to lock system state: {}", e))?;

    system.refresh_all();

    let cpu_usage = system
        .cpus()
        .iter()
        .map(|cpu| cpu.cpu_usage())
        .sum::<f32>()
        / system.cpus().len() as f32;

    let memory_total = system.total_memory();
    let memory_used = system.used_memory();
    let memory_free = system.free_memory();

    let disks = system.disks();
    let mut disk_total: u64 = 0;
    let mut disk_used: u64 = 0;
    let mut disk_free: u64 = 0;

    for disk in disks {
        disk_total += disk.total_space();
        disk_free += disk.available_space();
    }
    disk_used = disk_total.saturating_sub(disk_free);

    let load_avg = system.load_average();

    Ok(SystemStats {
        cpu_usage,
        memory_total,
        memory_used,
        memory_free,
        disk_total,
        disk_used,
        disk_free,
        load_average: [
            load_avg.one as f32,
            load_avg.five as f32,
            load_avg.fifteen as f32,
        ],
    })
}

#[command]
pub fn get_process_list(state: State<SystemState>) -> Result<Vec<ProcessInfo>, String> {
    let mut system = state
        .system
        .lock()
        .map_err(|e| format!("Failed to lock system state: {}", e))?;

    system.refresh_processes();

    Ok(system
        .processes()
        .iter()
        .take(50)
        .map(|(pid, process)| ProcessInfo {
            pid: pid.as_u32(),
            name: process.name().to_string(),
            cpu_usage: process.cpu_usage(),
            memory_usage: process.memory(),
        })
        .collect())
}

#[command]
pub fn get_disk_info(state: State<SystemState>) -> Result<Vec<DiskInfo>, String> {
    let mut system = state
        .system
        .lock()
        .map_err(|e| format!("Failed to lock system state: {}", e))?;

    system.refresh_disks();

    Ok(system
        .disks()
        .iter()
        .map(|disk| DiskInfo {
            name: disk.name().to_string_lossy().to_string(),
            mount_point: disk.mount_point().to_string_lossy().to_string(),
            total_space: disk.total_space(),
            used_space: disk.total_space().saturating_sub(disk.available_space()),
            free_space: disk.available_space(),
        })
        .collect())
}

#[command]
pub fn kill_process(state: State<SystemState>, pid: u32) -> Result<bool, String> {
    let mut system = state
        .system
        .lock()
        .map_err(|e| format!("Failed to lock system state: {}", e))?;

    system.refresh_processes();

    match system.processes().get(&sysinfo::Pid::from_u32(pid)) {
        Some(process) => Ok(process.kill()),
        None => Err(format!("Process with PID {} not found", pid)),
    }
}

#[command]
pub async fn graceful_kill_process(state: State<'_, SystemState>, pid: u32) -> Result<bool, String> {
    let system_arc = state.system.clone();

    let signal_sent = {
        let mut system = system_arc
            .lock()
            .map_err(|e| format!("Failed to lock system state: {}", e))?;
        system.refresh_processes();

        match system.processes().get(&sysinfo::Pid::from_u32(pid)) {
            Some(process) => {
                #[cfg(unix)]
                {
                    match process.kill_with(sysinfo::Signal::Term) {
                        Some(true) => {
                            log::info!("Sent SIGTERM to process {} ({})", pid, process.name());
                            true
                        }
                        Some(false) => {
                            log::warn!("Failed to send SIGTERM to process {}, force killing", pid);
                            return Ok(process.kill());
                        }
                        None => {
                            log::warn!("SIGTERM not available for process {}, force killing", pid);
                            return Ok(process.kill());
                        }
                    }
                }
                #[cfg(not(unix))]
                {
                    log::info!(
                        "Graceful termination not supported on this platform, force killing process {} ({})",
                        pid,
                        process.name()
                    );
                    return Ok(process.kill());
                }
            }
            None => return Err(format!("Process with PID {} not found", pid)),
        }
    };

    if signal_sent {
        let start = std::time::Instant::now();
        let timeout = std::time::Duration::from_secs(5);

        while start.elapsed() < timeout {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;

            let mut system = system_arc
                .lock()
                .map_err(|e| format!("Failed to lock system state: {}", e))?;
            system.refresh_processes();

            if system.processes().get(&sysinfo::Pid::from_u32(pid)).is_none() {
                log::info!("Process {} exited gracefully after SIGTERM", pid);
                return Ok(true);
            }
        }

        let mut system = system_arc
            .lock()
            .map_err(|e| format!("Failed to lock system state: {}", e))?;
        system.refresh_processes();

        match system.processes().get(&sysinfo::Pid::from_u32(pid)) {
            Some(process) => {
                log::warn!(
                    "Process {} ({}) did not exit after 5s, force killing",
                    pid,
                    process.name()
                );
                Ok(process.kill())
            }
            None => {
                log::info!("Process {} exited during grace period", pid);
                Ok(true)
            }
        }
    } else {
        Ok(false)
    }
}
