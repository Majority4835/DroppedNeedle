// The floating player: a small window of the browser's own that stays on top of other apps
// (Document Picture-in-Picture). It is part of this page, so it shows and drives the same
// `playerStore`; only the view inside it is its own. While `isOpen` the main player and the
// Listening Room leave out the controls the window has.
import { browser } from '$app/environment';
import { toastStore } from '$lib/stores/toast';

/** Draws the view into the window and hands back what takes it off again. */
type ShowView = (target: HTMLElement) => () => void;

const SIZE = { width: 420, height: 170 };

let view = $state.raw<ShowView | null>(null);
let shown = $state.raw<Window | null>(null);
let opening = false;
let release: (() => void) | null = null;

/** Give the window's page the app's theme, now and as it changes. */
function followTheme(page: Document): () => void {
	const copy = () => {
		page.documentElement.dataset.theme = document.documentElement.dataset.theme;
	};
	copy();
	const observer = new MutationObserver(copy);
	observer.observe(document.documentElement, { attributeFilter: ['data-theme'] });
	return () => observer.disconnect();
}

/** Give the window's page the app's styles; settles once they have loaded. */
async function copyStyles(page: Document): Promise<void> {
	const loads: Promise<void>[] = [];
	for (const sheet of document.querySelectorAll<HTMLElement>('link[rel="stylesheet"], style')) {
		const copy = page.importNode(sheet, true);
		if (sheet instanceof HTMLLinkElement) {
			(copy as HTMLLinkElement).href = sheet.href;
			loads.push(
				new Promise((resolve, reject) => {
					copy.addEventListener('load', () => resolve());
					copy.addEventListener('error', () => reject(new Error('A stylesheet did not load')));
				})
			);
		}
		page.head.append(copy);
	}
	// A constructed sheet (the custom CSS) belongs to one page, so the window gets a copy.
	const { CSSStyleSheet: Sheet } = page.defaultView as Window & typeof globalThis;
	page.adoptedStyleSheets = document.adoptedStyleSheets.map((sheet) => {
		const copy = new Sheet();
		copy.replaceSync([...sheet.cssRules].map((rule) => rule.cssText).join('\n'));
		return copy;
	});
	await Promise.all(loads);
}

async function open(): Promise<void> {
	const show = view;
	const api = window.documentPictureInPicture;
	if (!api || !show || shown || opening) return;
	opening = true;
	let win: Window | null = null;
	const undo: (() => void)[] = [];
	let gone = false;
	const letGo = () => {
		if (gone) return;
		gone = true;
		for (const step of undo) step();
		release = null;
		shown = null;
		win?.close();
	};
	try {
		// Must come first: the browser opens it only straight from a click.
		win = await api.requestWindow(SIZE);
		// The player went while the browser opened it.
		if (view !== show) return win.close();
		win.addEventListener('pagehide', letGo);
		release = letGo;
		win.document.title = 'DroppedNeedle';
		win.document.documentElement.lang = document.documentElement.lang;
		undo.push(followTheme(win.document));
		await copyStyles(win.document);
		// Closed, or the player went, while the styles loaded.
		if (gone) return;
		undo.push(show(win.document.body));
		shown = win;
	} catch {
		if (gone) return;
		letGo();
		toastStore.notify("Couldn't open the floating player. Try again.", 'error');
	} finally {
		opening = false;
	}
}

/** Close the window; playback carries on in the main player. */
function close(): void {
	release?.();
}

export const floatingPlayer = {
	/** Whether this browser has such a window and there is a player to put in it. */
	get isOffered() {
		return browser && view !== null && !!window.documentPictureInPicture;
	},
	get isOpen() {
		return shown !== null;
	},
	open,
	close,
	/** What the window shows, for as long as the player is there. Hands back its end. */
	provide(show: ShowView): () => void {
		view = show;
		return () => {
			close();
			view = null;
		};
	}
};
