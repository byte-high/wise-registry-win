//! Windows registry read helpers for Wise Registry.

pub const APP_KEY: &str = "Software\\Wise\\Wise Registry";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wise Registry";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wise Registry") },
        RegValue { name: "Version",     value: String::from("v3.4.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wise Registry") },
        RegValue { name: "Publisher",       value: String::from("Wise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wise Registry\\uninstall.exe\"") },
    ]
}
