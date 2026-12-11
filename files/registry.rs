//! Windows registry read helpers for Hex Rays Ida Pro.

pub const APP_KEY: &str = "Software\\Hex\\Hex Rays Ida Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hex Rays Ida Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hex Rays Ida Pro") },
        RegValue { name: "Version",     value: String::from("v1.2.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hex Rays Ida Pro") },
        RegValue { name: "Publisher",       value: String::from("Hex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hex Rays Ida Pro\\uninstall.exe\"") },
    ]
}
