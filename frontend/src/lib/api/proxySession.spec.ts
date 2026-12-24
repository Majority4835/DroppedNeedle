import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

type Module = typeof import('./proxySession');
let session: Module;
const fetchMock = vi.fn();

beforeEach(async () => {
	vi.resetModules();
	vi.stubGlobal('fetch', fetchMock);
	session = await import('./proxySession');
});
afterEach(() => {
	fetchMock.mockReset();
	vi.unstubAllGlobals();
	vi.useRealTimers();
});

describe('checkProxySession', () => {
	it('tells when a proxy redirects the health check, without following it', async () => {
		fetchMock.mockResolvedValue({ type: 'opaqueredirect' });
		const tell = vi.fn();
		session.onProxySignedOut(tell);
		await session.checkProxySession();
		expect(tell).toHaveBeenCalledOnce();
		expect(fetchMock).toHaveBeenCalledWith(
			'/health',
			expect.objectContaining({ redirect: 'manual', cache: 'no-store' })
		);
	});

	it('stays quiet while the server answers, and when nothing does', async () => {
		vi.useFakeTimers();
		const tell = vi.fn();
		session.onProxySignedOut(tell);
		fetchMock.mockResolvedValueOnce({ type: 'basic' });
		await session.checkProxySession();
		vi.advanceTimersByTime(6_000);
		fetchMock.mockRejectedValueOnce(new TypeError('Failed to fetch'));
		await session.checkProxySession();
		expect(fetchMock).toHaveBeenCalledTimes(2);
		expect(tell).not.toHaveBeenCalled();
	});

	it('asks once for a burst of failures, and never with nobody listening', async () => {
		await session.checkProxySession();
		expect(fetchMock).not.toHaveBeenCalled();
		fetchMock.mockResolvedValue({ type: 'basic' });
		const stop = session.onProxySignedOut(vi.fn());
		await Promise.all([session.checkProxySession(), session.checkProxySession()]);
		await session.checkProxySession();
		expect(fetchMock).toHaveBeenCalledOnce();
		stop();
	});
});
