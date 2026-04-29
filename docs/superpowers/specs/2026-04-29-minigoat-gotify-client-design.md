# Minigoat Gotify Client Design

## Goal

Build Minigoat as a minimal Windows/Linux desktop client for Gotify, modeled on the existing Miniover tray-client shape but using Gotify's client-token and WebSocket stream model instead of Pushover account login and device registration.

## Scope

Minigoat receives Gotify messages and shows native desktop notifications. It is not a Gotify sender, application-token manager, or full message-management client.

Supported targets:

- Windows 10/11
- Linux desktop environments with tray and notification support

Unsupported targets must fail compilation clearly.

## Authentication

First run asks for:

- Gotify server URL
- Existing Gotify client token

The app stores only those values plus local settings. It does not ask for username/password and does not create client tokens itself. This keeps setup simple and avoids account credential handling.

Gotify token model:

- Client tokens receive and manage messages and can connect to `/stream`.
- Application tokens send messages and are not valid for Minigoat's receive path.

## Runtime Flow

1. Start app and initialize config/log directories.
2. Load config.
3. If `server_url` or `client_token` is missing, show setup UI.
4. Normalize and validate the server URL.
5. Validate credentials with a small authenticated Gotify request.
6. Start the tray icon and event loop.
7. Connect to `ws://` or `wss://` `<server>/stream` using the client token.
8. Deserialize streamed Gotify messages.
9. Show native desktop notifications.
10. Reconnect after transient stream failures.

## Configuration

Config file: `config.json`

Fields:

- `server_url: Option<String>`
- `client_token: Option<String>`
- `start_on_boot: bool`
- `last_message_id: Option<u64>`

Paths:

- Windows config: `%APPDATA%\minigoat\config.json`
- Linux config: `~/.config/minigoat/config.json`
- Windows logs: `%APPDATA%\minigoat\logs\`
- Linux logs: `~/.local/share/minigoat/logs/`

## Main Modules

- `main.rs`: runtime setup, logging, tray creation, task orchestration
- `types.rs`: config, Gotify message DTOs, app events
- `gotify.rs`: URL normalization, API validation, stream URL construction, WebSocket connection and reconnect loop
- `setup.rs`: platform-specific first-run credential prompt for server URL and client token
- `toast.rs`: platform-specific desktop notifications
- `tray.rs`: tray menu event handling
- `utils.rs`: paths, config IO, autostart helpers

The implementation can reuse Miniover's tray, notification, logging, config, and autostart patterns where they still fit.

## Notification Mapping

Gotify messages include at least title, message content, priority, application id/name metadata depending on server response shape, and extras.

Minimum display behavior:

- Title: use message title when present, otherwise a Gotify fallback title.
- Body: use message body/content.
- Priority: map high values to more urgent platform notifications where supported.
- URL/open action: defer unless a stable Gotify extras shape is implemented and tested.

## Error Handling

- Missing config opens setup.
- Invalid URL or token shows an error notification or setup error and exits without starting the stream.
- Stream disconnects are logged and retried after a fixed delay.
- Unauthorized stream/API responses clear no config automatically; the user can use tray logout/reset.
- Tray logout clears `server_url`, `client_token`, and `last_message_id`, then exits.

## Testing

Use TDD for core behavior:

- Config defaults and serialization.
- Server URL normalization.
- HTTP-to-WebSocket stream URL construction.
- Gotify message deserialization.
- Notification title/body/urgency mapping.

Platform GUI, tray, and notification code should be guarded with `cfg` and verified with build/check commands for available targets.

## References

- Reference app: `https://github.com/CrispyyBaconx/miniover`
- Gotify docs intro: `https://gotify.net/docs/`
- Gotify push message docs: `https://gotify.net/docs/pushmsg`
- Gotify API docs: `https://gotify.net/api-docs`
