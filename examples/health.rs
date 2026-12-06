//! Asks the Orkosi API whether it is up. This call needs no API key.
//!
//! ```bash
//! cargo run --example health
//! ```

fn main() -> Result<(), orkosi::Error> {
    let client = orkosi::Client::from_env();
    let health = client.meta().health()?;
    println!("{health}");
    Ok(())
}
