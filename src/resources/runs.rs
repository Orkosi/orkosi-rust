// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The `runs` area of the API
///
/// Reached with [`Client::runs`].
#[derive(Clone, Copy, Debug)]
pub struct Runs<'a> {
    pub(super) client: &'a Client,
}

impl Runs<'_> {
    /// List agent runs
    ///
    /// `GET /runs`
    ///
    /// Query: `limit`, `offset`
    pub fn list_runs(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/runs", query, None)
    }

    /// Get an agent run
    ///
    /// `GET /runs/{id}`
    pub fn get_run(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/runs/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }
}
