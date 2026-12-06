// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The `protocols` area of the API
///
/// Reached with [`Client::protocols`].
#[derive(Clone, Copy, Debug)]
pub struct Protocols<'a> {
    pub(super) client: &'a Client,
}

impl Protocols<'_> {
    /// List protocols
    ///
    /// `GET /protocols`
    ///
    /// Query: `limit`, `offset`
    pub fn list_protocols(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/protocols", query, None)
    }

    /// Create a protocol
    ///
    /// `POST /protocols`
    pub fn create_protocol(&self, body: &Value) -> Result<Value, Error> {
        Client::request(self.client, "POST", "/protocols", &Value::Null, Some(body))
    }

    /// Get a protocol
    ///
    /// `GET /protocols/{id}`
    pub fn get_protocol(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/protocols/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Run a protocol
    ///
    /// `POST /protocols/{id}/run`
    pub fn run_protocol(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/protocols/{}/run", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }
}
