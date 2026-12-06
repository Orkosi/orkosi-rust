// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// Ads: campaigns, ad sets, ads and creatives, put live on Meta
///
/// Reached with [`Client::ads`].
#[derive(Clone, Copy, Debug)]
pub struct Ads<'a> {
    pub(super) client: &'a Client,
}

impl Ads<'_> {
    /// The ad accounts a campaign can run on
    ///
    /// `GET /ads/accounts`
    pub fn list_ad_accounts(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/ads/accounts", &Value::Null, None)
    }

    /// The objectives a campaign can have
    ///
    /// `GET /ads/objectives`
    pub fn list_ad_objectives(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/ads/objectives", &Value::Null, None)
    }

    /// Find interests or places to target
    ///
    /// `GET /ads/targeting/search`
    ///
    /// Query: `q`, `type`, `country`, `limit`
    pub fn search_ad_targeting(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/ads/targeting/search", query, None)
    }

    /// The campaigns of the workspace, newest first
    ///
    /// `GET /ads/campaigns`
    ///
    /// Query: `limit`, `offset`, `status`, `product`, `provider`
    pub fn list_ad_campaigns(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/ads/campaigns", query, None)
    }

    /// Create a campaign as a draft
    ///
    /// `POST /ads/campaigns`
    pub fn create_ad_campaign(&self, body: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "POST",
            "/ads/campaigns",
            &Value::Null,
            Some(body),
        )
    }

    /// One campaign with its ad sets and ads
    ///
    /// `GET /ads/campaigns/{id}`
    pub fn get_ad_campaign(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Change a campaign
    ///
    /// `PATCH /ads/campaigns/{id}`
    pub fn update_ad_campaign(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Remove a campaign
    ///
    /// `DELETE /ads/campaigns/{id}`
    pub fn delete_ad_campaign(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }

    /// Put a campaign live on Meta: real spend starts
    ///
    /// `POST /ads/campaigns/{id}/publish`
    pub fn publish_ad_campaign(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/publish", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }

    /// Pause a live campaign: the spend stops
    ///
    /// `POST /ads/campaigns/{id}/pause`
    pub fn pause_ad_campaign(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/pause", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, None)
    }

    /// Resume a paused campaign: the spend starts again
    ///
    /// `POST /ads/campaigns/{id}/resume`
    pub fn resume_ad_campaign(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/resume", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }

    /// Impressions, reach, clicks, conversions and spend of a campaign
    ///
    /// `GET /ads/campaigns/{id}/metrics`
    ///
    /// Query: `from`, `to`, `granularity`
    pub fn get_ad_campaign_metrics(&self, id: impl Display, query: &Value) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/metrics", encode(id));
        Client::request(self.client, "GET", &path, query, None)
    }

    /// The ad sets of a campaign
    ///
    /// `GET /ads/campaigns/{id}/adsets`
    pub fn list_ad_sets(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/adsets", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Add an ad set: an audience and its budget
    ///
    /// `POST /ads/campaigns/{id}/adsets`
    pub fn create_ad_set(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/adsets", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }

    /// Change an ad set
    ///
    /// `PATCH /ads/campaigns/{id}/adsets/{setId}`
    pub fn update_ad_set(
        &self,
        id: impl Display,
        set_id: impl Display,
        body: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/adsets/{}", encode(id), encode(set_id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Remove an ad set
    ///
    /// `DELETE /ads/campaigns/{id}/adsets/{setId}`
    pub fn delete_ad_set(&self, id: impl Display, set_id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/adsets/{}", encode(id), encode(set_id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }

    /// The ads of a campaign
    ///
    /// `GET /ads/campaigns/{id}/ads`
    pub fn list_ads(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/ads", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Add an ad: a creative shown to an ad set
    ///
    /// `POST /ads/campaigns/{id}/ads`
    pub fn create_ad(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/ads", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }

    /// Change an ad
    ///
    /// `PATCH /ads/campaigns/{id}/ads/{adId}`
    pub fn update_ad(
        &self,
        id: impl Display,
        ad_id: impl Display,
        body: &Value,
    ) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/ads/{}", encode(id), encode(ad_id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Remove an ad
    ///
    /// `DELETE /ads/campaigns/{id}/ads/{adId}`
    pub fn delete_ad(&self, id: impl Display, ad_id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/campaigns/{}/ads/{}", encode(id), encode(ad_id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }

    /// The creatives of the workspace: the text and picture of an ad
    ///
    /// `GET /ads/creatives`
    ///
    /// Query: `limit`, `offset`, `product`, `status`
    pub fn list_ad_creatives(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/ads/creatives", query, None)
    }

    /// Add a creative from text and a picture or video you already have
    ///
    /// `POST /ads/creatives`
    pub fn create_ad_creative(&self, body: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "POST",
            "/ads/creatives",
            &Value::Null,
            Some(body),
        )
    }

    /// One creative
    ///
    /// `GET /ads/creatives/{id}`
    pub fn get_ad_creative(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/creatives/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Change a creative
    ///
    /// `PATCH /ads/creatives/{id}`
    pub fn update_ad_creative(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/ads/creatives/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Remove a creative
    ///
    /// `DELETE /ads/creatives/{id}`
    pub fn delete_ad_creative(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/ads/creatives/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }

    /// Every campaign added up: totals, the daily series and the campaigns
    ///
    /// `GET /ads/metrics/overview`
    ///
    /// Query: `from`, `to`, `product`
    pub fn get_ads_overview(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/ads/metrics/overview", query, None)
    }

    /// Pacing per campaign: budget, spent, share of the cap, projected spend and alerts
    ///
    /// `GET /ads/budget`
    ///
    /// Query: `from`, `to`, `product`
    pub fn get_ads_budget(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/ads/budget", query, None)
    }
}
