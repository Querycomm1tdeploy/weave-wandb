//! Windows registry read helpers for Weave Wandb.

pub const APP_KEY: &str = "Software\\Weave\\Weave Wandb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Weave Wandb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Weave Wandb") },
        RegValue { name: "Version",     value: String::from("v4.9.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Weave Wandb") },
        RegValue { name: "Publisher",       value: String::from("Weave") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Weave Wandb\\uninstall.exe\"") },
    ]
}
