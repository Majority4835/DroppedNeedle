<!--
	Profile > Apps and sharing > App-passwords: sign a Jellyfin app in with the
	Quick Connect code it shows. The app and device are named and confirmed
	before the app gets an app-password of its own.
-->
<script lang="ts">
	import { ApiError } from '$lib/api/errors';
	import {
		createAllowQuickConnectMutation,
		createQuickConnectLookupMutation,
		type QuickConnectApp
	} from '$lib/features/profile/queries/connect-apps.svelte';
	import { toastStore } from '$lib/stores/toast';
	import Button from '$lib/ui/Button.svelte';
	import ConfirmDialog from '$lib/ui/ConfirmDialog.svelte';
	import Field from '$lib/ui/Field.svelte';
	import Input from '$lib/ui/Input.svelte';

	const lookup = createQuickConnectLookupMutation();
	const allow = createAllowQuickConnectMutation();

	let typed = $state('');
	let asking = $state<{ code: string; app: QuickConnectApp } | null>(null);
	const code = $derived(typed.replace(/\D/g, ''));

	function explain(err: unknown) {
		const status = err instanceof ApiError ? err.status : 0;
		const message =
			status === 404
				? 'No app is showing that code. Codes last 10 minutes.'
				: status === 409
					? 'Limit reached - revoke an app-password first'
					: 'Could not sign the app in';
		toastStore.show({ message, type: 'error' });
	}

	async function find(event: SubmitEvent) {
		event.preventDefault();
		if (code.length !== 6 || lookup.isPending) return;
		try {
			asking = { code, app: await lookup.mutateAsync(code) };
		} catch (err) {
			explain(err);
		}
	}

	async function confirm() {
		if (!asking) return;
		try {
			await allow.mutateAsync(asking);
			toastStore.show({ message: `${asking.app.app} is signing in`, type: 'success' });
			typed = '';
		} catch (err) {
			explain(err);
		}
	}
</script>

<form class="flex max-w-xl flex-wrap items-end gap-2" onsubmit={find}>
	<div class="min-w-48 flex-1">
		<Field
			label="Quick Connect code"
			help="In a Jellyfin app such as Finamp, choose Quick Connect and type the code it shows here."
		>
			{#snippet children(control)}
				<Input
					{...control}
					label="Quick Connect code"
					class="w-full"
					mono
					inputmode="numeric"
					autocomplete="off"
					placeholder="123456"
					bind:value={typed}
				/>
			{/snippet}
		</Field>
	</div>
	<Button type="submit" size="md" loading={lookup.isPending} disabled={code.length !== 6}>
		Continue
	</Button>
</form>

<ConfirmDialog
	bind:open={
		() => asking !== null,
		(open) => {
			if (!open) asking = null;
		}
	}
	title={`Sign in ${asking?.app.app ?? ''}?`}
	message={`${asking?.app.app ?? ''} on ${asking?.app.device ?? ''} will play your library as you, with its own app-password. Only allow an app you opened yourself.`}
	confirmLabel="Allow"
	pending={allow.isPending}
	onconfirm={confirm}
/>
