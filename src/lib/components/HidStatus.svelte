<script lang="ts">
	import type { PresenceSnapshot } from '$lib/native.svelte';

	let { presence }: { presence: PresenceSnapshot | null } = $props();
</script>

<section class="card mb-3">
	<header class="card-header border-b border-(--border)">
		<h2 class="section-title">HID status</h2>
	</header>
	<dl class="m-0 grid grid-cols-[110px_minmax(0,1fr)] gap-x-4 gap-y-2 px-4 py-3 select-text">
		<dt class="text-[12px] text-(--text-muted)">Raw response</dt>
		<dd class="m-0 font-mono text-[12px] break-all text-(--text-soft)">
			{presence?.rawResponse ?? 'none'}
		</dd>
		<dt class="text-[12px] text-(--text-muted)">Device path</dt>
		<dd class="m-0 font-mono text-[12px] break-all text-(--text-soft)">
			{presence?.devicePath ?? 'not found'}
		</dd>
		<dt class="text-[12px] text-(--text-muted)">Error</dt>
		<dd
			class={`m-0 text-[12px] break-words ${presence?.error ? 'text-(--danger-text)' : 'text-(--text-soft)'}`}
		>
			{presence?.error ?? 'none'}
		</dd>
	</dl>
</section>
