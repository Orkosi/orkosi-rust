//! The client: its settings, the one call every method goes through, and the retries.

use crate::error::Error;
use crate::transport::{HttpRequest, HttpResponse, Transport, UreqTransport};
use crate::version::VERSION;
use serde_json::Value;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

const DEFAULT_ORIGIN: &str = "https://orkosi.com";
const API_PREFIX: &str = "/api/v1/public";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
const DEFAULT_MAX_RETRIES: u32 = 2;
const FIRST_RETRY_WAIT: Duration = Duration::from_millis(500);
const MAX_RETRY_WAIT: Duration = Duration::from_secs(30);
const NO_API_KEY: &str = "No API key: pass one to Client::new or set ORKOSI_API_KEY. \
    See https://orkosi.com/docs/ai-agents for how to get one.";

type Sleep = Arc<dyn Fn(Duration) + Send + Sync>;

/// The Orkosi API client.
///
/// One accessor per area of the API (`client.products()`, `client.tasks()`, `client.social()`
/// and more), one method per route. Every call blocks until the answer arrived and returns the
/// parsed JSON as the API sent it.
///
/// A client is cheap to clone and can be shared between threads.
///
/// ```no_run
/// use orkosi::Client;
/// use serde_json::json;
///
/// let client = Client::new("ak_...");
/// let products = client.products().list_products(&json!({ "limit": 10 }))?;
/// println!("{}", products["data"]);
/// # Ok::<(), orkosi::Error>(())
/// ```
#[derive(Clone)]
pub struct Client {
    api_key: Option<String>,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    transport: Arc<dyn Transport>,
    sleep: Sleep,
}

impl Client {
    /// A client with this API key and the default settings.
    ///
    /// The server is `ORKOSI_API_URL` when that variable is set, else `https://orkosi.com`.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::builder().api_key(api_key).build()
    }

    /// A client configured from the environment: the key from `ORKOSI_API_KEY`, the server from
    /// `ORKOSI_API_URL`, then `https://orkosi.com`.
    ///
    /// It never fails: without a key the client still makes the calls that need none (signup,
    /// health), and every other call returns an [`Error`] with code `NO_API_KEY`.
    pub fn from_env() -> Self {
        Self::builder().build()
    }

    /// The way to set the server address, the timeout, the number of retries or the transport.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// The address every route is appended to, for example `https://orkosi.com/api/v1/public`.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// How long one attempt may take.
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// How many times a call is repeated after the first attempt.
    pub fn max_retries(&self) -> u32 {
        self.max_retries
    }

    /// One call to the API, with the API key.
    ///
    /// The generated methods use it; it is also the way to reach a route this version of the
    /// library does not name yet.
    ///
    /// - `method`: `GET`, `POST`, `PATCH`, `PUT` or `DELETE`.
    /// - `path`: the route under `/api/v1/public`, for example `/products`.
    /// - `query`: a JSON object, or `Value::Null` for none. A null value is left out, a list of
    ///   scalars repeats the key, a map or a list of maps is sent as one JSON string.
    /// - `body`: the JSON to send. `None` and `Value::Null` send no body.
    ///
    /// Returns the parsed JSON answer, `Value::Null` when the answer has no content.
    pub fn request(
        &self,
        method: &str,
        path: &str,
        query: &Value,
        body: Option<&Value>,
    ) -> Result<Value, Error> {
        self.call(method, path, query, body, true)
    }

    /// The same call for a route that needs no API key (signup, health, the OpenAPI document):
    /// no `Authorization` header is sent, and a client without a key can make it.
    pub fn request_without_key(
        &self,
        method: &str,
        path: &str,
        query: &Value,
        body: Option<&Value>,
    ) -> Result<Value, Error> {
        self.call(method, path, query, body, false)
    }

    fn call(
        &self,
        method: &str,
        path: &str,
        query: &Value,
        body: Option<&Value>,
        auth: bool,
    ) -> Result<Value, Error> {
        let method = method.to_ascii_uppercase();
        let mut headers = vec![
            ("Accept".to_string(), "application/json".to_string()),
            ("User-Agent".to_string(), format!("orkosi-rust/{VERSION}")),
        ];
        if auth {
            let key = self
                .api_key
                .as_deref()
                .ok_or_else(|| Error::refused("NO_API_KEY", NO_API_KEY.to_string()))?;
            headers.push(("Authorization".to_string(), format!("Bearer {key}")));
        }
        let body = body.filter(|json| !json.is_null()).map(Value::to_string);
        if body.is_some() {
            headers.push(("Content-Type".to_string(), "application/json".to_string()));
        }
        let request = HttpRequest {
            url: format!("{}{}{}", self.base_url, path, query_string(query)?),
            method,
            headers,
            body,
            timeout: self.timeout,
        };
        let safe = request.method == "GET";

        let mut attempt = 0;
        loop {
            let last = attempt >= self.max_retries;
            match self.transport.send(&request) {
                Ok(response) => {
                    // "Not processed, try again": the rate limit for any call; a gateway that
                    // did not reach the API only for a read, so a write is never sent twice.
                    let retryable =
                        response.status == 429 || (safe && matches!(response.status, 502..=504));
                    if !retryable || last {
                        return read_answer(response, &request.method, path);
                    }
                    (self.sleep)(retry_wait(Some(&response), attempt));
                }
                Err(cause) => {
                    if !safe || last {
                        let message = format!("{} {path}: {cause}", request.method);
                        return Err(Error::connection(message, cause));
                    }
                    (self.sleep)(retry_wait(None, attempt));
                }
            }
            attempt += 1;
        }
    }
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The key is a secret: say whether there is one, never which.
        f.debug_struct("Client")
            .field("api_key", &self.api_key.as_ref().map(|_| "ak_..."))
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .finish_non_exhaustive()
    }
}

/// The settings of a [`Client`]. Start with [`Client::builder`], finish with
/// [`build`](ClientBuilder::build).
///
/// ```
/// use orkosi::Client;
/// use std::time::Duration;
///
/// let client = Client::builder()
///     .api_key("ak_...")
///     .base_url("https://orkosi.com")
///     .timeout(Duration::from_secs(60))
///     .max_retries(2)
///     .build();
/// assert_eq!(client.base_url(), "https://orkosi.com/api/v1/public");
/// ```
#[derive(Default)]
pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    timeout: Option<Duration>,
    max_retries: Option<u32>,
    transport: Option<Arc<dyn Transport>>,
    sleep: Option<Sleep>,
}

impl ClientBuilder {
    /// The API key (`ak_...`). Default: the environment variable `ORKOSI_API_KEY`.
    ///
    /// An empty key means no key, whatever the environment says: only the calls that need none
    /// are sent.
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// The server address. Default: the environment variable `ORKOSI_API_URL`, then
    /// `https://orkosi.com`.
    ///
    /// It is an origin: `/api/v1/public` is appended unless the address already ends with it.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// How long one attempt may take, from connecting to the last byte of the answer.
    /// Default: 60 seconds.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// How many times a call is repeated after the first attempt. Default: 2.
    ///
    /// A rate limit (429) is repeated for any call. An unreachable gateway (502, 503, 504) or a
    /// network failure is repeated for a read (GET) only, so a write is never sent twice.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = Some(max_retries);
        self
    }

    /// Sends the requests through your own [`Transport`] instead of the built-in HTTP client:
    /// a fake that answers in a test, or a client that goes through your proxy.
    pub fn transport(mut self, transport: impl Transport + 'static) -> Self {
        self.transport = Some(Arc::new(transport));
        self
    }

    /// Replaces the wait between two attempts (default: `std::thread::sleep`), so a test of the
    /// retries does not wait.
    pub fn sleep_with(mut self, sleep: impl Fn(Duration) + Send + Sync + 'static) -> Self {
        self.sleep = Some(Arc::new(sleep));
        self
    }

    /// The client.
    pub fn build(self) -> Client {
        let read_env = |name: &str| std::env::var(name).ok();
        let (api_key, base_url) = settings(self.api_key, self.base_url, read_env);
        Client {
            api_key,
            base_url,
            timeout: self.timeout.unwrap_or(DEFAULT_TIMEOUT),
            max_retries: self.max_retries.unwrap_or(DEFAULT_MAX_RETRIES),
            transport: self
                .transport
                .unwrap_or_else(|| Arc::new(UreqTransport::new())),
            sleep: self.sleep.unwrap_or_else(|| Arc::new(std::thread::sleep)),
        }
    }
}

/// The key and the API address from what the builder was given and what the environment holds.
/// A value that was given wins; an empty one counts as not there.
fn settings(
    api_key: Option<String>,
    base_url: Option<String>,
    env: impl Fn(&str) -> Option<String>,
) -> (Option<String>, String) {
    let filled = |value: Option<String>| {
        value
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
    };
    let api_key = match api_key {
        Some(given) => filled(Some(given)),
        None => filled(env("ORKOSI_API_KEY")),
    };
    let origin = filled(base_url)
        .or_else(|| filled(env("ORKOSI_API_URL")))
        .unwrap_or_else(|| DEFAULT_ORIGIN.to_string());
    (api_key, api_base(&origin))
}

/// The address of the API from a server address: `https://orkosi.com` becomes
/// `https://orkosi.com/api/v1/public`.
fn api_base(origin: &str) -> String {
    let clean = origin.trim_end_matches('/');
    if clean.ends_with(API_PREFIX) {
        clean.to_string()
    } else {
        format!("{clean}{API_PREFIX}")
    }
}

/// A value percent-encoded for one segment of a route or one side of a query pair: everything
/// but letters, digits and `-` `_` `.` `~` is escaped.
pub(crate) fn encode(value: impl fmt::Display) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let text = value.to_string();
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    out
}

/// A string, a number or a boolean as the text a query carries; `None` for anything else.
fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// Query parameters as the API reads them: a null value is left out, a list of scalars repeats
/// the key, anything else (a map, a list of maps) is sent as one JSON string.
fn query_string(query: &Value) -> Result<String, Error> {
    let map = match query {
        Value::Null => return Ok(String::new()),
        Value::Object(map) => map,
        other => {
            let message = format!("The query must be a JSON object or Value::Null, not {other}.");
            return Err(Error::refused("INVALID_QUERY", message));
        }
    };
    let mut pairs = Vec::new();
    for (key, value) in map {
        let texts = match value {
            Value::Null => continue,
            Value::Array(items) => items
                .iter()
                .map(scalar)
                .collect::<Option<Vec<_>>>()
                .unwrap_or_else(|| vec![value.to_string()]),
            other => vec![scalar(other).unwrap_or_else(|| other.to_string())],
        };
        for text in texts {
            pairs.push(format!("{}={}", encode(key), encode(text)));
        }
    }
    if pairs.is_empty() {
        Ok(String::new())
    } else {
        Ok(format!("?{}", pairs.join("&")))
    }
}

/// How long to wait before the next attempt: the `Retry-After` header in seconds when the answer
/// has one, else half a second doubling with each attempt; never more than 30 seconds.
fn retry_wait(response: Option<&HttpResponse>, attempt: u32) -> Duration {
    let seconds = response
        .and_then(|answer| answer.header("retry-after"))
        .and_then(|header| header.trim().parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite());
    match seconds {
        Some(seconds) => Duration::from_secs_f64(seconds.clamp(0.0, MAX_RETRY_WAIT.as_secs_f64())),
        None => FIRST_RETRY_WAIT
            .saturating_mul(2u32.saturating_pow(attempt))
            .min(MAX_RETRY_WAIT),
    }
}

/// The words of a status, for the message of an error whose answer carries none.
fn reason(status: u16) -> &'static str {
    match status {
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "request failed",
    }
}

/// The JSON of an answer, or the error it describes.
///
/// The public API answers `{ error, code }`; a gateway in front of it may answer
/// `{ error: { message, code } }` or plain text.
fn read_answer(response: HttpResponse, method: &str, path: &str) -> Result<Value, Error> {
    let status = response.status;
    let json: Option<Value> = serde_json::from_str(&response.body).ok();
    if (200..300).contains(&status) {
        return Ok(json.unwrap_or(Value::Null));
    }
    let text = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    };
    let field = |name: &str| json.as_ref().and_then(|answer| answer.get(name));
    let nested = |name: &str| field("error").and_then(|error| error.get(name));
    let words = text(nested("message"))
        .or_else(|| text(field("error")))
        .unwrap_or_else(|| reason(status).to_string());
    let code = text(nested("code")).or_else(|| text(field("code")));
    let request_id = response.header("x-request-id").map(str::to_string);
    let message = format!("{method} {path}: {status} {words}");
    let body = match json {
        Some(answer) => answer,
        None if response.body.is_empty() => Value::Null,
        None => Value::String(response.body),
    };
    Err(Error::api(status, code, message, body, request_id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn the_key_and_the_server_default_to_the_environment_then_to_orkosi_com() {
        let none = settings(None, None, env(&[]));
        assert_eq!(none, (None, "https://orkosi.com/api/v1/public".to_string()));

        let both = &[
            ("ORKOSI_API_KEY", "ak_env"),
            ("ORKOSI_API_URL", "http://localhost:3000/"),
        ];
        let from_env = settings(None, None, env(both));
        assert_eq!(from_env.0.as_deref(), Some("ak_env"));
        assert_eq!(from_env.1, "http://localhost:3000/api/v1/public");

        let given = settings(
            Some("ak_given".to_string()),
            Some("https://example.com/api/v1/public/".to_string()),
            env(both),
        );
        assert_eq!(given.0.as_deref(), Some("ak_given"));
        assert_eq!(given.1, "https://example.com/api/v1/public");
    }

    #[test]
    fn an_empty_value_counts_as_not_there() {
        let empty = &[("ORKOSI_API_KEY", " "), ("ORKOSI_API_URL", "")];
        let from_env = settings(None, None, env(empty));
        assert_eq!(
            from_env,
            (None, "https://orkosi.com/api/v1/public".to_string())
        );

        // A key given as empty is a choice to have none: the environment does not fill it in.
        let filled = &[("ORKOSI_API_KEY", "ak_env")];
        assert_eq!(settings(Some(String::new()), None, env(filled)).0, None);
        assert_eq!(
            settings(Some(" ak_x\n".to_string()), None, env(filled))
                .0
                .as_deref(),
            Some("ak_x")
        );
    }

    #[test]
    fn a_value_is_percent_encoded_byte_by_byte() {
        assert_eq!(encode("a/b c"), "a%2Fb%20c");
        assert_eq!(encode("A-z_0.9~"), "A-z_0.9~");
        assert_eq!(encode(42), "42");
        assert_eq!(encode("?&=#+%"), "%3F%26%3D%23%2B%25");
        assert_eq!(encode("é"), "%C3%A9");
    }

    #[test]
    fn the_query_follows_the_three_rules() {
        assert_eq!(query_string(&Value::Null).unwrap(), "");
        assert_eq!(query_string(&json!({})).unwrap(), "");
        assert_eq!(query_string(&json!({ "a": null, "b": [] })).unwrap(), "");
        let query = json!({ "f": [{ "dim": "page" }], "l": 5, "m": { "k": 1.5 }, "on": true, "t": ["a", 2] });
        assert_eq!(
            query_string(&query).unwrap(),
            "?f=%5B%7B%22dim%22%3A%22page%22%7D%5D&l=5&m=%7B%22k%22%3A1.5%7D&on=true&t=a&t=2"
        );
        let refused = query_string(&json!("limit=5")).unwrap_err();
        assert_eq!(refused.code(), Some("INVALID_QUERY"));
    }

    #[test]
    fn the_wait_follows_retry_after_then_doubles_and_never_passes_thirty_seconds() {
        let answer = |header: &str| HttpResponse::new(429, "").with_header("Retry-After", header);
        assert_eq!(retry_wait(Some(&answer("2")), 0), Duration::from_secs(2));
        assert_eq!(
            retry_wait(Some(&answer("0.25")), 0),
            Duration::from_millis(250)
        );
        assert_eq!(retry_wait(Some(&answer("120")), 0), Duration::from_secs(30));
        assert_eq!(retry_wait(Some(&answer("-1")), 0), Duration::ZERO);
        // A date, or anything that is not a number of seconds, falls back to the doubling wait.
        assert_eq!(
            retry_wait(Some(&answer("Wed, 21 Oct 2026 07:28:00 GMT")), 1),
            Duration::from_secs(1)
        );
        assert_eq!(
            retry_wait(Some(&answer("inf")), 0),
            Duration::from_millis(500)
        );
        assert_eq!(retry_wait(None, 0), Duration::from_millis(500));
        assert_eq!(retry_wait(None, 2), Duration::from_secs(2));
        assert_eq!(retry_wait(None, 40), Duration::from_secs(30));
    }
}
