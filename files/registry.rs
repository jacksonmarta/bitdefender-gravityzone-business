//! Windows registry read helpers for Bitdefender Gravityzone Business.

pub const APP_KEY: &str = "Software\\Bitdefender\\Bitdefender Gravityzone Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitdefender Gravityzone Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitdefender Gravityzone Business") },
        RegValue { name: "Version",     value: String::from("v2.6.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitdefender Gravityzone Business") },
        RegValue { name: "Publisher",       value: String::from("Bitdefender") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitdefender Gravityzone Business\\uninstall.exe\"") },
    ]
}
