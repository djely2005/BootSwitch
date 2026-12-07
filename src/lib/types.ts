export interface BootEntry {
    id: string;
    label: string;
    active: boolean;
}

export interface BootStatus {
    current_os: string;
    efi_available: boolean;
    external_ssd_connected: boolean;
    boot_current: string | null;
    boot_order: string[];
    entries: BootEntry[];
}