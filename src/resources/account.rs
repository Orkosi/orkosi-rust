// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::{Client, Error};
use serde_json::Value;

/// Sign up and identity
///
/// Reached with [`Client::account`].
#[derive(Clone, Copy, Debug)]
pub struct Account<'a> {
    pub(super) client: &'a Client,
}

impl Account<'_> {
    /// Create an account and get an API key
    ///
    /// `POST /signup`
    pub fn signup(&self, body: &Value) -> Result<Value, Error> {
        Client::request_without_key(self.client, "POST", "/signup", &Value::Null, Some(body))
    }

    /// Who am I: workspace, plan, scopes and credit balance
    ///
    /// `GET /me`
    pub fn me(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/me", &Value::Null, None)
    }
}
