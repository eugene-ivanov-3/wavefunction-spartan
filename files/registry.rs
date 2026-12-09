//! Windows registry read helpers for Wavefunction Spartan.

pub const APP_KEY: &str = "Software\\Wavefunction\\Wavefunction Spartan";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wavefunction Spartan";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wavefunction Spartan") },
        RegValue { name: "Version",     value: String::from("v4.1.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wavefunction Spartan") },
        RegValue { name: "Publisher",       value: String::from("Wavefunction") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wavefunction Spartan\\uninstall.exe\"") },
    ]
}
