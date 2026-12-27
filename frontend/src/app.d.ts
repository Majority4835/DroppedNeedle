declare global {
	/** Document Picture-in-Picture, which TypeScript does not describe yet. Not in every browser. */
	interface Window {
		documentPictureInPicture?: {
			requestWindow(size: { width: number; height: number }): Promise<Window>;
		};
	}
	namespace App {
		interface Error {
			message: string;
			/** Set when the page failed because of the server or the network, not the page. */
			kind?: 'busy' | 'unreachable';
		}
		interface PageState {
			/** A page opened from the phone's list, in Settings or Profile, so Back returns to it. */
			fromList?: boolean;
		}
	}
}

export {};
