//! The HTTP call behind a trait, so a test (yours or the library's) can answer in its place.

use std::io::Read;
use std::time::Duration;
use ureq::http;
use ureq::RequestExt;

/// One HTTP request, ready to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRequest {
    /// `GET`, `POST`, `PATCH`, `PUT` or `DELETE`.
    pub method: String,
    /// The full address, query string included.
    pub url: String,
    /// The headers, in the order they were set.
    pub headers: Vec<(String, String)>,
    /// The JSON body, already serialised, when the call sends one.
    pub body: Option<String>,
    /// How long this attempt may take, from connecting to the last byte of the answer.
    pub timeout: Duration,
}

impl HttpRequest {
    /// The value of a header, whatever the case of its name.
    pub fn header(&self, name: &str) -> Option<&str> {
        find(&self.headers, name)
    }
}

/// One HTTP answer, whatever its status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    /// The HTTP status.
    pub status: u16,
    /// The headers of the answer.
    pub headers: Vec<(String, String)>,
    /// The body as text, empty when the answer has none.
    pub body: String,
}

impl HttpResponse {
    /// An answer with a status and a body, and no headers.
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    /// The same answer with one more header.
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// The value of a header, whatever the case of its name.
    pub fn header(&self, name: &str) -> Option<&str> {
        find(&self.headers, name)
    }
}

fn find<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

/// What a transport fails with when no answer arrived.
pub type TransportError = Box<dyn std::error::Error + Send + Sync>;

/// Sends one request and returns the answer.
///
/// An answer with any status, 404 and 503 included, is `Ok`: the client reads the status. `Err` is
/// for a request that got no answer at all (connection refused, DNS, TLS, timeout). The client
/// decides about retries; a transport sends once.
///
/// A closure of the same shape is a transport, which is all a test needs:
///
/// ```
/// use orkosi::{Client, HttpRequest, HttpResponse, TransportError};
///
/// let client = Client::builder()
///     .api_key("ak_test")
///     .transport(|_: &HttpRequest| -> Result<HttpResponse, TransportError> {
///         Ok(HttpResponse::new(200, r#"{"data":{"plan":"free"}}"#))
///     })
///     .build();
/// assert_eq!(client.account().me().unwrap()["data"]["plan"], "free");
/// ```
pub trait Transport: Send + Sync {
    /// Sends the request once.
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError>;
}

impl<F> Transport for F
where
    F: Fn(&HttpRequest) -> Result<HttpResponse, TransportError> + Send + Sync,
{
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        self(request)
    }
}

/// The transport a client uses unless it is given another: `ureq`, with TLS by `rustls`.
pub(crate) struct UreqTransport {
    agent: ureq::Agent,
}

impl UreqTransport {
    pub(crate) fn new() -> Self {
        // A status outside 2xx is an answer to read, not a failure of the transport.
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build();
        Self {
            agent: config.new_agent(),
        }
    }

    fn run<B: ureq::AsSendBody>(
        &self,
        request: http::Request<B>,
        timeout: Duration,
    ) -> Result<http::Response<ureq::Body>, ureq::Error> {
        request
            .with_agent(&self.agent)
            .configure()
            .timeout_global(Some(timeout))
            .run()
    }
}

impl Transport for UreqTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        let mut builder = http::Request::builder()
            .method(request.method.as_str())
            .uri(request.url.as_str());
        for (name, value) in &request.headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        let mut response = match &request.body {
            Some(body) => self.run(builder.body(body.as_str())?, request.timeout)?,
            None => self.run(builder.body(())?, request.timeout)?,
        };
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                let value = String::from_utf8_lossy(value.as_bytes()).into_owned();
                (name.as_str().to_string(), value)
            })
            .collect();
        let mut bytes = Vec::new();
        response.body_mut().as_reader().read_to_end(&mut bytes)?;
        let body = String::from_utf8_lossy(&bytes).into_owned();
        Ok(HttpResponse {
            status,
            headers,
            body,
        })
    }
}
