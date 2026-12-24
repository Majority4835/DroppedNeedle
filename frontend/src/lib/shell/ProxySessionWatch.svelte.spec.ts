import { beforeEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';

const h = vi.hoisted(() => ({
	tell: () => {},
	playing: false,
	reloadOnce: vi.fn(() => true),
	reloadPage: vi.fn()
}));
vi.mock('$lib/api/proxySession', () => ({
	checkProxySession: vi.fn(),
	onProxySignedOut: (listener: () => void) => {
		h.tell = listener;
		return () => {};
	}
}));
vi.mock('$lib/features/player/state/player.svelte', () => ({
	playerStore: {
		get isPlaying() {
			return h.playing;
		}
	}
}));
vi.mock('$lib/utils/pageErrors', () => ({ reloadOnce: h.reloadOnce, reloadPage: h.reloadPage }));

import ProxySessionWatch from './ProxySessionWatch.svelte';

describe('ProxySessionWatch.svelte', () => {
	beforeEach(() => {
		h.playing = false;
		h.reloadOnce.mockReset().mockReturnValue(true);
		h.reloadPage.mockReset();
	});

	it('reloads by itself when nothing would be lost', async () => {
		render(ProxySessionWatch);
		h.tell();
		expect(h.reloadOnce).toHaveBeenCalledOnce();
		await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
	});

	it('leaves the reload to the person while music plays', async () => {
		h.playing = true;
		render(ProxySessionWatch);
		h.tell();
		expect(h.reloadOnce).not.toHaveBeenCalled();
		await page.getByRole('button', { name: 'Reload' }).click();
		expect(h.reloadPage).toHaveBeenCalledOnce();
	});

	it('says so instead of looping when a reload did not help', async () => {
		h.reloadOnce.mockReturnValue(false);
		render(ProxySessionWatch);
		h.tell();
		await expect.element(page.getByText(/sign-in has expired/)).toBeVisible();
	});
});
