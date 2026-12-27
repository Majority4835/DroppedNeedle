<!-- The seek bar between the time played and the track's length. `class` is for layout only. -->
<script lang="ts">
	import type { ClassValue } from 'svelte/elements';
	import { playerStore } from '$lib/features/player/state/player.svelte';
	import SeekBar from '$lib/ui/SeekBar.svelte';
	import { formatDurationSec } from '$lib/utils/formatting';

	let { class: className = '' }: { class?: ClassValue } = $props();

	let seekBar = $state<ReturnType<typeof SeekBar> | null>(null);
	const locked = $derived(playerStore.shared?.locked ?? null);
	const shownProgress = $derived(seekBar?.position() ?? playerStore.progress);

	function formatTime(seconds: number): string {
		return formatDurationSec(seconds, '0:00');
	}
</script>

<div class={['flex items-center gap-2.5', className]}>
	<span class="dn-player__time text-right">{formatTime(shownProgress)}</span>
	<SeekBar
		bind:this={seekBar}
		trackKey={playerStore.playId}
		value={playerStore.progress}
		duration={playerStore.duration}
		disabled={!playerStore.isSeekable || !!locked}
		title={locked}
		class="min-w-0 flex-1"
		onseek={(at) => playerStore.seekTo(at)}
	/>
	<span class="dn-player__time">{formatTime(playerStore.duration)}</span>
</div>

<style>
	.dn-player__time {
		width: 2.75rem;
		flex-shrink: 0;
		font-family: var(--font-mono);
		font-size: 0.75rem;
		font-variant-numeric: tabular-nums;
		color: var(--dn-muted);
	}
</style>
