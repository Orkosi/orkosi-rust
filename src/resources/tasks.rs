// Generated from the Orkosi public API by scripts/public-sdk in the Orkosi platform repository. Do not edit.

use crate::client::encode;
use crate::{Client, Error};
use serde_json::Value;
use std::fmt::Display;

/// Work orders on a product; Orkosi builds them
///
/// Reached with [`Client::tasks`].
#[derive(Clone, Copy, Debug)]
pub struct Tasks<'a> {
    pub(super) client: &'a Client,
}

impl Tasks<'_> {
    /// List tasks
    ///
    /// `GET /tasks`
    ///
    /// Query: `limit`, `offset`, `status`, `priority`, `product_id`, `assignee`
    pub fn list_tasks(&self, query: &Value) -> Result<Value, Error> {
        Client::request(self.client, "GET", "/tasks", query, None)
    }

    /// Create a task on a product
    ///
    /// `POST /tasks`
    pub fn create_task(&self, body: &Value) -> Result<Value, Error> {
        Client::request(self.client, "POST", "/tasks", &Value::Null, Some(body))
    }

    /// Get a task
    ///
    /// `GET /tasks/{id}`
    pub fn get_task(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/tasks/{}", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }

    /// Update a task
    ///
    /// `PATCH /tasks/{id}`
    pub fn update_task(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/tasks/{}", encode(id));
        Client::request(self.client, "PATCH", &path, &Value::Null, Some(body))
    }

    /// Cancel a task (status cancelled)
    ///
    /// `DELETE /tasks/{id}`
    pub fn cancel_task(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/tasks/{}", encode(id));
        Client::request(self.client, "DELETE", &path, &Value::Null, None)
    }

    /// Approve, reject or answer a task that waits for the person
    ///
    /// `POST /tasks/{id}/decide`
    pub fn decide_task(&self, id: impl Display, body: &Value) -> Result<Value, Error> {
        let path = format!("/tasks/{}/decide", encode(id));
        Client::request(self.client, "POST", &path, &Value::Null, Some(body))
    }

    /// The task report as Markdown
    ///
    /// `GET /tasks/{id}/report`
    pub fn get_task_report(&self, id: impl Display) -> Result<Value, Error> {
        let path = format!("/tasks/{}/report", encode(id));
        Client::request(self.client, "GET", &path, &Value::Null, None)
    }
}
