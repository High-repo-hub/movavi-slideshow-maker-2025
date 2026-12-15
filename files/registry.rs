//! Windows registry read helpers for Movavi Slideshow Maker 2025.

pub const APP_KEY: &str = "Software\\Movavi\\Movavi Slideshow Maker 2025";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Movavi Slideshow Maker 2025";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Movavi Slideshow Maker 2025") },
        RegValue { name: "Version",     value: String::from("v2.5.28") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Movavi Slideshow Maker 2025") },
        RegValue { name: "Publisher",       value: String::from("Movavi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Movavi Slideshow Maker 2025\\uninstall.exe\"") },
    ]
}
