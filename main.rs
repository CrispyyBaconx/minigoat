#![cfg_attr(windows, windows_subsystem = "windows")]

mod gotify;
mod setup;
mod toast;
mod tray;
mod types;
mod utils;

use anyhow::{Error, Result};
use ftail::Ftail;
use log::{LevelFilter, debug, error, info};
use std::sync::mpsc as std_mpsc;
use std::sync::{Arc, Mutex as StdMutex};
use tokio::sync::{Mutex, mpsc};
use tray_item::{IconSource, TrayItem};
use types::{AppState, Event};
use utils::{get_app_paths, init_config};

#[tokio::main]
async fn main() -> Result<(), Error> {
    #[cfg(not(any(windows, target_os = "linux")))]
    compile_error!("Unsupported target OS: only Windows and Linux are supported");

    let (config_dir, log_dir) = get_app_paths();

    Ftail::new()
        .console(LevelFilter::Debug)
        .daily_file(&log_dir, LevelFilter::Debug)
        .max_file_size(1024 * 1024 * 10)
        .retention_days(2)
        .init()?;

    info!("Minigoat starting up");
    info!("Config directory: {:?}", config_dir);
    info!("Log directory: {:?}", log_dir);

    let config = init_config().await?;
    let (tokio_tx, tokio_rx) = mpsc::channel::<Event>(100);
    let app_state = Arc::new(Mutex::new(AppState { config }));
    debug!("App state initialized");

    let tokio_tx_clone = tokio_tx.clone();
    let (std_tx, std_rx) = std_mpsc::channel::<Event>();
    let tokio_tx_for_thread = Arc::new(StdMutex::new(tokio_tx_clone));
    let tokio_tx_clone_for_thread = tokio_tx_for_thread.clone();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to create runtime");

        runtime.block_on(async {
            while let Ok(event) = std_rx.recv() {
                let sender = tokio_tx_clone_for_thread.lock().unwrap();
                if let Err(e) = sender.send(event).await {
                    error!("Bridge failed to send tray event: {e}");
                }
            }
        });
    });

    #[cfg(windows)]
    let icon_source = IconSource::Resource("app-icon");

    #[cfg(target_os = "linux")]
    let icon_source = IconSource::Resource("dialog-information");

    let mut tray = TrayItem::new("Minigoat", icon_source)?;
    let state = app_state.lock().await.config.clone();
    let toggle_text = if state.start_on_boot {
        "Start on boot [✓]"
    } else {
        "Start on boot [ ]"
    };

    let toggle_startup_tx = std_tx.clone();
    let toggle_startup_menu_item_id =
        tray.inner_mut()
            .add_menu_item_with_id(toggle_text, move || {
                if let Err(e) = toggle_startup_tx.send(Event::ToggleStartOnBoot) {
                    error!("Failed to send toggle startup event: {e}");
                }
            })?;

    tray.inner_mut().add_separator()?;

    let show_logs_tx = std_tx.clone();
    tray.add_menu_item("Show Logs", move || {
        if let Err(e) = show_logs_tx.send(Event::ShowLogs) {
            error!("Failed to send show logs event: {e}");
        }
    })?;

    let about_tx = std_tx.clone();
    tray.add_menu_item("About", move || {
        if let Err(e) = about_tx.send(Event::ShowAbout) {
            error!("Failed to send about event: {e}");
        }
    })?;

    let logout_tx = std_tx.clone();
    tray.add_menu_item("Logout", move || {
        if let Err(e) = logout_tx.send(Event::Logout) {
            error!("Failed to send logout event: {e}");
        }
    })?;

    let quit_tx = std_tx.clone();
    tray.add_menu_item("Quit", move || {
        if let Err(e) = quit_tx.send(Event::Quit) {
            error!("Failed to send quit event: {e}");
        }
    })?;

    let message_handle = tokio::spawn(gotify::consume_message_feed(app_state.clone()));
    let tray_handle = tokio::spawn(tray::consume_tray_events(
        tokio_rx,
        app_state,
        tray::TrayContext {
            tray,
            toggle_startup_menu_item_id,
        },
    ));

    tokio::select! {
        result = message_handle => {
            error!("Message handler exited: {:?}", result);
            Err(anyhow::anyhow!("Message handler exited unexpectedly"))
        }
        result = tray_handle => {
            error!("Tray handler exited: {:?}", result);
            Err(anyhow::anyhow!("Tray handler exited unexpectedly"))
        }
    }
}
