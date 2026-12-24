import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { YouTubePlaybackSource } from './YouTubePlaybackSource';

/** A video plays on while the page is hidden, as local files do. */

const PLAYING = 1;
const PAUSED = 2;

let playerState = PLAYING;
let visibilityListeners: (() => void)[] = [];

const player = {
	playVideo: vi.fn(() => {
		playerState = PLAYING;
	}),
	pauseVideo: vi.fn(() => {
		playerState = PAUSED;
	}),
	getPlayerState: () => playerState,
	setVolume: vi.fn(),
	seekTo: vi.fn(),
	getCurrentTime: () => 0,
	getDuration: () => 0,
	destroy: vi.fn()
};

let lastPlayerVars: Record<string, unknown> = {};

function setVisibility(state: 'visible' | 'hidden'): void {
	(globalThis.document as unknown as { visibilityState: string }).visibilityState = state;
	for (const listener of [...visibilityListeners]) listener();
}

async function loadSource(): Promise<YouTubePlaybackSource> {
	const source = new YouTubePlaybackSource('yt-player-embed');
	await source.load({ trackSourceId: 'abc123' });
	return source;
}

beforeEach(() => {
	playerState = PLAYING;
	visibilityListeners = [];
	lastPlayerVars = {};
	vi.clearAllMocks();

	vi.stubGlobal('document', {
		visibilityState: 'visible',
		getElementById: () => ({ replaceChildren: vi.fn() }),
		querySelector: () => ({}),
		createElement: () => ({ remove: vi.fn() }),
		head: { appendChild: vi.fn() },
		addEventListener: (event: string, handler: () => void) => {
			if (event === 'visibilitychange') visibilityListeners.push(handler);
		},
		removeEventListener: (event: string, handler: () => void) => {
			if (event === 'visibilitychange') {
				visibilityListeners = visibilityListeners.filter((h) => h !== handler);
			}
		}
	});

	vi.stubGlobal('window', {
		YT: {
			Player: vi.fn(function (
				_element: string | HTMLElement,
				options: { playerVars: Record<string, unknown>; events: { onReady: () => void } }
			) {
				lastPlayerVars = options.playerVars;
				queueMicrotask(() => options.events.onReady());
				return player;
			})
		}
	});
});

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('YouTubePlaybackSource in the background', () => {
	it('plays on when the page is hidden, and pauses only when asked', async () => {
		const source = await loadSource();
		setVisibility('hidden');
		setVisibility('visible');
		expect(player.pauseVideo).not.toHaveBeenCalled();

		source.pause();
		setVisibility('hidden');
		setVisibility('visible');
		expect(player.playVideo).not.toHaveBeenCalled();
		source.destroy();
	});

	it('starts the next video and takes a play request while the page is hidden', async () => {
		setVisibility('hidden');
		const source = await loadSource();
		expect(lastPlayerVars.autoplay).toBe(1);

		source.play();
		expect(player.playVideo).toHaveBeenCalledTimes(1);
		source.destroy();
	});
});
