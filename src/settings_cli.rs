use crate::config::Config;

// ── The assistant's own configuration ────────────────────────────────────
//
// API keys and models belong to cosmic-ai (the `ai` command and its daemon),
// which reads ~/.config/cosmic-ai/config.json. The applet edits that file so
// the cloud backends can be set up without the terminal.

/// Default Claude model. Keep in step with cosmic-ai-core's `LlmConfig`.
const DEFAULT_CLAUDE_MODEL: &str = "claude-opus-5-5";
const DEFAULT_OPENAI_MODEL: &str = "gpt-4o";

/// Claude models offered in the dropdown: (id, label).
const CLAUDE_MODELS: &[(&str, &str)] = &[
    ("claude-opus-5-5", "Claude Opus 5.5"),
    ("claude-sonnet-5-5", "Claude Sonnet 5.5"),
    ("claude-haiku-5-5", "Claude Haiku 5.5"),
];

fn ai_config_path() -> std::path::PathBuf {
    dirs::config_dir()
        .unwrap_or_default()
        .join("cosmic-ai")
        .join("config.json")
}

/// Load cosmic-ai's config as JSON, with every field it requires present.
/// Fields this applet does not know about are kept as they are.
fn load_ai_config() -> serde_json::Map<String, serde_json::Value> {
    let mut map = std::fs::read_to_string(ai_config_path())
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let defaults = [
        ("name", serde_json::json!("ai")),
        ("ollama_url", serde_json::json!("http://localhost:11434")),
        ("ollama_model", serde_json::json!("qwen2")),
        ("claude_api_key", serde_json::Value::Null),
        ("claude_model", serde_json::json!(DEFAULT_CLAUDE_MODEL)),
        ("openai_api_key", serde_json::Value::Null),
        ("openai_model", serde_json::json!(DEFAULT_OPENAI_MODEL)),
    ];
    for (key, value) in defaults {
        map.entry(key).or_insert(value);
    }
    map
}

/// Save cosmic-ai's config. The file holds API keys, so it is readable by
/// the owner only.
fn save_ai_config(map: &serde_json::Map<String, serde_json::Value>) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let path = ai_config_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(map).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(json.as_bytes())?;
    }
    std::fs::rename(&tmp, &path)
}

fn has_key(map: &serde_json::Map<String, serde_json::Value>, key: &str) -> bool {
    map.get(key)
        .and_then(|v| v.as_str())
        .is_some_and(|s| !s.trim().is_empty())
}

fn str_of(map: &serde_json::Map<String, serde_json::Value>, key: &str) -> String {
    map.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string()
}

/// Description of a key field: the key itself is never sent to the settings
/// window, only whether one is stored.
fn key_item(key: &str, label: &str, stored: bool) -> serde_json::Value {
    serde_json::json!({
        "type": "text",
        "secure": true,
        "key": key,
        "label": label,
        "value": "",
        "placeholder": if stored {
            "Stored. Enter a new key to replace it"
        } else {
            "Not set. Paste a key and press Enter"
        }
    })
}

pub fn describe() {
    let config = Config::load();
    let ai = load_ai_config();
    let has_claude = has_key(&ai, "claude_api_key");
    let has_openai = has_key(&ai, "openai_api_key");

    // Offer the current models, plus whatever is configured if it is another.
    let claude_model = str_of(&ai, "claude_model");
    let mut claude_options: Vec<serde_json::Value> = CLAUDE_MODELS
        .iter()
        .map(|(id, label)| serde_json::json!({"value": id, "label": label}))
        .collect();
    if !CLAUDE_MODELS.iter().any(|(id, _)| *id == claude_model) {
        claude_options.push(serde_json::json!({"value": claude_model, "label": claude_model}));
    }

    let mut actions = Vec::new();
    if has_claude {
        actions.push(serde_json::json!({
            "id": "clear_claude_key", "label": "Remove Claude Key", "style": "destructive",
            "confirm": "Remove the stored Claude API key?"
        }));
    }
    if has_openai {
        actions.push(serde_json::json!({
            "id": "clear_openai_key", "label": "Remove OpenAI Key", "style": "destructive",
            "confirm": "Remove the stored OpenAI API key?"
        }));
    }
    actions.push(serde_json::json!(
        {"id": "reset", "label": "Reset to Defaults", "style": "destructive"}
    ));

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
                "title": "Local model (Ollama)",
                "items": [
                    {
                        "type": "text",
                        "key": "ollama_model",
                        "label": "Model",
                        "value": str_of(&ai, "ollama_model"),
                        "placeholder": "e.g. qwen2"
                    }
                ]
            },
            {
                "title": "Claude (cloud fallback)",
                "items": [
                    {
                        "type": "info",
                        "key": "claude_status",
                        "label": "Status",
                        "value": if has_claude { "API key stored" } else { "Not configured" }
                    },
                    key_item("claude_api_key", "API Key", has_claude),
                    {
                        "type": "select",
                        "key": "claude_model",
                        "label": "Model",
                        "value": claude_model,
                        "options": claude_options
                    }
                ]
            },
            {
                "title": "OpenAI (cloud fallback)",
                "items": [
                    {
                        "type": "info",
                        "key": "openai_status",
                        "label": "Status",
                        "value": if has_openai { "API key stored" } else { "Not configured" }
                    },
                    key_item("openai_api_key", "API Key", has_openai),
                    {
                        "type": "text",
                        "key": "openai_model",
                        "label": "Model",
                        "value": str_of(&ai, "openai_model"),
                        "placeholder": "e.g. gpt-4o"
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
        "actions": actions
    });

    println!("{}", serde_json::to_string_pretty(&schema).unwrap());
}

/// Change one of cosmic-ai's own settings. `None` when `key` is not one.
fn set_ai(key: &str, value: &str) -> Option<Result<&'static str, String>> {
    let done = match key {
        "claude_api_key" => "Claude API key stored",
        "openai_api_key" => "OpenAI API key stored",
        "claude_model" => "Updated Claude model",
        "openai_model" => "Updated OpenAI model",
        "ollama_model" => "Updated Ollama model",
        _ => return None,
    };
    let text = match serde_json::from_str::<String>(value) {
        Ok(v) => v.trim().to_string(),
        Err(e) => return Some(Err(format!("Invalid value: {e}"))),
    };
    // An empty field means "leave it": keys are removed with their own
    // action, and a model name cannot be empty.
    if text.is_empty() {
        return Some(Ok("No change"));
    }
    let mut ai = load_ai_config();
    ai.insert(key.to_string(), serde_json::Value::String(text));
    Some(match save_ai_config(&ai) {
        Ok(()) => Ok(done),
        Err(e) => Err(format!("Save failed: {e}")),
    })
}

/// Remove a stored API key.
fn clear_ai_key(key: &str, done: &str) {
    let mut ai = load_ai_config();
    ai.insert(key.to_string(), serde_json::Value::Null);
    match save_ai_config(&ai) {
        Ok(()) => print_response(true, done),
        Err(e) => print_response(false, &format!("Save failed: {e}")),
    }
}

pub fn set(key: &str, value: &str) {
    if let Some(result) = set_ai(key, value) {
        match result {
            Ok(msg) => print_response(true, msg),
            Err(msg) => print_response(false, &msg),
        }
        return;
    }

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
        "clear_claude_key" => clear_ai_key("claude_api_key", "Claude API key removed"),
        "clear_openai_key" => clear_ai_key("openai_api_key", "OpenAI API key removed"),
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
