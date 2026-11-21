//! Windows registry read helpers for Nordvpn Business.

pub const APP_KEY: &str = "Software\\Nordvpn\\Nordvpn Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nordvpn Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nordvpn Business") },
        RegValue { name: "Version",     value: String::from("v2.8.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nordvpn Business") },
        RegValue { name: "Publisher",       value: String::from("Nordvpn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nordvpn Business\\uninstall.exe\"") },
    ]
}
