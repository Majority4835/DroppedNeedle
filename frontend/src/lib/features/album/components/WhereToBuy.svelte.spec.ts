import { page } from 'vitest/browser';
import { expect, it } from 'vitest';
import { fakeApi } from '$lib/test/api';
import { renderWithQuery } from '$lib/test/render';
import WhereToBuy from './WhereToBuy.svelte';

it.each([false, true])(
	'shows where to buy unless an admin turned buy links off (off: %s)',
	async (hidden) => {
		fakeApi({
			'GET /api/v3/albums/{album_id}/purchase-options': {
				bandcamp_search_url: hidden ? '' : 'https://bandcamp.com/search?q=x',
				digital: [],
				free: [],
				hidden,
				physical: []
			}
		});
		await renderWithQuery(WhereToBuy, { releaseGroupMbid: 'group-1' });

		const heading = page.getByRole('heading', { name: 'Where to buy' });
		if (hidden) {
			await expect.element(heading).not.toBeInTheDocument();
		} else {
			await expect.element(page.getByRole('link', { name: 'Search Bandcamp' })).toBeVisible();
			await expect.element(heading).toBeVisible();
		}
	}
);
