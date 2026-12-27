<!-- Previous, play and next, for the player bar and the floating player. -->
<script lang="ts">
	import { playerStore } from '$lib/features/player/state/player.svelte';
	import IconButton from '$lib/ui/IconButton.svelte';
	import { CircleAlert, LoaderCircle, Pause, Play, SkipBack, SkipForward } from 'lucide-svelte';

	const shared = $derived(playerStore.shared);
	const locked = $derived(shared?.locked ?? null);
	// Play tries a shared queue's song again. A queue of one's own that stopped is closed.
	const closes = $derived(playerStore.playbackState === 'error' && !shared);
	const playPauseIcon = $derived(
		closes
			? CircleAlert
			: playerStore.isBuffering
				? LoaderCircle
				: playerStore.isPlaying
					? Pause
					: Play
	);
</script>

<IconButton
	icon={SkipBack}
	label="Previous"
	class="[&_svg]:fill-current"
	disabled={!playerStore.hasPrevious}
	{locked}
	onclick={() => playerStore.previousTrack()}
/>
<!-- Buffering shows a spinning icon rather than `loading`, which would block a pause. -->
<IconButton
	variant="primary"
	size="lg"
	icon={playPauseIcon}
	label={closes ? 'Close' : playerStore.isPlaying ? 'Pause' : 'Play'}
	locked={shared?.playLocked}
	class={closes
		? ''
		: playerStore.isBuffering
			? 'motion-safe:[&_svg]:animate-spin'
			: '[&_svg]:fill-current'}
	onclick={() => (closes ? playerStore.stop() : playerStore.togglePlay())}
/>
<IconButton
	icon={SkipForward}
	label="Next"
	class="[&_svg]:fill-current"
	disabled={!playerStore.hasNext}
	{locked}
	onclick={() => playerStore.nextTrack()}
/>
