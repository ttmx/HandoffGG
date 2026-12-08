<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { listen } from '@tauri-apps/api/event';
	import { Download } from '@lucide/svelte';

	type UpdateInfo = {
		version: string;
		currentVersion: string;
		notes: string | null;
	};

	let update = $state<UpdateInfo | null>(null);
	let installing = $state(false);
	let error = $state<string | null>(null);

	onMount(() => {
		// The background check may already have found one before the window opened.
		invoke<UpdateInfo | null>('get_available_update').then((found) => {
			if (found) update = found;
		});
		const unlisten = listen<UpdateInfo>('update-available', (event) => {
			update = event.payload;
		});
		return () => {
			unlisten.then((stop) => stop());
		};
	});

	async function install() {
		installing = true;
		error = null;
		try {
			// Restarts into the new version on success, so this only returns on failure.
			await invoke('install_update');
		} catch (cause) {
			error = String(cause);
		} finally {
			installing = false;
		}
	}
</script>

{#if update}
	<section
		class="mb-[18px] flex items-center gap-3 rounded-lg border border-[var(--border)] bg-[var(--surface)] px-3.5 py-3"
		aria-live="polite"
	>
		<Download size={16} strokeWidth={2.2} class="shrink-0 text-[var(--accent)]" aria-hidden="true" />
		<div class="min-w-0 flex-1">
			<div class="text-[13px] font-semibold text-[var(--text)]">
				HandoffGG {update.version} is available
			</div>
			<div class="text-[12px] text-[var(--text-muted)]">
				{#if error}
					<span class="text-[var(--danger-text)]">Update failed: {error}</span>
				{:else}
					You have {update.currentVersion}. Installing restarts HandoffGG.
				{/if}
			</div>
		</div>
		<button
			type="button"
			class="shrink-0 cursor-pointer rounded-md bg-[var(--accent)] px-3 py-1.5 text-[12px] font-semibold text-[var(--accent-contrast)] disabled:cursor-default disabled:opacity-60"
			onclick={install}
			disabled={installing}
		>
			{installing ? 'Installing…' : 'Install and restart'}
		</button>
	</section>
{/if}
