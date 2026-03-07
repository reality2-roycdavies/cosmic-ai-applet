use crate::config::Config;

pub fn describe() {
    let config = Config::load();

    let schema = serde_json::json!({
        "title": "AI Assistant Settings",
        "description": "Configure the AI assistant panel applet.",
        "sections": [
            {
                "title": "Connection",
                "items": [
                    {
                        "type": "text",
                        "key": "ollama_url",
                        "label": "Ollama URL",
                        "value": config.ollama_url
                    }
                ]
            },
            {
                "title": "Terminal",
                "items": [
                    {
                        "type": "select",
                        "key": "terminal",
                        "label": "Terminal Emulator",
                        "value": config.terminal,
                        "options": [
                            {"value": "cosmic-term", "label": "COSMIC Terminal"},
                            {"value": "gnome-terminal", "label": "GNOME Terminal"},
                            {"value": "kitty", "label": "Kitty"},
                            {"value": "alacritty", "label": "Alacritty"},
                            {"value": "foot", "label": "Foot"}
                        ]
                    }
                ]
            }
        ],
        "actions": [
            {"id": "reset", "label": "Reset to Defaults", "style": "destructive"}
        ]
    });

    println!("{}", serde_json::to_string_pretty(&schema).unwrap());
}

pub fn set(key: &str, value: &str) {
    let mut config = Config::load();

    let result = match key {
        "ollama_url" => match serde_json::from_str::<String>(value) {
            Ok(v) => {
                config.ollama_url = v;
                Ok("Updated Ollama URL")
            }
            Err(e) => Err(format!("Invalid value: {e}")),
        },
        "terminal" => match serde_json::from_str::<String>(value) {
            Ok(v) => {
                config.terminal = v;
                Ok("Updated terminal")
            }
            Err(e) => Err(format!("Invalid value: {e}")),
        },
        _ => Err(format!("Unknown key: {key}")),
    };

    match result {
        Ok(msg) => {
            if let Err(e) = config.save() {
                print_response(false, &format!("Save failed: {e}"));
            } else {
                print_response(true, msg);
            }
        }
        Err(msg) => print_response(false, &msg),
    }
}

pub fn action(id: &str) {
    match id {
        "reset" => {
            let config = Config::default();
            match config.save() {
                Ok(()) => print_response(true, "Reset to defaults"),
                Err(e) => print_response(false, &format!("Reset failed: {e}")),
            }
        }
        _ => print_response(false, &format!("Unknown action: {id}")),
    }
}

fn print_response(ok: bool, message: &str) {
    let resp = serde_json::json!({"ok": ok, "message": message});
    println!("{}", resp);
}
