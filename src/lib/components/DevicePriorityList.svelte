<script lang="ts">
	import { dndzone } from 'svelte-dnd-action';
	import { flip } from 'svelte/animate';
	import {
		mergeFlow,
		isRowAvailable,
		type DevicePref,
		type DeviceRow,
		type AudioEndpoint,
		type EndpointFlow,
	} from '$lib/native.svelte';
	import { GripVertical, Headphones } from '@lucide/svelte';

	let {
		title,
		flow,
		prefs = $bindable(),
		endpoints,
		connected,
		oncommit,
	}: {
		title: string;
		flow: EndpointFlow;
		prefs: DevicePref[];
		endpoints: AudioEndpoint[];
		connected: boolean;
		oncommit?: () => void;
	} = $props();

	const FLIP_MS = 160;

	let priorityRows = $state<DeviceRow[]>([]);
	let excludedRows = $state<DeviceRow[]>([]);
	let dragging = false;

	// Resync the two zones from saved prefs + live endpoints whenever they change,
	// but never while a drag is in flight (a presence event must not reorder the
	// list under the user's cursor).
	$effect(() => {
		const merged = mergeFlow(prefs, endpoints, flow);
		if (dragging) return;
		priorityRows = merged.filter((row) => !row.excluded);
		excludedRows = merged.filter((row) => row.excluded);
	});

	// The device this flow would currently route to: first available, in order.
	let activeId = $derived(priorityRows.find((row) => isRowAvailable(row, connected))?.id);

	function consider(zone: 'priority' | 'excluded', items: DeviceRow[]) {
		dragging = true;
		if (zone === 'priority') priorityRows = items;
		else excludedRows = items;
	}

	function finalize(zone: 'priority' | 'excluded', items: DeviceRow[]) {
		if (zone === 'priority') priorityRows = items;
		else excludedRows = items;
		dragging = false;
		prefs = [
			...priorityRows.map((row) => ({ id: row.id, name: row.name, excluded: false })),
			...excludedRows.map((row) => ({ id: row.id, name: row.name, excluded: true })),
		];
		oncommit?.();
	}

	function stateLabel(row: DeviceRow): string {
		if (!row.present) return 'offline';
		if (row.isPresenceTracked) return connected ? 'connected' : 'disconnected';
		return row.state;
	}
</script>

<div class="card flex h-full flex-col">
	<header class="card-header border-b border-(--border)">
		<h2 class="section-title">{title}</h2>
		<p class="section-hint">Drag to reorder</p>
	</header>

	<div class="grid flex-1 content-start gap-2 p-3">
		<p class="eyebrow px-0.5">Priority</p>
		<section
			class="grid min-h-12 auto-rows-max content-start gap-1 rounded-lg bg-(--surface-2) p-1"
			use:dndzone={{ items: priorityRows, flipDurationMs: FLIP_MS, dropTargetStyle: {} }}
			onconsider={(e) => consider('priority', e.detail.items as DeviceRow[])}
			onfinalize={(e) => finalize('priority', e.detail.items as DeviceRow[])}
		>
			{#each priorityRows as row (row.id)}
				{@const available = isRowAvailable(row, connected)}
				<article
					class={`flex min-h-9 cursor-grab items-center gap-2 rounded-md border bg-(--surface) px-2 transition-colors active:cursor-grabbing ${
						row.id === activeId
							? 'border-(--accent) shadow-[inset_3px_0_0_var(--accent)]'
							: 'border-(--border) hover:border-(--border-strong)'
					}`}
					animate:flip={{ duration: FLIP_MS }}
				>
					<GripVertical
						size={14}
						strokeWidth={2}
						class="shrink-0 text-(--text-muted) opacity-70"
						aria-hidden="true"
					/>
					{#if row.isPresenceTracked}
						<span
							class={`inline-flex shrink-0 ${connected ? 'text-(--text-soft)' : 'text-(--text-muted) opacity-60'}`}
							title={stateLabel(row)}
						>
							<Headphones size={14} strokeWidth={2} />
						</span>
					{/if}
					<span
						class={`min-w-0 flex-1 truncate ${
							available ? 'text-(--text)' : 'text-(--text-muted) line-through decoration-(--text-muted)'
						}`}
						title={row.name}
					>
						{row.name}
					</span>
					<span class={`chip ${available ? 'chip-ok' : ''}`}>{stateLabel(row)}</span>
				</article>
			{/each}
			{#if priorityRows.length === 0}
				<p
					class="m-0 rounded-md border border-dashed border-(--border-strong) px-2 py-2.5 text-center text-[12px] text-(--text-muted)"
				>
					Drag devices here to prioritise them.
				</p>
			{/if}
		</section>

		<p class="eyebrow mt-2 px-0.5">Excluded</p>
		<section
			class="grid min-h-12 auto-rows-max content-start gap-1 rounded-lg bg-(--surface-2) p-1"
			use:dndzone={{ items: excludedRows, flipDurationMs: FLIP_MS, dropTargetStyle: {} }}
			onconsider={(e) => consider('excluded', e.detail.items as DeviceRow[])}
			onfinalize={(e) => finalize('excluded', e.detail.items as DeviceRow[])}
		>
			{#each excludedRows as row (row.id)}
				<article
					class="flex min-h-9 cursor-grab items-center gap-2 rounded-md border border-dashed border-(--border-strong) px-2 text-(--text-muted) transition-colors hover:border-(--text-muted) active:cursor-grabbing"
					animate:flip={{ duration: FLIP_MS }}
				>
					<GripVertical size={14} strokeWidth={2} class="shrink-0 opacity-70" aria-hidden="true" />
					{#if row.isPresenceTracked}
						<span class="inline-flex shrink-0" title={stateLabel(row)}>
							<Headphones size={14} strokeWidth={2} />
						</span>
					{/if}
					<span class="min-w-0 flex-1 truncate" title={row.name}>{row.name}</span>
					<span class="chip">{stateLabel(row)}</span>
				</article>
			{/each}
			{#if excludedRows.length === 0}
				<p
					class="m-0 rounded-md border border-dashed border-(--border-strong) px-2 py-2.5 text-center text-[12px] text-(--text-muted)"
				>
					Drag devices here to ignore them.
				</p>
			{/if}
		</section>
	</div>
</div>
