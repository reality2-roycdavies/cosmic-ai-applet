mod applet;
mod config;
mod settings_cli;

use std::env;

const APPLET_ID: &str = "io.github.reality2_roycdavies.cosmic-ai-applet";

fn print_help() {
    println!(
        r#"cosmic-ai-applet - AI assistant panel applet for COSMIC desktop

Usage: cosmic-ai-applet [OPTIONS]

Options:
    -s, --settings           Open COSMIC Extras or print the applet configuration
    --settings-standalone    Print the applet configuration as JSON
    -h, --help               Show this help message
    -v, --version            Show version information

No arguments: Run as a COSMIC panel applet.
"#
    );
}

fn print_version() {
    println!("cosmic-ai-applet {}", env!("CARGO_PKG_VERSION"));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    // Handle settings protocol before tracing init
    if args.len() > 1 {
        match args[1].as_str() {
            "--settings-describe" => {
                settings_cli::describe();
                return Ok(());
            }
            "--settings-set" => {
                if args.len() < 4 {
                    eprintln!("Usage: cosmic-ai-applet --settings-set <key> <json_value>");
                    std::process::exit(1);
                }
                settings_cli::set(&args[2], &args[3]);
                return Ok(());
            }
            "--settings-action" => {
                if args.len() < 3 {
                    eprintln!("Usage: cosmic-ai-applet --settings-action <action_id>");
                    std::process::exit(1);
                }
                settings_cli::action(&args[2]);
                return Ok(());
            }
            _ => {}
        }
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("cosmic_ai_applet=info".parse().expect("valid log directive")),
        )
        .init();

    tracing::info!("Starting cosmic-ai-applet v{}", env!("CARGO_PKG_VERSION"));

    if args.len() > 1 {
        match args[1].as_str() {
            "-h" | "--help" => {
                print_help();
                Ok(())
            }
            "-v" | "--version" => {
                print_version();
                Ok(())
            }
            "-s" | "--settings" => {
                tracing::info!("Opening settings");
                open_settings().map_err(|e| e.into())
            }
            "--settings-standalone" => {
                // For now, just print config; a full settings GUI can be added later
                let config = config::Config::load();
                println!("{}", serde_json::to_string_pretty(&config).unwrap());
                Ok(())
            }
            arg => Err(format!("Unknown argument: {}", arg).into()),
        }
    } else {
        tracing::info!("Starting COSMIC panel applet");
        applet::run_applet().map_err(|e| e.into())
    }
}

fn open_settings() -> cosmic::iced::Result {
    use std::process::Command;
    if Command::new("cosmic-applet-settings")
        .arg(APPLET_ID)
        .spawn()
        .is_ok()
    {
        Ok(())
    } else {
        // Fallback: print config
        let config = config::Config::load();
        println!("{}", serde_json::to_string_pretty(&config).unwrap());
        Ok(())
    }
}
