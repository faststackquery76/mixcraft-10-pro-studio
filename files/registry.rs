//! Windows registry read helpers for Mixcraft 10 Pro Studio.

pub const APP_KEY: &str = "Software\\Mixcraft\\Mixcraft 10 Pro Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mixcraft 10 Pro Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mixcraft 10 Pro Studio") },
        RegValue { name: "Version",     value: String::from("v2.6.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mixcraft 10 Pro Studio") },
        RegValue { name: "Publisher",       value: String::from("Mixcraft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mixcraft 10 Pro Studio\\uninstall.exe\"") },
    ]
}
