use anyhow::Result;

use crate::types::NotificationMessage;

#[cfg(windows)]
use tauri_winrt_notification::{Duration, Sound, Toast};

#[cfg(windows)]
pub fn show_notification(message: &NotificationMessage) -> Result<()> {
    let mut notification = Toast::new(Toast::POWERSHELL_APP_ID)
        .title(&message.title)
        .text1(&message.body)
        .duration(Duration::Short);

    if message.priority >= 8 {
        notification = notification.sound(Some(Sound::SMS));
    }

    notification.show()?;
    Ok(())
}

#[cfg(windows)]
pub fn show_status_notification(title: &str, message: &str) -> Result<()> {
    Toast::new(Toast::POWERSHELL_APP_ID)
        .title(title)
        .text1(message)
        .duration(Duration::Short)
        .show()?;
    Ok(())
}

#[cfg(target_os = "linux")]
use notify_rust::{Notification, Urgency};

#[cfg(target_os = "linux")]
pub fn show_notification(message: &NotificationMessage) -> Result<()> {
    let urgency = if message.priority >= 8 {
        Urgency::Critical
    } else if message.priority >= 4 {
        Urgency::Normal
    } else {
        Urgency::Low
    };

    Notification::new()
        .summary(&message.title)
        .body(&message.body)
        .appname("Minigoat")
        .urgency(urgency)
        .show()?;

    Ok(())
}

#[cfg(target_os = "linux")]
pub fn show_status_notification(title: &str, message: &str) -> Result<()> {
    Notification::new()
        .summary(title)
        .body(message)
        .appname("Minigoat")
        .urgency(Urgency::Normal)
        .show()?;

    Ok(())
}
