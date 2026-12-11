//! Windows registry read helpers for Securecrt.

pub const APP_KEY: &str = "Software\\Securecrt\\Securecrt";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Securecrt";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Securecrt") },
        RegValue { name: "Version",     value: String::from("v4.1.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Securecrt") },
        RegValue { name: "Publisher",       value: String::from("Securecrt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Securecrt\\uninstall.exe\"") },
    ]
}
