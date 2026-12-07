use std::process::Command;

use super::{BootEntry, BootStatus};

fn run_command(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
    .args(args)
    .output()
    .map_err(|e| format!("Could not execute {program}: {e}"))?;

    if !output.status.success(){
        return Err(format!("{program} failed: {}", String::from_utf8_lossy(&output.stderr)));
    }

    String::from_utf8(output.stdout)
    .map_err(|e| format!("Invalid command output: {e}"))

}


fn get_boot_entries() -> Result<(Option<String>, Vec<String>, Vec<BootEntry>), String> {
    let output = run_command("efibootmgr", &["-v"])?;

    let mut current = None;
    let mut order = Vec::new();
    let mut entries = Vec::new();
    for line in output.lines() {
        if let Some(value) = line.strip_prefix("BootCurrent:") {
            current = Some(value.trim().to_string())
        } else if let Some(value) = line.strip_prefix("BootOrder:") {
            order = value
            .trim()
            .split(",")
            .map(str::trim)
            .map(String::from)
            .collect();
        } else if line.starts_with("Boot") && line.len() >= 8 {
            let id = &line[4..8];

            if !id.chars().all(|c| c.is_ascii_hexdigit()){
                continue;
            }


            let remainder = &line[8..];
            let active = remainder.starts_with('*');
            let label = remainder
            .trim_start_matches('*')
            .trim()
            .split("HD(")
            .next()
            .unwrap_or("")
            .trim()
            .to_string();


            entries.push(BootEntry {
                id: id.to_string(),
                label,
                active
            });
        }
    }

    Ok((current, order, entries))
}


fn is_external_ssd_connected() -> Result<bool, String> {
    let output = run_command("lsblk", &["-dn", "-o", "MODEL,TRAN"],)?;

    Ok(output.lines().any(|line| {
        let lower = line.to_lowercase();
        lower.contains("fikWOT".to_lowercase().as_str())
        && lower.contains("usb")
    }))
}

pub fn get_boot_status() -> Result<BootStatus, String> {
    let efi_available = std::path::Path::new("/sys/firmware/efi").exists();

    if !efi_available {
        return Err("System was booted in UEFI mode".into())
    }

    let (boot_current, boot_order, entries) = get_boot_entries()?;

    let external_ssd_connected = is_external_ssd_connected()?;

    Ok(BootStatus { current_os: "Ubuntu".into(), efi_available, external_ssd_connected, boot_current, boot_order, entries })
}


fn find_target_entry(target: &str) -> Result<String, String> {
    let (_, _, entries) = get_boot_entries()?;
    let entry = entries
    .iter()
    .find(|entry| {
        let label = entry.label.to_lowercase();
        match target {
            "ubuntu" => label == "ubuntu",
            "windows" => label == "windows boot manager",
            _ => false
        }
    }).ok_or_else(|| format!("Boot entry not found: {target}"))?;

    if !entry.active {
        return Err(format!("Boot entry {} is disabled", entry.id));
    }

    Ok(entry.id.clone())
}

pub fn set_next_boot(target: &str) -> Result<String, String> {
    if !matches!(target, "ubuntu" | "windows") {
        return Err("Invalid boot target".into());
    }

    if target == "ubuntu" && !is_external_ssd_connected()? {
        return Err("External Ubuntu SSD is not connected".into());
    }

    let boot_id = find_target_entry(target)?;

    let output = Command::new("pkexec")
        .args([
            "efibootmgr",
            "--bootnext",
            &boot_id,
        ])
        .output()
        .map_err(|e| format!("Failed to launch privileged helper: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "Could not set BootNext: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(format!(
        "Next boot configured: {} (Boot{})",
        target, boot_id
    ))
}

pub fn restart_system() -> Result<(), String> {
    let output = Command::new("pkexec")
        .args(["/usr/bin/systemctl", "reboot"])
        .output()
        .map_err(|e| format!("Could not request restart: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "Restart failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(())
}

