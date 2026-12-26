//! Windows registry read helpers for Easeus Video Editor Pro 2 5.

pub const APP_KEY: &str = "Software\\Easeus\\Easeus Video Editor Pro 2 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Easeus Video Editor Pro 2 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Easeus Video Editor Pro 2 5") },
        RegValue { name: "Version",     value: String::from("v2.1.19") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Easeus Video Editor Pro 2 5") },
        RegValue { name: "Publisher",       value: String::from("Easeus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Easeus Video Editor Pro 2 5\\uninstall.exe\"") },
    ]
}
