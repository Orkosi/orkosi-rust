// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// Social publishing: write, schedule and publish posts on the connected accounts
///
/// Reached with [`Client::social`].
#[derive(Clone, Copy, Debug)]
pub struct Social<'a> {
    pub(super) client: &'a Client,
}

impl Social<'_> {
    /// The social accounts connected to the workspace
    ///
    /// `GET /social/accounts`
    pub fn list_social_accounts(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/social/accounts", &Value::Null, None)
    }

    /// Every network a post can go to and what a post may contain on it
    ///
    /// `GET /social/platforms`
    pub fn list_social_platforms(&self) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/social/platforms", &Value::Null, None)
    }

    /// Which networks take a first comment or a thread, and the limits of a thread part
    ///
    /// `GET /social/capabilities`
    pub fn get_social_capabilities(&self) -> Result<Value, Error> {
        Client::request(
            self.client,
            "GET",
            "/social/capabilities",
            &Value::Null,
            None,
        )
    }

    /// The posts of the workspace, newest first
    ///
    /// `GET /social/posts`
    ///
    /// Query: `limit`, `offset`, `status`, `product`, `from`, `to`
    pub fn list_social_posts(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/social/posts", query, None)
    }

    /// Create a post: a draft, a scheduled post, or published now
    ///
    /// `POST /social/posts`
    pub fn create_social_post(&self, body: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "POST",
            "/social/posts",
            &Value::Null,
            Some(body),
        )
    }

    /// One post with its outcome on each network
    ///
    /// `GET /social/posts/{id}`
    pub fn get_social_post(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/social/posts/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Edit or (re)schedule a draft, scheduled or failed post
    ///
    /// `PATCH /social/posts/{id}`
    pub fn update_social_post(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/social/posts/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Remove a post from the workspace
    ///
    /// `DELETE /social/posts/{id}`
    pub fn delete_social_post(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/social/posts/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }

    /// Publish a post now
    ///
    /// `POST /social/posts/{id}/publish`
    pub fn publish_social_post(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/social/posts/{}/publish", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, None)
    }

    /// Cancel a draft, scheduled or failed post
    ///
    /// `POST /social/posts/{id}/cancel`
    pub fn cancel_social_post(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/social/posts/{}/cancel", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, None)
    }

    /// What the networks report for a published post
    ///
    /// `GET /social/posts/{id}/metrics`
    pub fn get_social_post_metrics(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/social/posts/{}/metrics", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Followers and reach per account, and the posts that did best
    ///
    /// `GET /social/analytics`
    ///
    /// Query: `from`, `to`, `account_id`
    pub fn get_social_analytics(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/social/analytics", query, None)
    }

    /// A link the person opens to connect a social account, an ad account or an app
    ///
    /// `POST /connect/handover`
    pub fn create_connect_handover(&self, body: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "POST",
            "/connect/handover",
            &Value::Null,
            Some(body),
        )
    }

    /// The newest connect links of the workspace
    ///
    /// `GET /connect/links`
    ///
    /// Query: `limit`, `offset`
    pub fn list_connect_links(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/connect/links", query, None)
    }

    /// Make a single-use link where one of your users connects a social account
    ///
    /// `POST /connect/links`
    pub fn create_connect_link(&self, body: &Value) -> Result<Value, Error> {
        Client::request(
            self.client,
            "POST",
            "/connect/links",
            &Value::Null,
            Some(body),
        )
    }

    /// One connect link: its state, and the connected account once it completed
    ///
    /// `GET /connect/links/{id}`
    pub fn get_connect_link(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/connect/links/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Revoke a connect link that has not finished
    ///
    /// `DELETE /connect/links/{id}`
    pub fn revoke_connect_link(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/connect/links/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }
}
