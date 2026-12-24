//! Quick Connect for the Jellyfin API: an app signs in with a short code.
//!
//! The app asks for a code and shows it. The person types it into
//! DroppedNeedle, sees which app and device asks, and allows it. The app,
//! which polls with a private secret, then trades that secret for an app
//! password of its own, listed and revoked like any other.
//!
//! Codes live [`TTL_SECS`] in memory only: a restart costs a sign-in that
//! was under way. A secret trades once, and codes and secrets are never
//! logged. Starts are open to anyone who can reach the API, so each address
//! holds at most [`PER_ADDRESS`] (its oldest goes first) and all together
//! [`MAX_WAITING`].

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::session::tokens::{TokenError, hash_token, mint_token};

/// How long a code can be allowed and traded.
pub const TTL_SECS: i64 = 600;
/// Codes one address may have waiting.
pub const PER_ADDRESS: usize = 8;
/// Codes waiting in all.
pub const MAX_WAITING: usize = 256;
/// Longest app, device and version label kept, in characters.
const MAX_LABEL: usize = 40;

/// What an app says about itself, trimmed to something fit to show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AskingApp {
    /// The app's name.
    pub app: String,
    /// The app's version.
    pub version: String,
    /// The device's name.
    pub device: String,
    /// The app's id for the device.
    pub device_id: String,
}

impl AskingApp {
    /// From the values of the app's own header.
    pub fn new(
        app: Option<String>,
        version: Option<String>,
        device: Option<String>,
        device_id: Option<String>,
    ) -> Self {
        let label = |value: Option<String>| {
            let value: String = value
                .unwrap_or_default()
                .chars()
                .filter(|letter| !letter.is_control())
                .take(MAX_LABEL)
                .collect();
            value.trim().to_owned()
        };
        let or = |value: String, absent: &str| {
            if value.is_empty() {
                absent.to_owned()
            } else {
                value
            }
        };
        Self {
            app: or(label(app), "Unknown app"),
            version: label(version),
            device: or(label(device), "Unknown device"),
            device_id: label(device_id),
        }
    }

    /// The name its app password gets.
    pub fn password_name(&self) -> String {
        format!("{} ({})", self.app, self.device)
    }
}

/// A waiting code, as the app that asked for it sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    /// The six digits the person types.
    pub code: String,
    /// Who asks.
    pub asking: AskingApp,
    /// When it was asked for, unix seconds.
    pub asked_at: i64,
    /// Whether somebody allowed it.
    pub allowed: bool,
}

/// An allowed code, traded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Traded {
    /// Who allowed it.
    pub user_id: String,
    /// The app that asked.
    pub asking: AskingApp,
}

struct Entry {
    secret_sha256: String,
    address: String,
    code: String,
    asking: AskingApp,
    asked_at: i64,
    user_id: Option<String>,
}

impl Entry {
    fn view(&self) -> Waiting {
        Waiting {
            code: self.code.clone(),
            asking: self.asking.clone(),
            asked_at: self.asked_at,
            allowed: self.user_id.is_some(),
        }
    }
}

/// The codes waiting now, oldest first.
#[derive(Default)]
pub struct QuickConnectCodes {
    entries: Mutex<Vec<Entry>>,
}

impl QuickConnectCodes {
    fn live(&self, now: i64) -> MutexGuard<'_, Vec<Entry>> {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|entry| now - entry.asked_at < TTL_SECS);
        entries
    }

    /// A new code for `asking`, with the secret only that app gets. `None`
    /// while too many wait.
    pub fn start(
        &self,
        asking: AskingApp,
        address: &str,
        now: i64,
    ) -> Result<Option<(String, Waiting)>, TokenError> {
        let secret = mint_token()?;
        let mut entries = self.live(now);
        let from_here = entries.iter().filter(|entry| entry.address == address);
        if from_here.count() >= PER_ADDRESS
            && let Some(oldest) = entries.iter().position(|entry| entry.address == address)
        {
            entries.remove(oldest);
        }
        if entries.len() >= MAX_WAITING {
            return Ok(None);
        }
        let code = loop {
            let code = six_digits()?;
            if entries.iter().all(|entry| entry.code != code) {
                break code;
            }
        };
        let entry = Entry {
            secret_sha256: hash_token(&secret),
            address: address.to_owned(),
            code,
            asking,
            asked_at: now,
            user_id: None,
        };
        let view = entry.view();
        entries.push(entry);
        Ok(Some((secret, view)))
    }

    /// How the code behind `secret` stands.
    pub fn poll(&self, secret: &str, now: i64) -> Option<Waiting> {
        let sha256 = hash_token(secret);
        let entries = self.live(now);
        let entry = entries.iter().find(|entry| entry.secret_sha256 == sha256)?;
        Some(entry.view())
    }

    /// Who asks with `code`, while nobody allowed it.
    pub fn asking(&self, code: &str, now: i64) -> Option<AskingApp> {
        let entries = self.live(now);
        let entry = entries
            .iter()
            .find(|entry| entry.code == code && entry.user_id.is_none())?;
        Some(entry.asking.clone())
    }

    /// Allow `code` as `user_id`, if `asking` is still who asks with it.
    pub fn allow(&self, code: &str, asking: &AskingApp, user_id: &str, now: i64) -> bool {
        let mut entries = self.live(now);
        let Some(entry) = entries
            .iter_mut()
            .find(|entry| entry.code == code && entry.user_id.is_none() && entry.asking == *asking)
        else {
            return false;
        };
        entry.user_id = Some(user_id.to_owned());
        true
    }

    /// Trade an allowed code by its secret. It is gone afterwards.
    pub fn trade(&self, secret: &str, now: i64) -> Option<Traded> {
        let sha256 = hash_token(secret);
        let mut entries = self.live(now);
        let at = entries
            .iter()
            .position(|entry| entry.secret_sha256 == sha256 && entry.user_id.is_some())?;
        let entry = entries.remove(at);
        Some(Traded {
            user_id: entry.user_id?,
            asking: entry.asking,
        })
    }
}

fn six_digits() -> Result<String, TokenError> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).map_err(|_| TokenError::RngUnavailable)?;
    Ok(format!("{:06}", u64::from_le_bytes(bytes) % 1_000_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finamp() -> AskingApp {
        AskingApp::new(
            Some("Finamp".into()),
            None,
            Some("Pi\nxel".into()),
            Some("d1".into()),
        )
    }

    #[test]
    fn a_code_is_allowed_once_and_its_secret_trades_once() {
        let codes = QuickConnectCodes::default();
        let (secret, waiting) = codes.start(finamp(), "a", 0).unwrap().unwrap();
        assert_eq!(waiting.code.len(), 6);
        assert_eq!(waiting.asking.password_name(), "Finamp (Pixel)");
        assert!(codes.trade(&secret, 1).is_none(), "nobody allowed it yet");
        assert!(codes.allow(&waiting.code, &finamp(), "ada", 1));
        assert!(!codes.allow(&waiting.code, &finamp(), "bob", 1));
        assert!(codes.poll(&secret, 1).unwrap().allowed);
        assert!(
            codes.trade(&waiting.code, 1).is_none(),
            "the code is no secret"
        );
        assert_eq!(codes.trade(&secret, 1).unwrap().user_id, "ada");
        assert!(codes.trade(&secret, 1).is_none());
    }

    #[test]
    fn codes_run_out_and_one_address_cannot_fill_the_list() {
        let codes = QuickConnectCodes::default();
        let (first, _) = codes.start(finamp(), "a", 0).unwrap().unwrap();
        let (other, _) = codes.start(finamp(), "b", 0).unwrap().unwrap();
        for _ in 0..PER_ADDRESS {
            codes.start(finamp(), "a", 1).unwrap().unwrap();
        }
        assert!(codes.poll(&first, 1).is_none(), "the oldest made room");
        assert!(codes.poll(&other, 1).is_some());
        assert!(codes.poll(&other, TTL_SECS).is_none());
    }
}
