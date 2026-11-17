//! Windows registry read helpers for Kaspersky Security Cloud Plus 2026.

pub const APP_KEY: &str = "Software\\Kaspersky\\Kaspersky Security Cloud Plus 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kaspersky Security Cloud Plus 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kaspersky Security Cloud Plus 2026") },
        RegValue { name: "Version",     value: String::from("v1.8.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kaspersky Security Cloud Plus 2026") },
        RegValue { name: "Publisher",       value: String::from("Kaspersky") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kaspersky Security Cloud Plus 2026\\uninstall.exe\"") },
    ]
}
