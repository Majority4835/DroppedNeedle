<!--
	The top bar's profile button and the short menu under it: the profile
	page and log out. It closes on a pick, a click outside it, tabbing out of
	it, and Escape, which hands focus back to the button.
-->
<script lang="ts">
	import { LogOut, UserRound } from 'lucide-svelte';
	import IconButton from '$lib/ui/IconButton.svelte';
	import { getApiUrl } from '$lib/api/api-utils';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { withBasePath } from '$lib/utils/basePath';
	import { logout } from '$lib/utils/logout';

	let open = $state(false);
	let root: HTMLDivElement | undefined = $state();
	const menuId = $props.id();

	function pressAway(event: PointerEvent): void {
		if (open && !root?.contains(event.target as Node)) open = false;
	}

	function leave(event: FocusEvent): void {
		const next = event.relatedTarget;
		if (next instanceof Node && !root?.contains(next)) open = false;
	}

	function escape(event: KeyboardEvent): void {
		if (!open || event.key !== 'Escape') return;
		event.preventDefault();
		event.stopPropagation();
		open = false;
		root?.querySelector('button')?.focus();
	}

	function logOut(): void {
		open = false;
		void logout();
	}
</script>

<svelte:document onpointerdown={pressAway} />

<div class="relative" bind:this={root} onfocusout={leave} onkeydown={escape} role="presentation">
	<IconButton
		label="Profile menu"
		icon={UserRound}
		image={authStore.user?.avatar_url ? getApiUrl(authStore.user.avatar_url) : null}
		aria-expanded={open}
		aria-controls={open ? menuId : undefined}
		onclick={() => (open = !open)}
	/>
	{#if open}
		<ul
			id={menuId}
			class="dn-profile-menu menu absolute top-full right-0 mt-2 w-48 gap-0.5 rounded-box border border-line bg-base-200 p-2 shadow-lg"
			aria-label="Profile menu"
		>
			<li>
				<a href={withBasePath('/profile')} onclick={() => (open = false)}>
					<UserRound class="size-5" aria-hidden="true" />
					Profile
				</a>
			</li>
			<li>
				<button type="button" onclick={logOut}>
					<LogOut class="size-5" aria-hidden="true" />
					Log out
				</button>
			</li>
		</ul>
	{/if}
</div>

<style>
	.dn-profile-menu :is(a, button) {
		min-height: 2.75rem;
		border-radius: 0.5rem;
		font-weight: 600;
	}
</style>
