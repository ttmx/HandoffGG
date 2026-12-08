<script lang="ts">
	import { onMount } from 'svelte';
	import { native } from '$lib/native.svelte';
	import AppRouting from '$lib/components/AppRouting.svelte';
	import DevicePriorityList from '$lib/components/DevicePriorityList.svelte';
	import HeadsetStatus from '$lib/components/HeadsetStatus.svelte';
	import SidetoneControl from '$lib/components/SidetoneControl.svelte';
	import HidStatus from '$lib/components/HidStatus.svelte';
	import DiagnosticsLog from '$lib/components/DiagnosticsLog.svelte';
	import UpdateNotice from '$lib/components/UpdateNotice.svelte';
	import { version } from '../../package.json';
	import { ChevronRight, LoaderCircle } from '@lucide/svelte';

	onMount(() => {
		let cleanup: (() => void) | undefined;
		native.start().then((stop) => (cleanup = stop));
		return () => cleanup?.();
	});
</script>

<main class="mx-auto max-w-[1040px] p-5 max-[760px]:p-4">
	{#if native.error}
		<section class="mb-[18px] rounded-lg border border-[var(--danger-border)] bg-[var(--danger-bg)] px-3.5 py-3 text-[var(--danger-text)]">
			{native.error}
		</section>
	{/if}

	<UpdateNotice />

	{#if native.busy || !native.config}
		<section
			class="flex items-center justify-center gap-2 py-16 text-[13px] text-(--text-muted)"
			aria-live="polite"
		>
			<LoaderCircle size={16} strokeWidth={2.2} class="animate-spin" aria-hidden="true" />
			Loading…
		</section>
	{:else}
		<HeadsetStatus presence={native.presence} />

		<SidetoneControl sidetone={native.config.sidetone} />

		<section class="mb-5 grid grid-cols-2 gap-x-5 gap-y-4 max-[760px]:grid-cols-1">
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
				class="mb-1.5 inline-flex cursor-pointer list-none items-center gap-1.5 rounded-md py-1 pr-2 text-[13px] font-semibold text-(--text-muted) transition-colors select-none hover:text-(--text) [&::-webkit-details-marker]:hidden"
			>
				<ChevronRight
					size={14}
					strokeWidth={2.4}
					class="transition-transform group-open:rotate-90"
					aria-hidden="true"
				/>
				Debug
			</summary>
			<section class="panel mb-4 grid overflow-hidden">
				<div
					class="flex items-center justify-between border-b border-(--border) px-3 py-1.5 text-[13px] font-medium text-(--text-soft)"
				>
					<span>Version</span>
					<span class="text-(--text-muted) tabular-nums">v{version}</span>
				</div>
				<label
					class="switch-control justify-between border-b border-(--border) px-3 py-1.5 text-[13px] font-medium"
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
					class="switch-control justify-between border-b border-(--border) px-3 py-1.5 text-[13px] font-medium"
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
				<label class="switch-control justify-between px-3 py-1.5 text-[13px] font-medium">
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
			</section>
			<HidStatus presence={native.presence} />
			<DiagnosticsLog diagnostics={native.diagnostics} />
		</details>
	{/if}
</main>
