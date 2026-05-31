use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentConfig {
    pub version: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: i64,
    pub containers: Vec<ContainerConfig>,
    pub node: Option<NodeEnvironment>,
    pub python: Option<PythonEnvironment>,
    pub env_vars: Vec<EnvVar>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerConfig {
    pub name: String,
    pub image: String,
    pub ports: Vec<PortMappingConfig>,
    pub env_vars: Vec<EnvVar>,
    pub volumes: Vec<VolumeConfig>,
    pub command: Option<Vec<String>>,
    pub entrypoint: Option<Vec<String>>,
    pub restart_policy: String,
    pub network_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortMappingConfig {
    pub host_port: u16,
    pub container_port: u16,
    pub protocol: String,
    pub host_ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeConfig {
    pub host_path: String,
    pub container_path: String,
    pub read_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvVar {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeEnvironment {
    pub version: String,
    pub manager: String,
    pub global_packages: Vec<NpmPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpmPackage {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PythonEnvironment {
    pub version: String,
    pub manager: String,
    pub packages: Vec<PipPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipPackage {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub path: String,
    pub filename: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub success: bool,
    pub message: String,
    pub containers_imported: usize,
    pub packages_installed: usize,
    pub errors: Vec<String>,
}
