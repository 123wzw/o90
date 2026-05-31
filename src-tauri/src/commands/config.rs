use crate::models::{
    ContainerConfig, EnvironmentConfig, EnvVar, ExportResult, ImportResult, NodeEnvironment,
    NpmPackage, PipPackage, PortMappingConfig, PythonEnvironment, VolumeConfig,
};
use anyhow::{anyhow, Result};
use bollard::container::{Config, CreateContainerOptions, ListContainersOptions};
use bollard::Docker;
use log::{error, info, warn};
use serde_json;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{command, AppHandle, Manager};
use which::which;

#[command]
pub async fn export_environment(
    app_handle: AppHandle,
    name: String,
    description: Option<String>,
    include_containers: bool,
    include_node: bool,
    include_python: bool,
    include_env_vars: bool,
) -> Result<ExportResult, String> {
    info!("Exporting environment: {}", name);

    let mut config = EnvironmentConfig {
        version: "1.0".to_string(),
        name: name.clone(),
        description,
        created_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0),
        containers: Vec::new(),
        node: None,
        python: None,
        env_vars: Vec::new(),
    };

    if include_containers {
        match export_containers().await {
            Ok(containers) => {
                config.containers = containers;
                info!("Exported {} containers", config.containers.len());
            }
            Err(e) => warn!("Failed to export containers: {}", e),
        }
    }

    if include_node {
        match export_node_environment() {
            Ok(node) => {
                config.node = Some(node);
                info!("Exported Node.js environment");
            }
            Err(e) => warn!("Failed to export Node.js environment: {}", e),
        }
    }

    if include_python {
        match export_python_environment() {
            Ok(python) => {
                config.python = Some(python);
                info!("Exported Python environment");
            }
            Err(e) => warn!("Failed to export Python environment: {}", e),
        }
    }

    if include_env_vars {
        config.env_vars = export_env_vars();
        info!("Exported {} environment variables", config.env_vars.len());
    }

    let filename = format!(
        "{}-{}.json",
        name.to_lowercase().replace(' ', "-"),
        config.created_at
    );

    let mut path = app_handle
        .path()
        .document_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    path.push("DevBox");
    path.push("exports");
    fs::create_dir_all(&path).map_err(|e| format!("Failed to create export directory: {}", e))?;
    path.push(&filename);

    let json = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;

    fs::write(&path, json).map_err(|e| format!("Failed to write config file: {}", e))?;

    let size = fs::metadata(&path)
        .map(|m| m.len())
        .unwrap_or(0);

    info!("Environment exported to: {:?}", path);

    Ok(ExportResult {
        path: path.to_string_lossy().to_string(),
        filename,
        size,
    })
}

#[command]
pub async fn import_environment(
    app_handle: AppHandle,
    file_path: String,
    import_containers: bool,
    import_node: bool,
    import_python: bool,
    import_env_vars: bool,
    dry_run: bool,
) -> Result<ImportResult, String> {
    info!("Importing environment from: {}", file_path);

    let path = PathBuf::from(&file_path);
    if !path.exists() {
        return Err(format!("File not found: {}", file_path));
    }

    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read config file: {}", e))?;

    let config: EnvironmentConfig = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse config file: {}", e))?;

    let mut result = ImportResult {
        success: true,
        message: String::new(),
        containers_imported: 0,
        packages_installed: 0,
        errors: Vec::new(),
    };

    if dry_run {
        result.message = format!(
            "Dry run completed. Would import {} containers, {} Node.js packages, {} Python packages",
            config.containers.len(),
            config.node.as_ref().map(|n| n.global_packages.len()).unwrap_or(0),
            config.python.as_ref().map(|p| p.packages.len()).unwrap_or(0)
        );
        return Ok(result);
    }

    if import_containers && !config.containers.is_empty() {
        match import_containers(&config.containers).await {
            Ok(count) => {
                result.containers_imported = count;
                info!("Imported {} containers", count);
            }
            Err(e) => {
                result.errors.push(format!("Container import failed: {}", e));
                result.success = false;
            }
        }
    }

    if import_node && config.node.is_some() {
        match import_node_environment(config.node.as_ref().unwrap()).await {
            Ok(count) => {
                result.packages_installed += count;
                info!("Installed {} Node.js packages", count);
            }
            Err(e) => {
                result.errors.push(format!("Node.js import failed: {}", e));
                result.success = false;
            }
        }
    }

    if import_python && config.python.is_some() {
        match import_python_environment(config.python.as_ref().unwrap()).await {
            Ok(count) => {
                result.packages_installed += count;
                info!("Installed {} Python packages", count);
            }
            Err(e) => {
                result.errors.push(format!("Python import failed: {}", e));
                result.success = false;
            }
        }
    }

    if import_env_vars && !config.env_vars.is_empty() {
        import_env_vars(&config.env_vars);
        info!("Set {} environment variables", config.env_vars.len());
    }

    result.message = if result.success {
        format!(
            "Successfully imported {} containers and {} packages",
            result.containers_imported, result.packages_installed
        )
    } else {
        format!(
            "Import completed with {} errors",
            result.errors.len()
        )
    };

    Ok(result)
}

#[command]
pub fn list_exports(app_handle: AppHandle) -> Result<Vec<ExportResult>, String> {
    let mut path = app_handle
        .path()
        .document_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    path.push("DevBox");
    path.push("exports");

    if !path.exists() {
        return Ok(Vec::new());
    }

    let mut exports = Vec::new();
    for entry in fs::read_dir(&path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let file_path = entry.path();
        if file_path.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Ok(metadata) = fs::metadata(&file_path) {
                exports.push(ExportResult {
                    path: file_path.to_string_lossy().to_string(),
                    filename: entry.file_name().to_string_lossy().to_string(),
                    size: metadata.len(),
                });
            }
        }
    }

    exports.sort_by(|a, b| b.filename.cmp(&a.filename));
    Ok(exports)
}

#[command]
pub fn delete_export(file_path: String) -> Result<bool, String> {
    let path = PathBuf::from(&file_path);
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("Failed to delete file: {}", e))?;
        info!("Deleted export: {}", file_path);
        Ok(true)
    } else {
        Err(format!("File not found: {}", file_path))
    }
}

async fn export_containers() -> Result<Vec<ContainerConfig>> {
    let docker = Docker::connect_with_local_defaults()?;
    docker.ping().await?;

    let options = ListContainersOptions::<String> {
        all: true,
        ..Default::default()
    };

    let containers = docker.list_containers(Some(options)).await?;
    let mut result = Vec::new();

    for container in containers {
        let name = container
            .names
            .and_then(|names| names.first().cloned())
            .unwrap_or_default()
            .trim_start_matches('/')
            .to_string();

        let inspect = docker
            .inspect_container(&container.id.clone().unwrap_or_default(), None)
            .await
            .ok();

        let ports = container
            .ports
            .unwrap_or_default()
            .into_iter()
            .map(|p| PortMappingConfig {
                host_port: p.public_port.unwrap_or(0) as u16,
                container_port: p.private_port.unwrap_or(0) as u16,
                protocol: p.type_.unwrap_or_default().to_string(),
                host_ip: p.ip,
            })
            .collect();

        let env_vars = inspect
            .as_ref()
            .and_then(|i| i.config.as_ref())
            .and_then(|c| c.env.clone())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|e| {
                let parts: Vec<&str> = e.splitn(2, '=').collect();
                if parts.len() == 2 {
                    Some(EnvVar {
                        key: parts[0].to_string(),
                        value: parts[1].to_string(),
                    })
                } else {
                    None
                }
            })
            .collect();

        let volumes = inspect
            .as_ref()
            .and_then(|i| i.host_config.as_ref())
            .and_then(|h| h.binds.clone())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|b| {
                let parts: Vec<&str> = b.split(':').collect();
                match parts.len() {
                    2 => Some(VolumeConfig {
                        host_path: parts[0].to_string(),
                        container_path: parts[1].to_string(),
                        read_only: false,
                    }),
                    3 => Some(VolumeConfig {
                        host_path: parts[0].to_string(),
                        container_path: parts[1].to_string(),
                        read_only: parts[2].contains('r') && parts[2].contains('o'),
                    }),
                    _ => None,
                }
            })
            .collect();

        result.push(ContainerConfig {
            name,
            image: container.image.unwrap_or_default(),
            ports,
            env_vars,
            volumes,
            command: None,
            entrypoint: None,
            restart_policy: inspect
                .as_ref()
                .and_then(|i| i.host_config.as_ref())
                .and_then(|h| h.restart_policy.as_ref())
                .and_then(|r| r.name.clone())
                .unwrap_or_else(|| "no".to_string()),
            network_mode: inspect
                .as_ref()
                .and_then(|i| i.host_config.as_ref())
                .and_then(|h| h.network_mode.clone()),
        });
    }

    Ok(result)
}

fn export_node_environment() -> Result<NodeEnvironment> {
    let (manager, version) = if which("fnm").is_ok() {
        let output = std::process::Command::new("fnm")
            .args(["current"])
            .output()?;
        let version = String::from_utf8_lossy(&output.stdout)
            .trim()
            .trim_start_matches('v')
            .to_string();
        ("fnm".to_string(), version)
    } else if which("node").is_ok() {
        let output = std::process::Command::new("node")
            .args(["--version"])
            .output()?;
        let version = String::from_utf8_lossy(&output.stdout)
            .trim()
            .trim_start_matches('v')
            .to_string();
        ("system".to_string(), version)
    } else {
        return Err(anyhow!("Node.js not found"));
    };

    let global_packages = if which("npm").is_ok() {
        let output = std::process::Command::new("npm")
            .args(["list", "-g", "--json", "--depth=0"])
            .output()?;
        parse_npm_packages(&String::from_utf8_lossy(&output.stdout))
    } else {
        Vec::new()
    };

    Ok(NodeEnvironment {
        version,
        manager,
        global_packages,
    })
}

fn export_python_environment() -> Result<PythonEnvironment> {
    let (manager, version) = if which("pyenv").is_ok() {
        let output = std::process::Command::new("pyenv")
            .args(["version-name"])
            .output()?;
        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        ("pyenv".to_string(), version)
    } else if which("python3").is_ok() {
        let output = std::process::Command::new("python3")
            .args(["--version"])
            .output()?;
        let version = String::from_utf8_lossy(&output.stdout)
            .trim()
            .trim_start_matches("Python ")
            .to_string();
        ("system".to_string(), version)
    } else if which("python").is_ok() {
        let output = std::process::Command::new("python")
            .args(["--version"])
            .output()?;
        let version = String::from_utf8_lossy(&output.stdout)
            .trim()
            .trim_start_matches("Python ")
            .to_string();
        ("system".to_string(), version)
    } else {
        return Err(anyhow!("Python not found"));
    };

    let packages = if which("pip").is_ok() || which("pip3").is_ok() {
        let pip_cmd = if which("pip3").is_ok() { "pip3" } else { "pip" };
        let output = std::process::Command::new(pip_cmd)
            .args(["list", "--format=freeze"])
            .output()?;
        parse_pip_packages(&String::from_utf8_lossy(&output.stdout))
    } else {
        Vec::new()
    };

    Ok(PythonEnvironment {
        version,
        manager,
        packages,
    })
}

fn export_env_vars() -> Vec<EnvVar> {
    let relevant_keys = [
        "PATH",
        "HOME",
        "USER",
        "LANG",
        "LC_ALL",
        "NODE_ENV",
        "PYTHONPATH",
        "JAVA_HOME",
        "GOPATH",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "NVM_DIR",
        "FNM_DIR",
        "PYENV_ROOT",
        "DOCKER_HOST",
    ];

    let mut vars = Vec::new();
    for key in relevant_keys.iter() {
        if let Ok(value) = std::env::var(key) {
            vars.push(EnvVar {
                key: key.to_string(),
                value,
            });
        }
    }
    vars
}

async fn import_containers(containers: &[ContainerConfig]) -> Result<usize> {
    let docker = Docker::connect_with_local_defaults()?;
    docker.ping().await?;

    let mut count = 0;
    for config in containers {
        let env: Vec<String> = config
            .env_vars
            .iter()
            .map(|e| format!("{}={}", e.key, e.value))
            .collect();

        let port_bindings = std::collections::HashMap::new();

        let container_config = Config {
            image: Some(config.image.clone()),
            env: Some(env),
            ..Default::default()
        };

        let options = CreateContainerOptions {
            name: config.name.clone(),
            ..Default::default()
        };

        match docker.create_container(Some(options), container_config).await {
            Ok(_) => {
                count += 1;
                info!("Created container: {}", config.name);
            }
            Err(e) => {
                warn!("Failed to create container {}: {}", config.name, e);
            }
        }
    }

    Ok(count)
}

async fn import_node_environment(node: &NodeEnvironment) -> Result<usize> {
    let mut count = 0;

    if which("npm").is_ok() {
        for pkg in &node.global_packages {
            let pkg_spec = format!("{}@{}", pkg.name, pkg.version);
            let status = std::process::Command::new("npm")
                .args(["install", "-g", &pkg_spec])
                .status()
                .map_err(|e| anyhow!("Failed to install {}: {}", pkg.name, e))?;
            if status.success() {
                count += 1;
            }
        }
    }

    Ok(count)
}

async fn import_python_environment(python: &PythonEnvironment) -> Result<usize> {
    let mut count = 0;
    let pip_cmd = if which("pip3").is_ok() { "pip3" } else { "pip" };

    for pkg in &python.packages {
        let pkg_spec = format!("{}=={}", pkg.name, pkg.version);
        let status = std::process::Command::new(pip_cmd)
            .args(["install", &pkg_spec])
            .status()
            .map_err(|e| anyhow!("Failed to install {}: {}", pkg.name, e))?;
        if status.success() {
            count += 1;
        }
    }

    Ok(count)
}

fn import_env_vars(vars: &[EnvVar]) {
    for var in vars {
        std::env::set_var(&var.key, &var.value);
    }
}

fn parse_npm_packages(json_str: &str) -> Vec<NpmPackage> {
    let mut packages = Vec::new();
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(json_str) {
        if let Some(deps) = json.get("dependencies").and_then(|d| d.as_object()) {
            for (name, info) in deps {
                if let Some(version) = info.get("version").and_then(|v| v.as_str()) {
                    packages.push(NpmPackage {
                        name: name.clone(),
                        version: version.to_string(),
                    });
                }
            }
        }
    }
    packages
}

fn parse_pip_packages(output: &str) -> Vec<PipPackage> {
    output
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.splitn(2, "==").collect();
            if parts.len() == 2 {
                Some(PipPackage {
                    name: parts[0].to_string(),
                    version: parts[1].to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}
