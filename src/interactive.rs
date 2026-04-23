use anyhow::Result;
use inquire::Select;

use crate::settings;

pub fn run() -> Result<()> {
    loop {
        let choice = Select::new(
            "win-settings — choose a category:",
            vec!["Display", "Power", "Network", "Exit"],
        )
        .prompt();

        match choice {
            Ok("Display") => display_menu()?,
            Ok("Power") => power_menu()?,
            Ok("Network") => network_menu()?,
            _ => break,
        }
    }
    Ok(())
}

fn display_menu() -> Result<()> {
    loop {
        let choice = Select::new(
            "Display:",
            vec!["Scaling — get current", "Scaling — set", "Back"],
        )
        .prompt();

        match choice {
            Ok("Scaling — get current") => match settings::display::get_scaling_percent() {
                Ok(pct) => println!("Display scaling: {}%", pct),
                Err(e) => eprintln!("Error: {:#}", e),
            },
            Ok("Scaling — set") => {
                let options = vec![
                    "100%", "125%", "150%", "175%", "200%", "225%", "250%", "300%",
                ];
                if let Ok(pct_str) = Select::new("Choose scaling:", options).prompt() {
                    let pct: u32 = pct_str.trim_end_matches('%').parse().unwrap_or(100);
                    match settings::display::set_scaling_percent(pct) {
                        Ok(_) => println!("Scaling set to {}% — sign out to apply.", pct),
                        Err(e) => eprintln!("Error: {:#}", e),
                    }
                }
            }
            _ => break,
        }
    }
    Ok(())
}

fn power_menu() -> Result<()> {
    loop {
        let choice = Select::new(
            "Power:",
            vec!["List plans", "Get active plan", "Set plan", "Back"],
        )
        .prompt();

        match choice {
            Ok("List plans") => match settings::power::list_plans() {
                Ok(plans) => {
                    for plan in &plans {
                        let marker = if plan.active { " [active]" } else { "" };
                        println!("  {}{}", plan.name, marker);
                    }
                }
                Err(e) => eprintln!("Error: {:#}", e),
            },
            Ok("Get active plan") => match settings::power::get_active_plan() {
                Ok(plan) => println!("Active: {}", plan.name),
                Err(e) => eprintln!("Error: {:#}", e),
            },
            Ok("Set plan") => match settings::power::list_plans() {
                Ok(plans) => {
                    let names: Vec<String> = plans.iter().map(|p| p.name.clone()).collect();
                    if let Ok(selected) = Select::new("Choose plan:", names).prompt() {
                        if let Some(plan) = plans.iter().find(|p| p.name == selected) {
                            match settings::power::set_active_plan(&plan.guid) {
                                Ok(_) => println!("Activated: {}", plan.name),
                                Err(e) => eprintln!("Error: {:#}", e),
                            }
                        }
                    }
                }
                Err(e) => eprintln!("Error: {:#}", e),
            },
            _ => break,
        }
    }
    Ok(())
}

fn network_menu() -> Result<()> {
    loop {
        let choice = Select::new(
            "Network — Wi-Fi:",
            vec!["Status", "List profiles", "Connect", "Disconnect", "Back"],
        )
        .prompt();

        match choice {
            Ok("Status") => match settings::network::get_wifi_status() {
                Ok(status) => println!("{}", status),
                Err(e) => eprintln!("Error: {:#}", e),
            },
            Ok("List profiles") => match settings::network::list_wifi_profiles() {
                Ok(profiles) => {
                    if profiles.is_empty() {
                        println!("No saved profiles.");
                    } else {
                        for p in &profiles {
                            println!("  {}", p);
                        }
                    }
                }
                Err(e) => eprintln!("Error: {:#}", e),
            },
            Ok("Connect") => match settings::network::list_wifi_profiles() {
                Ok(profiles) => {
                    if profiles.is_empty() {
                        println!("No saved profiles to connect to.");
                    } else {
                        if let Ok(ssid) = Select::new("Choose network:", profiles).prompt() {
                            match settings::network::connect_wifi(&ssid) {
                                Ok(_) => println!("Connected to: {}", ssid),
                                Err(e) => eprintln!("Error: {:#}", e),
                            }
                        }
                    }
                }
                Err(e) => eprintln!("Error: {:#}", e),
            },
            Ok("Disconnect") => match settings::network::disconnect_wifi() {
                Ok(_) => println!("Disconnected."),
                Err(e) => eprintln!("Error: {:#}", e),
            },
            _ => break,
        }
    }
    Ok(())
}
