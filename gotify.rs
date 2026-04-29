use crate::{
    toast,
    types::{AppState, GotifyMessage, NotificationMessage},
    utils::{get_app_config_dir, save_config},
};
use anyhow::{Result, anyhow};
use futures_util::StreamExt;
use log::{debug, error, info};
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message as WsMessage};
use url::Url;

const RECONNECT_DELAY: Duration = Duration::from_secs(5);

pub fn normalize_server_url(input: &str) -> Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("Gotify server URL is required"));
    }

    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };

    let mut url = Url::parse(&with_scheme)?;
    match url.scheme() {
        "http" | "https" => {}
        other => return Err(anyhow!("unsupported Gotify URL scheme: {other}")),
    }

    url.set_query(None);
    url.set_fragment(None);

    let normalized = url.to_string().trim_end_matches('/').to_string();
    Ok(normalized)
}

pub fn build_stream_url(server_url: &str, client_token: &str) -> Result<String> {
    let normalized = normalize_server_url(server_url)?;
    let mut url = Url::parse(&normalized)?;

    let stream_scheme = match url.scheme() {
        "http" => "ws",
        "https" => "wss",
        other => return Err(anyhow!("unsupported Gotify URL scheme: {other}")),
    };
    url.set_scheme(stream_scheme)
        .map_err(|_| anyhow!("failed to set WebSocket scheme"))?;

    let base_path = url.path().trim_end_matches('/');
    let stream_path = if base_path.is_empty() {
        "/stream".to_string()
    } else {
        format!("{base_path}/stream")
    };
    url.set_path(&stream_path);
    url.set_query(None);
    url.query_pairs_mut().append_pair("token", client_token);

    Ok(url.to_string())
}

pub async fn validate_credentials(server_url: &str, client_token: &str) -> Result<()> {
    let normalized = normalize_server_url(server_url)?;
    let url = format!("{normalized}/message?limit=1");
    let response = Client::new()
        .get(url)
        .header("X-Gotify-Key", client_token)
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(anyhow!(
            "Gotify credential validation failed: {}",
            response.status()
        ));
    }

    Ok(())
}

async fn process_stream_text(app_state: &Arc<Mutex<AppState>>, text: &str) -> Result<()> {
    let message: GotifyMessage = serde_json::from_str(text)?;
    let notification = NotificationMessage::from_gotify(&message);

    if let Err(e) = toast::show_notification(&notification) {
        error!("Failed to show notification: {e}");
    }

    let config_dir = get_app_config_dir();
    let mut state = app_state.lock().await;
    state.config.last_message_id = Some(message.id);
    save_config(&state.config, &config_dir)?;

    Ok(())
}

pub async fn consume_message_feed(app_state: Arc<Mutex<AppState>>) -> Result<()> {
    loop {
        let (server_url, client_token) = {
            let state = app_state.lock().await;
            let server_url = state
                .config
                .server_url
                .clone()
                .ok_or_else(|| anyhow!("missing Gotify server URL"))?;
            let client_token = state
                .config
                .client_token
                .clone()
                .ok_or_else(|| anyhow!("missing Gotify client token"))?;
            (server_url, client_token)
        };

        let stream_url = build_stream_url(&server_url, &client_token)?;
        info!("Connecting to Gotify stream");

        match connect_async(&stream_url).await {
            Ok((mut stream, _)) => {
                info!("Connected to Gotify stream");

                while let Some(message) = stream.next().await {
                    match message {
                        Ok(WsMessage::Text(text)) => {
                            if let Err(e) = process_stream_text(&app_state, text.as_ref()).await {
                                error!("Failed to process Gotify message: {e}");
                            }
                        }
                        Ok(WsMessage::Binary(binary)) => match String::from_utf8(binary.to_vec()) {
                            Ok(text) => {
                                if let Err(e) = process_stream_text(&app_state, &text).await {
                                    error!("Failed to process Gotify binary message: {e}");
                                }
                            }
                            Err(e) => debug!("Ignoring non-UTF8 binary WebSocket message: {e}"),
                        },
                        Ok(WsMessage::Ping(_)) | Ok(WsMessage::Pong(_)) => {}
                        Ok(WsMessage::Close(close)) => {
                            info!("Gotify stream closed: {:?}", close);
                            break;
                        }
                        Ok(WsMessage::Frame(frame)) => {
                            debug!("Received raw WebSocket frame: {:?}", frame);
                        }
                        Err(e) => {
                            error!("Gotify stream error: {e}");
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                error!("Failed to connect to Gotify stream: {e}");
            }
        }

        info!(
            "Reconnecting to Gotify stream in {} seconds",
            RECONNECT_DELAY.as_secs()
        );
        time::sleep(RECONNECT_DELAY).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_server_url_by_trimming_and_removing_trailing_slashes() {
        assert_eq!(
            normalize_server_url(" https://push.example.com/// ").unwrap(),
            "https://push.example.com"
        );
    }

    #[test]
    fn builds_wss_stream_url_from_https_server() {
        assert_eq!(
            build_stream_url("https://push.example.com", "CTOKEN").unwrap(),
            "wss://push.example.com/stream?token=CTOKEN"
        );
    }

    #[test]
    fn builds_ws_stream_url_from_http_server_with_path() {
        assert_eq!(
            build_stream_url("http://example.test/gotify", "abc123").unwrap(),
            "ws://example.test/gotify/stream?token=abc123"
        );
    }
}
