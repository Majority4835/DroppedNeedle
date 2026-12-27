<!-- The cover of what is playing. -->
<script lang="ts">
	import { playerStore } from '$lib/features/player/state/player.svelte';
	import AlbumImage from '$lib/media/AlbumImage.svelte';
	import { isValidMbid } from '$lib/utils/formatting';

	let { class: className = '', requestSize = 250 }: { class?: string; requestSize?: 250 | 500 } =
		$props();
</script>

{#if playerStore.nowPlaying}
	{@const np = playerStore.nowPlaying}
	<AlbumImage
		mbid={!np.coverUrl && np.sourceType !== 'local' && isValidMbid(np.albumId) ? np.albumId : ''}
		customUrl={np.coverUrl ?? null}
		alt={np.albumName}
		size="full"
		{requestSize}
		lazy={false}
		rounded="sm"
		{className}
	/>
{/if}
