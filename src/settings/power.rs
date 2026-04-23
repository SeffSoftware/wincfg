use anyhow::{Context, Result};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct PowerPlan {
    pub name: String,
    pub guid: String,
    pub active: bool,
}

pub fn list_plans() -> Result<Vec<PowerPlan>> {
    let out = Command::new("powercfg")
        .arg("/list")
        .output()
        .context("Failed to run powercfg — are you on Windows?")?;
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_power_plans(&text))
}

pub fn get_active_plan() -> Result<PowerPlan> {
    let out = Command::new("powercfg")
        .arg("/getactivescheme")
        .output()
        .context("Failed to run powercfg — are you on Windows?")?;
    let text = String::from_utf8_lossy(&out.stdout);
    parse_power_plans(&text)
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("Could not parse active power plan from powercfg output"))
}

/// Activate a plan by GUID (36-char hex string) or by display name.
pub fn set_active_plan(guid_or_name: &str) -> Result<()> {
    let guid = if is_guid(guid_or_name) {
        guid_or_name.to_string()
    } else {
        list_plans()?
            .into_iter()
            .find(|p| p.name.eq_ignore_ascii_case(guid_or_name))
            .map(|p| p.guid)
            .ok_or_else(|| anyhow::anyhow!("No power plan named \"{}\"", guid_or_name))?
    };

    let out = Command::new("powercfg")
        .args(["/setactive", &guid])
        .output()
        .context("Failed to run powercfg")?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("powercfg /setactive failed: {}", err.trim());
    }
    Ok(())
}

/// Parse lines like:
///   Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced) *
pub fn parse_power_plans(output: &str) -> Vec<PowerPlan> {
    let prefix = "Power Scheme GUID:";
    let mut plans = Vec::new();

    for line in output.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix(prefix) else {
            continue;
        };
        let rest = rest.trim();
        let active = rest.ends_with('*');
        let rest = rest.trim_end_matches('*').trim();

        // Expect:  <guid>  (<name>)
        if let Some(paren) = rest.rfind("  (") {
            let guid = rest[..paren].trim().to_string();
            let name = rest[paren + 3..].trim_end_matches(')').to_string();
            plans.push(PowerPlan { name, guid, active });
        }
    }
    plans
}

fn is_guid(s: &str) -> bool {
    s.len() == 36
        && s.chars().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const POWERCFG_LIST_OUTPUT: &str = "\
Existing Power Schemes (* Active)
-----------------------------------
Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced) *
Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
Power Scheme GUID: a1841308-3541-4fab-bc81-f71556f20b4a  (Power saver)
";

    #[test]
    fn parses_three_plans() {
        let plans = parse_power_plans(POWERCFG_LIST_OUTPUT);
        assert_eq!(plans.len(), 3);
    }

    #[test]
    fn active_plan_is_balanced() {
        let plans = parse_power_plans(POWERCFG_LIST_OUTPUT);
        assert_eq!(plans[0].name, "Balanced");
        assert!(plans[0].active);
        assert_eq!(plans[0].guid, "381b4222-f694-41f0-9685-ff5bb260df2e");
    }

    #[test]
    fn inactive_plans_are_not_active() {
        let plans = parse_power_plans(POWERCFG_LIST_OUTPUT);
        assert!(!plans[1].active);
        assert_eq!(plans[1].name, "High performance");
        assert!(!plans[2].active);
        assert_eq!(plans[2].name, "Power saver");
    }

    #[test]
    fn empty_output_returns_empty_vec() {
        assert!(parse_power_plans("").is_empty());
        assert!(parse_power_plans("Existing Power Schemes (* Active)\n---\n").is_empty());
    }

    #[test]
    fn is_guid_accepts_valid_guid() {
        assert!(is_guid("381b4222-f694-41f0-9685-ff5bb260df2e"));
        assert!(is_guid("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"));
    }

    #[test]
    fn is_guid_rejects_names_and_garbage() {
        assert!(!is_guid("Balanced"));
        assert!(!is_guid(""));
        assert!(!is_guid("381b4222-f694-41f0-9685-ff5bb260df2e-extra"));
        assert!(!is_guid("xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"));
    }
}
