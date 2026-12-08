<script lang="ts">
	import type { AudioSession, ChatMixRoute } from '$lib/native.svelte';

	let {
		sessions,
		onroute,
	}: {
		sessions: AudioSession[];
		onroute: (appId: string, route: ChatMixRoute, displayName: string) => Promise<void>;
	} = $props();

	const routes: { value: ChatMixRoute; label: string }[] = [
		{ value: 'game', label: 'Game' },
		{ value: 'chat', label: 'Chat' },
	];

	function appSubtitle(session: AudioSession): string {
		if (session.executablePath) return session.executablePath;
		return `Process ${session.processId}`;
	}
</script>

<section class="mb-4 grid gap-1.5">
	<h2 class="section-title">App routing</h2>

	{#if sessions.length === 0}
		<p class="m-0 text-[12px] text-(--text-muted)">No apps playing audio</p>
	{:else}
		<ul class="panel m-0 list-none overflow-hidden p-0">
			{#each sessions as session (session.id)}
				<li
					class="grid grid-cols-[minmax(0,1fr)_max-content] items-center gap-4 border-b border-(--border) px-3 py-1.5 transition-colors last:border-b-0 hover:bg-(--hover)"
				>
					<div class="grid min-w-0 gap-0.5">
						<span class="truncate font-semibold text-(--text)">{session.displayName}</span>
						<span class="truncate text-[11px] text-(--text-muted)" title={appSubtitle(session)}>
							{appSubtitle(session)}
						</span>
					</div>
					<div class="segmented" role="group" aria-label={`${session.displayName} ChatMix route`}>
						{#each routes as route (route.value)}
							<button
								type="button"
								aria-pressed={session.route === route.value}
								onclick={() => onroute(session.appId, route.value, session.displayName)}
							>
								{route.label}
							</button>
						{/each}
					</div>
				</li>
			{/each}
		</ul>
	{/if}
</section>
