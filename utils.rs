use crate::{gotify, setup, types::Config};
use anyhow::{Result, anyhow};
use log::debug;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[cfg(windows)]
use auto_launch::AutoLaunch;

const APP_NAME: &str = "minigoat";
const CONFIG_FILENAME: &str = "config.json";

pub fn get_app_config_dir() -> PathBuf {
    let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push(APP_NAME);
    let _ = fs::create_dir_all(&path);
    path
}

pub fn get_app_paths() -> (PathBuf, PathBuf) {
    let config_dir = get_app_config_dir();

    let mut log_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    log_dir.push(APP_NAME);
    log_dir.push("logs");
    let _ = fs::create_dir_all(&log_dir);

    (config_dir, log_dir)
}

pub fn save_config(config: &Config, config_dir: &Path) -> Result<()> {
    fs::create_dir_all(config_dir)?;
    let config_path = config_dir.join(CONFIG_FILENAME);
    let config_json = serde_json::to_string_pretty(config)?;

    let mut file = fs::File::create(config_path)?;
    file.write_all(config_json.as_bytes())?;

    Ok(())
}

pub fn load_config(config_dir: &Path) -> Result<Config> {
    let config_path = config_dir.join(CONFIG_FILENAME);

    if !config_path.exists() {
        return Ok(Config::default());
    }

    let config_data = fs::read_to_string(config_path)?;
    Ok(serde_json::from_str(&config_data)?)
}

pub async fn init_config() -> Result<Config> {
    let (config_dir, _) = get_app_paths();
    let mut config = load_config(&config_dir)?;
    config.start_on_boot = is_autostart_enabled().unwrap_or(false);

    if config.server_url.is_none() || config.client_token.is_none() {
        let credentials = setup::get_setup_credentials()
            .await
            .ok_or_else(|| anyhow!("Gotify setup cancelled"))?;

        let server_url = gotify::normalize_server_url(&credentials.server_url)?;
        gotify::validate_credentials(&server_url, &credentials.client_token).await?;

        config.server_url = Some(server_url);
        config.client_token = Some(credentials.client_token);
        config.last_message_id = None;
        save_config(&config, &config_dir)?;
    }

    Ok(config)
}

#[cfg(windows)]
pub fn is_autostart_enabled() -> Result<bool> {
    let auto_launch = AutoLaunch::new(
        "Minigoat",
        std::env::current_exe()?.to_str().unwrap(),
        &[""],
    );
    Ok(auto_launch.is_enabled()?)
}

#[cfg(windows)]
pub fn set_autostart_enabled(enabled: bool) -> Result<()> {
    let auto_launch = AutoLaunch::new(
        "Minigoat",
        std::env::current_exe()?.to_str().unwrap(),
        &[""],
    );
    match (enabled, auto_launch.is_enabled()?) {
        (true, false) => auto_launch.enable()?,
        (false, true) => auto_launch.disable()?,
        _ => {}
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn is_autostart_enabled() -> Result<bool> {
    use std::process::Command;

    let output = Command::new("systemctl")
        .args(["--user", "is-enabled", "minigoat.service"])
        .output();

    match output {
        Ok(output) => {
            let status = String::from_utf8_lossy(&output.stdout);
            let is_enabled = status.trim() == "enabled";
            debug!(
                "systemd service status: {} (enabled={})",
                status.trim(),
                is_enabled
            );
            Ok(is_enabled)
        }
        Err(e) => {
            debug!("Failed to check systemd service status: {e}");
            Ok(false)
        }
    }
}

#[cfg(target_os = "linux")]
fn is_service_installed() -> bool {
    if let Some(config_dir) = dirs::config_dir() {
        if config_dir.join("systemd/user/minigoat.service").exists() {
            return true;
        }
    }

    PathBuf::from("/usr/lib/systemd/user/minigoat.service").exists()
}

#[cfg(target_os = "linux")]
pub fn set_autostart_enabled(enabled: bool) -> Result<()> {
    use std::process::Command;

    if enabled && !is_service_installed() {
        return Err(anyhow!(
            "systemd service not installed; copy minigoat.service to ~/.config/systemd/user/"
        ));
    }

    let action = if enabled { "enable" } else { "disable" };
    let output = Command::new("systemctl")
        .args(["--user", action, "minigoat.service"])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("failed to {action} minigoat.service: {stderr}"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_config() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            server_url: Some("https://push.example.com".to_string()),
            client_token: Some("CTOKEN".to_string()),
            start_on_boot: true,
            last_message_id: Some(42),
        };

        save_config(&config, dir.path()).unwrap();
        let loaded = load_config(dir.path()).unwrap();

        assert_eq!(
            loaded.server_url.as_deref(),
            Some("https://push.example.com")
        );
        assert_eq!(loaded.client_token.as_deref(), Some("CTOKEN"));
        assert!(loaded.start_on_boot);
        assert_eq!(loaded.last_message_id, Some(42));
    }
}
