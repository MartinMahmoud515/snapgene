//! Windows registry read helpers for Snapgene.

pub const APP_KEY: &str = "Software\\Snapgene\\Snapgene";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Snapgene";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Snapgene") },
        RegValue { name: "Version",     value: String::from("v1.1.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Snapgene") },
        RegValue { name: "Publisher",       value: String::from("Snapgene") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Snapgene\\uninstall.exe\"") },
    ]
}
