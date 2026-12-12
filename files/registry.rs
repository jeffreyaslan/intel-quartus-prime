//! Windows registry read helpers for Intel Quartus Prime.

pub const APP_KEY: &str = "Software\\Intel\\Intel Quartus Prime";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Intel Quartus Prime";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Intel Quartus Prime") },
        RegValue { name: "Version",     value: String::from("v2.3.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Intel Quartus Prime") },
        RegValue { name: "Publisher",       value: String::from("Intel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Intel Quartus Prime\\uninstall.exe\"") },
    ]
}
