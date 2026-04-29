# Minigoat Gotify Client Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Minigoat as a minimal Gotify receiving client for Windows and Linux.

**Architecture:** Start from Miniover's proven Rust tray-client shape, replacing Pushover-specific auth and message handling with Gotify client-token setup and `/stream` WebSocket receiving. Keep core Gotify behavior testable in pure modules, with platform-specific UI, tray, and notification code isolated behind `cfg`.

**Tech Stack:** Rust 2024, Tokio, reqwest, tokio-tungstenite, serde, tray-item, notify-rust, tauri-winrt-notification, native-windows-gui, gtk4.

---

## File Structure

- Create `Cargo.toml`: package metadata and platform dependencies.
- Create `main.rs`: app startup, logging, tray creation, task orchestration.
- Create `types.rs`: config, Gotify message types, notification view model, app events.
- Create `gotify.rs`: Gotify URL normalization, token validation, stream URL construction, WebSocket loop.
- Create `setup.rs`: first-run setup prompt for server URL and client token.
- Create `toast.rs`: Windows/Linux desktop notification display.
- Create `tray.rs`: tray menu event handling.
- Create `utils.rs`: config paths, config IO, autostart helpers.
- Create `build.rs`, `minigoat.exe.manifest`, `minigoat-manifest.rc`, `minigoat.service`: Windows manifest and Linux autostart assets.
- Copy/adapt `icon.png` from Miniover if available.
- Create unit tests inside `types.rs` and `gotify.rs` for pure behavior.

## Task 1: Scaffold The Rust App

**Files:**

- Create: `Cargo.toml`
- Create: `main.rs`
- Create: `types.rs`

- [ ] **Step 1: Write the failing config defaults test**

Add a unit test in `types.rs`:

```rust
#[test]
fn config_defaults_to_missing_credentials_and_autostart_off() {
    let config = Config::default();

    assert!(config.server_url.is_none());
    assert!(config.client_token.is_none());
    assert!(!config.start_on_boot);
    assert!(config.last_message_id.is_none());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test config_defaults_to_missing_credentials_and_autostart_off`

Expected: fail because the crate/files do not exist yet.

- [ ] **Step 3: Add package and core types**

Create `Cargo.toml` with the Miniover dependency set renamed to `minigoat`. Create `types.rs` with `Config`, `AppState`, `Event`, `GotifyMessage`, and `NotificationMessage`. Create a minimal `main.rs` that compiles.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test config_defaults_to_missing_credentials_and_autostart_off`

Expected: pass.

## Task 2: Implement Gotify Pure Helpers

**Files:**

- Create: `gotify.rs`
- Modify: `main.rs`

- [ ] **Step 1: Write failing URL tests**

Add tests in `gotify.rs`:

```rust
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
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test gotify::tests`

Expected: fail because helpers are missing.

- [ ] **Step 3: Implement helpers**

Implement `normalize_server_url`, `build_stream_url`, `validate_credentials`, and a placeholder `consume_message_feed` signature. Use the `url` crate for URL handling instead of ad hoc parsing.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test gotify::tests`

Expected: pass.

## Task 3: Deserialize And Map Gotify Messages

**Files:**

- Modify: `types.rs`

- [ ] **Step 1: Write failing message tests**

Add tests:

```rust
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
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test types::tests`

Expected: fail until DTOs and mapping exist.

- [ ] **Step 3: Implement DTOs and mapping**

Define `GotifyMessage` with tolerant optional fields and `NotificationMessage::from_gotify`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test types::tests`

Expected: pass.

## Task 4: Config IO And Autostart Helpers

**Files:**

- Create: `utils.rs`
- Create: `minigoat.service`

- [ ] **Step 1: Write failing config IO test**

Add a test in `utils.rs` that saves and reloads config through a temporary directory.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test utils::tests`

Expected: fail because config helpers are missing.

- [ ] **Step 3: Implement helpers**

Adapt Miniover path/config/autostart logic with names changed from `miniover` to `minigoat`. Use `tempfile` as a dev dependency for the test.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test utils::tests`

Expected: pass.

## Task 5: First-Run Setup UI

**Files:**

- Create: `setup.rs`
- Modify: `utils.rs`

- [ ] **Step 1: Write the setup contract**

Define `SetupCredentials { server_url, client_token }` and `get_setup_credentials() -> Option<SetupCredentials>`.

- [ ] **Step 2: Implement platform setup prompts**

Adapt Miniover's credential dialog:

- Windows: native-windows-gui dialog with server URL and client token fields.
- Linux: GTK4 dialog with terminal fallback.

- [ ] **Step 3: Wire setup into `init_config`**

When credentials are missing, prompt, normalize URL, validate token through Gotify API, then save config.

- [ ] **Step 4: Verify**

Run: `cargo check`

Expected: pass on the current host.

## Task 6: Notifications, Tray, And Runtime

**Files:**

- Create: `toast.rs`
- Create: `tray.rs`
- Modify: `main.rs`
- Modify: `gotify.rs`

- [ ] **Step 1: Port notification display**

Adapt Miniover's Windows and Linux notification modules to use `NotificationMessage`.

- [ ] **Step 2: Port tray event handling**

Adapt Miniover tray behavior: start-on-boot toggle, show logs, about, logout, quit.

- [ ] **Step 3: Implement WebSocket consume loop**

Connect to the stream URL with the client token query parameter, parse text messages as `GotifyMessage`, show notifications, update `last_message_id`, and reconnect on disconnect.

- [ ] **Step 4: Wire `main.rs`**

Initialize config/logging, create tray, bridge tray callbacks into Tokio events, spawn Gotify stream and tray tasks, and fail unsupported OSes at compile time.

- [ ] **Step 5: Verify**

Run: `cargo test`

Expected: pass.

Run: `cargo check`

Expected: pass.

## Task 7: Packaging Assets And Docs

**Files:**

- Create: `README.md`
- Create: `LICENSE`
- Create: `build.rs`
- Create: `minigoat.exe.manifest`
- Create: `minigoat-manifest.rc`

- [ ] **Step 1: Add docs and platform assets**

Adapt Miniover README, service file, Windows manifest, and icon handling to Minigoat/Gotify.

- [ ] **Step 2: Verify package metadata**

Run: `cargo test`

Expected: pass.

Run: `cargo check`

Expected: pass.

Run: `cargo fmt --check`

Expected: pass.

