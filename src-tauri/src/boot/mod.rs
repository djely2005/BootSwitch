use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct BootEntry {
    pub id: String,
    pub label: String,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct BootStatus {
    pub current_os: String,
    pub efi_available: bool,
    pub external_ssd_connected: bool,
    pub boot_current: Option<String>,
    pub boot_order: Vec<String>,
    pub entries: Vec<BootEntry>,
}

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(target_os = "windows")]
pub use windows::*;