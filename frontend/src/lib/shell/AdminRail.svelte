<!--
	The admin area's own menu, beside its pages as Settings has one: a column
	on a desktop, a row of links above the page on a narrower screen. A phone
	lists the same pages in its More sheet instead.
-->
<script lang="ts">
	import { page } from '$app/state';
	import NavIcon from './NavIcon.svelte';
	import NavItemBadge from './NavItemBadge.svelte';
	import { navHref, type NavItem } from './navItems';

	interface Props {
		items: NavItem[];
		label: string;
		currentPath: string;
	}

	let { items, label, currentPath }: Props = $props();
</script>

<aside class="dn-admin-rail" class:dn-admin-rail--single={items.length < 2}>
	<nav aria-label={label}>
		<h2 class="dn-admin-rail__label">{label}</h2>
		<ul>
			{#each items as item (item.id)}
				{@const active =
					item.sidebar?.active?.(currentPath, page.url.searchParams.get('tab')) ?? false}
				<li>
					<a
						href={navHref(item, false)}
						class:is-active={active}
						aria-current={active ? 'page' : undefined}
					>
						<NavIcon {item}>
							{#if item.badge}
								<NavItemBadge badge={item.badge} place="sidebar" updateAvailable={false} />
							{/if}
						</NavIcon>
						<span class="min-w-0 truncate">{item.label}</span>
					</a>
				</li>
			{/each}
		</ul>
	</nav>
</aside>

<style>
	.dn-admin-rail {
		display: none;
	}
	.dn-admin-rail__label {
		display: none;
	}
	ul {
		display: flex;
		gap: 0.25rem;
	}
	a {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-height: 2.25rem;
		padding: 0.25rem 0.75rem;
		border: 1px solid transparent;
		border-radius: 0.5rem;
		font-size: 0.9375rem;
		transition: background-color 120ms;
	}
	a:hover {
		background-color: var(--dn-selected);
	}
	a:focus-visible {
		outline: 2px solid var(--dn-focus);
		outline-offset: 1px;
	}
	a.is-active {
		border-color: var(--dn-action-edge);
		background-color: var(--dn-action);
		color: var(--dn-action-content);
		font-weight: 700;
	}

	@media (min-width: 768px) {
		.dn-admin-rail:not(.dn-admin-rail--single) {
			display: block;
			flex: none;
			padding: 0.75rem 1rem 0;
			overflow-x: auto;
		}
	}

	@media (min-width: 1024px) {
		.dn-admin-rail:not(.dn-admin-rail--single) {
			position: sticky;
			top: calc(4rem + var(--ms-safe-top));
			align-self: flex-start;
			width: 15rem;
			max-height: calc(100dvh - 4rem - var(--ms-safe-top));
			padding: 1.5rem 0.5rem 1.5rem 1.5rem;
			overflow: hidden auto;
		}
		.dn-admin-rail__label {
			display: block;
			margin-bottom: 0.375rem;
			padding-inline: 0.75rem;
			font-family: var(--font-mono);
			font-size: 0.6875rem;
			font-weight: 600;
			letter-spacing: 0.14em;
			color: var(--dn-muted);
		}
		ul {
			flex-direction: column;
			gap: 0.125rem;
		}
	}

	@media (forced-colors: active) {
		a.is-active {
			outline: 2px solid Highlight;
		}
	}
</style>
