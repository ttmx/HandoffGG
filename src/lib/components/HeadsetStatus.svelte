<script lang="ts">
	import { Gamepad2, MessageCircle } from '@lucide/svelte';
	import { native, type PresenceSnapshot } from '$lib/native.svelte';

	let { presence }: { presence: PresenceSnapshot | null } = $props();

	// Clamp before saving: the backend stores the threshold as a percentage byte.
	const saveLowBattery = () => {
		if (!native.config) return;
		native.config.lowBatteryPercent = Math.max(
			0,
			Math.min(99, Math.round(Number(native.config.lowBatteryPercent) || 0)),
		);
		native.save();
	};

	let hasBattery = $derived(
		presence?.batteryPercent !== null && presence?.batteryPercent !== undefined,
	);
	let batteryLabel = $derived(hasBattery ? `${presence?.batteryPercent}%` : 'Unknown');
	let batteryFill = $derived(
		hasBattery ? Math.max(0, Math.min(100, presence?.batteryPercent ?? 0)) : 0,
	);
	let lowBattery = $derived(
		hasBattery &&
			(native.config?.lowBatteryPercent ?? 0) > 0 &&
			batteryFill <= (native.config?.lowBatteryPercent ?? 0),
	);
	let game = $derived(presence?.gameVolume ?? null);
	let chat = $derived(presence?.chatVolume ?? null);
	let connected = $derived(presence?.connected ?? false);
	let hasChatMix = $derived(game !== null && chat !== null && game + chat > 0);
	let chatMixPosition = $derived.by(() => {
		if (game === null || chat === null || game + chat <= 0) return 50;
		return Math.round((chat / (game + chat)) * 100);
	});
	let chatMixLabel = $derived(hasChatMix ? `Game ${game} / Chat ${chat}` : 'Unknown');
</script>

<section
	class="card mb-3 grid grid-cols-[auto_minmax(0,1fr)_auto] items-start gap-x-5 px-4 py-3 max-[760px]:grid-cols-[auto_minmax(0,1fr)] max-[760px]:gap-y-3"
	aria-label="Headset status"
>
	<div class="grid gap-1.5">
		<p class="eyebrow">Headset</p>
		<div class="flex h-7 items-center gap-2.5">
			<div
				class={`relative flex h-4.5 w-8 shrink-0 items-stretch rounded-[5px] border-[1.5px] p-0.5 transition-opacity ${
					connected ? 'border-(--text-soft)' : 'border-(--text-muted) opacity-70'
				}`}
				role="meter"
				aria-label="Battery"
				aria-valuemin="0"
				aria-valuemax="100"
				aria-valuenow={batteryFill}
				aria-valuetext={batteryLabel}
			>
				<span
					class={`absolute top-1/2 -right-1 h-2 w-0.75 -translate-y-1/2 rounded-r-[2px] ${
						connected ? 'bg-(--text-soft)' : 'bg-(--text-muted)'
					}`}
					aria-hidden="true"
				></span>
				<span
					class={`h-full rounded-[2px] transition-[width] ${
						!connected ? 'bg-(--text-muted)' : lowBattery ? 'bg-(--warn)' : 'bg-(--ok)'
					}`}
					style={`width: ${batteryFill}%`}
				></span>
			</div>
			<strong
				class={`min-w-9 text-[15px] leading-none font-semibold tabular-nums ${
					hasBattery ? 'text-(--text)' : 'text-(--text-muted)'
				}`}
			>
				{hasBattery ? batteryLabel : '—'}
			</strong>
			<span
				class={`chip ${connected ? 'chip-ok' : ''}`}
				title={connected ? 'Headset is connected' : 'Headset is off or out of range'}
			>
				<span
					class={`h-1.5 w-1.5 rounded-full ${connected ? 'bg-(--ok)' : 'bg-(--text-muted)'}`}
					aria-hidden="true"
				></span>
				{connected ? 'Connected' : 'Disconnected'}
			</span>
		</div>
	</div>

	<div
		class={`grid min-w-0 gap-1.5 border-l border-(--border) pl-5 transition-opacity max-[760px]:border-l-0 max-[760px]:pl-0 ${
			connected ? '' : 'opacity-55 grayscale'
		}`}
	>
		<div class="flex items-baseline justify-between gap-3 leading-[13px]">
			<p class="eyebrow">ChatMix</p>
			<span class="text-[12px] text-(--text-muted) tabular-nums">
				{#if hasChatMix}
					Game <span class="font-semibold text-(--text-soft)">{game}</span>
					<span class="px-0.5" aria-hidden="true">·</span>
					Chat <span class="font-semibold text-(--text-soft)">{chat}</span>
				{:else}
					No reading
				{/if}
			</span>
		</div>
		<div class="grid h-7 grid-cols-[16px_minmax(120px,1fr)_16px] items-center gap-2.5">
			<span class="inline-flex text-(--text-muted)" title="Game">
				<Gamepad2 size={16} strokeWidth={2.1} aria-hidden="true" />
				<span class="sr-only">Game</span>
			</span>
			<div
				class={`relative h-4 ${hasChatMix ? '' : 'opacity-45'}`}
				role="meter"
				aria-label="ChatMix balance"
				aria-valuemin="0"
				aria-valuemax="100"
				aria-valuenow={chatMixPosition}
				aria-valuetext={chatMixLabel}
			>
				<span
					class="absolute inset-x-0 top-1/2 block h-1.5 -translate-y-1/2 rounded-full bg-[linear-gradient(90deg,var(--accent),var(--border-strong)_50%,var(--ok))]"
				></span>
				<span
					class="absolute top-1/2 left-1/2 h-2.5 w-px -translate-x-1/2 -translate-y-1/2 bg-(--text-muted) opacity-60"
					aria-hidden="true"
				></span>
				{#if hasChatMix}
					<span
						class="absolute top-1/2 h-4 w-1.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-(--text) shadow-[0_0_0_2px_var(--surface)] transition-[left] duration-150"
						style={`left: ${chatMixPosition}%`}
						aria-hidden="true"
					></span>
				{/if}
			</div>
			<span class="inline-flex text-(--text-muted)" title="Chat">
				<MessageCircle size={16} strokeWidth={2.1} aria-hidden="true" />
				<span class="sr-only">Chat</span>
			</span>
		</div>
	</div>

	{#if native.config}
		<label
			class="grid gap-1.5 border-l border-(--border) pl-5 max-[760px]:col-span-2 max-[760px]:border-l-0 max-[760px]:pl-0"
			title="Send a desktop notification when the battery drops to this level. 0 disables it."
		>
			<span class="eyebrow">Low-battery alert</span>
			<span class="flex h-7 items-center gap-1.5 text-[12px] text-(--text-muted)">
				<input
					type="number"
					min="0"
					max="99"
					class="text-input w-14 text-right tabular-nums"
					bind:value={native.config.lowBatteryPercent}
					onchange={saveLowBattery}
				/>
				<span>%</span>
			</span>
		</label>
	{/if}
</section>
