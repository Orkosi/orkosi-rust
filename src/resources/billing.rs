// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::{Client, Error};
use serde_json::Value;

/// The `billing` area of the API
///
/// Reached with [`Client::billing`].
#[derive(Clone, Copy, Debug)]
pub struct Billing<'a> {
    pub(super) client: &'a Client,
}

impl Billing<'_> {
    /// Spend summary of the workspace
    ///
    /// `GET /costs`
    pub fn costs(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/costs", &Value::Null, None)
    }

    /// Credit balance of the workspace
    ///
    /// `GET /credits`
    pub fn get_credits(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/credits", &Value::Null, None)
    }

    /// Credit charges of the last days, per task
    ///
    /// `GET /credits/ledger`
    ///
    /// Query: `days`, `limit`
    pub fn get_credits_ledger(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/credits/ledger", query, None)
    }

    /// A payment link for the person: the plan, or a credit pack
    ///
    /// `POST /billing/payment-link`
    pub fn create_payment_link(&self, body: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "POST",
            "/billing/payment-link",
            &Value::Null,
            Some(body),
        )
    }
}
