use anyhow::{anyhow, Result};
use reqwest::Client;
use url::Url;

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
