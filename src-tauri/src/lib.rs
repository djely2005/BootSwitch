// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod boot;

#[tauri::command]
fn get_boot_status() -> Result<boot::BootStatus, String> {
    boot::get_boot_status()
}

#[tauri::command]
fn set_next_boot(target: String) -> Result<String, String> {
    boot::set_next_boot(&target)
}

#[tauri::command]
fn restart_system() -> Result<(), String> {
    boot::restart_system()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_boot_status, set_next_boot, restart_system])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
