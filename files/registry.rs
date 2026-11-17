//! Windows registry read helpers for Solarwinds Dameware 14.

pub const APP_KEY: &str = "Software\\Solarwinds\\Solarwinds Dameware 14";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Solarwinds Dameware 14";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Solarwinds Dameware 14") },
        RegValue { name: "Version",     value: String::from("v3.0.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Solarwinds Dameware 14") },
        RegValue { name: "Publisher",       value: String::from("Solarwinds") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Solarwinds Dameware 14\\uninstall.exe\"") },
    ]
}
