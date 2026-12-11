# cosmic-ai-applet

A COSMIC desktop panel applet for the [cosmic-ai](https://github.com/reality2-roycdavies/cosmic-ai) local AI assistant.

Shows the current status of your AI backends at a glance and provides quick access to open a terminal session or settings.

## Features

- **Status indicator**: Shows whether ollama is running, which model is loaded, and whether Claude/OpenAI API keys are configured
- **Quick terminal**: Opens a terminal with your AI assistant ready to go (uses the name you configured — e.g. `alfred`)
- **Settings integration**: Works with [cosmic-applet-settings](https://github.com/reality2-roycdavies/cosmic-applet-settings) hub
- **Auto-refresh**: Checks backend status every 5 seconds
- **Tooltip**: Hover to see status without opening the popup

## Screenshot

When added to the COSMIC panel, the applet shows a small icon. Click it to see:

```
 ┌──────────────────────────────┐
 │ alfred                       │
 │──────────────────────────────│
 │ ● Ollama: online (llama3.2) │
 │ ○ Claude: not configured    │
 │ ○ OpenAI: not configured    │
 │──────────────────────────────│
 │ [Terminal]      [Settings...] │
 └──────────────────────────────┘
```

## Prerequisites

- **Rust** (edition 2021+)
- **cosmic-ai** installed and configured (`~/.config/cosmic-ai/config.json` must exist)
- **COSMIC desktop** environment
- **just** command runner

### Build dependencies

```bash
# Ubuntu / Debian / Tuxedo OS
sudo apt install pkg-config libssl-dev libdbus-1-dev build-essential \
    libwayland-dev libxkbcommon-dev libinput-dev libudev-dev

# Fedora
sudo dnf install pkg-config openssl-devel dbus-devel gcc \
    wayland-devel libxkbcommon-devel libinput-devel systemd-devel

# Arch
sudo pacman -S pkg-config openssl dbus base-devel \
    wayland libxkbcommon libinput
```

## Building & Installing

```bash
git clone https://github.com/reality2-roycdavies/cosmic-ai-applet.git
cd cosmic-ai-applet
just install-local
```

This builds the release binary and installs:
- Binary to `~/.local/bin/cosmic-ai-applet`
- Desktop entry to `~/.local/share/applications/`
- Icons to `~/.local/share/icons/hicolor/`
- Settings registration to `~/.local/share/cosmic-applet-settings/applets/`

## Adding to your panel

After installation, right-click on the COSMIC panel and select "Add Applet". Find "AI Assistant" in the list and add it.

## Configuration

The applet has its own config at `~/.config/cosmic-ai-applet/config.json`:

```json
{
  "ollama_url": "http://localhost:11434",
  "terminal": "cosmic-term"
}
```

### Settings

- **Ollama URL**: Where to reach the ollama API (default: `http://localhost:11434`)
- **Terminal**: Which terminal emulator to use when opening AI sessions. Supported: `cosmic-term`, `kitty`, `alacritty`, `foot`, `gnome-terminal`

Settings can be changed via the cosmic-applet-settings hub or by editing the config file directly.

### Cloud backends

The settings page also configures the assistant itself: Claude and OpenAI API keys and models, and the Ollama model. These are stored in cosmic-ai's config, `~/.config/cosmic-ai/config.json` (readable by you only), the same file the `ai set ...` commands change. A stored key is never shown again; enter a new one to replace it, or use the Remove Key button.

## Uninstalling

```bash
just uninstall-local
```

## Related projects

- [cosmic-ai](https://github.com/reality2-roycdavies/cosmic-ai) — The AI assistant CLI and daemon
- [cosmic-applet-settings](https://github.com/reality2-roycdavies/cosmic-applet-settings) — Unified settings hub for custom COSMIC applets

## License

GPL-3.0
