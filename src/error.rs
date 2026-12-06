//! The one error type of the library.

use serde_json::Value;
use std::fmt;

/// What a transport failed with: kept as the [`source`](std::error::Error::source) of the [`Error`].
pub(crate) type Cause = Box<dyn std::error::Error + Send + Sync>;

/// A call that did not succeed.
///
/// One type covers the three ways a call fails, told apart by [`status`](Error::status) and
/// [`code`](Error::code):
///
/// - the API answered with a status outside 2xx: `status` is that status and `code` is the stable
///   code of the API, such as `NOT_FOUND` or `VALIDATION_ERROR`;
/// - no answer arrived (network, timeout): `status` is 0, `code` is `CONNECTION_ERROR` and
///   [`is_connection`](Error::is_connection) is true;
/// - the call was refused before it was sent: `status` is 0 and `code` is `NO_API_KEY` (the call
///   needs a key and the client has none) or `INVALID_QUERY` (the query is not a JSON object).
pub struct Error {
    // Boxed so that a `Result<Value, Error>` stays small on the path where nothing failed.
    details: Box<Details>,
}

#[derive(Debug)]
struct Details {
    status: u16,
    code: Option<String>,
    message: String,
    body: Value,
    request_id: Option<String>,
    source: Option<Cause>,
}

impl Error {
    /// The HTTP status, 0 when no answer arrived or the call was not sent.
    pub fn status(&self) -> u16 {
        self.details.status
    }

    /// The stable machine code of the API, for example `NOT_FOUND` or `VALIDATION_ERROR`.
    pub fn code(&self) -> Option<&str> {
        self.details.code.as_deref()
    }

    /// What happened, in words: `GET /products/999: 404 Product not found`.
    pub fn message(&self) -> &str {
        &self.details.message
    }

    /// The answer as the API sent it: the parsed JSON, a string when the answer was not JSON,
    /// `Value::Null` when there was none.
    pub fn body(&self) -> &Value {
        &self.details.body
    }

    /// The `X-Request-Id` of the answer, to quote when asking for support.
    pub fn request_id(&self) -> Option<&str> {
        self.details.request_id.as_deref()
    }

    /// True when no answer arrived: the network failed or the request ran past its timeout.
    pub fn is_connection(&self) -> bool {
        self.status() == 0 && self.code() == Some(CONNECTION_ERROR)
    }

    /// The API answered with a status outside 2xx.
    pub(crate) fn api(
        status: u16,
        code: Option<String>,
        message: String,
        body: Value,
        request_id: Option<String>,
    ) -> Self {
        let source = None;
        let details = Details {
            status,
            code,
            message,
            body,
            request_id,
            source,
        };
        Self {
            details: Box::new(details),
        }
    }

    /// No answer arrived.
    pub(crate) fn connection(message: String, cause: Cause) -> Self {
        let mut error = Self::refused(CONNECTION_ERROR, message);
        error.details.source = Some(cause);
        error
    }

    /// The call was not sent.
    pub(crate) fn refused(code: &str, message: String) -> Self {
        Self::api(0, Some(code.to_string()), message, Value::Null, None)
    }
}

const CONNECTION_ERROR: &str = "CONNECTION_ERROR";

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let details = &*self.details;
        f.debug_struct("Error")
            .field("status", &details.status)
            .field("code", &details.code)
            .field("message", &details.message)
            .field("request_id", &details.request_id)
            .field("body", &details.body)
            .field("source", &details.source)
            .finish()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.details.message)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.details
            .source
            .as_deref()
            .map(|cause| cause as &(dyn std::error::Error + 'static))
    }
}
