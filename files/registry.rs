//! Windows registry read helpers for Pdf24 Creator Pro.

pub const APP_KEY: &str = "Software\\Pdf24\\Pdf24 Creator Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdf24 Creator Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdf24 Creator Pro") },
        RegValue { name: "Version",     value: String::from("v2.3.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdf24 Creator Pro") },
        RegValue { name: "Publisher",       value: String::from("Pdf24") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdf24 Creator Pro\\uninstall.exe\"") },
    ]
}
