// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The `companies` area of the API
///
/// Reached with [`Client::companies`].
#[derive(Clone, Copy, Debug)]
pub struct Companies<'a> {
    pub(super) client: &'a Client,
}

impl Companies<'_> {
    /// List companies
    ///
    /// `GET /companies`
    ///
    /// Query: `limit`, `offset`
    pub fn list_companies(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/companies", query, None)
    }

    /// Create a company
    ///
    /// `POST /companies`
    pub fn create_company(&self, body: &Value) -> Result<Value, Error> {
        Client::request(self.client, "POST", "/companies", &Value::Null, Some(body))
    }

    /// Get a company
    ///
    /// `GET /companies/{id}`
    pub fn get_company(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/companies/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// List members
    ///
    /// `GET /companies/{id}/members`
    pub fn list_company_members(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/companies/{}/members", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Add a member
    ///
    /// `POST /companies/{id}/members`
    pub fn add_company_member(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/companies/{}/members", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }

    /// Remove a member
    ///
    /// `DELETE /companies/{id}/members/{userId}`
    pub fn remove_company_member(
        &self,
        id: impl Display,
        user_id: impl Display,
    ) -> Result<Value, Error> {
        let path = format!("/companies/{}/members/{}", encode(id), encode(user_id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }
}
