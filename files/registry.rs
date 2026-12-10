//! Windows registry read helpers for Tal J 8.

pub const APP_KEY: &str = "Software\\Tal\\Tal J 8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tal J 8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tal J 8") },
        RegValue { name: "Version",     value: String::from("v3.8.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tal J 8") },
        RegValue { name: "Publisher",       value: String::from("Tal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tal J 8\\uninstall.exe\"") },
    ]
}
