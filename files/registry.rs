//! Windows registry read helpers for Yumi Multiboot Portable.

pub const APP_KEY: &str = "Software\\Yumi\\Yumi Multiboot Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Yumi Multiboot Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Yumi Multiboot Portable") },
        RegValue { name: "Version",     value: String::from("v4.0.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Yumi Multiboot Portable") },
        RegValue { name: "Publisher",       value: String::from("Yumi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Yumi Multiboot Portable\\uninstall.exe\"") },
    ]
}
