use thiserror::Error;

#[derive(Debug, Error)]
pub enum SlackError {
    #[error("Missing required configuration: {0}")]
    MissingConfig(String),

    #[error("Slack API error: {0}")]
    Api(String),

    #[error("Rate limited, retry after {0} seconds")]
    RateLimited(u64),

    #[error("Timeout waiting for reply after {0} seconds")]
    Timeout(u64),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
