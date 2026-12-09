//! Windows registry read helpers for Textadept.

pub const APP_KEY: &str = "Software\\Textadept\\Textadept";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Textadept";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Textadept") },
        RegValue { name: "Version",     value: String::from("v3.9.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Textadept") },
        RegValue { name: "Publisher",       value: String::from("Textadept") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Textadept\\uninstall.exe\"") },
    ]
}
