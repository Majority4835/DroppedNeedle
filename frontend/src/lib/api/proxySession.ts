import { getApiUrl } from './api-utils';

// A sign-in proxy in front of the server (Pomerium, Authelia and the like)
// answers every request with a redirect to its own sign-in page once its
// session ends. Only a page load can follow that; a request from the open
// page just fails, as if the server were gone. This tells the two apart.

/** Failures come in bursts, and one question answers for all of them. */
const ASK_AGAIN_MS = 5_000;
const ASK_TIMEOUT_MS = 10_000;

const listeners = new Set<() => void>();
let asking = false;
let askedAt = -Infinity;

/** Calls `listener` whenever the proxy is found to want a new sign-in. */
export function onProxySignedOut(listener: () => void): () => void {
	listeners.add(listener);
	return () => listeners.delete(listener);
}

/**
 * Asks whether a sign-in proxy now answers in the server's place. Call it
 * when something failed to arrive, or when the page comes back into view.
 */
export async function checkProxySession(): Promise<void> {
	const now = Date.now();
	if (listeners.size === 0 || asking || now - askedAt < ASK_AGAIN_MS) return;
	asking = true;
	askedAt = now;
	try {
		// The server never redirects its health check, so a redirect is the proxy's.
		const answer = await globalThis.fetch(getApiUrl('/health'), {
			credentials: 'include',
			cache: 'no-store',
			redirect: 'manual',
			signal: AbortSignal.timeout(ASK_TIMEOUT_MS)
		});
		if (answer.type === 'opaqueredirect') for (const tell of [...listeners]) tell();
	} catch {
		// No answer at all: the server or the network is down, not the sign-in.
	} finally {
		asking = false;
	}
}
