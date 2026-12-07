<script lang="ts">
    import { onMount } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import type { BootStatus } from "../lib/types";

    let status: BootStatus | null = $state(null);
    let loading = $state(true);
    let error = $state<string | null>(null);
    let switching = $state(false);
    let switchMessage = $state("");

    async function refreshStatus() {
        loading = true;
        error = null;

        try {
            status = await invoke<BootStatus>("get_boot_status");
            let order = status.boot_order;
            console.log(order);
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    }

    async function switchOS(target: "ubuntu" | "windows") {
        const destination = target === "ubuntu" ? "Ubuntu" : "Windows";

        if (!window.confirm(`Restart your computer into ${destination}?`)) {
            return;
        }

        switching = true;
        switchMessage = "";

        try {
            const result = await invoke<string>("set_next_boot", {
                target,
            });

            console.log(result);

            switchMessage = result;

            // Restart the computer.
            await invoke("restart_system");
        } catch (e) {
            console.log(e);
            switchMessage = `Error: ${String(e)}`;
            switching = false;
        }
    }

    onMount(() => {
        refreshStatus();
    });
</script>

<main class="max-w-3xl mx-0 my-auto px-10 py-6">
    <header class="flex justify-between items-center mb-8">
        <div>
            <h1 class="m-0 text-3xl">BootSwitch</h1>
            <p class="text-gray-400">Dual Boot Manager</p>
        </div>

        <button
            class="bg-violet-500 text-white border-0 py-2.5 px-5 rounded-lg cursor-pointer"
            onclick={refreshStatus}
        >
            Refresh
        </button>
    </header>

    {#if loading}
        <p>Detecting system...</p>
    {:else if error}
        <section class="error bg-red-950 p-5 rounded-xl">
            <h2>Detection failed</h2>
            <p>{error}</p>
            <button onclick={refreshStatus}>Retry</button>
        </section>
    {:else if status}
        <section class="card">
            <h2 class="text-xl font-bold">System</h2>
            <p class="text-gray-500">
                Current OS: <strong class="text-white">
                    {status.current_os}
                </strong>
            </p>
            <p class="text-gray-500">
                UEFI: <strong
                    class={status.efi_available
                        ? "text-blue-300"
                        : "text-red-400"}
                >
                    {status.efi_available ? "Available" : "Unavailable"}
                </strong>
            </p>
            <p class="text-gray-500">
                External SSD:
                <strong class:success={status.external_ssd_connected}>
                    {status.external_ssd_connected
                        ? "Connected"
                        : "Disconnected"}
                </strong>
            </p>
        </section>

        <section class="card">
            <h2 class="text-xl font-bold mb-4">Boot entries</h2>

            {#each status.entries as entry}
                {@const label = entry.label.toLowerCase()}
                {@const target =
                    label === "ubuntu"
                        ? "ubuntu"
                        : label === "windows boot manager"
                          ? "windows"
                          : null}

                <div
                    class="entry flex items-center justify-between gap-4 py-3 border-b border-gray-700 last:border-0"
                >
                    <div class="min-w-0 flex items-center gap-3">
                        <strong
                            class="truncate max-w-50 cursor-help"
                            title={entry.label}
                        >
                            {entry.label}
                        </strong>

                        <small class="text-gray-500 shrink-0">
                            Boot ID: {entry.id}
                        </small>
                    </div>

                    {#if target}
                        <button
                            class="px-4 py-2 rounded-lg bg-violet-600 hover:bg-violet-700 disabled:opacity-40 disabled:cursor-not-allowed transition-colors text-white text-sm font-medium"
                            disabled={switching ||
                                (target === "ubuntu" &&
                                    !status.external_ssd_connected)}
                            onclick={() => switchOS(target)}
                        >
                            Restart
                        </button>
                    {/if}
                </div>
            {/each}
            {#if switchMessage}
                <p>{switchMessage}</p>
            {/if}
        </section>

        <section class="card">
            <h2 class="text-xl font-bold">Boot order</h2>
            <p>{status.boot_order.join(" → ")}</p>
            <small class="text-gray-500 font-bold">
                Current boot entry: <strong class="text-white font-medium">
                    {status.boot_current ?? "Unknown"}
                </strong>
            </small>
        </section>
    {/if}
</main>

<style>
    :global(body) {
        margin: 0;
        background: #101114;
        color: #f5f5f5;
        font-family: Inter, sans-serif;
    }

    @layer components {
        .card {
            background: #1d1f24;
            border: 1px solid #30323a;
            border-radius: 14px;
            padding: 20px;
            margin-bottom: 18px;
        }
        .success {
            color: #4ade80;
        }
    }
</style>
