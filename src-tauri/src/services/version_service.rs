use crate::models::{NodeVersion, PythonVersion};
use anyhow::{anyhow, Result};
use std::process::Command;

pub struct VersionService;

impl VersionService {
    pub fn new() -> Self {
        Self
    }

    pub fn get_command_version(cmd: &str, args: &[&str]) -> Result<String> {
        let output = Command::new(cmd).args(args).output()?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(anyhow!(
                "Command failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }

    pub fn parse_semver(version: &str) -> String {
        version
            .trim()
            .trim_start_matches('v')
            .trim_start_matches("Python ")
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_semver() {
        assert_eq!(VersionService::parse_semver("v18.17.0"), "18.17.0");
        assert_eq!(VersionService::parse_semver("Python 3.11.4"), "3.11.4");
        assert_eq!(VersionService::parse_semver("20.10.0"), "20.10.0");
    }

    #[test]
    fn test_version_comparison() {
        let versions = ["18.17.0", "20.10.0", "16.20.0"];
        let mut sorted: Vec<&str> = versions.clone().into();
        sorted.sort_by(|a, b| {
            let a_parts: Vec<u32> = a.split('.').filter_map(|s| s.parse().ok()).collect();
            let b_parts: Vec<u32> = b.split('.').filter_map(|s| s.parse().ok()).collect();
            b_parts.cmp(&a_parts)
        });
        assert_eq!(sorted, ["20.10.0", "18.17.0", "16.20.0"]);
    }
}
