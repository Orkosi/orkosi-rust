//! The built-in HTTP transport against a server on the loopback interface: what goes on the wire
//! and how an answer is read. Nothing leaves the machine.

use orkosi::{Client, ClientBuilder};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// What the server read from one connection.
struct Received {
    /// `POST /api/v1/public/tasks HTTP/1.1`
    request_line: String,
    /// The headers: the name in lowercase, the value as it was sent.
    headers: Vec<(String, String)>,
    body: String,
}

impl Received {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// A full HTTP/1.1 answer that closes the connection.
fn http(status: &str, headers: &[&str], body: &str) -> String {
    let mut text = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
    for header in headers {
        text.push_str(header);
        text.push_str("\r\n");
    }
    format!("{text}Content-Length: {}\r\n\r\n{body}", body.len())
}

/// A server that answers one connection with `answer`. Returns its address and what it read.
fn serve_once(answer: String) -> (String, JoinHandle<Received>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream);
        let mut lines = Vec::new();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line.trim_end().is_empty() {
                break;
            }
            lines.push(line.trim_end().to_string());
        }
        let request_line = lines.remove(0);
        let headers = lines
            .iter()
            .map(|line| {
                let (name, value) = line.split_once(':').expect("name: value");
                (name.to_ascii_lowercase(), value.trim().to_string())
            })
            .collect();
        let mut received = Received {
            request_line,
            headers,
            body: String::new(),
        };
        let length = received
            .header("content-length")
            .map_or(0, |value| value.parse().unwrap());
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        received.body = String::from_utf8(body).unwrap();
        reader.get_mut().write_all(answer.as_bytes()).unwrap();
        received
    });
    (origin, server)
}

fn client(origin: &str) -> ClientBuilder {
    Client::builder().api_key("ak_test").base_url(origin)
}

#[test]
fn a_write_goes_on_the_wire_with_its_headers_and_its_body() {
    let created = http(
        "201 Created",
        &["Content-Type: application/json"],
        r#"{"data":{"id":7}}"#,
    );
    let (origin, server) = serve_once(created);
    let task = json!({ "title": "Add a pricing page" });
    let answer = client(&origin).build().tasks().create_task(&task).unwrap();
    assert_eq!(answer, json!({ "data": { "id": 7 } }));

    let received = server.join().unwrap();
    assert_eq!(received.request_line, "POST /api/v1/public/tasks HTTP/1.1");
    assert_eq!(received.header("authorization"), Some("Bearer ak_test"));
    assert_eq!(received.header("accept"), Some("application/json"));
    assert_eq!(received.header("content-type"), Some("application/json"));
    let agent = format!("orkosi-rust/{}", orkosi::VERSION);
    assert_eq!(received.header("user-agent"), Some(agent.as_str()));
    let sent: Value = serde_json::from_str(&received.body).unwrap();
    assert_eq!(sent, task);
}

#[test]
fn a_read_carries_its_query_and_no_body_and_an_empty_answer_is_null() {
    let (origin, server) = serve_once(http("204 No Content", &[], ""));
    let query = json!({ "limit": 5, "status": "live now" });
    let client = client(&origin).build();
    assert_eq!(
        client.products().list_products(&query).unwrap(),
        Value::Null
    );

    let received = server.join().unwrap();
    assert_eq!(
        received.request_line,
        "GET /api/v1/public/products?limit=5&status=live%20now HTTP/1.1"
    );
    assert_eq!(received.header("content-type"), None);
    assert_eq!(received.body, "");
}

#[test]
fn a_status_outside_2xx_is_an_answer_to_read_with_its_request_id() {
    let not_found = http(
        "404 Not Found",
        &["Content-Type: application/json", "X-Request-Id: req_9"],
        r#"{"error":"Product not found","code":"NOT_FOUND"}"#,
    );
    let (origin, server) = serve_once(not_found);
    let err = client(&origin)
        .build()
        .products()
        .get_product(9)
        .unwrap_err();
    server.join().unwrap();
    assert_eq!(err.status(), 404);
    assert_eq!(err.code(), Some("NOT_FOUND"));
    assert_eq!(err.request_id(), Some("req_9"));
    assert_eq!(err.message(), "GET /products/9: 404 Product not found");
    assert!(!err.is_connection());
}

#[test]
fn a_server_that_does_not_answer_in_time_is_a_connection_error() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    // Accepts and never answers: it reads until the client gives up and closes. Should the
    // client never give up, it hangs up after five seconds and the test fails on the time.
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let patience = Some(Duration::from_secs(5));
        stream.set_read_timeout(patience).unwrap();
        let mut sink = Vec::new();
        let _ = stream.read_to_end(&mut sink);
    });
    let impatient = client(&origin)
        .timeout(Duration::from_millis(300))
        .max_retries(0)
        .build();
    let started = Instant::now();
    let err = impatient.account().me().unwrap_err();
    assert!(err.is_connection(), "{err}");
    assert_eq!(err.status(), 0);
    assert_eq!(err.code(), Some("CONNECTION_ERROR"));
    assert!(started.elapsed() < Duration::from_secs(3));
    server.join().unwrap();
}

#[test]
fn nothing_listening_is_a_connection_error() {
    // Bind to learn a free port, then close it: nothing answers there.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let nobody = client(&origin).max_retries(0).build();
    let err = nobody
        .tasks()
        .create_task(&json!({ "title": "x" }))
        .unwrap_err();
    assert!(err.is_connection(), "{err}");
    assert!(std::error::Error::source(&err).is_some());
}
