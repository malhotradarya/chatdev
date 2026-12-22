//! Windows registry read helpers for Chatdev.

pub const APP_KEY: &str = "Software\\Chatdev\\Chatdev";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chatdev";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chatdev") },
        RegValue { name: "Version",     value: String::from("v4.9.14") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chatdev") },
        RegValue { name: "Publisher",       value: String::from("Chatdev") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chatdev\\uninstall.exe\"") },
    ]
}
