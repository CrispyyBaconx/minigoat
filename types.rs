use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug)]
pub struct AppState {
    pub config: Config,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub server_url: Option<String>,
    pub client_token: Option<String>,
    pub start_on_boot: bool,
    pub last_message_id: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server_url: None,
            client_token: None,
            start_on_boot: false,
            last_message_id: None,
        }
    }
}

#[derive(Debug)]
pub enum Event {
    Quit,
    ToggleStartOnBoot,
    ShowLogs,
    ShowAbout,
    Logout,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GotifyMessage {
    pub id: u64,
    pub appid: u64,
    pub message: String,
    pub title: Option<String>,
    #[serde(default)]
    pub priority: i32,
    pub date: Option<String>,
    pub extras: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationMessage {
    pub title: String,
    pub body: String,
    pub priority: i32,
}

impl NotificationMessage {
    pub fn from_gotify(message: &GotifyMessage) -> Self {
        let title = message
            .title
            .as_deref()
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .unwrap_or("Gotify")
            .to_string();

        Self {
            title,
            body: message.message.clone(),
            priority: message.priority,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_defaults_to_missing_credentials_and_autostart_off() {
        let config = Config::default();

        assert!(config.server_url.is_none());
        assert!(config.client_token.is_none());
        assert!(!config.start_on_boot);
        assert!(config.last_message_id.is_none());
    }

    #[test]
    fn deserializes_gotify_stream_message() {
        let raw = r#"{"id":42,"appid":7,"message":"build done","title":"CI","priority":5,"date":"2026-04-29T03:12:00Z"}"#;
        let msg: GotifyMessage = serde_json::from_str(raw).unwrap();

        assert_eq!(msg.id, 42);
        assert_eq!(msg.title.as_deref(), Some("CI"));
        assert_eq!(msg.message, "build done");
        assert_eq!(msg.priority, 5);
    }

    #[test]
    fn maps_empty_title_to_default_notification_title() {
        let msg = GotifyMessage {
            id: 1,
            appid: 1,
            message: "hello".to_string(),
            title: None,
            priority: 0,
            date: None,
            extras: None,
        };

        let notification = NotificationMessage::from_gotify(&msg);

        assert_eq!(notification.title, "Gotify");
        assert_eq!(notification.body, "hello");
        assert_eq!(notification.priority, 0);
    }
}
