// Windows-only HKCU registry helpers used by the settings modules.

#[cfg(windows)]
use anyhow::Result;
#[cfg(windows)]
use winreg::{enums::*, RegKey};

#[cfg(windows)]
pub fn hkcu_read_dword(subkey: &str, value_name: &str) -> Result<u32> {
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(subkey)?;
    let val: u32 = key.get_value(value_name)?;
    Ok(val)
}

#[cfg(windows)]
pub fn hkcu_write_dword(subkey: &str, value_name: &str, data: u32) -> Result<()> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(subkey)?;
    key.set_value(value_name, &data)?;
    Ok(())
}
