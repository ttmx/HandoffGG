<script lang="ts">
	import type { DiagnosticEvent } from '$lib/native.svelte';

	let { diagnostics }: { diagnostics: DiagnosticEvent[] } = $props();

	// Events without an explicit category are treated as "general".
	const categoryOf = (event: DiagnosticEvent) => event.category || 'general';

	const FILTERS = [
		{ id: 'general', label: 'General' },
		{ id: 'chatmix', label: 'ChatMix' }
	] as const;

	// Which categories are currently shown. Both on by default; toggle ChatMix off to
	// filter the noisy wheel events out, or General off to look at ChatMix on its own.
	let visible = $state<Record<string, boolean>>({ general: true, chatmix: true });

	const filtered = $derived(diagnostics.filter((event) => visible[categoryOf(event)] ?? true));
</script>

<section class="mb-4 grid gap-1.5">
	<header class="flex items-center justify-between gap-3">
		<h2 class="section-title">Diagnostics</h2>
		<div class="segmented" role="group" aria-label="Diagnostics categories">
			{#each FILTERS as filter (filter.id)}
				<button
					type="button"
					aria-pressed={visible[filter.id]}
					onclick={() => (visible[filter.id] = !visible[filter.id])}
				>
					{filter.label}
				</button>
			{/each}
		</div>
	</header>
	<div class="panel max-h-[280px] overflow-auto select-text">
		{#each filtered as event, index (index)}
			<article
				class="grid grid-cols-[84px_44px_minmax(0,1fr)] items-baseline gap-3 border-b border-(--border) px-3 py-1 last:border-b-0"
			>
				<time class="text-[11px] text-(--text-muted) tabular-nums">
					{new Date(Number(event.timestampMs)).toLocaleTimeString()}
				</time>
				<span
					class={`chip justify-center px-1.5 uppercase ${event.level === 'warn' ? 'chip-warn' : ''}`}
				>
					{event.level}
				</span>
				<span class="text-[12px] break-words text-(--text-soft)">{event.message}</span>
			</article>
		{:else}
			<p class="m-0 px-3 py-2 text-[12px] text-(--text-muted)">No events</p>
		{/each}
	</div>
</section>
