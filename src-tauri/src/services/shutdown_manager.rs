use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::Mutex;
use log::{info, warn, error};

#[derive(Clone)]
pub struct ShutdownManager {
    managed_containers: Arc<Mutex<HashSet<String>>>,
}

impl ShutdownManager {
    pub fn new() -> Self {
        Self {
            managed_containers: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub async fn register_container(&self, id: String) {
        let short_id = &id[..8.min(id.len())];
        let mut containers = self.managed_containers.lock().await;
        info!("Registering container {} for shutdown tracking", short_id);
        containers.insert(id);
    }

    pub async fn unregister_container(&self, id: &str) {
        let short_id = &id[..8.min(id.len())];
        let mut containers = self.managed_containers.lock().await;
        info!("Unregistering container {} from shutdown tracking", short_id);
        containers.remove(id);
    }

    pub async fn managed_count(&self) -> usize {
        let containers = self.managed_containers.lock().await;
        containers.len()
    }

    pub async fn graceful_shutdown(&self) -> Result<(), String> {
        let container_ids: Vec<String> = {
            let containers = self.managed_containers.lock().await;
            containers.iter().cloned().collect()
        };

        if container_ids.is_empty() {
            info!("No managed containers to clean up");
            return Ok(());
        }

        info!(
            "Starting graceful shutdown for {} container(s)",
            container_ids.len()
        );

        let docker = match bollard::Docker::connect_with_local_defaults() {
            Ok(d) => d,
            Err(e) => {
                warn!(
                    "Cannot connect to Docker during shutdown: {}. Skipping container cleanup.",
                    e
                );
                return Ok(());
            }
        };

        if docker.ping().await.is_err() {
            warn!("Docker daemon not running during shutdown. Skipping container cleanup.");
            return Ok(());
        }

        let mut failed_ids: Vec<String> = Vec::new();
        for id in &container_ids {
            let short_id = &id[..8.min(id.len())];
            info!("Stopping container {} gracefully (SIGTERM + 30s timeout)...", short_id);
            match Self::stop_container_graceful(&docker, id).await {
                Ok(()) => info!("Container {} stopped gracefully", short_id),
                Err(e) => {
                    warn!(
                        "Graceful stop failed for container {}: {}. Will force kill.",
                        short_id, e
                    );
                    failed_ids.push(id.clone());
                }
            }
        }

        for id in &failed_ids {
            let short_id = &id[..8.min(id.len())];
            warn!("Force killing container {}...", short_id);
            match Self::kill_container(&docker, id).await {
                Ok(()) => warn!("Container {} force killed", short_id),
                Err(e) => error!("Failed to force kill container {}: {}", short_id, e),
            }
        }

        {
            let mut containers = self.managed_containers.lock().await;
            containers.clear();
        }

        info!("Graceful shutdown completed");
        Ok(())
    }

    pub async fn quick_shutdown(&self) -> Result<(), String> {
        let container_ids: Vec<String> = {
            let containers = self.managed_containers.lock().await;
            containers.iter().cloned().collect()
        };

        if container_ids.is_empty() {
            return Ok(());
        }

        warn!(
            "Performing quick shutdown for {} container(s)",
            container_ids.len()
        );

        let docker = match bollard::Docker::connect_with_local_defaults() {
            Ok(d) => d,
            Err(_) => return Ok(()),
        };

        if docker.ping().await.is_err() {
            return Ok(());
        }

        for id in &container_ids {
            let _ = Self::kill_container(&docker, id).await;
        }

        {
            let mut containers = self.managed_containers.lock().await;
            containers.clear();
        }

        Ok(())
    }

    async fn stop_container_graceful(
        docker: &bollard::Docker,
        id: &str,
    ) -> Result<(), String> {
        let options = bollard::container::StopContainerOptions { t: 30 };

        match tokio::time::timeout(
            std::time::Duration::from_secs(35),
            docker.stop_container(id, Some(options)),
        )
        .await
        {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(format!("Docker stop error: {}", e)),
            Err(_) => Err("Docker stop timed out after 35 seconds".to_string()),
        }
    }

    async fn kill_container(docker: &bollard::Docker, id: &str) -> Result<(), String> {
        docker
            .kill_container::<String>(id, None)
            .await
            .map(|_| ())
            .map_err(|e| format!("Docker kill error: {}", e))
    }
}
