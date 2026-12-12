# AI Assistant for COSMIC

A COSMIC desktop panel applet for the [cosmic-ai](https://github.com/reality2-roycdavies/cosmic-ai) local AI assistant.

Shows the current status of your AI backends at a glance and provides quick access to open a terminal session or settings.

## Features

- **Status indicator**: Shows whether ollama is running, which model is loaded, and whether Claude/OpenAI API keys are configured
- **Quick terminal**: Opens a terminal with your AI assistant ready to go (uses the name you configured — e.g. `alfred`)
- **Settings integration**: Works with [COSMIC Extras](https://github.com/reality2-roycdavies/cosmic-applet-settings)
- **Auto-refresh**: Checks backend status every 5 seconds
- **Tooltip**: Hover to see status without opening the popup

## Settings preview

![AI Assistant settings in COSMIC Extras](screenshots/settings-inline.png)

## Prerequisites

- COSMIC desktop, Git, a current stable Rust toolchain (1.93 or later) and [just](https://github.com/casey/just).
- [Ollama](https://ollama.com/) with a downloaded model for local inference.
- [COSMIC Extras](https://github.com/reality2-roycdavies/cosmic-applet-settings) for the graphical settings page. Without it, the standalone settings command prints the applet configuration to the terminal.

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

## Install the assistant first

The panel applet launches the [cosmic-ai](https://github.com/reality2-roycdavies/cosmic-ai) command in a terminal. Ensure `~/.local/bin` is on your desktop session’s PATH. If you already use cosmic-ai, skip to the applet installation.

With Ollama running, download a model and set up the assistant. You can substitute a model you already have.

```sh
ollama pull llama3.2
git clone https://github.com/reality2-roycdavies/cosmic-ai.git
(cd cosmic-ai && just install-local)
"$HOME/.local/bin/ai"
```

Complete the first-run prompts. Select the model you downloaded. Cloud keys are optional. Exit the assistant before continuing.

## Install the panel applet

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

Open **COSMIC Settings → Desktop → Panel**, configure the applets and add **AI Assistant**. Click its icon to check the backend status. **Terminal** opens a session using the assistant name you chose. **Settings** opens COSMIC Extras.

If the terminal opens but cannot start the assistant, check that the configured name is available as an executable on your desktop session’s PATH. The applet invokes it directly.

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

Settings can be changed via COSMIC Extras or by editing the config file directly.

### Cloud backends

The settings page also configures the assistant itself: Claude and OpenAI API keys and models, and the Ollama model. These are stored in cosmic-ai's config, `~/.config/cosmic-ai/config.json` (readable by you only), the same file the `ai set ...` commands change. A stored key is never shown again; enter a new one to replace it, or use the Remove Key button.

## Uninstalling

```bash
just uninstall-local
```

## Related projects

- [cosmic-ai](https://github.com/reality2-roycdavies/cosmic-ai) — The AI assistant CLI and daemon
- [COSMIC Extras](https://github.com/reality2-roycdavies/cosmic-applet-settings) — Unified settings hub for custom COSMIC applets

## License

[GNU GPL version 3](LICENSE)
