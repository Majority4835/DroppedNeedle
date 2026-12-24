//! Linking a person's own Jellyfin account with Quick Connect: Jellyfin
//! shows a code box to anyone signed in there, and typing the code
//! DroppedNeedle was given links their account, no password involved.
//!
//! The person sees only the code. The secret that trades the approved code
//! for a token stays here, in memory, under the person who asked: another
//! caller cannot finish the link, and a restart drops the ones under way.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use droppedneedle_auth::federated::jellyfin_login::emby_auth_header;
use droppedneedle_auth::federated::jellyfin_models::QuickConnectWire;

use super::connections::{ServerSettings, UserLink};
use super::jellyfin::{JellyfinAdapter, JellyfinSession};
use super::linking::save_failure;
use super::models::{QuickConnectCode, QuickConnectPoll, QuickConnectState, SourceName};
use super::service::{
    RemotesFailure, RemotesResult, RemotesService, adapter_failure, resolve_failure,
};
use super::source::AdapterError;
use super::transport::RemoteHttp;

const JELLYFIN: SourceName = SourceName::Jellyfin;

/// How long a code waits for approval. Jellyfin drops its own after ten
/// minutes too.
const CODE_TTL_MS: i64 = 10 * 60 * 1000;

/// What the person reads when their server refuses to hand out codes.
const QUICK_CONNECT_OFF: &str =
    "Quick Connect is turned off on the Jellyfin server. Link with your username and password.";

/// One code waiting for approval.
#[derive(Clone, PartialEq, Eq)]
struct Waiting {
    /// The server the code belongs to.
    base_url: String,
    secret: String,
    expires_at: i64,
}

/// The codes waiting for approval, one a person.
#[derive(Default)]
pub(super) struct QuickConnects(Mutex<HashMap<String, Waiting>>);

impl QuickConnects {
    fn put(&self, user_id: &str, waiting: Waiting, now_ms: i64) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|_, waiting| waiting.expires_at > now_ms);
        all.insert(user_id.to_owned(), waiting);
    }

    /// The person's code on the server at `base_url`, while it lasts.
    fn get(&self, user_id: &str, base_url: &str, now_ms: i64) -> Option<Waiting> {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(user_id)
            .filter(|waiting| waiting.expires_at > now_ms && waiting.base_url == base_url)
            .cloned()
    }

    /// Take `waiting` out. False when another call did, or a newer code
    /// took its place.
    fn take(&self, user_id: &str, waiting: &Waiting) -> bool {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if all.get(user_id) != Some(waiting) {
            return false;
        }
        all.remove(user_id).is_some()
    }
}

impl JellyfinAdapter {
    /// Ask for a Quick Connect code. A refusal means it is switched off.
    async fn quick_connect_code(
        client: &reqwest::Client,
        server: &ServerSettings,
    ) -> Result<QuickConnectWire, AdapterError> {
        let endpoint = "/QuickConnect/Initiate";
        let request = client
            .post(RemoteHttp::url(&server.base_url, endpoint)?)
            .header("Accept", "application/json")
            .header("Authorization", emby_auth_header(&server.client_id));
        RemoteHttp::new(client.clone(), JELLYFIN, None)
            .send(endpoint, request)
            .await?
            .json()
            .await
    }

    /// Whether the code behind `secret` was approved. A server that no
    /// longer knows it answers [`AdapterError::NotFound`].
    async fn quick_connect_approved(
        client: &reqwest::Client,
        server: &ServerSettings,
        secret: &str,
    ) -> Result<bool, AdapterError> {
        let endpoint = "/QuickConnect/Connect";
        let request = client
            .get(RemoteHttp::url(&server.base_url, endpoint)?)
            .query(&[("secret", secret)])
            .header("Accept", "application/json")
            .header("Authorization", emby_auth_header(&server.client_id));
        let answer = RemoteHttp::new(client.clone(), JELLYFIN, None)
            .send(endpoint, request)
            .await?;
        if answer.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(AdapterError::NotFound);
        }
        let state: QuickConnectWire = answer.json().await?;
        Ok(state.authenticated)
    }

    /// Trade an approved secret for the session of whoever approved it.
    async fn quick_connect_session(
        client: &reqwest::Client,
        server: &ServerSettings,
        secret: &str,
    ) -> Result<JellyfinSession, AdapterError> {
        let endpoint = "/Users/AuthenticateWithQuickConnect";
        let body = serde_json::json!({ "Secret": secret });
        Self::session(
            client,
            &server.base_url,
            &server.client_id,
            endpoint,
            &body,
            "Jellyfin",
        )
        .await
    }
}

impl RemotesService {
    /// The admin's Jellyfin server, or why there is none.
    fn jellyfin_server(&self) -> RemotesResult<ServerSettings> {
        self.resolver
            .server(JELLYFIN)
            .map_err(|error| resolve_failure(JELLYFIN, error))?
            .ok_or_else(|| {
                RemotesFailure::InvalidInput(
                    "Jellyfin is not configured by the administrator".to_owned(),
                )
            })
    }

    /// Start linking the caller's Jellyfin account: a code to type into
    /// Jellyfin, replacing any they were given before.
    pub async fn start_quick_connect(&self, user_id: &str) -> RemotesResult<QuickConnectCode> {
        let server = self.jellyfin_server()?;
        let started = JellyfinAdapter::quick_connect_code(&self.http, &server)
            .await
            .map_err(|error| match error {
                AdapterError::Auth => RemotesFailure::Conflict(QUICK_CONNECT_OFF.to_owned()),
                other => adapter_failure(JELLYFIN, other),
            })?;
        if started.secret.is_empty() || started.code.is_empty() {
            return Err(RemotesFailure::Upstream {
                source: JELLYFIN,
                detail: "Quick Connect answered without a code".to_owned(),
            });
        }
        let now = self.clock.now_ms();
        self.quick_connects.put(
            user_id,
            Waiting {
                base_url: server.base_url,
                secret: started.secret,
                expires_at: now + CODE_TTL_MS,
            },
            now,
        );
        Ok(QuickConnectCode { code: started.code })
    }

    /// Where the caller's code stands. An approved one links the account it
    /// was approved from, replacing any earlier link.
    pub async fn poll_quick_connect(&self, user_id: &str) -> RemotesResult<QuickConnectPoll> {
        let answer = |state| Ok(QuickConnectPoll { state });
        let server = self.jellyfin_server()?;
        let now = self.clock.now_ms();
        let Some(waiting) = self.quick_connects.get(user_id, &server.base_url, now) else {
            return answer(QuickConnectState::Expired);
        };
        match JellyfinAdapter::quick_connect_approved(&self.http, &server, &waiting.secret).await {
            Ok(true) => {}
            Ok(false) => return answer(QuickConnectState::Waiting),
            Err(AdapterError::NotFound | AdapterError::Auth) => {
                self.quick_connects.take(user_id, &waiting);
                return answer(QuickConnectState::Expired);
            }
            Err(error) => return Err(adapter_failure(JELLYFIN, error)),
        }
        // Spent once: a second poll at the same moment waits for the first.
        if !self.quick_connects.take(user_id, &waiting) {
            return answer(QuickConnectState::Waiting);
        }
        let session = JellyfinAdapter::quick_connect_session(&self.http, &server, &waiting.secret)
            .await
            .map_err(|error| adapter_failure(JELLYFIN, error))?;
        self.resolver
            .save_link(
                user_id,
                &UserLink::Jellyfin {
                    access_token: session.access_token,
                    jellyfin_user_id: session.user_id,
                    username: session.user_name,
                },
            )
            .await
            .map_err(save_failure)?;
        answer(QuickConnectState::Linked)
    }
}

#[cfg(test)]
mod tests {
    use super::{QuickConnects, Waiting};

    fn waiting(secret: &str, expires_at: i64) -> Waiting {
        Waiting {
            base_url: "http://jellyfin".to_owned(),
            secret: secret.to_owned(),
            expires_at,
        }
    }

    #[test]
    fn a_code_is_its_owners_until_it_expires_and_is_spent_once() {
        let all = QuickConnects::default();
        let first = waiting("one", 100);
        all.put("ada", first.clone(), 0);
        assert!(all.get("bob", "http://jellyfin", 1).is_none());
        assert!(all.get("ada", "http://elsewhere", 1).is_none());
        assert!(all.get("ada", "http://jellyfin", 100).is_none(), "expired");

        let second = waiting("two", 200);
        all.put("ada", second.clone(), 1);
        assert!(!all.take("ada", &first), "the newer code took its place");
        assert!(all.take("ada", &second));
        assert!(!all.take("ada", &second), "already spent");
    }
}
