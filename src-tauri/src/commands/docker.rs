use crate::models::{Container, ContainerLogEntry, ContainerStats, PortMapping};
use crate::services::shutdown_manager::ShutdownManager;
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::{command, State};

#[derive(Debug, Serialize, Deserialize)]
pub struct DockerStatus {
    pub is_installed: bool,
    pub is_running: bool,
    pub version: Option<String>,
}

#[command]
pub async fn check_docker_status() -> Result<DockerStatus, String> {
    let docker = bollard::Docker::connect_with_local_defaults();

    match docker {
        Ok(docker) => {
            match docker.ping().await {
                Ok(_) => {
                    let version = docker.version().await.ok();
                    Ok(DockerStatus {
                        is_installed: true,
                        is_running: true,
                        version: version.and_then(|v| v.version),
                    })
                }
                Err(_) => Ok(DockerStatus {
                    is_installed: true,
                    is_running: false,
                    version: None,
                }),
            }
        }
        Err(_) => Ok(DockerStatus {
            is_installed: false,
            is_running: false,
            version: None,
        }),
    }
}

#[command]
pub async fn list_containers() -> Result<Vec<Container>, String> {
    let docker = bollard::Docker::connect_with_local_defaults()
        .map_err(|e| format!("Failed to connect to Docker: {}", e))?;

    let options = bollard::container::ListContainersOptions::<String> {
        all: true,
        ..Default::default()
    };

    let containers = docker
        .list_containers(Some(options))
        .await
        .map_err(|e| format!("Failed to list containers: {}", e))?;

    Ok(containers
        .into_iter()
        .map(|c| Container {
            id: c.id.unwrap_or_default(),
            name: c
                .names
                .and_then(|names| names.first().cloned())
                .unwrap_or_default()
                .trim_start_matches('/')
                .to_string(),
            image: c.image.unwrap_or_default(),
            state: c.state.unwrap_or_default(),
            ports: c
                .ports
                .unwrap_or_default()
                .into_iter()
                .map(|p| PortMapping {
                    ip: p.ip,
                    private_port: p.private_port.unwrap_or(0),
                    public_port: p.public_port,
                    protocol: p.type_.unwrap_or_default().to_string(),
                })
                .collect(),
            created: c.created.unwrap_or(0),
        })
        .collect())
}

#[command]
pub async fn start_container(
    id: String,
    shutdown_mgr: State<'_, ShutdownManager>,
) -> Result<bool, String> {
    let docker = bollard::Docker::connect_with_local_defaults()
        .map_err(|e| format!("Failed to connect to Docker: {}", e))?;

    docker
        .start_container::<String>(&id, None)
        .await
        .map(|_| true)
        .map_err(|e| format!("Failed to start container: {}", e))?;

    shutdown_mgr.register_container(id).await;
    log::info!("Container {} started and registered for shutdown tracking", &id[..8.min(id.len())]);
    Ok(true)
}

#[command]
pub async fn stop_container(
    id: String,
    shutdown_mgr: State<'_, ShutdownManager>,
) -> Result<bool, String> {
    let docker = bollard::Docker::connect_with_local_defaults()
        .map_err(|e| format!("Failed to connect to Docker: {}", e))?;

    let options = bollard::container::StopContainerOptions { t: 10 };

    docker
        .stop_container(&id, Some(options))
        .await
        .map(|_| true)
        .map_err(|e| format!("Failed to stop container: {}", e))?;

    shutdown_mgr.unregister_container(&id).await;
    log::info!("Container {} stopped and unregistered from shutdown tracking", &id[..8.min(id.len())]);
    Ok(true)
}

#[command]
pub async fn restart_container(
    id: String,
    shutdown_mgr: State<'_, ShutdownManager>,
) -> Result<bool, String> {
    let docker = bollard::Docker::connect_with_local_defaults()
        .map_err(|e| format!("Failed to connect to Docker: {}", e))?;

    let options = bollard::container::RestartContainerOptions { t: 10 };

    docker
        .restart_container(&id, Some(options))
        .await
        .map(|_| true)
        .map_err(|e| format!("Failed to restart container: {}", e))?;

    shutdown_mgr.register_container(id).await;
    Ok(true)
}

#[command]
pub async fn remove_container(
    id: String,
    shutdown_mgr: State<'_, ShutdownManager>,
) -> Result<bool, String> {
    let docker = bollard::Docker::connect_with_local_defaults()
        .map_err(|e| format!("Failed to connect to Docker: {}", e))?;

    let container_info = docker
        .inspect_container(&id, None)
        .await
        .ok();

    if let Some(ref info) = container_info {
        let state = info.state.as_ref();
        if state.map_or(false, |s| s.running.unwrap_or(false)) {
            log::info!("Container {} is running, stopping gracefully before removal", &id[..8.min(id.len())]);
            let stop_opts = bollard::container::StopContainerOptions { t: 15 };
            if let Err(e) = docker.stop_container(&id, Some(stop_opts)).await {
                log::warn!("Graceful stop failed for container {}: {}, force removing", &id[..8.min(id.len())], e);
            }
        }
    }

    let options = bollard::container::RemoveContainerOptions {
        force: false,
        ..Default::default()
    };

    let result = docker
        .remove_container(&id, Some(options))
        .await
        .map(|_| true)
        .map_err(|e| format!("Failed to remove container: {}", e));

    if result.is_ok() {
        shutdown_mgr.unregister_container(&id).await;
        log::info!("Container {} removed and unregistered", &id[..8.min(id.len())]);
    }

    result
}

#[command]
pub async fn get_container_logs(id: String, tail: Option<i64>) -> Result<Vec<ContainerLogEntry>, String> {
    let docker = bollard::Docker::connect_with_local_defaults()
        .map_err(|e| format!("Failed to connect to Docker: {}", e))?;

    let tail_value = tail.unwrap_or(100);
    let options = bollard::container::LogsOptions::<String> {
        stdout: true,
        stderr: true,
        tail: tail_value.to_string(),
        timestamps: true,
        ..Default::default()
    };

    let logs = docker
        .logs(&id, Some(options))
        .await
        .map_err(|e| format!("Failed to get container logs: {}", e))?;

    let mut entries = Vec::new();
    for log in logs {
        if let Ok(log) = log {
            let message = log.to_string();
            let parts: Vec<&str> = message.splitn(2, ' ').collect();
            if parts.len() == 2 {
                entries.push(ContainerLogEntry {
                    timestamp: parts[0].to_string(),
                    message: parts[1].to_string(),
                });
            } else {
                entries.push(ContainerLogEntry {
                    timestamp: String::new(),
                    message,
                });
            }
        }
    }

    Ok(entries)
}

#[command]
pub async fn get_container_stats(id: String) -> Result<ContainerStats, String> {
    let docker = bollard::Docker::connect_with_local_defaults()
        .map_err(|e| format!("Failed to connect to Docker: {}", e))?;

    let options = bollard::container::StatsOptions {
        stream: false,
        one_shot: true,
    };

    let mut stats = docker
        .stats(&id, Some(options))
        .await
        .map_err(|e| format!("Failed to get container stats: {}", e))?;

    if let Some(Ok(stat)) = stats.next().await {
        let cpu_delta = stat.cpu_stats.cpu_usage.total_usage
            - stat.precpu_stats.cpu_usage.total_usage;
        let system_delta = stat.cpu_stats.system_cpu_usage
            - stat.precpu_stats.system_cpu_usage;
        let num_cpus = stat.cpu_stats.online_cpus.unwrap_or(1) as f64;

        let cpu_percent = if system_delta > 0 {
            (cpu_delta as f64 / system_delta as f64) * num_cpus * 100.0
        } else {
            0.0
        };

        Ok(ContainerStats {
            cpu_percent,
            memory_usage: stat.memory_stats.usage.unwrap_or(0),
            memory_limit: stat.memory_stats.limit.unwrap_or(0),
            network_rx: stat
                .networks
                .as_ref()
                .and_then(|n| n.values().next().map(|v| v.rx_bytes))
                .unwrap_or(0),
            network_tx: stat
                .networks
                .as_ref()
                .and_then(|n| n.values().next().map(|v| v.tx_bytes))
                .unwrap_or(0),
        })
    } else {
        Err("Failed to get container stats".to_string())
    }
}

#[command]
pub async fn get_managed_container_count(
    shutdown_mgr: State<'_, ShutdownManager>,
) -> Result<usize, String> {
    Ok(shutdown_mgr.managed_count().await)
}
