# tly-api-client

Async Rust client for the [T.LY API](https://t.ly).

This crate wraps the endpoints documented in the provided OpenAPI file, including:

- short links
- OneLinks
- QR codes
- pixels
- tags
- UTM presets
- click/statistics endpoints

The T.LY OpenAPI spec mixes `application/json` and `text/plain` responses, and some
`text/plain` responses still contain JSON payloads. This client handles that for you
so the high-level methods return Rust types instead of raw strings.

For short-link creation, use `create_short_link` for JSON responses and
`create_short_link_text` when you explicitly set `format = text`.

## Get Access

1. Create a T.LY account at [t.ly/register](https://t.ly/register).
2. After signing in, open [t.ly/settings#/api](https://t.ly/settings#/api).
3. Generate an API token there and use that token with `TlyClient::new("your-api-token")`.

## Install

```toml
[dependencies]
tly-api-client = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick Start

```rust,ignore
use tly_api_client::{CreateShortLinkRequest, TlyClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TlyClient::new("your-api-token")?;

    let short_link = client
        .create_short_link(&CreateShortLinkRequest {
            long_url: "https://example.com".into(),
            description: Some("Docs example".into()),
            ..Default::default()
        })
        .await?;

    println!("Created {}", short_link.short_url);
    Ok(())
}
```

## Publishing

The crate is set up to pass `cargo package`. If you want to publish under a different
crate name, update the `name` field in `Cargo.toml` before running `cargo publish`.
