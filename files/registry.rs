//! Windows registry read helpers for Smartdraw Standalone Business.

pub const APP_KEY: &str = "Software\\Smartdraw\\Smartdraw Standalone Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Smartdraw Standalone Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Smartdraw Standalone Business") },
        RegValue { name: "Version",     value: String::from("v4.6.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Smartdraw Standalone Business") },
        RegValue { name: "Publisher",       value: String::from("Smartdraw") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Smartdraw Standalone Business\\uninstall.exe\"") },
    ]
}
