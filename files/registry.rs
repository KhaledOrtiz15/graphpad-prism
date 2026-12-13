//! Windows registry read helpers for Graphpad Prism.

pub const APP_KEY: &str = "Software\\Graphpad\\Graphpad Prism";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Graphpad Prism";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Graphpad Prism") },
        RegValue { name: "Version",     value: String::from("v1.8.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Graphpad Prism") },
        RegValue { name: "Publisher",       value: String::from("Graphpad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Graphpad Prism\\uninstall.exe\"") },
    ]
}
