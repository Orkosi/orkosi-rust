// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// Free utilities that run without credits: SEO, text, data, developer, business
///
/// Reached with [`Client::tools`].
#[derive(Clone, Copy, Debug)]
pub struct Tools<'a> {
    pub(super) client: &'a Client,
}

impl Tools<'_> {
    /// The free tools an agent can run, with their input schema
    ///
    /// `GET /tools`
    ///
    /// Query: `lang`
    pub fn list_free_tools(&self, query: &Value) -> Result<Value, Error> {
        Client::request_without_key(self.client, "GET", "/tools", query, None)
    }

    /// Run one free tool
    ///
    /// `POST /tools/{slug}/run`
    ///
    /// Query: `lang`
    pub fn run_free_tool(
        &self,
        slug: impl Display,
        body: &Value,
        query: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/tools/{}/run", encode(slug));
        Client::request(self.client, "POST", &path, query, Some(body))
    }
}
