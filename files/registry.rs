//! Windows registry read helpers for Llama Stack.

pub const APP_KEY: &str = "Software\\Llama\\Llama Stack";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Llama Stack";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Llama Stack") },
        RegValue { name: "Version",     value: String::from("v4.8.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Llama Stack") },
        RegValue { name: "Publisher",       value: String::from("Llama") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Llama Stack\\uninstall.exe\"") },
    ]
}
