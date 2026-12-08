<script lang="ts">
	import { Mic } from '@lucide/svelte';
	import { native, type Sidetone } from '$lib/native.svelte';

	let { sidetone }: { sidetone: Sidetone } = $props();

	const levels: { value: Sidetone; label: string }[] = [
		{ value: 'off', label: 'Off' },
		{ value: 'low', label: 'Low' },
		{ value: 'medium', label: 'Medium' },
		{ value: 'high', label: 'High' },
	];
</script>

<section class="card card-header mb-4" aria-label="Mic sidetone">
	<div class="flex min-w-0 items-center gap-2.5">
		<span
			class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-md bg-(--surface-2) text-(--text-soft)"
		>
			<Mic size={15} strokeWidth={2.1} aria-hidden="true" />
		</span>
		<div class="min-w-0">
			<h2 class="section-title">Mic sidetone</h2>
			<p class="section-hint">Hear your own voice through the headset.</p>
		</div>
	</div>
	<div class="segmented" role="group" aria-label="Mic sidetone level">
		{#each levels as level (level.value)}
			<button
				type="button"
				aria-pressed={sidetone === level.value}
				onclick={() => native.setSidetone(level.value)}
			>
				{level.label}
			</button>
		{/each}
	</div>
</section>
