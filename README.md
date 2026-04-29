# Minigoat

A minimal Gotify desktop client for Windows and Linux.

Minigoat is modeled after [Miniover](https://github.com/CrispyyBaconx/miniover), but it receives messages from Gotify instead of Pushover.

## Features

- System tray integration
- Native desktop notifications for Gotify messages
- Gotify `/stream` WebSocket connection for real-time notifications
- Existing client-token setup flow
- Start-on-boot toggle
- Local config and log files

## Requirements

- Windows 10/11 or Linux
- A reachable Gotify server
- A Gotify client token

Create a client token in the Gotify WebUI under **Clients**. Do not use an application token; application tokens are for sending messages, while Minigoat needs a client token to receive messages.

## Building

```bash
cargo build --release
```

Output:

- Windows: `target/release/minigoat.exe`
- Linux: `target/release/minigoat`

## First Run

Run Minigoat once and enter:

- Gotify server URL, for example `https://push.example.com`
- Gotify client token

On Linux, first-run setup currently uses the terminal. If Minigoat is launched without a terminal before it has credentials, it exits with a setup error.

## Linux Dependencies

Install equivalents for:

- `libdbus`
- `libappindicator` / StatusNotifier tray support
- `libnotify`

On Arch Linux:

```bash
sudo pacman -S libdbusmenu-glib libappindicator-gtk3 libnotify
```

## Linux Autostart

Build and install:

```bash
cargo install --path .
```

Install the user service:

```bash
mkdir -p ~/.config/systemd/user
cp minigoat.service ~/.config/systemd/user/
systemctl --user daemon-reload
```

Use the tray menu to enable or disable **Start on boot**.

## Configuration

Config:

- Windows: `%APPDATA%\minigoat\config.json`
- Linux: `~/.config/minigoat/config.json`

Logs:

- Windows: `%APPDATA%\minigoat\logs\`
- Linux: `~/.local/share/minigoat/logs/`

## License

GPL-3.0-only. See `LICENSE`.
