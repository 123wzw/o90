use crate::models::{NodeVersion, VersionManagerInfo};
use anyhow::Result;
use regex::Regex;
use std::path::PathBuf;
use std::process::Command;
use tauri::command;
use which::which;

fn command_exists(cmd: &str) -> bool {
    which(cmd).is_ok()
}

fn run_command(cmd: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(cmd)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to execute {}: {}", cmd, e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(format!("Command failed: {}", stderr))
    }
}

#[command]
pub fn check_node_manager() -> Result<VersionManagerInfo, String> {
    if command_exists("nvm") {
        let version = run_command("nvm", &["--version"]).unwrap_or_default();
        return Ok(VersionManagerInfo {
            name: "nvm".to_string(),
            version: version.trim().to_string(),
            is_installed: true,
            path: which("nvm")
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
        });
    }

    if command_exists("fnm") {
        let version = run_command("fnm", &["--version"]).unwrap_or_default();
        return Ok(VersionManagerInfo {
            name: "fnm".to_string(),
            version: version.trim().to_string(),
            is_installed: true,
            path: which("fnm")
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
        });
    }

    Ok(VersionManagerInfo {
        name: "none".to_string(),
        version: String::new(),
        is_installed: false,
        path: String::new(),
    })
}

#[command]
pub fn get_current_node_version() -> Result<String, String> {
    run_command("node", &["--version"])
        .map(|v| v.trim().trim_start_matches('v').to_string())
}

#[command]
pub fn list_node_versions() -> Result<Vec<NodeVersion>, String> {
    let manager = check_node_manager()?;
    let current_version = get_current_node_version().unwrap_or_default();

    let mut versions: Vec<NodeVersion> = Vec::new();

    match manager.name.as_str() {
        "nvm" => {
            let output = run_command("nvm", &["ls"])?;
            let re = Regex::new(r"(?:\*?\s*)v?(\d+\.\d+\.\d+)(?:\s*\(default\))?").unwrap();
            
            for line in output.lines() {
                if let Some(caps) = re.captures(line) {
                    let version = caps.get(1).unwrap().as_str().to_string();
                    let is_default = line.contains("default");
                    let is_current = version == current_version;
                    
                    versions.push(NodeVersion {
                        version,
                        is_default,
                        is_current,
                        path: String::new(),
                    });
                }
            }
        }
        "fnm" => {
            let output = run_command("fnm", &["list"])?;
            let re = Regex::new(r"(?:\*?\s*)v?(\d+\.\d+\.\d+)").unwrap();
            
            for line in output.lines() {
                if let Some(caps) = re.captures(line) {
                    let version = caps.get(1).unwrap().as_str().to_string();
                    let is_default = line.contains("default") || line.contains("*");
                    let is_current = version == current_version;
                    
                    versions.push(NodeVersion {
                        version,
                        is_default,
                        is_current,
                        path: String::new(),
                    });
                }
            }
        }
        _ => {
            if let Ok(version) = get_current_node_version() {
                versions.push(NodeVersion {
                    version,
                    is_default: true,
                    is_current: true,
                    path: which("node")
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default(),
                });
            }
        }
    }

    versions.sort_by(|a, b| {
        let a_parts: Vec<u32> = a.version.split('.').filter_map(|s| s.parse().ok()).collect();
        let b_parts: Vec<u32> = b.version.split('.').filter_map(|s| s.parse().ok()).collect();
        b_parts.cmp(&a_parts)
    });

    Ok(versions)
}

#[command]
pub fn switch_node_version(version: String) -> Result<bool, String> {
    let manager = check_node_manager()?;

    match manager.name.as_str() {
        "nvm" => {
            run_command("nvm", &["use", &version])?;
            Ok(true)
        }
        "fnm" => {
            run_command("fnm", &["use", &version])?;
            Ok(true)
        }
        _ => Err("No Node version manager installed".to_string()),
    }
}

#[command]
pub fn install_node_version(version: String) -> Result<bool, String> {
    let manager = check_node_manager()?;

    match manager.name.as_str() {
        "nvm" => {
            run_command("nvm", &["install", &version])?;
            Ok(true)
        }
        "fnm" => {
            run_command("fnm", &["install", &version])?;
            Ok(true)
        }
        _ => Err("No Node version manager installed".to_string()),
    }
}

#[command]
pub fn get_node_path(version: Option<String>) -> Result<PathBuf, String> {
    if let Some(v) = version {
        let manager = check_node_manager()?;
        
        if manager.name == "nvm" {
            let output = run_command("nvm", &["which", &v])?;
            return Ok(PathBuf::from(output.trim()));
        }
    }
    
    which("node")
        .map_err(|e| format!("Node not found: {}", e))
}
