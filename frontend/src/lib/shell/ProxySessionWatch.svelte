<!--
	Signs back in when a sign-in proxy's session ended while the page was open.
	A page load renews it, so the page reloads by itself, unless that would stop
	the music or lose an edit: then it says so and leaves the moment to the person.
-->
<script lang="ts">
	import { RotateCw } from 'lucide-svelte';
	import { checkProxySession, onProxySignedOut } from '$lib/api/proxySession';
	import { playerStore } from '$lib/features/player/state/player.svelte';
	import Button from '$lib/ui/Button.svelte';
	import { hasUnsavedSettings } from '$lib/ui/settingsSection.svelte';
	import { reloadOnce, reloadPage } from '$lib/utils/pageErrors';

	let signedOut = $state(false);

	const typing = () =>
		document.activeElement instanceof HTMLElement &&
		document.activeElement.matches('input, textarea, [contenteditable="true"]');

	$effect(() =>
		onProxySignedOut(() => {
			const busy =
				playerStore.isPlaying ||
				hasUnsavedSettings() ||
				typing() ||
				document.querySelector('dialog[open]') !== null;
			// Reloaded a moment ago and signed out again: another would only loop.
			if (busy || !reloadOnce()) signedOut = true;
		})
	);

	// Part of the app failed to download (Vite's own event).
	$effect(() => {
		const failed = () => void checkProxySession();
		window.addEventListener('vite:preloadError', failed);
		return () => window.removeEventListener('vite:preloadError', failed);
	});

	function cameBack() {
		if (document.visibilityState === 'visible') void checkProxySession();
	}
</script>

<svelte:document onvisibilitychange={cameBack} />
<svelte:window ononline={cameBack} />

{#if signedOut}
	<div class="pointer-events-none fixed inset-x-0 top-0 z-[116] flex justify-center">
		<div
			class="alert alert-warning pointer-events-auto mx-auto mt-2 max-w-xl gap-2 py-2 text-sm shadow-lg"
			role="alert"
		>
			<span>Your sign-in has expired. Reload the page to carry on.</span>
			<Button size="sm" icon={RotateCw} onclick={reloadPage}>Reload</Button>
		</div>
	</div>
{/if}
