//! Windows registry read helpers for Avolites Titan.

pub const APP_KEY: &str = "Software\\Avolites\\Avolites Titan";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Avolites Titan";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Avolites Titan") },
        RegValue { name: "Version",     value: String::from("v3.8.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Avolites Titan") },
        RegValue { name: "Publisher",       value: String::from("Avolites") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Avolites Titan\\uninstall.exe\"") },
    ]
}
