//! Links the Jellyfin account of someone who signs in with single sign-on.
//!
//! The identity provider and Jellyfin know the person by the same username:
//! the verified `preferred_username` claim names the Jellyfin user, compared
//! whole and without case. A token for that user comes from Quick Connect,
//! approved with the admin's API key, so nobody types a Jellyfin password.
//!
//! Off until an admin turns it on. It never fails or holds up a sign-in for
//! long, and it leaves the account alone when:
//!
//! - the person already has a Jellyfin link, or removed one themself;
//! - no Jellyfin user, or more than one, has the name, or theirs is disabled;
//! - the Jellyfin user runs the server and the person is no admin here;
//! - another account here signs in with that Jellyfin user.

use std::time::Duration;

use super::jellyfin_http::JellyfinHttp;
use super::jellyfin_models::UserWire;
use super::users::{PROVIDER_JELLYFIN, ROLE_ADMIN, StoredUser};
use super::{FederatedError, MediaLinks};
use crate::sqlite::{FederatedUsers, UserConnections};

/// Longest a sign-in waits for the link. A slow server is tried again at
/// the next sign-in.
const LONGEST: Duration = Duration::from_secs(8);

/// Links Jellyfin accounts at single sign-on.
#[derive(Clone)]
pub struct JellyfinSsoLink {
    users: FederatedUsers,
    connections: UserConnections,
    idp: JellyfinHttp,
    links: MediaLinks,
}

impl JellyfinSsoLink {
    /// Build over the Jellyfin client, the stored links and the media links
    /// a sign-in saves.
    pub fn new(
        users: FederatedUsers,
        connections: UserConnections,
        idp: JellyfinHttp,
        links: MediaLinks,
    ) -> Self {
        Self {
            users,
            connections,
            idp,
            links,
        }
    }

    /// Link the Jellyfin account named `username` to `user` when the rules
    /// above allow it. A failure is logged and the person can link by hand.
    pub async fn link(&self, user: &StoredUser, username: Option<&str>) {
        match tokio::time::timeout(LONGEST, self.try_link(user, username)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                tracing::warn!(%error, "could not link the Jellyfin account at single sign-on");
            }
            Err(_) => {
                tracing::warn!("Jellyfin was too slow to link an account at single sign-on");
            }
        }
    }

    async fn try_link(
        &self,
        user: &StoredUser,
        username: Option<&str>,
    ) -> Result<(), FederatedError> {
        let Some(server) = self.idp.sso_link_server() else {
            return Ok(());
        };
        let Some(username) = username.map(str::trim).filter(|name| !name.is_empty()) else {
            tracing::debug!("the sign-in names no username to find a Jellyfin account by");
            return Ok(());
        };
        let store = |error: droppedneedle_kernel::db::DbError| {
            FederatedError::StoreUnavailable(error.to_string())
        };
        if self
            .connections
            .known(&user.id, PROVIDER_JELLYFIN)
            .await
            .map_err(store)?
        {
            return Ok(());
        }
        let users = self.idp.users_with_policy(&server).await?;
        let Some(found) = account_named(&users, username, user.role == ROLE_ADMIN) else {
            tracing::info!("no Jellyfin account to link at single sign-on");
            return Ok(());
        };
        if let Some(binding) = self
            .users
            .get_provider(PROVIDER_JELLYFIN, &found.id)
            .await?
            && binding.user_id != user.id
        {
            tracing::warn!(
                "the matching Jellyfin account signs in to another account here; not linking it"
            );
            return Ok(());
        }
        let profile = self.idp.session_for(&server, found).await?;
        self.links
            .link_jellyfin(&user.id, &profile)
            .await
            .map_err(FederatedError::StoreUnavailable)
    }
}

/// The one enabled user named `username`, unless they run the Jellyfin
/// server and `admin` is false. A user whose policy the server left out is
/// not taken: what they may do is unknown.
fn account_named<'a>(users: &'a [UserWire], username: &str, admin: bool) -> Option<&'a UserWire> {
    let wanted = username.to_lowercase();
    let mut named = users.iter().filter(|user| {
        user.name
            .as_deref()
            .is_some_and(|name| name.trim().to_lowercase() == wanted)
    });
    let found = named.next()?;
    if named.next().is_some() {
        return None;
    }
    let policy = found.policy.as_ref()?;
    (!policy.is_disabled && (admin || !policy.is_administrator)).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::account_named;
    use crate::federated::jellyfin_models::UserWire;

    fn users() -> Vec<UserWire> {
        serde_json::from_value(serde_json::json!([
            {"Id": "1", "Name": "Jane", "Policy": {"IsAdministrator": false, "IsDisabled": false}},
            {"Id": "2", "Name": "root", "Policy": {"IsAdministrator": true, "IsDisabled": false}},
            {"Id": "3", "Name": "gone", "Policy": {"IsAdministrator": false, "IsDisabled": true}},
            {"Id": "4", "Name": "bare"},
            {"Id": "5", "Name": "twin", "Policy": {"IsAdministrator": false, "IsDisabled": false}},
            {"Id": "6", "Name": "TWIN", "Policy": {"IsAdministrator": false, "IsDisabled": false}},
        ]))
        .expect("users decode")
    }

    #[test]
    fn only_one_enabled_account_with_the_whole_name_is_taken() {
        let users = users();
        let found = |name: &str, admin| account_named(&users, name, admin).map(|u| u.id.as_str());
        assert_eq!(found("jane", false), Some("1"));
        assert_eq!(found("jan", false), None, "part of a name is no match");
        assert_eq!(found("gone", true), None, "a disabled account");
        assert_eq!(found("bare", true), None, "an account of unknown rights");
        assert_eq!(found("twin", true), None, "two accounts share the name");
    }

    #[test]
    fn a_jellyfin_administrator_is_linked_to_an_admin_only() {
        let users = users();
        assert!(account_named(&users, "root", false).is_none());
        assert_eq!(
            account_named(&users, "root", true).map(|u| u.id.as_str()),
            Some("2")
        );
    }
}
