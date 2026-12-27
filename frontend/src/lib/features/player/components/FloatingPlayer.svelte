<!--
	What the floating window shows: the cover, the names, the transport, the seek
	bar and the volume, with a way to the app and one back to the main player. A
	short window has the cover on the left; a tall one has it large, on top.
-->
<script lang="ts">
	import PlayerSeek from '$lib/features/player/components/PlayerSeek.svelte';
	import PlayerTransport from '$lib/features/player/components/PlayerTransport.svelte';
	import PlayerVolume from '$lib/features/player/components/PlayerVolume.svelte';
	import PlayingCover from '$lib/features/player/components/PlayingCover.svelte';
	import { unplayableNote } from '$lib/features/player/state/failureNotes';
	import { floatingPlayer } from '$lib/features/player/state/floatingPlayer.svelte';
	import { playerStore } from '$lib/features/player/state/player.svelte';
	import IconButton from '$lib/ui/IconButton.svelte';
	import { AppWindow, Undo2 } from 'lucide-svelte';

	const np = $derived(playerStore.nowPlaying);
	const item = $derived(playerStore.currentQueueItem);
	const isError = $derived(playerStore.playbackState === 'error');
	const note = $derived(
		isError
			? unplayableNote(item ? playerStore.unplayableReasonFor(item) : null, item?.format)
			: playerStore.serverNote
	);
</script>

{#if np}
	<main class="dn-floating">
		<div class="dn-floating__cover">
			<PlayingCover class="dn-floating__art" requestSize={500} />
		</div>
		<div class="dn-floating__side">
			<div class="flex items-start gap-1">
				<div class="min-w-0 flex-1">
					<p class="truncate text-[0.9375rem] leading-tight font-bold">
						{np.trackName || np.albumName}
					</p>
					{#if note}
						<p
							class={['truncate text-xs font-semibold', isError ? 'text-error' : 'text-muted']}
							role="status"
							title={note}
						>
							{note}
						</p>
					{:else}
						<p class="truncate text-xs text-muted">{np.artistName}</p>
					{/if}
				</div>
				<IconButton
					size="sm"
					icon={AppWindow}
					label="Show DroppedNeedle"
					onclick={() => window.focus()}
				/>
				<IconButton
					size="sm"
					icon={Undo2}
					label="Return to main player"
					onclick={() => floatingPlayer.close()}
				/>
			</div>
			<PlayerSeek />
			<div class="flex items-center justify-between gap-2">
				<div class="flex items-center gap-1"><PlayerTransport /></div>
				<PlayerVolume class="dn-floating__volume" />
			</div>
		</div>
	</main>
{/if}

<style>
	.dn-floating {
		display: flex;
		height: 100dvh;
		align-items: center;
		gap: 0.75rem;
		padding: 0.625rem;
		overflow: hidden;
		background: var(--color-base-200);
	}
	.dn-floating__cover {
		flex: none;
		height: min(100%, 9rem);
		aspect-ratio: 1;
	}
	.dn-floating :global(.dn-floating__art) {
		width: 100%;
		height: 100%;
	}
	.dn-floating__side {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0.25rem;
	}
	.dn-floating :global(.dn-floating__volume) {
		width: 5rem;
		min-width: 2.5rem;
	}

	/* no room for a cover beside the controls */
	@media (width < 22rem) and (height < 20rem) {
		.dn-floating__cover {
			display: none;
		}
	}

	@media (height >= 20rem) {
		.dn-floating {
			flex-direction: column;
			justify-content: center;
		}
		.dn-floating__cover {
			flex: 0 1 auto;
			height: auto;
			min-height: 0;
			width: min(100%, 100dvh - 11rem);
		}
		.dn-floating__side {
			width: 100%;
			flex: none;
		}
	}
</style>
