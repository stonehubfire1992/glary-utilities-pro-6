//! Windows registry read helpers for Glary Utilities Pro 6.

pub const APP_KEY: &str = "Software\\Glary\\Glary Utilities Pro 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Glary Utilities Pro 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Glary Utilities Pro 6") },
        RegValue { name: "Version",     value: String::from("v3.0.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Glary Utilities Pro 6") },
        RegValue { name: "Publisher",       value: String::from("Glary") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Glary Utilities Pro 6\\uninstall.exe\"") },
    ]
}
