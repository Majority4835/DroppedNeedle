import { page, userEvent } from 'vitest/browser';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

const logout = vi.hoisted(() => vi.fn());
vi.mock('$lib/utils/logout', () => ({ logout }));

import ProfileMenu from './ProfileMenu.svelte';

const trigger = () => page.getByRole('button', { name: 'Profile menu' });
const logOut = () => page.getByRole('button', { name: 'Log out' });

describe('ProfileMenu', () => {
	beforeEach(async () => {
		logout.mockReset();
		await render(ProfileMenu);
	});

	it('opens to the profile page and log out', async () => {
		await expect.element(trigger()).toHaveAttribute('aria-expanded', 'false');
		await expect.element(logOut()).not.toBeInTheDocument();
		await trigger().click();
		await expect.element(trigger()).toHaveAttribute('aria-expanded', 'true');
		await expect
			.element(page.getByRole('link', { name: 'Profile' }))
			.toHaveAttribute('href', '/profile');
		expect(logout).not.toHaveBeenCalled();
		await logOut().click();
		expect(logout).toHaveBeenCalledOnce();
		await expect.element(logOut()).not.toBeInTheDocument();
	});

	it('closes on Escape with focus back on its button', async () => {
		await trigger().click();
		await userEvent.keyboard('{Tab}');
		await expect.element(page.getByRole('link', { name: 'Profile' })).toHaveFocus();
		await userEvent.keyboard('{Escape}');
		await expect.element(logOut()).not.toBeInTheDocument();
		await expect.element(trigger()).toHaveFocus();
	});

	it('closes on a press outside it and on tabbing out', async () => {
		const outside = document.createElement('button');
		outside.textContent = 'Outside';
		document.body.append(outside);
		try {
			await trigger().click();
			await expect.element(logOut()).toBeVisible();
			document.body.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
			await expect.element(logOut()).not.toBeInTheDocument();
			await trigger().click();
			await userEvent.keyboard('{Tab}{Tab}{Tab}');
			await expect.element(logOut()).not.toBeInTheDocument();
		} finally {
			outside.remove();
		}
	});
});
