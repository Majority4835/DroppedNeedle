<!--
	What the player bar shows of a playing station, and of a YouTube video this
	server can save: a line perched on the bar's top-left edge, not on a phone.
-->
<script lang="ts">
	import {
		isStationItem,
		playingStation,
		steerRadio
	} from '$lib/features/player/playback/launchRadio';
	import {
		createRequestAlbumMutation,
		createRequestTrackMutation
	} from '$lib/features/downloads/queries/DownloadMutations.svelte';
	import { useIntegrationStatus } from '$lib/features/home/queries/home.svelte';
	import { playerStore } from '$lib/features/player/state/player.svelte';
	import { libraryStore } from '$lib/stores/library';
	import Button from '$lib/ui/Button.svelte';
	import Tape from '$lib/ui/Tape.svelte';
	import { isValidMbid } from '$lib/utils/formatting';
	import { Ban, Check, Download, Plus } from 'lucide-svelte';

	// What the bar shows of a station is about the station's own track
	// playing now, never one queued beside it.
	const onStation = $derived(playingStation() !== null);
	const stationItem = $derived.by(() => {
		const item = onStation ? playerStore.currentQueueItem : null;
		return item && isStationItem(item) ? item : null;
	});
	const reason = $derived(stationItem?.reason ?? null);
	const bySound = $derived(!!reason?.seed_track_id);
	const steerable = $derived(stationItem?.sourceType === 'local' && !!stationItem.trackSourceId);
	// Keep asks for the album of a track the library lacks, or for the song
	// itself when only its recording is known; with neither there is no Keep.
	const keepWhat = $derived.by((): { album?: string; recording?: string } | null => {
		if (!stationItem || stationItem.sourceType === 'local') return null;
		if (isValidMbid(stationItem.albumId)) return { album: stationItem.albumId };
		const recording = stationItem.recordingIds?.youtube;
		return recording && isValidMbid(recording) ? { recording } : null;
	});
	const albumRequest = createRequestAlbumMutation();
	const songRequest = createRequestTrackMutation();
	// The YouTube video playing now, when this server can save its audio and
	// the song it is for is known.
	const integrations = useIntegrationStatus();
	const playingVideo = $derived.by((): { id: string; recording: string } | null => {
		const item = playerStore.currentQueueItem;
		if (!integrations.current.youtube_download || item?.sourceType !== 'youtube') return null;
		const id = item.trackSourceId ?? '';
		const recording = item.recordingIds?.youtube;
		if (!/^[\w-]{11}$/.test(id) || !recording || !isValidMbid(recording)) return null;
		return { id, recording };
	});
	let savedVideos = $state<string[]>([]);
	const videoSaved = $derived(!!playingVideo && savedVideos.includes(playingVideo.id));
	// Asking for the song alone would only wait beside the video's download.
	const showKeep = $derived(!!keepWhat && !(keepWhat.recording && playingVideo));

	function saveVideo(): void {
		const item = playerStore.currentQueueItem;
		const video = playingVideo;
		if (!item || !video || videoSaved) return;
		savedVideos = [...savedVideos, video.id];
		songRequest
			.mutateAsync({
				recording_mbid: video.recording,
				artist_name: item.artistName,
				track_title: item.trackName,
				album_title: item.albumName || null,
				artist_mbid: item.artistId ?? null,
				release_group_mbid: isValidMbid(item.albumId) ? item.albumId : null,
				youtube_video_id: video.id
			})
			.catch(() => (savedVideos = savedVideos.filter((one) => one !== video.id)));
	}
	let asked = $state<string[]>([]);
	const keptId = $derived(keepWhat ? (keepWhat.album ?? keepWhat.recording) : null);
	const kept = $derived(
		!!keptId && (asked.includes(keptId) || libraryStore.isRequested(keepWhat?.album))
	);

	function keep(): void {
		const item = stationItem;
		const what = keepWhat;
		const id = keptId;
		if (!item || !what || !id || kept) return;
		// Marked at once; a refused request takes the mark back.
		asked = [...asked, id];
		const undo = () => (asked = asked.filter((one) => one !== id));
		if (what.album) {
			albumRequest
				.mutateAsync({
					release_group_mbid: what.album,
					artist_name: item.artistName || undefined,
					album_title: item.albumName,
					artist_mbid: item.artistId,
					made_from: 'radio'
				})
				.then((answer) => {
					if (!answer.success) undo();
				})
				.catch(undo);
		} else if (what.recording) {
			songRequest
				.mutateAsync({
					recording_mbid: what.recording,
					artist_name: item.artistName,
					track_title: item.trackName,
					album_title: item.albumName || null,
					artist_mbid: item.artistId ?? null
				})
				.catch(undo);
		}
	}
</script>

{#if playingVideo || (stationItem && (bySound || reason || steerable || keepWhat))}
	<div class="dn-player__station">
		{#if bySound || reason}
			<p class="dn-player__station-why">
				{#if bySound}
					<Tape look="embossed" size="sm">Found by sound</Tape>
				{/if}
				{#if reason}
					<span class="truncate" title={reason.line}>{reason.line}</span>
				{/if}
			</p>
		{/if}
		{#if steerable}
			<Button
				variant="neutral"
				size="xs"
				icon={Plus}
				class="dn-player__tab"
				onclick={() => stationItem && void steerRadio('more_like', stationItem)}
			>
				More like this
			</Button>
			<Button
				variant="neutral"
				size="xs"
				icon={Ban}
				class="dn-player__tab"
				onclick={() => stationItem && void steerRadio('not_this', stationItem)}
			>
				Not this
			</Button>
		{:else if showKeep}
			<Button
				variant="primary"
				size="xs"
				icon={kept ? Check : Download}
				disabled={kept}
				class="dn-player__tab"
				onclick={keep}
			>
				{kept ? 'Requested' : 'Keep'}
			</Button>
		{/if}
		{#if playingVideo}
			<Button
				variant="neutral"
				size="xs"
				icon={videoSaved ? Check : Download}
				disabled={videoSaved}
				class="dn-player__tab"
				title="Save this video's audio to the library"
				onclick={saveVideo}
			>
				{videoSaved ? 'Song requested' : 'Download song'}
			</Button>
		{/if}
	</div>
{/if}

<style>
	/* a station's line and its steering, perched on the bar's top-left edge
	   mirroring Close player on the top-right so the bar keeps its fixed height */
	.dn-player__station {
		position: absolute;
		bottom: 100%;
		left: 1rem;
		display: none;
		max-width: min(calc(100% - 9rem), 44rem);
	}
	@media (width >= 40rem) {
		.dn-player__station {
			display: flex;
		}
	}
	@media (width >= 48rem) {
		.dn-player__station {
			max-width: min(calc(100% - 17rem), 44rem);
		}
	}
	.dn-player__station-why {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		min-width: 0;
		height: var(--ms-player-tabs-height);
		margin: 0;
		padding: 0 0.5rem;
		border: 1px solid var(--dn-edge);
		border-bottom-width: 0;
		border-radius: var(--radius-field) var(--radius-field) 0 0;
		background: var(--color-base-200);
		font-size: 0.75rem;
		color: var(--dn-muted);
	}
	.dn-player__station-why :global(.dn-tape) {
		flex: none;
	}
</style>
