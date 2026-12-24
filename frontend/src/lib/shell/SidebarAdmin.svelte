<!--
	The sidebar's sub menu of admin destinations, folded to one row so the
	rail stays short. It opens on a click, and by itself on one of its own
	pages. While it is folded its row carries the count of what waits inside.
-->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ChevronDown, ShieldCheck } from 'lucide-svelte';
	import { slide } from '$lib/ui/motion';
	import NavItemBadge from './NavItemBadge.svelte';
	import type { NavItem } from './navItems';

	interface Props {
		items: NavItem[];
		label: string;
		currentPath: string;
		/** One of the items is the page showing. */
		current: boolean;
		entry: Snippet<[NavItem]>;
	}

	let { items, label, currentPath, current, entry }: Props = $props();

	const menuId = $props.id();
	let opened = $state(false);
	// Folding it on one of its own pages holds until another page shows.
	let foldedOn = $state<string | null>(null);
	const open = $derived(opened || (current && foldedOn !== currentPath));
	// The badge that matters most stands for the group: the first with one.
	const badge = $derived(items.find((item) => item.badge)?.badge);

	function toggle() {
		const folding = open;
		foldedOn = folding ? currentPath : null;
		opened = !folding;
	}
</script>

<li>
	<button
		type="button"
		onclick={toggle}
		class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
		aria-expanded={open}
		aria-controls={open ? menuId : undefined}
		aria-label={label}
		data-tip={label}
	>
		<span class="relative flex h-5 w-5 shrink-0">
			<ShieldCheck class="h-5 w-5" aria-hidden="true" />
			{#if !open && badge}
				<NavItemBadge {badge} place="sidebar" updateAvailable={false} />
			{/if}
		</span>
		<span class="is-drawer-close:hidden">{label}</span>
		<ChevronDown
			class="ml-auto h-4 w-4 shrink-0 text-muted transition-transform duration-150 is-drawer-close:hidden {open
				? 'rotate-180'
				: ''}"
			aria-hidden="true"
		/>
	</button>
	{#if open}
		<ul
			id={menuId}
			aria-label={label}
			class="is-drawer-close:ml-0 is-drawer-close:pl-0 is-drawer-close:before:hidden"
			transition:slide={{ duration: 150 }}
		>
			{#each items as item (item.id)}
				{@render entry(item)}
			{/each}
		</ul>
	{/if}
</li>
