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

<section class="card mb-4 overflow-hidden">
	<header class="card-header border-b border-(--border)">
		<div class="min-w-0">
			<h2 class="section-title">App routing</h2>
			<p class="section-hint">Choose which side of the ChatMix wheel controls each app.</p>
		</div>
	</header>

	{#if sessions.length === 0}
		<p class="m-0 px-4 py-6 text-center text-[12px] text-(--text-muted)">
			No apps are playing audio right now. They show up here once they do.
		</p>
	{:else}
		<ul class="m-0 list-none p-0">
			{#each sessions as session (session.id)}
				<li
					class="grid grid-cols-[minmax(0,1fr)_max-content] items-center gap-4 border-b border-(--border) px-4 py-2.5 transition-colors last:border-b-0 hover:bg-(--hover)"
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
