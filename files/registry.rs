//! Windows registry read helpers for Box Sync Legacy.

pub const APP_KEY: &str = "Software\\Box\\Box Sync Legacy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Box Sync Legacy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Box Sync Legacy") },
        RegValue { name: "Version",     value: String::from("v1.8.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Box Sync Legacy") },
        RegValue { name: "Publisher",       value: String::from("Box") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Box Sync Legacy\\uninstall.exe\"") },
    ]
}
