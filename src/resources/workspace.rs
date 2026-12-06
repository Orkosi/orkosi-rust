// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The actions of the Orkosi assistant, for an assistant you bring
///
/// Reached with [`Client::workspace`].
#[derive(Clone, Copy, Debug)]
pub struct Workspace<'a> {
    pub(super) client: &'a Client,
}

impl Workspace<'_> {
    /// The actions of the Orkosi assistant this key can run
    ///
    /// `GET /actions`
    pub fn list_actions(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/actions", &Value::Null, None)
    }

    /// Run one action of the Orkosi assistant for the workspace
    ///
    /// `POST /actions/{name}`
    pub fn run_action(&self, name: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/actions/{}", encode(name));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }

    /// Send the answer of the person to a proposed change
    ///
    /// `POST /confirmations/{id}`
    pub fn decide_confirmation(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/confirmations/{}", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }
}
