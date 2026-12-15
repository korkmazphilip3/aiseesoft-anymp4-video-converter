//! Windows registry read helpers for Aiseesoft Anymp4 Video Converter.

pub const APP_KEY: &str = "Software\\Aiseesoft\\Aiseesoft Anymp4 Video Converter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Aiseesoft Anymp4 Video Converter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Aiseesoft Anymp4 Video Converter") },
        RegValue { name: "Version",     value: String::from("v2.9.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Aiseesoft Anymp4 Video Converter") },
        RegValue { name: "Publisher",       value: String::from("Aiseesoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Aiseesoft Anymp4 Video Converter\\uninstall.exe\"") },
    ]
}
