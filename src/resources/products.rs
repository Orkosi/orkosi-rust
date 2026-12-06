// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// The products (apps, sites, SaaS) of the workspace
///
/// Reached with [`Client::products`].
#[derive(Clone, Copy, Debug)]
pub struct Products<'a> {
    pub(super) client: &'a Client,
}

impl Products<'_> {
    /// List products
    ///
    /// `GET /products`
    ///
    /// Query: `limit`, `offset`, `status`
    pub fn list_products(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/products", query, None)
    }

    /// Create a product
    ///
    /// `POST /products`
    pub fn create_product(&self, body: &Value) -> Result<Value, Error> {
        Client::request(self.client, "POST", "/products", &Value::Null, Some(body))
    }

    /// Get a product
    ///
    /// `GET /products/{id}`
    pub fn get_product(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/products/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Rename, describe, pause, resume or archive a product
    ///
    /// `PATCH /products/{id}`
    pub fn update_product(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/products/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Archive a product (nothing is deleted)
    ///
    /// `DELETE /products/{id}`
    pub fn archive_product(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/products/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }

    /// Status of a product: hosting environments, latest builds/deploys and tasks
    ///
    /// `GET /products/{id}/status`
    pub fn get_product_status(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/products/{}/status", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Analytics of a product: visitors, visits, pageviews, bounce rate, visit duration and the chart
    ///
    /// `GET /products/{id}/analytics`
    ///
    /// Query: `period`, `date`, `from`, `to`, `tz`, `interval`, `compare`, `filters`
    pub fn get_product_analytics(&self, id: impl Display, query: &Value) -> Result<Value, Error> {
        let path = format!("/products/{}/analytics", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }

    /// Analytics of a product grouped by one dimension (pages, sources, countries, devices, events…)
    ///
    /// `GET /products/{id}/analytics/breakdown`
    ///
    /// Query: `dimension`, `period`, `date`, `from`, `to`, `tz`, `interval`, `compare`, `filters`, `limit`, `offset`, `search`
    pub fn get_product_analytics_breakdown(
        &self,
        id: impl Display,
        query: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/products/{}/analytics/breakdown", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }

    /// Revenue of a product by source: which channel the visitors, sign-ups, customers and revenue came from
    ///
    /// `GET /products/{id}/revenue-sources`
    ///
    /// Query: `range`, `by`, `model`
    pub fn get_product_revenue_sources(
        &self,
        id: impl Display,
        query: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/products/{}/revenue-sources", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }
}
