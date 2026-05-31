use crate::models::{PythonVersion, VersionManagerInfo};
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
pub fn check_python_manager() -> Result<VersionManagerInfo, String> {
    if command_exists("pyenv") {
        let version = run_command("pyenv", &["--version"]).unwrap_or_default();
        return Ok(VersionManagerInfo {
            name: "pyenv".to_string(),
            version: version.trim().to_string(),
            is_installed: true,
            path: which("pyenv")
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
        });
    }

    if command_exists("conda") {
        let version = run_command("conda", &["--version"]).unwrap_or_default();
        return Ok(VersionManagerInfo {
            name: "conda".to_string(),
            version: version.trim().to_string(),
            is_installed: true,
            path: which("conda")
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
pub fn get_current_python_version() -> Result<String, String> {
    if let Ok(version) = run_command("python3", &["--version"]) {
        return Ok(version.trim().trim_start_matches("Python ").to_string());
    }
    
    run_command("python", &["--version"])
        .map(|v| v.trim().trim_start_matches("Python ").to_string())
}

#[command]
pub fn list_python_versions() -> Result<Vec<PythonVersion>, String> {
    let manager = check_python_manager()?;
    let current_version = get_current_python_version().unwrap_or_default();

    let mut versions: Vec<PythonVersion> = Vec::new();

    match manager.name.as_str() {
        "pyenv" => {
            let output = run_command("pyenv", &["versions"])?;
            let re = Regex::new(r"(?:\*?\s*)(\d+\.\d+\.\d+)(?:\s*\(set by.*\))?").unwrap();
            
            for line in output.lines() {
                if let Some(caps) = re.captures(line) {
                    let version = caps.get(1).unwrap().as_str().to_string();
                    let is_default = line.contains("*");
                    let is_current = version == current_version;
                    
                    versions.push(PythonVersion {
                        version,
                        is_default,
                        is_current,
                        path: String::new(),
                    });
                }
            }
        }
        "conda" => {
            let output = run_command("conda", &["env", "list"])?;
            let re = Regex::new(r"^(\S+)\s+(\S+)").unwrap();
            
            for (i, line) in output.lines().enumerate() {
                if i == 0 || line.starts_with('#') {
                    continue;
                }
                if let Some(caps) = re.captures(line) {
                    let name = caps.get(1).unwrap().as_str().to_string();
                    let path = caps.get(2).unwrap().as_str().to_string();
                    let is_current = line.contains('*');
                    
                    let version = if name == "base" {
                        get_current_python_version().unwrap_or_default()
                    } else {
                        name.clone()
                    };
                    
                    versions.push(PythonVersion {
                        version,
                        is_default: name == "base",
                        is_current,
                        path,
                    });
                }
            }
        }
        _ => {
            if let Ok(version) = get_current_python_version() {
                versions.push(PythonVersion {
                    version,
                    is_default: true,
                    is_current: true,
                    path: which("python3")
                        .or_else(|_| which("python"))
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
pub fn switch_python_version(version: String) -> Result<bool, String> {
    let manager = check_python_manager()?;

    match manager.name.as_str() {
        "pyenv" => {
            run_command("pyenv", &["global", &version])?;
            Ok(true)
        }
        "conda" => {
            run_command("conda", &["activate", &version])?;
            Ok(true)
        }
        _ => Err("No Python version manager installed".to_string()),
    }
}

#[command]
pub fn install_python_version(version: String) -> Result<bool, String> {
    let manager = check_python_manager()?;

    match manager.name.as_str() {
        "pyenv" => {
            run_command("pyenv", &["install", &version])?;
            Ok(true)
        }
        "conda" => {
            run_command("conda", &["create", "-n", &format!("python{}", version), "python", &version, "-y"])?;
            Ok(true)
        }
        _ => Err("No Python version manager installed".to_string()),
    }
}

#[command]
pub fn get_python_path(version: Option<String>) -> Result<PathBuf, String> {
    if let Some(v) = version {
        let manager = check_python_manager()?;
        
        if manager.name == "pyenv" {
            let output = run_command("pyenv", &["which", "python"])?;
            return Ok(PathBuf::from(output.trim()));
        }
    }
    
    which("python3")
        .or_else(|_| which("python"))
        .map_err(|e| format!("Python not found: {}", e))
}
