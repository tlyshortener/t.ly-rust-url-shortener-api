use reqwest::StatusCode;
use thiserror::Error;

/// Result type used throughout this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by the T.LY API client.
#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid base URL: {0}")]
    InvalidBaseUrl(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("T.LY API returned {status}: {body}")]
    Api { status: StatusCode, body: String },
    #[error("failed to parse response body as JSON: {source}; body preview: {body}")]
    InvalidJsonBody {
        body: String,
        source: serde_json::Error,
    },
    #[error("unexpected response body: {0}")]
    InvalidResponse(String),
}
