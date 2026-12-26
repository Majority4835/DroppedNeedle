import { page } from 'vitest/browser';
import { expect, it } from 'vitest';
import { fakeApi } from '$lib/test/api';
import { renderWithQuery } from '$lib/test/render';
import ArtistWhereToBuy from './ArtistWhereToBuy.svelte';

it.each([false, true])(
	'offers the artist stores unless an admin turned buy links off (off: %s)',
	async (hidden) => {
		fakeApi({
			'GET /api/v3/artists/{artist_mbid}/purchase-options': {
				bandcamp_search_url: hidden ? '' : 'https://bandcamp.com/search?q=x',
				hidden,
				links: []
			}
		});
		await renderWithQuery(ArtistWhereToBuy, { artistMbid: 'artist-1', artistName: 'Artist' });

		const heading = page.getByRole('heading', { name: 'Support the artist' });
		if (hidden) {
			await expect.element(heading).not.toBeInTheDocument();
		} else {
			await expect.element(page.getByRole('link', { name: 'Search Bandcamp' })).toBeVisible();
			await expect.element(heading).toBeVisible();
		}
	}
);
