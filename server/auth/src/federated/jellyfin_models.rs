//! Jellyfin wire shapes for sign-in and the admin user import.
//!
//! The user id is required wherever it appears: it is the identity the
//! DroppedNeedle account is bound to.

use serde::Deserialize;

/// `POST /Users/AuthenticateByName` answer.
#[derive(Debug, Clone, Deserialize)]
pub struct AuthenticationResultWire {
    /// The signed-in user.
    #[serde(rename = "User")]
    pub user: UserWire,
    /// User-scoped access token.
    #[serde(rename = "AccessToken")]
    pub access_token: String,
}

/// One Jellyfin user (`AuthenticateByName` and `GET /Users`).
#[derive(Debug, Clone, Deserialize)]
pub struct UserWire {
    /// User id; the provider uid.
    #[serde(rename = "Id")]
    pub id: String,
    /// Display name.
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// Set when the user has an avatar.
    #[serde(rename = "HasPrimaryImage", default)]
    pub has_primary_image: Option<bool>,
    /// Avatar tag; another way servers say an avatar exists.
    #[serde(rename = "PrimaryImageTag", default)]
    pub primary_image_tag: Option<String>,
    /// What the account may do; the admin's user list carries it.
    #[serde(rename = "Policy", default)]
    pub policy: Option<UserPolicyWire>,
}

/// The parts of a Jellyfin user's policy the single sign-on link reads.
#[derive(Debug, Clone, Deserialize)]
pub struct UserPolicyWire {
    /// Whether the account runs the Jellyfin server.
    #[serde(rename = "IsAdministrator")]
    pub is_administrator: bool,
    /// Whether the account is switched off.
    #[serde(rename = "IsDisabled")]
    pub is_disabled: bool,
}

/// A Quick Connect request, as `POST /QuickConnect/Initiate` and
/// `GET /QuickConnect/Connect` answer it. The `Debug` impl redacts the
/// secret, which signs in as whoever approves the code.
#[derive(Clone, Deserialize)]
pub struct QuickConnectWire {
    /// Whether someone approved the code.
    #[serde(rename = "Authenticated", default)]
    pub authenticated: bool,
    /// What the approved request is traded for a token with.
    #[serde(rename = "Secret")]
    pub secret: String,
    /// The code a person types into Jellyfin.
    #[serde(rename = "Code")]
    pub code: String,
}

impl std::fmt::Debug for QuickConnectWire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuickConnectWire")
            .field("authenticated", &self.authenticated)
            .finish_non_exhaustive()
    }
}

impl UserWire {
    /// True when the server says this user has an avatar.
    pub fn has_avatar(&self) -> bool {
        self.has_primary_image == Some(true)
            || self
                .primary_image_tag
                .as_deref()
                .is_some_and(|tag| !tag.is_empty())
    }
}
