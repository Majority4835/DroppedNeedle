<!--
	The desktop sidebar: the destinations from `navItems`, the connected
	services, and the footer entries (settings, collapse, log out).
	Closed it is a tight icon rail with tooltips; the current destination
	sits on the action fill.
-->
<script lang="ts">
	import { page } from '$app/state';
	import { LogOut, PanelLeft, ShieldCheck } from 'lucide-svelte';
	import { part } from '$lib/ui/parts';
	import SidebarServices from '$lib/shell/SidebarServices.svelte';
	import { sidebarStore } from '$lib/stores/sidebar.svelte';
	import { logout } from '$lib/utils/logout';
	import NavIcon from './NavIcon.svelte';
	import NavItemBadge from './NavItemBadge.svelte';
	import {
		adminAreaOf,
		canSee,
		navHref,
		navItems,
		type NavItem,
		type NavViewer,
		type SidebarGroup
	} from './navItems';

	interface Props {
		currentPath: string;
		viewer: NavViewer;
		updateAvailable: boolean;
		onsearch: () => void;
		ontoggle: () => void;
	}

	let { currentPath, viewer, updateAvailable, onsearch, ontoggle }: Props = $props();

	function inGroup(group: SidebarGroup): NavItem[] {
		return navItems.filter((item) => item.sidebar?.group === group && canSee(item, viewer));
	}

	const searchItems = $derived(inGroup('search'));
	const browseItems = $derived(inGroup('browse'));
	const requestItems = $derived(inGroup('requests'));
	const admin = $derived(adminAreaOf(viewer));
	const adminActive = $derived(admin.items.some(isActive));
	// The badge that matters most stands for the area: the first with one.
	const adminBadge = $derived(admin.items.find((item) => item.badge)?.badge);
	const footerItems = $derived(inGroup('footer'));
	const collapseLabel = $derived(sidebarStore.expanded ? 'Collapse sidebar' : 'Expand sidebar');

	function isActive(item: NavItem): boolean {
		return item.sidebar?.active?.(currentPath, page.url.searchParams.get('tab')) ?? false;
	}

	function footerLabel(item: NavItem): string {
		return item.badge === 'update' && updateAvailable
			? `${item.label} - update available`
			: item.label;
	}
</script>

{#snippet entry(item: NavItem)}
	{@const active = isActive(item)}
	<li>
		{#if item.href === undefined}
			<button
				type="button"
				onclick={onsearch}
				class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
				data-tip={item.label}
				aria-label={item.label}
			>
				<item.icon class="h-5 w-5 shrink-0" />
				<span class="is-drawer-close:hidden">{item.label}</span>
			</button>
		{:else}
			<a
				href={navHref(item, updateAvailable)}
				class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
				class:menu-active={active}
				aria-current={active ? 'page' : undefined}
				aria-label={item.label}
				data-tip={item.label}
			>
				<NavIcon {item}>
					{#if item.badge}
						<NavItemBadge badge={item.badge} place="sidebar" {updateAvailable} />
					{/if}
				</NavIcon>
				<span class="is-drawer-close:hidden">{item.label}</span>
			</a>
		{/if}
	</li>
{/snippet}

<div class="drawer-side hidden md:block is-drawer-close:overflow-visible">
	<label for="main-drawer" aria-label="close sidebar" class="drawer-overlay"></label>
	<div
		class="dn-rail is-drawer-close:w-14 is-drawer-open:w-60 is-drawer-close:overflow-visible flex h-dvh min-h-0 flex-col items-start overflow-hidden border-r border-base-300 bg-base-100"
		data-part={part('sidebar')}
	>
		<ul
			class="menu dn-rail__main w-full min-h-0 flex-nowrap gap-0.5 overflow-x-hidden overflow-y-auto px-2 py-2"
		>
			{#each searchItems as item (item.id)}
				{@render entry(item)}
			{/each}

			<div class="dn-rail__rule" aria-hidden="true"></div>

			{#each browseItems as item (item.id)}
				{@render entry(item)}
			{/each}

			<SidebarServices {currentPath} />

			{#if requestItems.length > 0}
				<div class="dn-rail__rule" aria-hidden="true"></div>
				{#each requestItems as item (item.id)}
					{@render entry(item)}
				{/each}
			{/if}

			{#if admin.items.length > 0}
				<div class="dn-rail__rule" aria-hidden="true"></div>
				<!-- Its pages are in a second menu beside them (AdminRail). -->
				<li>
					<a
						href={navHref(admin.items[0], false)}
						class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
						class:menu-active={adminActive}
						aria-current={adminActive ? 'true' : undefined}
						aria-label={admin.label}
						data-tip={admin.label}
					>
						<span class="relative flex h-5 w-5 shrink-0">
							<ShieldCheck class="h-5 w-5" aria-hidden="true" />
							{#if adminBadge}
								<NavItemBadge badge={adminBadge} place="sidebar" updateAvailable={false} />
							{/if}
						</span>
						<span class="is-drawer-close:hidden">{admin.label}</span>
					</a>
				</li>
			{/if}
		</ul>
		<ul
			class="menu dn-rail__footer w-full flex-nowrap gap-0.5 border-t border-base-300 px-2 py-2"
			style:--dn-rail-rows={footerItems.length + 2}
		>
			{#each footerItems as item (item.id)}
				{@const active = isActive(item)}
				{@const accessibleLabel = footerLabel(item)}
				<li>
					<a
						href={navHref(item, updateAvailable)}
						class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
						class:menu-active={active}
						aria-current={active ? 'page' : undefined}
						aria-label={accessibleLabel}
						data-tip={accessibleLabel}
					>
						<NavIcon {item}>
							{#if item.badge}
								<NavItemBadge badge={item.badge} place="sidebar" {updateAvailable} />
							{/if}
						</NavIcon>
						<span class="is-drawer-close:hidden">{item.label}</span>
					</a>
				</li>
			{/each}
			<li>
				<button
					type="button"
					onclick={ontoggle}
					class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
					aria-expanded={sidebarStore.expanded}
					aria-label={collapseLabel}
					data-tip={collapseLabel}
				>
					<PanelLeft class="h-5 w-5 shrink-0 is-drawer-open:rotate-y-180" aria-hidden="true" />
					<span class="is-drawer-close:hidden">{collapseLabel}</span>
				</button>
			</li>
			<li>
				<button
					type="button"
					onclick={() => void logout()}
					class="is-drawer-close:tooltip is-drawer-close:tooltip-right"
					aria-label="Log out"
					data-tip="Log out"
				>
					<LogOut class="h-5 w-5 shrink-0" aria-hidden="true" />
					<span class="is-drawer-close:hidden">Log out</span>
				</button>
			</li>
		</ul>
	</div>
</div>

<style>
	/* Rail items: one 40px target each, the icon centred while closed. On a
	   short window both lists give up height at the same rate, down to 28px an
	   item, before the main one scrolls. */
	.dn-rail {
		--dn-rail-item-min: 1.75rem;
	}
	.dn-rail__main {
		flex: 1 1 auto;
		scrollbar-width: thin;
	}
	.dn-rail__footer {
		flex: 0 1 auto;
		min-height: calc(var(--dn-rail-rows) * (var(--dn-rail-item-min) + 0.125rem) + 1rem);
	}
	.dn-rail :global(.menu > li) {
		flex: 0 1 2.5rem;
		flex-wrap: nowrap;
		min-height: var(--dn-rail-item-min);
	}
	.dn-rail :global(.menu li > :is(a, button)) {
		flex: 1 1 auto;
		align-content: center;
		min-height: 0;
		padding: 0 0.625rem;
		border-radius: 0.5rem;
		color: var(--color-base-content);
		font-weight: 600;
		transition:
			background-color 150ms,
			color 150ms;
	}
	@media (hover: hover) {
		.dn-rail :global(.menu li > :is(a, button):not(.menu-active):hover) {
			background-color: var(--color-neutral);
		}
	}
	.dn-rail :global(.menu li > a.menu-active) {
		background-color: var(--dn-action);
		color: var(--dn-action-content);
		box-shadow: inset 0 0 0 1px var(--dn-action-edge);
	}
	.dn-rail :global(.dn-rail__rule) {
		flex: none;
		height: 1px;
		margin: 0.375rem 0.5rem;
		background-color: var(--color-base-300);
	}
</style>
