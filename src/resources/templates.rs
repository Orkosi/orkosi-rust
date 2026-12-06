// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The `templates` area of the API
///
/// Reached with [`Client::templates`].
#[derive(Clone, Copy, Debug)]
pub struct Templates<'a> {
    pub(super) client: &'a Client,
}

impl Templates<'_> {
    /// List templates
    ///
    /// `GET /templates`
    ///
    /// Query: `limit`, `offset`
    pub fn list_templates(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/templates", query, None)
    }

    /// Create a template
    ///
    /// `POST /templates`
    pub fn create_template(&self, body: &Value) -> Result<Value, Error> {
        Client::request(self.client, "POST", "/templates", &Value::Null, Some(body))
    }

    /// Get a template
    ///
    /// `GET /templates/{id}`
    pub fn get_template(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/templates/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Update a template
    ///
    /// `PATCH /templates/{id}`
    pub fn update_template(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/templates/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Archive a template
    ///
    /// `DELETE /templates/{id}`
    pub fn delete_template(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/templates/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }
}
