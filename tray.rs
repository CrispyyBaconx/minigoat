use crate::toast;
use crate::types::{AppState, Event};
use crate::utils::{get_app_config_dir, get_app_paths, save_config, set_autostart_enabled};
use anyhow::Result;
use log::{debug, error, info};
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
use tray_item::TrayItem;

pub struct TrayContext {
    pub tray: TrayItem,
    pub toggle_startup_menu_item_id: u32,
}

pub async fn consume_tray_events(
    mut rx: mpsc::Receiver<Event>,
    app_state: Arc<Mutex<AppState>>,
    mut tray_context: TrayContext,
) -> Result<()> {
    let config_dir = get_app_config_dir();

    while let Some(event) = rx.recv().await {
        debug!("Received tray event: {:?}", event);

        match event {
            Event::Quit => {
                info!("Quitting application");
                std::process::exit(0);
            }
            Event::ToggleStartOnBoot => {
                let mut state = app_state.lock().await;
                state.config.start_on_boot = !state.config.start_on_boot;

                if let Err(e) = set_autostart_enabled(state.config.start_on_boot) {
                    state.config.start_on_boot = !state.config.start_on_boot;
                    error!("Failed to update autostart: {e}");
                    toast::show_status_notification("Autostart Failed", &e.to_string()).ok();
                } else {
                    save_config(&state.config, &config_dir)?;

                    let toggle_text = if state.config.start_on_boot {
                        "Start on boot [✓]"
                    } else {
                        "Start on boot [ ]"
                    };
                    tray_context.tray.inner_mut().set_menu_item_label(
                        toggle_text,
                        tray_context.toggle_startup_menu_item_id,
                    )?;

                    let status = if state.config.start_on_boot {
                        "enabled"
                    } else {
                        "disabled"
                    };
                    toast::show_status_notification(
                        "Autostart Updated",
                        &format!("Start on boot {status}"),
                    )
                    .ok();
                }
            }
            Event::ShowAbout => {
                toast::show_status_notification(
                    "About Minigoat",
                    "Minigoat v0.1.0\nA minimal Gotify desktop client\nGitHub: github.com/CrispyyBaconx/minigoat",
                )
                .ok();
            }
            Event::Logout => {
                let mut state = app_state.lock().await;
                state.config.server_url = None;
                state.config.client_token = None;
                state.config.last_message_id = None;
                save_config(&state.config, &config_dir)?;
                toast::show_status_notification("Logged Out", "Gotify credentials were cleared")
                    .ok();
                std::process::exit(0);
            }
            Event::ShowLogs => {
                let logs_dir = get_app_paths().1;
                if let Err(e) = open::that(&logs_dir) {
                    error!("Failed to open logs directory: {e}");
                    toast::show_status_notification("Failed to Open Logs", &e.to_string()).ok();
                }
            }
        }
    }

    Ok(())
}
