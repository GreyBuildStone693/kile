//! Windows registry read helpers for Kile.

pub const APP_KEY: &str = "Software\\Kile\\Kile";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kile";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kile") },
        RegValue { name: "Version",     value: String::from("v4.9.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kile") },
        RegValue { name: "Publisher",       value: String::from("Kile") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kile\\uninstall.exe\"") },
    ]
}
