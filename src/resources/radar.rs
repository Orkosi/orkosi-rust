// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// Brand radar: what is said about a business on the web, Reddit, X and elsewhere, which mentions are harmful, and who is behind each website
///
/// Reached with [`Client::radar`].
#[derive(Clone, Copy, Debug)]
pub struct Radar<'a> {
    pub(super) client: &'a Client,
}

impl Radar<'_> {
    /// The brand radar of one product
    ///
    /// `GET /radar`
    ///
    /// Query: `product_slug`
    pub fn get_brand_radar(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/radar", query, None)
    }

    /// Set the brand radar up for a product, or change what it watches
    ///
    /// `PUT /radar/monitor`
    pub fn save_brand_radar_monitor(&self, body: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "PUT",
            "/radar/monitor",
            &Value::Null,
            Some(body),
        )
    }

    /// Every monitor of the workspace
    ///
    /// `GET /radar/monitors`
    pub fn list_brand_radar_monitors(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/radar/monitors", &Value::Null, None)
    }

    /// One monitor: figures, last scans, the watched website
    ///
    /// `GET /radar/monitors/{id}`
    pub fn get_brand_radar_monitor(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/radar/monitors/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// The last scans of a monitor
    ///
    /// `GET /radar/monitors/{id}/scans`
    pub fn list_brand_radar_scans(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/radar/monitors/{}/scans", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Start a scan now
    ///
    /// `POST /radar/monitors/{id}/scans`
    pub fn start_brand_radar_scan(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/radar/monitors/{}/scans", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, None)
    }

    /// The mentions a monitor holds
    ///
    /// `GET /radar/monitors/{id}/mentions`
    ///
    /// Query: `source`, `sentiment`, `harmful`, `status`, `q`, `limit`, `offset`
    pub fn list_brand_radar_mentions(
        &self,
        id: impl Display,
        query: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/radar/monitors/{}/mentions", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }

    /// What the watched website shows to the outside
    ///
    /// `GET /radar/monitors/{id}/site`
    ///
    /// Query: `fresh`
    pub fn get_brand_radar_own_site(
        &self,
        id: impl Display,
        query: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/radar/monitors/{}/site", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }

    /// One mention with what is known about its website
    ///
    /// `GET /radar/mentions/{id}`
    ///
    /// Query: `fresh`
    pub fn get_brand_radar_mention(&self, id: impl Display, query: &Value) -> Result<Value, Error> {
        let path = format!("/radar/mentions/{}", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }

    /// Mark a mention reviewed, dismissed or new again
    ///
    /// `PATCH /radar/mentions/{id}`
    pub fn update_brand_radar_mention(
        &self,
        id: impl Display,
        body: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/radar/mentions/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Hand a mention to the product’s agents as a task
    ///
    /// `POST /radar/mentions/{id}/task`
    pub fn create_brand_radar_mention_task(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/radar/mentions/{}/task", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, None)
    }
}
