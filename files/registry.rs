//! Windows registry read helpers for Writage Pro 2.

pub const APP_KEY: &str = "Software\\Writage\\Writage Pro 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Writage Pro 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Writage Pro 2") },
        RegValue { name: "Version",     value: String::from("v4.5.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Writage Pro 2") },
        RegValue { name: "Publisher",       value: String::from("Writage") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Writage Pro 2\\uninstall.exe\"") },
    ]
}
