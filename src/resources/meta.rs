// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::{Client, Error};
use serde_json::Value;

/// The `meta` area of the API
///
/// Reached with [`Client::meta`].
#[derive(Clone, Copy, Debug)]
pub struct Meta<'a> {
    pub(super) client: &'a Client,
}

impl Meta<'_> {
    /// This document
    ///
    /// `GET /openapi.json`
    pub fn openapi(&self) -> Result<Value, Error> {
        Client::request_without_key(self.client, "GET", "/openapi.json", &Value::Null, None)
    }

    /// API health
    ///
    /// `GET /health`
    pub fn health(&self) -> Result<Value, Error> {
        Client::request_without_key(self.client, "GET", "/health", &Value::Null, None)
    }
}
