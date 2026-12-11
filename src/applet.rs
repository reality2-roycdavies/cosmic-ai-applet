use cosmic::app::{Core, Task};
use cosmic::iced::window::Id;
use cosmic::iced::{Alignment, Length, Rectangle};
use cosmic::iced::window;
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget::{self, text};
use cosmic::Element;

use crate::config::Config;

use std::time::Duration;

const APP_ID: &str = "io.github.reality2_roycdavies.cosmic-ai-applet";
const POPUP_WIDTH: u32 = 300;
const POPUP_HEIGHT: u32 = 200;

#[derive(Debug, Clone)]
pub enum Message {
    StatusCheck,
    StatusResult(BackendStatus),
    PopupClosed(Id),
    Surface(cosmic::surface::Action<Message>),
    OpenTerminal,
    OpenSettings,
}

#[derive(Debug, Clone, Default)]
pub struct BackendStatus {
    pub ollama_running: bool,
    pub ollama_model: String,
    pub ai_name: String,
    pub has_claude: bool,
    pub has_openai: bool,
}

pub struct AiApplet {
    core: Core,
    config: Config,
    popup: Option<Id>,
    status: BackendStatus,
    tooltip: String,
}

impl cosmic::Application for AiApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let config = Config::load();

        let applet = Self {
            core,
            config,
            popup: None,
            status: BackendStatus::default(),
            tooltip: String::from("AI Assistant"),
        };

        (applet, Task::none())
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::StatusCheck => {
                self.config = Config::load();
                let ollama_url = self.config.ollama_url.clone();
                return cosmic::task::future(async move {
                    let status = check_backends(&ollama_url).await;
                    Message::StatusResult(status)
                });
            }

            Message::StatusResult(status) => {
                self.tooltip = if status.ollama_running {
                    format!("{}: online ({})", status.ai_name, status.ollama_model)
                } else {
                    format!("{}: offline", status.ai_name)
                };
                self.status = status;
            }

            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }

            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Surface(action));
            }

            Message::OpenTerminal => {
                let terminal = self.config.terminal.clone();
                let ai_name = self.status.ai_name.clone();
                std::thread::spawn(move || {
                    let name = if ai_name.is_empty() { "ai".to_string() } else { ai_name };
                    let _ = launch_terminal(&terminal, &name);
                });
            }

            Message::OpenSettings => {
                std::thread::spawn(|| {
                    let unified = std::process::Command::new("cosmic-applet-settings")
                        .arg(APP_ID)
                        .spawn();
                    if unified.is_err() {
                        let exe = std::env::current_exe()
                            .unwrap_or_else(|_| "cosmic-ai-applet".into());
                        let _ = std::process::Command::new(exe)
                            .arg("--settings-standalone")
                            .spawn();
                    }
                });
            }
        }

        Task::none()
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Self::Message> {
        cosmic::iced::time::every(Duration::from_secs(5)).map(|_| Message::StatusCheck)
    }

    fn view(&self) -> Element<'_, Message> {
        let suggested = self.core.applet.suggested_size(true);
        let icon_size = suggested.0.min(suggested.1) as u16;

        let icon_name = if self.status.ollama_running {
            "io.github.reality2_roycdavies.cosmic-ai-applet-symbolic"
        } else {
            "dialog-warning-symbolic"
        };

        let content: Element<Message> = widget::icon::from_name(icon_name)
            .size(icon_size)
            .into();

        let have_popup = self.popup;
        let btn = self
            .core
            .applet
            .button_from_element(content, true)
            .on_press_with_rectangle(move |offset, bounds| {
                if let Some(id) = have_popup {
                    Message::Surface(destroy_popup(id))
                } else {
                    Message::Surface(app_popup::<AiApplet>(
                        |_| Default::default(),
                        move |state: &mut AiApplet| {
                            let new_id = Id::unique();
                            state.popup = Some(new_id);

                            let Some(main_id) = state.core.main_window_id() else {
                                return state.core.applet.get_popup_settings(
                                    Id::unique(),
                                    new_id,
                                    Some((POPUP_WIDTH, POPUP_HEIGHT)),
                                    None,
                                    None,
                                );
                            };

                            let mut popup_settings = state.core.applet.get_popup_settings(
                                main_id,
                                new_id,
                                Some((POPUP_WIDTH, POPUP_HEIGHT)),
                                None,
                                None,
                            );
                            popup_settings.positioner.anchor_rect = Rectangle {
                                x: (bounds.x - offset.x) as i32,
                                y: (bounds.y - offset.y) as i32,
                                width: bounds.width as i32,
                                height: bounds.height as i32,
                            };
                            popup_settings
                        },
                        Some(Box::new(|state: &AiApplet| {
                            Element::from(state.core.applet.popup_container(
                                state.popup_content(),
                            ))
                            .map(cosmic::Action::App)
                        })),
                    ))
                }
            });

        Element::from(self.core.applet.applet_tooltip::<Message>(
            btn,
            self.tooltip.clone(),
            self.popup.is_some(),
            Message::Surface,
            None,
        ))
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        "".into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl AiApplet {
    fn popup_content(&self) -> Element<'_, Message> {
        let name = if self.status.ai_name.is_empty() {
            "AI Assistant"
        } else {
            &self.status.ai_name
        };

        let ollama_label = if self.status.ollama_running {
            format!("\u{25CF} Ollama: online ({})", self.status.ollama_model)
        } else {
            "\u{25CB} Ollama: offline".into()
        };
        let claude_label = if self.status.has_claude {
            "\u{25CF} Claude: configured"
        } else {
            "\u{25CB} Claude: not configured"
        };
        let openai_label = if self.status.has_openai {
            "\u{25CF} OpenAI: configured"
        } else {
            "\u{25CB} OpenAI: not configured"
        };

        widget::Column::new()
            .push(text::body(name))
            .push(widget::divider::horizontal::default())
            .push(
                widget::Column::new()
                    .push(text::caption(ollama_label))
                    .push(text::caption(claude_label))
                    .push(text::caption(openai_label))
                    .spacing(4),
            )
            .push(widget::divider::horizontal::default())
            .push(
                widget::Row::new()
                    .push(widget::button::standard("Terminal").on_press(Message::OpenTerminal))
                    .push(cosmic::iced::widget::Space::new().width(Length::Fill))
                    .push(widget::button::standard("Settings...").on_press(Message::OpenSettings))
                    .spacing(8)
                    .align_y(Alignment::Center),
            )
            .spacing(8)
            .padding(12)
            .into()
    }
}

async fn check_backends(ollama_url: &str) -> BackendStatus {
    let (ollama_running, ollama_model) = check_ollama(ollama_url).await;

    let ai_config_path = dirs::config_dir()
        .map(|d| d.join("cosmic-ai").join("config.json"))
        .unwrap_or_default();

    let (ai_name, has_claude, has_openai) = if ai_config_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&ai_config_path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                let name = val.get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("ai")
                    .to_string();
                let claude = val.get("claude_api_key")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| !s.trim().is_empty());
                let openai = val.get("openai_api_key")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| !s.trim().is_empty());
                (name, claude, openai)
            } else {
                ("ai".into(), false, false)
            }
        } else {
            ("ai".into(), false, false)
        }
    } else {
        ("ai".into(), false, false)
    };

    BackendStatus {
        ollama_running,
        ollama_model,
        ai_name,
        has_claude,
        has_openai,
    }
}

async fn check_ollama(ollama_url: &str) -> (bool, String) {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap_or_default();

    let tags_url = format!("{}/api/tags", ollama_url);
    match client.get(&tags_url).send().await {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(body) = resp.json::<serde_json::Value>().await {
                let model = body.get("models")
                    .and_then(|m| m.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|m| m.get("name"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                (true, model)
            } else {
                (true, "unknown".into())
            }
        }
        _ => (false, String::new()),
    }
}

fn launch_terminal(terminal: &str, ai_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::process::Command;

    match terminal {
        "cosmic-term" => {
            Command::new("cosmic-term").args(["-e", ai_name]).spawn()?;
        }
        "kitty" => {
            Command::new("kitty").args(["-e", ai_name]).spawn()?;
        }
        "alacritty" => {
            Command::new("alacritty").args(["-e", ai_name]).spawn()?;
        }
        "foot" => {
            Command::new("foot").arg(ai_name).spawn()?;
        }
        "gnome-terminal" => {
            Command::new("gnome-terminal").args(["--", ai_name]).spawn()?;
        }
        _ => {
            Command::new(terminal).args(["-e", ai_name]).spawn()?;
        }
    }

    Ok(())
}

pub fn run_applet() -> cosmic::iced::Result {
    cosmic::applet::run::<AiApplet>(())
}
