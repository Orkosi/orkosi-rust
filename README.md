# Orkosi Rust library

The official Rust library for the [Orkosi](https://orkosi.com) API. Create products, run tasks, publish to social
networks, manage ads and read analytics from your own code or from an agent you run.

- A blocking client: no async runtime needed. Rust 1.85 or later.
- Two dependencies: `serde_json` for the JSON and `ureq` for HTTP, with TLS by `rustls`.
- Every route of the public API is a method: see the [method reference](API.md).

## Install

The crate is installed from this repository. In your `Cargo.toml`:

```toml
[dependencies]
orkosi = { git = "https://github.com/Orkosi/orkosi-rust" }
serde_json = "1"
```

`serde_json` is there because the arguments and the answers are `serde_json::Value`, and its `json!` macro is the
short way to write them.

## First call

Get an API key ([how](https://orkosi.com/docs/ai-agents)) and keep it in the `ORKOSI_API_KEY` environment variable.

```rust
use orkosi::Client;
use serde_json::json;

fn main() -> Result<(), orkosi::Error> {
    let client = Client::from_env(); // reads ORKOSI_API_KEY

    let me = client.account().me()?;
    println!("{}", me["data"]);

    let products = client.products().list_products(&json!({ "limit": 10 }))?;

    let task = client.tasks().create_task(&json!({
        "product_id": products["data"][0]["id"],
        "title": "Add a pricing page with three plans",
    }))?;
    println!("{} {}", task["data"]["id"], task["data"]["status"]);
    Ok(())
}
```

A key you hold in your own code works the same way:

```rust
let client = orkosi::Client::new("ak_...");
```

## How a method is shaped

One accessor per area of the API (`account()`, `products()`, `tasks()`, `social()`, `ads()`, `billing()`,
`bookings()`, `radar()`, `tools()` and more), one method per route. The arguments are always in the same order:

1. the values of the route, in order (`get_product(id)`, `update_ad_set(id, set_id, body)`): anything that prints, a
   number or a string;
2. `body`, the JSON to send as a `&serde_json::Value`, when the route takes one;
3. `query`, the query parameters as a `&serde_json::Value` object, when the route has any. Pass `&Value::Null` for
   none.

Every method returns `Result<serde_json::Value, orkosi::Error>`: the parsed JSON answer as the API sent it,
`{ data, meta }` for a list, `{ data }` for one item, and `Value::Null` when the answer has no content.

```rust
client.social().create_social_post(&json!({ "content": "We are live", "platforms": ["linkedin"] }))?;
client.products().get_product_analytics(42, &json!({ "period": "30d" }))?;
client.tasks().list_tasks(&Value::Null)?;
```

A route this version does not name yet is one call away:

```rust
client.request("GET", "/products", &json!({ "limit": 1 }), None)?;
```

## Errors

A call that fails returns an `orkosi::Error`. A status outside 2xx carries what the API answered:

```rust
match client.products().get_product(999) {
    Ok(product) => println!("{}", product["data"]),
    Err(err) => {
        err.status(); // 404
        err.code(); // Some("NOT_FOUND"), the stable code of the API
        err.message(); // "GET /products/999: 404 Product not found"
        err.request_id(); // quote it when you ask for support
        err.body(); // the answer as the API sent it
    }
}
```

When no answer arrives (network, timeout) it is the same type with status 0 and the code `CONNECTION_ERROR`, and
`err.is_connection()` is true. A call that needs a key on a client that has none is refused before it is sent, with
the code `NO_API_KEY`. `orkosi::Error` implements `std::error::Error`, so `?` carries it into `anyhow` or a
`Box<dyn Error>`.

## Configuration

```rust
use std::time::Duration;

let client = orkosi::Client::builder()
    .api_key("ak_...") // default: ORKOSI_API_KEY
    .base_url("https://orkosi.com") // default: ORKOSI_API_URL, then https://orkosi.com
    .timeout(Duration::from_secs(60)) // per attempt
    .max_retries(2) // see below
    .build();
```

Retries: a rate limit (429) is waited out and repeated for any call, following the `Retry-After` header. An
unreachable gateway (502, 503, 504) or a network failure is repeated for a read (GET) only, so a write is never
sent twice.

A client is cheap to clone and can be shared between threads. To answer in place of the network in your own tests,
give the builder a `.transport(...)`: any type that implements `orkosi::Transport`, or a closure from an
`HttpRequest` to an `HttpResponse`.

## Other ways to use Orkosi

- From an AI assistant: the [MCP server](https://orkosi.com/build-with) at `https://orkosi.com/api/v1/public/mcp`.
- The API document: [OpenAPI 3.1](https://orkosi.com/api/v1/public/openapi.json).
- Documentation: [orkosi.com/docs](https://orkosi.com/docs).

## Support

Questions and problems: [orkosi.com/support](https://orkosi.com/support). Service state:
[status.orkosi.com](https://status.orkosi.com).

## License

[MIT](LICENSE)
