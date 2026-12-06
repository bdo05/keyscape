//! Windows registry read helpers for Keyscape.

pub const APP_KEY: &str = "Software\\Keyscape\\Keyscape";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Keyscape";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Keyscape") },
        RegValue { name: "Version",     value: String::from("v2.6.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Keyscape") },
        RegValue { name: "Publisher",       value: String::from("Keyscape") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Keyscape\\uninstall.exe\"") },
    ]
}
