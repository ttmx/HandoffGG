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

<section class="mb-4 flex items-center gap-3">
	<h2 class="section-title flex items-center gap-1.5">
		<Mic size={14} strokeWidth={2.1} class="text-(--text-soft)" aria-hidden="true" />
		Mic sidetone
	</h2>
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
