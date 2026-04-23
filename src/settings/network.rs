use anyhow::{Context, Result};
use std::{fmt, process::Command};

#[derive(Debug, Default)]
pub struct WifiStatus {
    pub interface_name: String,
    pub description: String,
    pub state: String,
    pub ssid: Option<String>,
    pub signal: Option<String>,
}

impl fmt::Display for WifiStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.interface_name.is_empty() {
            return write!(f, "No Wi-Fi interface found.");
        }
        writeln!(f, "Interface : {}", self.interface_name)?;
        if !self.description.is_empty() {
            writeln!(f, "Adapter   : {}", self.description)?;
        }
        writeln!(f, "State     : {}", self.state)?;
        if let Some(ssid) = &self.ssid {
            writeln!(f, "SSID      : {ssid}")?;
        }
        if let Some(signal) = &self.signal {
            write!(f, "Signal    : {signal}")?;
        }
        Ok(())
    }
}

pub fn get_wifi_status() -> Result<WifiStatus> {
    let out = Command::new("netsh")
        .args(["wlan", "show", "interfaces"])
        .output()
        .context("Failed to run netsh — are you on Windows?")?;
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_wifi_status(&text))
}

pub fn list_wifi_profiles() -> Result<Vec<String>> {
    let out = Command::new("netsh")
        .args(["wlan", "show", "profiles"])
        .output()
        .context("Failed to run netsh — are you on Windows?")?;
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_wifi_profiles(&text))
}

pub fn connect_wifi(ssid: &str) -> Result<()> {
    let out = Command::new("netsh")
        .args(["wlan", "connect", &format!("name={ssid}")])
        .output()
        .context("Failed to run netsh")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("netsh connect failed: {}", err.trim());
    }
    Ok(())
}

pub fn disconnect_wifi() -> Result<()> {
    let out = Command::new("netsh")
        .args(["wlan", "disconnect"])
        .output()
        .context("Failed to run netsh")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("netsh disconnect failed: {}", err.trim());
    }
    Ok(())
}

/// Parse the output of `netsh wlan show interfaces`.
///
/// If multiple interfaces are present, only the last one's fields are returned;
/// for typical single-adapter machines this is unambiguous.
pub fn parse_wifi_status(output: &str) -> WifiStatus {
    let mut status = WifiStatus::default();
    for line in output.lines() {
        let line = line.trim();
        // Field lines look like: "Name                   : Wi-Fi"
        // We split on the first " : " to separate field name from value.
        let Some(colon) = line.find(" : ") else {
            continue;
        };
        let field = line[..colon].trim();
        let value = line[colon + 3..].trim().to_string();

        match field {
            "Name" => status.interface_name = value,
            "Description" => status.description = value,
            "State" => status.state = value,
            // "SSID" must be matched exactly to avoid matching "BSSID"
            "SSID" => status.ssid = Some(value),
            "Signal" => status.signal = Some(value),
            _ => {}
        }
    }
    status
}

/// Parse the output of `netsh wlan show profiles`.
///
/// Extracts names from lines like:
///   All User Profile     : MyNetwork
pub fn parse_wifi_profiles(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if !line.starts_with("All User Profile") {
                return None;
            }
            let colon = line.find(':')?;
            let name = line[colon + 1..].trim().to_string();
            if name.is_empty() {
                None
            } else {
                Some(name)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOW_INTERFACES: &str = "\
There is 1 interface on the system:

    Name                   : Wi-Fi
    Description            : Intel(R) Wireless-AC 9560 160MHz
    GUID                   : 12345678-0000-0000-0000-000000000000
    Physical address       : aa:bb:cc:dd:ee:ff
    State                  : connected
    SSID                   : HomeNetwork
    BSSID                  : 11:22:33:44:55:66
    Network type           : Infrastructure
    Signal                 : 82%
    Receive rate (Mbps)    : 867
    Transmit rate (Mbps)   : 867
";

    const SHOW_PROFILES: &str = "\
Profiles on interface Wi-Fi:

Group policy profiles (read only)
---------------------------------
    <None>

User profiles
-------------
    All User Profile     : HomeNetwork
    All User Profile     : OfficeWifi
    All User Profile     : CafeSpot
";

    #[test]
    fn parses_connected_interface() {
        let s = parse_wifi_status(SHOW_INTERFACES);
        assert_eq!(s.interface_name, "Wi-Fi");
        assert_eq!(s.description, "Intel(R) Wireless-AC 9560 160MHz");
        assert_eq!(s.state, "connected");
        assert_eq!(s.ssid, Some("HomeNetwork".to_string()));
        assert_eq!(s.signal, Some("82%".to_string()));
    }

    #[test]
    fn bssid_does_not_overwrite_ssid() {
        let s = parse_wifi_status(SHOW_INTERFACES);
        // SSID should be "HomeNetwork", not the BSSID value
        assert_eq!(s.ssid, Some("HomeNetwork".to_string()));
    }

    #[test]
    fn parses_disconnected_interface() {
        let output = "\
    Name                   : Wi-Fi
    Description            : Realtek 8821CE
    State                  : disconnected
";
        let s = parse_wifi_status(output);
        assert_eq!(s.state, "disconnected");
        assert!(s.ssid.is_none());
        assert!(s.signal.is_none());
    }

    #[test]
    fn empty_input_returns_default() {
        let s = parse_wifi_status("");
        assert!(s.interface_name.is_empty());
        assert!(s.ssid.is_none());
    }

    #[test]
    fn parses_three_profiles() {
        let profiles = parse_wifi_profiles(SHOW_PROFILES);
        assert_eq!(profiles, vec!["HomeNetwork", "OfficeWifi", "CafeSpot"]);
    }

    #[test]
    fn empty_profiles_output() {
        assert!(parse_wifi_profiles("").is_empty());
        assert!(parse_wifi_profiles("User profiles\n---\n    <None>\n").is_empty());
    }

    #[test]
    fn display_shows_no_interface_when_empty() {
        let s = WifiStatus::default();
        assert_eq!(format!("{s}"), "No Wi-Fi interface found.");
    }
}
