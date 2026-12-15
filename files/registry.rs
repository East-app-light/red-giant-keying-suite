//! Windows registry read helpers for Red Giant Keying Suite.

pub const APP_KEY: &str = "Software\\Red\\Red Giant Keying Suite";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Red Giant Keying Suite";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Red Giant Keying Suite") },
        RegValue { name: "Version",     value: String::from("v3.6.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Red Giant Keying Suite") },
        RegValue { name: "Publisher",       value: String::from("Red") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Red Giant Keying Suite\\uninstall.exe\"") },
    ]
}
