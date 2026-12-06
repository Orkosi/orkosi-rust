// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::{Client, Error};
use serde_json::Value;

/// Model Context Protocol transport
///
/// Reached with [`Client::mcp`].
#[derive(Clone, Copy, Debug)]
pub struct Mcp<'a> {
    pub(super) client: &'a Client,
}

impl Mcp<'_> {
    /// Transport note: this server answers POST only (no server-sent events)
    ///
    /// `GET /mcp`
    pub fn mcp_info(&self) -> Result<Value, Error> {
        Client::request_without_key(self.client, "GET", "/mcp", &Value::Null, None)
    }

    /// Model Context Protocol endpoint (Streamable HTTP, stateless)
    ///
    /// `POST /mcp`
    pub fn mcp(&self, body: &Value) -> Result<Value, Error> {
        Client::request(self.client, "POST", "/mcp", &Value::Null, Some(body))
    }
}
