//! The official Rust library for the [Orkosi](https://orkosi.com) API: create products, run
//! tasks, publish to social networks, manage ads and read analytics from your own code or from
//! an agent you run.
//!
//! The client is blocking: no async runtime is needed. Every route of the public API is a
//! method, grouped by area ([`Client::products`], [`Client::tasks`], [`Client::social`] and
//! more); the arguments are the values of the route in order, then `body` (the JSON to send)
//! when the route takes one, then `query` (the query parameters) when it has any. Every method
//! returns the parsed JSON answer as a [`serde_json::Value`], or an [`Error`].
//!
//! ```no_run
//! use orkosi::Client;
//! use serde_json::json;
//!
//! let client = Client::from_env(); // reads ORKOSI_API_KEY
//!
//! let me = client.account().me()?;
//! println!("{}", me["data"]);
//!
//! let products = client.products().list_products(&json!({ "limit": 10 }))?;
//! let task = client.tasks().create_task(&json!({
//!     "product_id": products["data"][0]["id"],
//!     "title": "Add a pricing page with three plans",
//! }))?;
//! println!("{} {}", task["data"]["id"], task["data"]["status"]);
//! # Ok::<(), orkosi::Error>(())
//! ```
//!
//! A call that fails returns one [`Error`] type, with the HTTP status, the stable code of the
//! API, the message, the answer and the request id; when no answer arrived the status is 0 and
//! [`Error::is_connection`] is true.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod client;
mod error;
pub mod resources;
mod transport;
mod version;

pub use client::{Client, ClientBuilder};
pub use error::Error;
pub use transport::{HttpRequest, HttpResponse, Transport, TransportError};
pub use version::{API_VERSION, VERSION};
