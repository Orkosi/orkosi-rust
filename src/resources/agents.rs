// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The `agents` area of the API
///
/// Reached with [`Client::agents`].
#[derive(Clone, Copy, Debug)]
pub struct Agents<'a> {
    pub(super) client: &'a Client,
}

impl Agents<'_> {
    /// List agents
    ///
    /// `GET /agents`
    ///
    /// Query: `limit`, `offset`
    pub fn list_agents(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/agents", query, None)
    }

    /// Create a agent
    ///
    /// `POST /agents`
    pub fn create_agent(&self, body: &Value) -> Result<Value, Error> {
        Client::request(self.client, "POST", "/agents", &Value::Null, Some(body))
    }

    /// Get a agent
    ///
    /// `GET /agents/{id}`
    pub fn get_agent(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/agents/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Update a agent
    ///
    /// `PATCH /agents/{id}`
    pub fn update_agent(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/agents/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Archive a agent
    ///
    /// `DELETE /agents/{id}`
    pub fn delete_agent(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/agents/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }
}
