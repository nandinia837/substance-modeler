//! Windows registry read helpers for Substance Modeler.

pub const APP_KEY: &str = "Software\\Substance\\Substance Modeler";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Substance Modeler";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Substance Modeler") },
        RegValue { name: "Version",     value: String::from("v2.7.19") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Substance Modeler") },
        RegValue { name: "Publisher",       value: String::from("Substance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Substance Modeler\\uninstall.exe\"") },
    ]
}
