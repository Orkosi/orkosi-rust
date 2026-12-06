//! The contract of the client, offline: a fake transport records what it was asked and answers
//! from a queue, and the wait between two attempts is recorded instead of slept.

use orkosi::{Client, ClientBuilder, HttpRequest, HttpResponse, Transport, TransportError};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::error::Error as _;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What the fake gives back for one request: an answer, or the words of a network failure.
type Answer = Result<HttpResponse, &'static str>;

/// A transport that records the requests and answers from a queue; the last answer repeats.
#[derive(Clone)]
struct Fake {
    calls: Arc<Mutex<Vec<HttpRequest>>>,
    answers: Arc<Mutex<VecDeque<Answer>>>,
    waits: Arc<Mutex<Vec<Duration>>>,
}

impl Fake {
    fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
        Self {
            calls: Arc::default(),
            answers: Arc::new(Mutex::new(answers.into_iter().collect())),
            waits: Arc::default(),
        }
    }

    /// A client with a key, the public server, this transport and a recorded wait.
    fn client(&self) -> Client {
        self.builder().build()
    }

    fn builder(&self) -> ClientBuilder {
        let waits = Arc::clone(&self.waits);
        Client::builder()
            .api_key("ak_test")
            .base_url("https://orkosi.com")
            .transport(self.clone())
            .sleep_with(move |wait| waits.lock().unwrap().push(wait))
    }

    fn calls(&self) -> Vec<HttpRequest> {
        self.calls.lock().unwrap().clone()
    }

    fn waits(&self) -> Vec<Duration> {
        self.waits.lock().unwrap().clone()
    }
}

impl Transport for Fake {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        self.calls.lock().unwrap().push(request.clone());
        let mut answers = self.answers.lock().unwrap();
        let next = if answers.len() > 1 {
            answers.pop_front()
        } else {
            answers.front().cloned()
        };
        next.unwrap_or_else(|| Ok(HttpResponse::new(200, r#"{"data":{}}"#)))
            .map_err(TransportError::from)
    }
}

fn answer(status: u16, body: Value) -> Answer {
    Ok(HttpResponse::new(status, body.to_string()))
}

/// The pairs of a query string, decoded, in the order they were sent.
fn query_pairs(url: &str) -> Vec<(String, String)> {
    let Some((_, query)) = url.split_once('?') else {
        return Vec::new();
    };
    query
        .split('&')
        .map(|pair| {
            let (key, value) = pair.split_once('=').expect("key=value");
            (decode(key), decode(value))
        })
        .collect()
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            out.push(u8::from_str_radix(&text[i + 1..i + 3], 16).expect("two hex digits"));
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).expect("UTF-8")
}

#[test]
fn a_call_carries_the_key_the_library_name_and_the_route_under_the_prefix() {
    let fake = Fake::new([answer(200, json!({ "data": { "plan": "free" } }))]);
    let me = fake.client().account().me().unwrap();
    assert_eq!(me, json!({ "data": { "plan": "free" } }));

    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].url, "https://orkosi.com/api/v1/public/me");
    assert_eq!(calls[0].method, "GET");
    assert_eq!(calls[0].header("Authorization"), Some("Bearer ak_test"));
    assert_eq!(calls[0].header("Accept"), Some("application/json"));
    let agent = format!("orkosi-rust/{}", env!("CARGO_PKG_VERSION"));
    assert_eq!(calls[0].header("User-Agent"), Some(agent.as_str()));
    assert_eq!(calls[0].header("Content-Type"), None);
    assert_eq!(calls[0].body, None);
    assert_eq!(calls[0].timeout, Duration::from_secs(60));
}

#[test]
fn path_values_are_encoded_and_the_body_is_json() {
    let fake = Fake::new([]);
    let client = fake.client();
    client
        .products()
        .update_product("a/b c", &json!({ "name": "Shop" }))
        .unwrap();
    client.ads().delete_ad_set(7, "set 1").unwrap();

    let calls = fake.calls();
    assert_eq!(
        calls[0].url,
        "https://orkosi.com/api/v1/public/products/a%2Fb%20c"
    );
    assert_eq!(calls[0].method, "PATCH");
    assert_eq!(calls[0].header("Content-Type"), Some("application/json"));
    let sent: Value = serde_json::from_str(calls[0].body.as_deref().unwrap()).unwrap();
    assert_eq!(sent, json!({ "name": "Shop" }));

    assert_eq!(
        calls[1].url,
        "https://orkosi.com/api/v1/public/ads/campaigns/7/adsets/set%201"
    );
    assert_eq!(calls[1].method, "DELETE");
    assert_eq!(calls[1].body, None);
}

#[test]
fn the_query_follows_the_three_rules() {
    let fake = Fake::new([]);
    let client = fake.client();
    let query = json!({
        "limit": 5,
        "status": null,
        "archived": false,
        "tag": ["a", "b"],
        "filters": [{ "dim": "page" }],
        "range": { "from": "2026-01-01" },
        "q": "a b&c",
    });
    client.products().list_products(&query).unwrap();
    client.products().list_products(&Value::Null).unwrap();
    client
        .bookings()
        .get_booking_appointment("R 1", &json!({ "product_id": 3 }))
        .unwrap();

    let calls = fake.calls();
    let (route, _) = calls[0].url.split_once('?').unwrap();
    assert_eq!(route, "https://orkosi.com/api/v1/public/products");
    let mut pairs = query_pairs(&calls[0].url);
    pairs.sort();
    let text = |key: &str, value: &str| (key.to_string(), value.to_string());
    assert_eq!(
        pairs,
        [
            text("archived", "false"),
            text("filters", r#"[{"dim":"page"}]"#),
            text("limit", "5"),
            text("q", "a b&c"),
            text("range", r#"{"from":"2026-01-01"}"#),
            text("tag", "a"),
            text("tag", "b"),
        ]
    );
    assert!(calls[0].url.contains("q=a%20b%26c"), "{}", calls[0].url);

    assert_eq!(calls[1].url, "https://orkosi.com/api/v1/public/products");
    assert_eq!(
        calls[2].url,
        "https://orkosi.com/api/v1/public/bookings/appointments/R%201?product_id=3"
    );
}

#[test]
fn a_query_that_is_not_an_object_is_refused_before_it_is_sent() {
    let fake = Fake::new([]);
    let err = fake
        .client()
        .products()
        .list_products(&json!("limit=5"))
        .unwrap_err();
    assert_eq!(err.code(), Some("INVALID_QUERY"));
    assert_eq!(err.status(), 0);
    assert!(!err.is_connection());
    assert!(fake.calls().is_empty());
}

#[test]
fn a_null_body_is_not_sent() {
    let fake = Fake::new([]);
    fake.client()
        .protocols()
        .run_protocol(4, &Value::Null)
        .unwrap();
    let calls = fake.calls();
    assert_eq!(calls[0].method, "POST");
    assert_eq!(calls[0].body, None);
    assert_eq!(calls[0].header("Content-Type"), None);
}

#[test]
fn signup_needs_no_key_and_every_other_call_refuses_to_leave_without_one() {
    let fake = Fake::new([answer(201, json!({ "data": { "api_key": "ak_new" } }))]);
    let client = fake.builder().api_key("").build();

    let err = client.account().me().unwrap_err();
    assert_eq!(err.code(), Some("NO_API_KEY"));
    assert_eq!(err.status(), 0);
    assert!(!err.is_connection());
    assert!(err.message().contains("ORKOSI_API_KEY"));
    assert!(fake.calls().is_empty());

    let created = client
        .account()
        .signup(&json!({ "email": "ada@example.com" }))
        .unwrap();
    assert_eq!(created["data"]["api_key"], "ak_new");
    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].url, "https://orkosi.com/api/v1/public/signup");
    assert_eq!(calls[0].header("Authorization"), None);

    // A client that has a key does not show it to a route that needs none.
    fake.client().meta().health().unwrap();
    assert_eq!(fake.calls()[1].header("Authorization"), None);
}

#[test]
fn an_error_answer_carries_the_status_the_code_the_message_the_body_and_the_request_id() {
    let body = json!({ "error": "Product not found", "code": "NOT_FOUND" });
    let not_found = HttpResponse::new(404, body.to_string()).with_header("X-Request-Id", "req_1");
    let fake = Fake::new([Ok(not_found)]);
    let err = fake.client().products().get_product(9).unwrap_err();
    assert_eq!(err.status(), 404);
    assert_eq!(err.code(), Some("NOT_FOUND"));
    assert_eq!(err.request_id(), Some("req_1"));
    assert_eq!(err.body(), &body);
    assert_eq!(err.message(), "GET /products/9: 404 Product not found");
    assert_eq!(err.to_string(), "GET /products/9: 404 Product not found");
    assert!(!err.is_connection());
    assert!(err.source().is_none());
    assert_eq!(fake.calls().len(), 1);
}

#[test]
fn a_nested_error_and_an_answer_that_is_not_json_are_read_too() {
    let nested = json!({ "error": { "message": "Bad title", "code": "VALIDATION_ERROR" } });
    let fake = Fake::new([answer(422, nested.clone())]);
    let err = fake
        .client()
        .tasks()
        .create_task(&json!({ "title": "" }))
        .unwrap_err();
    assert_eq!(err.status(), 422);
    assert_eq!(err.code(), Some("VALIDATION_ERROR"));
    assert_eq!(err.message(), "POST /tasks: 422 Bad title");
    assert_eq!(err.body(), &nested);
    assert_eq!(err.request_id(), None);

    let fake = Fake::new([Ok(HttpResponse::new(500, "<html>boom</html>"))]);
    let err = fake.client().tasks().get_task(1).unwrap_err();
    assert_eq!(err.status(), 500);
    assert_eq!(err.code(), None);
    assert_eq!(err.message(), "GET /tasks/1: 500 Internal Server Error");
    assert_eq!(err.body(), &json!("<html>boom</html>"));

    let fake = Fake::new([Ok(HttpResponse::new(403, ""))]);
    let err = fake.client().tasks().get_task(1).unwrap_err();
    assert_eq!(err.message(), "GET /tasks/1: 403 Forbidden");
    assert_eq!(err.body(), &Value::Null);
}

#[test]
fn a_rate_limit_is_waited_out_and_repeated_for_a_write_up_to_max_retries() {
    let limited = |retry_after: &str| -> Answer {
        let body = json!({ "error": "Slow down", "code": "RATE_LIMITED" }).to_string();
        Ok(HttpResponse::new(429, body).with_header("Retry-After", retry_after))
    };
    let fake = Fake::new([limited("2"), answer(201, json!({ "data": { "id": 1 } }))]);
    let created = fake
        .client()
        .tasks()
        .create_task(&json!({ "title": "x" }))
        .unwrap();
    assert_eq!(created, json!({ "data": { "id": 1 } }));
    assert_eq!(fake.calls().len(), 2);
    assert_eq!(fake.calls()[0], fake.calls()[1]);
    assert_eq!(fake.waits(), [Duration::from_secs(2)]);

    // Always limited: the first attempt and max_retries more, then the error. Retry-After is
    // capped at 30 seconds.
    let fake = Fake::new([limited("120")]);
    let client = fake.builder().max_retries(1).build();
    let err = client
        .tasks()
        .create_task(&json!({ "title": "x" }))
        .unwrap_err();
    assert_eq!(err.status(), 429);
    assert_eq!(err.code(), Some("RATE_LIMITED"));
    assert_eq!(fake.calls().len(), 2);
    assert_eq!(fake.waits(), [Duration::from_secs(30)]);

    // Without the header the wait is half a second, doubling. The default is two retries.
    let fake = Fake::new([answer(429, json!({ "error": "Slow down" }))]);
    let err = fake.client().tasks().cancel_task(5).unwrap_err();
    assert_eq!(err.status(), 429);
    assert_eq!(fake.calls().len(), 3);
    assert_eq!(
        fake.waits(),
        [Duration::from_millis(500), Duration::from_secs(1)]
    );

    let fake = Fake::new([answer(429, json!({}))]);
    let client = fake.builder().max_retries(0).build();
    assert_eq!(client.tasks().get_task(5).unwrap_err().status(), 429);
    assert_eq!(fake.calls().len(), 1);
    assert!(fake.waits().is_empty());
}

#[test]
fn an_unreachable_gateway_is_repeated_for_a_read_and_never_for_a_write() {
    let down = || -> Answer {
        Ok(HttpResponse::new(503, "upstream down").with_header("retry-after", "0"))
    };
    let fake = Fake::new([down(), answer(200, json!({ "data": [] }))]);
    let listed = fake
        .client()
        .products()
        .list_products(&Value::Null)
        .unwrap();
    assert_eq!(listed, json!({ "data": [] }));
    assert_eq!(fake.calls().len(), 2);
    assert_eq!(fake.waits(), [Duration::ZERO]);

    let fake = Fake::new([down()]);
    let err = fake
        .client()
        .products()
        .create_product(&json!({ "name": "x" }))
        .unwrap_err();
    assert_eq!(err.status(), 503);
    assert_eq!(err.body(), &json!("upstream down"));
    assert_eq!(err.message(), "POST /products: 503 Service Unavailable");
    assert_eq!(fake.calls().len(), 1);
    assert!(fake.waits().is_empty());

    for status in [502, 504] {
        let fake = Fake::new([Ok(HttpResponse::new(status, "")), answer(200, json!({}))]);
        fake.client()
            .request("get", "/me", &Value::Null, None)
            .unwrap();
        assert_eq!(fake.calls().len(), 2, "{status}");
        let fake = Fake::new([Ok(HttpResponse::new(status, ""))]);
        let err = fake.client().tasks().cancel_task(1).unwrap_err();
        assert_eq!((err.status(), fake.calls().len()), (status, 1));
    }
}

#[test]
fn a_network_failure_is_a_connection_error_raised_once_for_a_write() {
    let fake = Fake::new([Err("connection refused")]);
    let err = fake
        .client()
        .tasks()
        .create_task(&json!({ "title": "x" }))
        .unwrap_err();
    assert!(err.is_connection());
    assert_eq!(err.status(), 0);
    assert_eq!(err.code(), Some("CONNECTION_ERROR"));
    assert_eq!(err.message(), "POST /tasks: connection refused");
    assert_eq!(err.body(), &Value::Null);
    assert_eq!(err.source().unwrap().to_string(), "connection refused");
    assert_eq!(fake.calls().len(), 1);
    assert!(fake.waits().is_empty());
}

#[test]
fn a_network_failure_is_repeated_for_a_read() {
    let fake = Fake::new([
        Err("timed out"),
        answer(200, json!({ "data": { "id": 2 } })),
    ]);
    let task = fake.client().tasks().get_task(2).unwrap();
    assert_eq!(task["data"]["id"], 2);
    assert_eq!(fake.calls().len(), 2);
    assert_eq!(fake.waits(), [Duration::from_millis(500)]);

    let fake = Fake::new([Err("timed out")]);
    let err = fake.client().tasks().get_task(2).unwrap_err();
    assert!(err.is_connection());
    assert_eq!(fake.calls().len(), 3);
    assert_eq!(fake.waits().len(), 2);
}

#[test]
fn the_server_address_is_an_option_with_or_without_the_prefix_and_an_empty_answer_is_null() {
    let fake = Fake::new([Ok(HttpResponse::new(204, ""))]);
    let local = fake.builder().base_url("http://localhost:3000/").build();
    assert_eq!(local.base_url(), "http://localhost:3000/api/v1/public");
    assert_eq!(local.meta().health().unwrap(), Value::Null);
    assert_eq!(
        fake.calls()[0].url,
        "http://localhost:3000/api/v1/public/health"
    );

    let prefixed = fake
        .builder()
        .base_url("http://localhost:3000/api/v1/public")
        .build();
    let query = json!({ "limit": 1 });
    let answer = prefixed.request("GET", "/products", &query, None).unwrap();
    assert_eq!(answer, Value::Null);
    assert_eq!(
        fake.calls()[1].url,
        "http://localhost:3000/api/v1/public/products?limit=1"
    );
}

#[test]
fn the_timeout_and_the_retries_are_options() {
    let fake = Fake::new([]);
    let client = fake
        .builder()
        .timeout(Duration::from_secs(5))
        .max_retries(4)
        .build();
    assert_eq!(client.timeout(), Duration::from_secs(5));
    assert_eq!(client.max_retries(), 4);
    client.account().me().unwrap();
    assert_eq!(fake.calls()[0].timeout, Duration::from_secs(5));

    let defaults = Client::new("ak_test");
    assert_eq!(defaults.timeout(), Duration::from_secs(60));
    assert_eq!(defaults.max_retries(), 2);
    assert!(!format!("{defaults:?}").contains("ak_test"));
}

#[test]
fn the_generic_call_reaches_a_route_the_library_does_not_name() {
    let fake = Fake::new([answer(200, json!({ "data": { "ok": true } }))]);
    let client = fake.client();
    let body = json!({ "a": 1 });
    let answer = client
        .request("PUT", "/new/route", &json!({ "dry": true }), Some(&body))
        .unwrap();
    assert_eq!(answer["data"]["ok"], true);
    client
        .request_without_key("GET", "/health", &Value::Null, None)
        .unwrap();

    let calls = fake.calls();
    assert_eq!(calls[0].method, "PUT");
    assert_eq!(
        calls[0].url,
        "https://orkosi.com/api/v1/public/new/route?dry=true"
    );
    assert_eq!(calls[0].body.as_deref(), Some(r#"{"a":1}"#));
    assert_eq!(calls[0].header("Authorization"), Some("Bearer ak_test"));
    assert_eq!(calls[1].header("Authorization"), None);
}

#[test]
fn every_area_of_the_api_is_on_the_client_and_the_version_is_the_one_of_the_manifest() {
    let fake = Fake::new([]);
    let client = fake.client();
    client.account().me().unwrap();
    client.products().get_product(1).unwrap();
    client.tasks().get_task(1).unwrap();
    client.agents().list_agents(&Value::Null).unwrap();
    client
        .social()
        .create_social_post(&json!({ "content": "We are live" }))
        .unwrap();
    client.ads().list_ad_campaigns(&Value::Null).unwrap();
    client.billing().get_credits().unwrap();
    client
        .bookings()
        .list_booking_services(&Value::Null)
        .unwrap();
    client.tools().list_free_tools(&Value::Null).unwrap();
    client.meta().openapi().unwrap();
    assert_eq!(fake.calls().len(), 10);
    assert_eq!(
        fake.calls()[4].url,
        "https://orkosi.com/api/v1/public/social/posts"
    );

    assert_eq!(orkosi::VERSION, env!("CARGO_PKG_VERSION"));
    assert_eq!(orkosi::API_VERSION.split('.').count(), 3);

    // A client is shared between threads as it is.
    fn shared<T: Send + Sync + Clone>(_: &T) {}
    shared(&client);
    let handle: orkosi::resources::Products<'_> = client.products();
    shared(&handle);
}
