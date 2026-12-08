<script lang="ts">
	import { onMount } from 'svelte';
	import { native } from '$lib/native.svelte';
	import AppRouting from '$lib/components/AppRouting.svelte';
	import DevicePriorityList from '$lib/components/DevicePriorityList.svelte';
	import HeadsetStatus from '$lib/components/HeadsetStatus.svelte';
	import SidetoneControl from '$lib/components/SidetoneControl.svelte';
	import HidStatus from '$lib/components/HidStatus.svelte';
	import DiagnosticsLog from '$lib/components/DiagnosticsLog.svelte';
	import { version } from '../../package.json';
	import { ChevronRight, LoaderCircle } from '@lucide/svelte';

	onMount(() => {
		let cleanup: (() => void) | undefined;
		native.start().then((stop) => (cleanup = stop));
		return () => cleanup?.();
	});
</script>

<main class="mx-auto max-w-[1040px] p-7 max-[760px]:p-[18px]">
	{#if native.error}
		<section class="mb-[18px] rounded-lg border border-[var(--danger-border)] bg-[var(--danger-bg)] px-3.5 py-3 text-[var(--danger-text)]">
			{native.error}
		</section>
	{/if}

	{#if native.busy || !native.config}
		<section
			class="flex items-center justify-center gap-2 py-16 text-[13px] text-(--text-muted)"
			aria-live="polite"
		>
			<LoaderCircle size={16} strokeWidth={2.2} class="animate-spin" aria-hidden="true" />
			Loading settings…
		</section>
	{:else}
		<HeadsetStatus presence={native.presence} />

		<SidetoneControl sidetone={native.config.sidetone} />

		<section class="mb-4 grid grid-cols-2 gap-4 max-[760px]:grid-cols-1">
			<DevicePriorityList
				title="Output devices"
				flow="render"
				bind:prefs={native.config.output.priorities}
				endpoints={native.outputEndpoints}
				connected={native.presence?.connected ?? false}
				oncommit={native.persistAndApply}
			/>
			<DevicePriorityList
				title="Input devices"
				flow="capture"
				bind:prefs={native.config.input.priorities}
				endpoints={native.inputEndpoints}
				connected={native.presence?.connected ?? false}
				oncommit={native.persistAndApply}
			/>
		</section>

		<AppRouting sessions={native.audioSessions} onroute={native.setChatMixRoute} />

		<details class="group">
			<summary
				class="mb-2 inline-flex cursor-pointer list-none items-center gap-1.5 rounded-md py-1 pr-2 text-[12px] font-semibold tracking-[0.04em] text-(--text-muted) uppercase transition-colors select-none hover:text-(--text) [&::-webkit-details-marker]:hidden"
			>
				<ChevronRight
					size={14}
					strokeWidth={2.4}
					class="transition-transform group-open:rotate-90"
					aria-hidden="true"
				/>
				Debug
			</summary>
			<section class="card mb-3">
				<header class="card-header border-b border-(--border)">
					<h2 class="section-title">Debug settings</h2>
					<span class="chip tabular-nums">v{version}</span>
				</header>
				<div class="grid">
					<label
						class="switch-control justify-between border-b border-(--border) px-4 py-2.5 text-[13px] font-medium"
					>
						<span>ChatMix writes</span>
						<input
							type="checkbox"
							bind:checked={native.config.debug.chatmixEnabled}
							onchange={native.saveAndSyncChatMix}
						/>
						<span class="switch-track" aria-hidden="true">
							<span class="switch-thumb"></span>
						</span>
					</label>
					<label
						class="switch-control justify-between border-b border-(--border) px-4 py-2.5 text-[13px] font-medium"
					>
						<span>ChatMix dry run</span>
						<input
							type="checkbox"
							bind:checked={native.config.debug.chatmixDryRun}
							onchange={native.saveAndSyncChatMix}
						/>
						<span class="switch-track" aria-hidden="true">
							<span class="switch-thumb"></span>
						</span>
					</label>
					<label class="switch-control justify-between px-4 py-2.5 text-[13px] font-medium">
						<span>App session polling while settings is open</span>
						<input
							type="checkbox"
							bind:checked={native.config.debug.audioSessionPollingEnabled}
							onchange={native.save}
						/>
						<span class="switch-track" aria-hidden="true">
							<span class="switch-thumb"></span>
						</span>
					</label>
				</div>
			</section>
			<HidStatus presence={native.presence} />
			<DiagnosticsLog diagnostics={native.diagnostics} />
		</details>
	{/if}
</main>
