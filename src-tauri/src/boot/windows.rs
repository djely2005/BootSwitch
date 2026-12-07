use super::{BootEntry, BootStatus};
use std::process::Command;

fn run_command(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Could not execute {program}: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid command output: {e}"))
}

// Parse a BCDEdit firmware entry.
fn parse_entries(
    output: &str,
) -> (Vec<String>, Vec<BootEntry>) {
    let normalized = output.replace("\r\n", "\n");

    let mut boot_order = Vec::new();
    let mut entries = Vec::new();

    for block in normalized.split("\n\n") {
        let mut identifier = None;
        let mut description = None;
        let mut display_order = Vec::new();
        let mut reading_display_order = false;

        for line in block.lines() {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                continue;
            }

            if let Some((key, value)) = trimmed.split_once(char::is_whitespace) {
                reading_display_order = false;

                match key.to_lowercase().as_str() {
                    "identifier" => identifier = Some(value.trim().to_string()),
                    "description" => description = Some(value.trim().to_string()),
                    "displayorder" => {
                        reading_display_order = true;

                        display_order.extend(
                            value
                                .split_whitespace()
                                .map(String::from),
                        );
                    }
                    _ => {}
                }
            } else if reading_display_order && trimmed.starts_with('{') {
                display_order.push(trimmed.to_string());
            }
        }

        let Some(id) = identifier else {
            continue;
        };

        // The firmware boot manager contains the boot order.
        if id.eq_ignore_ascii_case("{fwbootmgr}") {
            boot_order = display_order;
            continue;
        }

        let Some(label) = description else {
            continue;
        };

        // Ignore unrelated BCD objects.
        if !id.starts_with('{') {
            continue;
        }

        let active = boot_order
            .iter()
            .any(|entry| entry.eq_ignore_ascii_case(&id));

        entries.push(BootEntry {
            id,
            label,
            active,
        });
    }

    // Recalculate active flags after reading all firmware blocks.
    for entry in &mut entries {
        entry.active = boot_order
            .iter()
            .any(|id| id.eq_ignore_ascii_case(&entry.id));
    }

    (boot_order, entries)
}

fn get_boot_entries() -> Result<(Vec<String>, Vec<BootEntry>), String> {
    let output = run_command(
        "bcdedit.exe",
        &["/enum", "firmware", "/v"],
    )?;

    let (order, entries) = parse_entries(&output);

    if entries.is_empty() {
        return Err("No firmware boot entries were found".into());
    }

    Ok((order, entries))
}

// Detect the external FIKWOT SSD.
fn is_external_ssd_connected() -> Result<bool, String> {
    let script = r#"
        $disk = Get-CimInstance Win32_DiskDrive |
            Where-Object {
                $_.Model -match 'FIKWOT' -and
                ($_.InterfaceType -eq 'USB' -or $_.PNPDeviceID -like 'USB*')
            }

        if ($disk) { 'true' } else { 'false' }
    "#;

    let output = run_command(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
        ],
    )?;

    Ok(output.trim().eq_ignore_ascii_case("true"))
}

pub fn get_boot_status() -> Result<BootStatus, String> {
    // Successful firmware enumeration indicates accessible UEFI BCD data.
    let (boot_order, entries) = get_boot_entries()?;

    let external_ssd_connected = is_external_ssd_connected()?;

    Ok(BootStatus {
        current_os: "Windows".into(),
        efi_available: true,
        external_ssd_connected,
        boot_current: None,
        boot_order,
        entries,
    })
}

// Find a firmware entry by its description.
fn find_target_entry(target: &str) -> Result<String, String> {
    let (_, entries) = get_boot_entries()?;

    let entry = entries
        .iter()
        .find(|entry| {
            let label = entry.label.to_lowercase();

            match target {
                "ubuntu" => label.contains("ubuntu"),
                "windows" => label == "windows boot manager",
                _ => false,
            }
        })
        .ok_or_else(|| format!("Boot entry not found: {target}"))?;

    Ok(entry.id.clone())
}

// Configure the next boot.
pub fn set_next_boot(target: &str) -> Result<String, String> {
    if !matches!(target, "ubuntu" | "windows") {
        return Err("Invalid boot target".into());
    }

    if target == "ubuntu" && !is_external_ssd_connected()? {
        return Err("External Ubuntu SSD is not connected".into());
    }

    let boot_id = find_target_entry(target)?;

    run_command(
        "bcdedit.exe",
        &["/bootsequence", &boot_id],
    )?;

    Ok(format!(
        "Next boot configured: {} ({})",
        target, boot_id
    ))
}

// Restart Windows.
pub fn restart_system() -> Result<(), String> {
    run_command(
        "shutdown.exe",
        &["/r", "/t", "0"],
    )?;

    Ok(())
}