import '../../../../app.css';
import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { page } from 'vitest/browser';

import { deckFocus } from '$lib/features/player/state/deckFocus.svelte';
import { playerStore } from '$lib/features/player/state/player.svelte';
import { toastStore } from '$lib/stores/toast';
import { fakeApi } from '$lib/test/api';
import { renderWithQuery } from '$lib/test/render';
import { playSeekableTrack } from '$lib/test/seekBar';
import Player from './Player.svelte';

// Stands in for the browser's floating window: a frame of the same origin, which has its own
// document and goes with a `pagehide`, as the real one does.
let frame: HTMLIFrameElement | null = null;

function closeFrame(): void {
	frame?.contentWindow?.dispatchEvent(new Event('pagehide'));
	frame?.remove();
	frame = null;
}

function stubFloatingWindow() {
	const requestWindow = vi.fn(async ({ width, height }: { width: number; height: number }) => {
		frame = document.createElement('iframe');
		frame.dataset.testid = 'floating-window';
		frame.width = String(width);
		frame.height = String(height);
		document.body.append(frame);
		const win = frame.contentWindow as Window;
		win.close = closeFrame;
		return win;
	});
	vi.stubGlobal('documentPictureInPicture', { requestWindow });
	return requestWindow;
}

const TRANSPORT = ['Previous', 'Pause', 'Next'];
const floating = () => page.frameLocator(page.getByTestId('floating-window'));
// Locator assertions refuse elements of another document, so these read the window's own.
const control = (name: string) =>
	frame?.contentDocument?.querySelector<HTMLInputElement>(`[aria-label="${name}"]`);
const FLOATING = [...TRANSPORT, 'Seek', 'Volume', 'Show DroppedNeedle', 'Return to main player'];

/** The controls that are missing from the window or reach past its edges. */
function outOfSight(): string[] {
	const { clientWidth, clientHeight } = frame!.contentDocument!.documentElement;
	return FLOATING.filter((name) => {
		const box = control(name)?.getBoundingClientRect();
		return (
			!box?.width ||
			box.left < 0 ||
			box.top < 0 ||
			box.right > clientWidth ||
			box.bottom > clientHeight
		);
	});
}

const popOut = () => page.getByRole('button', { name: 'Pop out player' });
const comeBack = () => page.getByRole('button', { name: 'Return to main player' });

async function expectMainControls(shown: boolean): Promise<void> {
	for (const name of TRANSPORT) {
		const button = page.getByRole('button', { name, exact: true });
		if (shown) await expect.element(button).toBeVisible();
		else await expect.element(button).not.toBeInTheDocument();
	}
	for (const name of ['Seek', 'Volume']) {
		const slider = page.getByRole('slider', { name });
		if (shown) await expect.element(slider).toBeVisible();
		else await expect.element(slider).not.toBeInTheDocument();
	}
}

describe('the floating player', () => {
	beforeEach(async () => {
		fakeApi({
			'GET /api/v3/library/tracks/{id}/loudness': {},
			'GET /api/v3/library/tracks/{id}/lyrics': { is_synced: false, lines: [], text: '' },
			'GET /api/v3/me/section-prefs': { pages: {} },
			'GET /api/v3/library/tracks': { total: 0, next: null, items: [] },
			'POST /api/v3/ratings/lookup': { albums: {}, artists: {}, tracks: {} }
		});
		await playSeekableTrack();
	});

	afterEach(() => {
		closeFrame();
		deckFocus.set(false);
		playerStore.stop();
		document.documentElement.dataset.theme = 'dark';
		vi.unstubAllGlobals();
		vi.restoreAllMocks();
	});

	it('is not offered where the browser has no such window', async () => {
		vi.stubGlobal('documentPictureInPicture', undefined);
		await renderWithQuery(Player, {});
		await expectMainControls(true);
		await expect.element(popOut()).not.toBeInTheDocument();
	});

	it('takes over the controls, plays on, and gives them back', async () => {
		const requestWindow = stubFloatingWindow();
		await renderWithQuery(Player, {});
		await expectMainControls(true);
		const play = playerStore.playId;
		const barHeight = () => document.querySelector('.dn-player')!.getBoundingClientRect().height;
		const full = barHeight();

		await popOut().click();
		await expect.poll(outOfSight).toEqual([]);
		expect(frame!.contentDocument!.body.textContent).toContain('Artist');
		expect(control('Seek')!.disabled).toBe(false);
		for (const [width, height] of [
			[300, 150],
			[320, 480]
		]) {
			frame!.width = String(width);
			frame!.height = String(height);
			await expect.poll(outOfSight, { message: `${width} by ${height}` }).toEqual([]);
		}
		await expectMainControls(false);
		for (const name of ['Toggle queue', 'Toggle sound', 'Toggle shuffle', 'Close player']) {
			await expect.element(page.getByRole('button', { name }).last()).toBeVisible();
		}
		expect(barHeight()).toBeLessThan(full);
		expect(playerStore.playbackState).toBe('playing');
		expect(playerStore.playId).toBe(play);
		expect(frame!.contentDocument!.querySelector('audio')).toBeNull();

		const toggle = vi.spyOn(playerStore, 'togglePlay').mockImplementation(() => {});
		await floating().getByRole('button', { name: 'Pause' }).click();
		expect(toggle).toHaveBeenCalledTimes(1);
		await floating().getByRole('slider', { name: 'Volume' }).fill('30');
		expect(playerStore.volume).toBe(30);

		document.documentElement.dataset.theme = 'light';
		await expect.poll(() => frame!.contentDocument!.documentElement.dataset.theme).toBe('light');

		// back by its own button, then by the browser's
		await floating().getByRole('button', { name: 'Return to main player' }).click();
		await expect.element(page.getByTestId('floating-window')).not.toBeInTheDocument();
		await expectMainControls(true);
		await popOut().click();
		await expectMainControls(false);
		closeFrame();
		await expectMainControls(true);
		await popOut().click();
		await comeBack().click();
		await expectMainControls(true);
		expect(requestWindow).toHaveBeenCalledTimes(3);
		expect(playerStore.playId).toBe(play);
		expect(playerStore.isPlaying).toBe(true);
	});

	it('keeps the main player when the window will not open', async () => {
		const said = vi.spyOn(toastStore, 'notify');
		vi.stubGlobal('documentPictureInPicture', {
			requestWindow: () => Promise.reject(new DOMException('No', 'NotAllowedError'))
		});
		await renderWithQuery(Player, {});
		await popOut().click();
		await expect.poll(() => said.mock.calls.length).toBe(1);
		await expectMainControls(true);
		await expect.element(popOut()).toBeEnabled();
	});

	it('keeps the bar in the Listening Room, as the way back', async () => {
		stubFloatingWindow();
		await renderWithQuery(Player, {});
		await popOut().click();
		await expectMainControls(false);
		deckFocus.set(true);
		await comeBack().click();
		await expect.poll(() => document.querySelector('.dn-player')).toBeNull();
	});

	it('locks what a shared queue locks', async () => {
		stubFloatingWindow();
		await renderWithQuery(Player, {});
		await popOut().click();
		await expectMainControls(false);
		const why = 'Press Play to bring it here';
		const shared = playerStore.share({
			name: 'Shared',
			Panel: () => ({}),
			line: 'Shared',
			count: 3,
			upcoming: null,
			locked: why,
			playLocked: 'Harvey paused',
			takesNext: true,
			passes: () => 0,
			elsewhere: true,
			play: () => true,
			add: () => {},
			resume: () => true,
			close: () => false
		});
		onTestFinished(() => shared.letGo('left'));
		shared.show([playerStore.currentQueueItem!], 0, 5);
		for (const name of ['Previous', 'Play', 'Next', 'Seek']) {
			await expect.poll(() => control(name)?.disabled, { message: name }).toBe(true);
		}
	});

	it('goes when playback is closed and when the player goes', async () => {
		stubFloatingWindow();
		const view = await renderWithQuery(Player, {});
		await popOut().click();
		await expectMainControls(false);
		view.unmount();
		await expect.element(page.getByTestId('floating-window')).not.toBeInTheDocument();
		expect(playerStore.isPlaying).toBe(true);

		await renderWithQuery(Player, {});
		await popOut().click();
		await expectMainControls(false);
		await page.getByRole('button', { name: 'Close player' }).click();
		await expect.element(page.getByTestId('floating-window')).not.toBeInTheDocument();
	});
});
