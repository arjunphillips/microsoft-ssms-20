//! Windows registry read helpers for Microsoft Ssms 20.

pub const APP_KEY: &str = "Software\\Microsoft\\Microsoft Ssms 20";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Microsoft Ssms 20";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Microsoft Ssms 20") },
        RegValue { name: "Version",     value: String::from("v3.3.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Microsoft Ssms 20") },
        RegValue { name: "Publisher",       value: String::from("Microsoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Microsoft Ssms 20\\uninstall.exe\"") },
    ]
}
