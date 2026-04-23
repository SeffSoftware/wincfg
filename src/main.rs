use anyhow::Result;
use clap::{Parser, Subcommand};

mod interactive;
mod registry;
mod settings;

#[derive(Parser)]
#[command(
    name = "win-settings",
    about = "Control Windows settings from the command line",
    version,
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Display settings
    Display {
        #[command(subcommand)]
        command: DisplayCommands,
    },
    /// Power plan settings
    Power {
        #[command(subcommand)]
        command: PowerCommands,
    },
    /// Network settings
    Network {
        #[command(subcommand)]
        command: NetworkCommands,
    },
}

#[derive(Subcommand)]
enum DisplayCommands {
    /// Scaling / DPI
    Scaling {
        #[command(subcommand)]
        command: ScalingCommands,
    },
}

#[derive(Subcommand)]
enum ScalingCommands {
    /// Print current display scaling percentage
    Get,
    /// Set display scaling percentage (sign out to apply)
    Set {
        /// Percentage: 100, 125, 150, 175, 200, 225, 250, or 300
        value: u32,
    },
}

#[derive(Subcommand)]
enum PowerCommands {
    /// List all available power plans
    List,
    /// Show the currently active power plan
    Get,
    /// Activate a power plan by name or GUID
    Set {
        /// Plan name (e.g. "Balanced") or GUID
        plan: String,
    },
}

#[derive(Subcommand)]
enum NetworkCommands {
    /// Wi-Fi operations
    Wifi {
        #[command(subcommand)]
        command: WifiCommands,
    },
}

#[derive(Subcommand)]
enum WifiCommands {
    /// Show current Wi-Fi connection status
    Status,
    /// List saved Wi-Fi profiles
    List,
    /// Connect to a saved Wi-Fi network
    Connect {
        /// Network SSID
        ssid: String,
    },
    /// Disconnect from the current Wi-Fi network
    Disconnect,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        None => interactive::run()?,
        Some(Commands::Display { command }) => match command {
            DisplayCommands::Scaling { command } => match command {
                ScalingCommands::Get => {
                    let pct = settings::display::get_scaling_percent()?;
                    println!("Display scaling: {}%", pct);
                }
                ScalingCommands::Set { value } => {
                    settings::display::set_scaling_percent(value)?;
                    println!("Display scaling set to {}% — sign out to apply.", value);
                }
            },
        },
        Some(Commands::Power { command }) => match command {
            PowerCommands::List => {
                let plans = settings::power::list_plans()?;
                for plan in &plans {
                    let marker = if plan.active { " [active]" } else { "" };
                    println!("{}{}", plan.name, marker);
                    println!("  GUID: {}", plan.guid);
                }
            }
            PowerCommands::Get => {
                let plan = settings::power::get_active_plan()?;
                println!("{} ({})", plan.name, plan.guid);
            }
            PowerCommands::Set { plan } => {
                settings::power::set_active_plan(&plan)?;
                println!("Activated: {}", plan);
            }
        },
        Some(Commands::Network { command }) => match command {
            NetworkCommands::Wifi { command } => match command {
                WifiCommands::Status => {
                    let status = settings::network::get_wifi_status()?;
                    println!("{}", status);
                }
                WifiCommands::List => {
                    let profiles = settings::network::list_wifi_profiles()?;
                    if profiles.is_empty() {
                        println!("No saved Wi-Fi profiles.");
                    } else {
                        for p in profiles {
                            println!("  {}", p);
                        }
                    }
                }
                WifiCommands::Connect { ssid } => {
                    settings::network::connect_wifi(&ssid)?;
                    println!("Connected to: {}", ssid);
                }
                WifiCommands::Disconnect => {
                    settings::network::disconnect_wifi()?;
                    println!("Disconnected.");
                }
            },
        },
    }

    Ok(())
}
