use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_ollama_url")]
    pub ollama_url: String,
    #[serde(default = "default_terminal")]
    pub terminal: String,
}

fn default_ollama_url() -> String {
    "http://localhost:11434".into()
}

fn default_terminal() -> String {
    "cosmic-term".into()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ollama_url: default_ollama_url(),
            terminal: default_terminal(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = dirs::config_dir()
            .map(|d| d.join("cosmic-ai-applet").join("config.json"))
            .unwrap_or_default();

        if path.exists() {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let dir = dirs::config_dir()
            .map(|d| d.join("cosmic-ai-applet"))
            .unwrap_or_default();
        std::fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(self).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, e)
        })?;
        std::fs::write(dir.join("config.json"), json)
    }
}
