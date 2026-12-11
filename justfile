name := 'cosmic-ai-applet'
appid := 'io.github.reality2_roycdavies.cosmic-ai-applet'

default: build-release

build-debug:
    cargo build

build-release:
    cargo build --release

run:
    cargo run

check:
    cargo clippy --all-features

fmt:
    cargo fmt

clean:
    cargo clean

install-local:
    #!/bin/bash
    set -e

    echo "Building release..."
    cargo build --release

    echo "Stopping any running instances..."
    pkill -x "$(printf '%.15s' 'cosmic-ai-applet')" 2>/dev/null || true
    sleep 1

    mkdir -p ~/.local/bin
    rm -f ~/.local/bin/{{name}}
    cp target/release/{{name}} ~/.local/bin/

    # The panel restarts a stopped applet at once, possibly before the new
    # binary was in place, so stop it again now that it is.
    pkill -x "$(printf '%.15s' '{{name}}')" 2>/dev/null || true

    mkdir -p ~/.local/share/applications
    cp resources/{{appid}}.desktop ~/.local/share/applications/

    mkdir -p ~/.local/share/icons/hicolor/scalable/apps
    cp resources/{{appid}}.svg ~/.local/share/icons/hicolor/scalable/apps/
    mkdir -p ~/.local/share/icons/hicolor/symbolic/apps
    cp resources/{{appid}}-symbolic.svg ~/.local/share/icons/hicolor/symbolic/apps/

    mkdir -p ~/.local/share/cosmic-applet-settings/applets
    cp resources/applet-settings.json ~/.local/share/cosmic-applet-settings/applets/{{name}}.json

    echo "Installation complete!"
    echo "Add the applet to your COSMIC panel to use it."

uninstall-local:
    rm -f ~/.local/bin/{{name}}
    rm -f ~/.local/share/applications/{{appid}}.desktop
    rm -f ~/.local/share/icons/hicolor/scalable/apps/{{appid}}.svg
    rm -f ~/.local/share/icons/hicolor/symbolic/apps/{{appid}}-symbolic.svg
    rm -f ~/.local/share/cosmic-applet-settings/applets/{{name}}.json
