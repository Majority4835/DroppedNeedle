<!-- The volume slider. `class` is for layout only. -->
<script lang="ts">
	import { playerStore } from '$lib/features/player/state/player.svelte';

	let { class: className = '' }: { class?: string } = $props();
</script>

<input
	type="range"
	class="dn-range {className}"
	style:--fill="{playerStore.volume}%"
	min="0"
	max="100"
	value={playerStore.volume}
	oninput={(event) => playerStore.setVolume(Number(event.currentTarget.value))}
	aria-label="Volume"
/>
