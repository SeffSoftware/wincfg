use anyhow::Result;

#[cfg(windows)]
use crate::registry;

const DPI_SUBKEY: &str = r"Control Panel\Desktop";

/// Valid scaling percentages and their DPI equivalents (96 DPI = 100 %).
pub const VALID_SCALING: &[u32] = &[100, 125, 150, 175, 200, 225, 250, 300];

/// Convert a raw DPI value to a scaling percentage.
pub fn dpi_to_percent(dpi: u32) -> u32 {
    (dpi * 100) / 96
}

/// Convert a scaling percentage to the corresponding DPI value.
pub fn percent_to_dpi(percent: u32) -> u32 {
    (percent * 96) / 100
}

pub fn get_scaling_percent() -> Result<u32> {
    Ok(dpi_to_percent(get_dpi()?))
}

pub fn set_scaling_percent(percent: u32) -> Result<()> {
    if !VALID_SCALING.contains(&percent) {
        let valid: Vec<String> = VALID_SCALING.iter().map(|v| format!("{}%", v)).collect();
        anyhow::bail!(
            "Invalid scaling {}%. Valid values: {}",
            percent,
            valid.join(", ")
        );
    }
    set_dpi(percent_to_dpi(percent))
}

pub fn get_dpi() -> Result<u32> {
    #[cfg(windows)]
    {
        registry::hkcu_read_dword(DPI_SUBKEY, "LogPixels")
            .or_else(|_| registry::hkcu_read_dword(DPI_SUBKEY, "AppliedDPI"))
            .map_err(|e| anyhow::anyhow!("Could not read DPI from registry: {}", e))
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("Display scaling is only supported on Windows")
    }
}

pub fn set_dpi(dpi: u32) -> Result<()> {
    #[cfg(windows)]
    {
        registry::hkcu_write_dword(DPI_SUBKEY, "LogPixels", dpi)?;
        // Win8DpiScaling = 0 tells Windows to use LogPixels rather than per-monitor override
        registry::hkcu_write_dword(DPI_SUBKEY, "Win8DpiScaling", 0)?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = dpi;
        anyhow::bail!("Display scaling is only supported on Windows")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_to_percent_standard_values() {
        assert_eq!(dpi_to_percent(96), 100);
        assert_eq!(dpi_to_percent(120), 125);
        assert_eq!(dpi_to_percent(144), 150);
        assert_eq!(dpi_to_percent(168), 175);
        assert_eq!(dpi_to_percent(192), 200);
        assert_eq!(dpi_to_percent(216), 225);
        assert_eq!(dpi_to_percent(240), 250);
        assert_eq!(dpi_to_percent(288), 300);
    }

    #[test]
    fn percent_to_dpi_standard_values() {
        assert_eq!(percent_to_dpi(100), 96);
        assert_eq!(percent_to_dpi(125), 120);
        assert_eq!(percent_to_dpi(150), 144);
        assert_eq!(percent_to_dpi(175), 168);
        assert_eq!(percent_to_dpi(200), 192);
        assert_eq!(percent_to_dpi(225), 216);
        assert_eq!(percent_to_dpi(250), 240);
        assert_eq!(percent_to_dpi(300), 288);
    }

    #[test]
    fn round_trip_all_valid_values() {
        for &pct in VALID_SCALING {
            assert_eq!(dpi_to_percent(percent_to_dpi(pct)), pct);
        }
    }

    #[test]
    fn set_scaling_rejects_invalid_value() {
        assert!(set_scaling_percent(110).is_err());
        assert!(set_scaling_percent(0).is_err());
        assert!(set_scaling_percent(99).is_err());
    }
}
