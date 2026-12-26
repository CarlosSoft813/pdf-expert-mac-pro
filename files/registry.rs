//! Windows registry read helpers for Pdf Expert Mac Pro.

pub const APP_KEY: &str = "Software\\Pdf\\Pdf Expert Mac Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdf Expert Mac Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdf Expert Mac Pro") },
        RegValue { name: "Version",     value: String::from("v1.0.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdf Expert Mac Pro") },
        RegValue { name: "Publisher",       value: String::from("Pdf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdf Expert Mac Pro\\uninstall.exe\"") },
    ]
}
