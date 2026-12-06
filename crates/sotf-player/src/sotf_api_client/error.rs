#[derive(Debug, thiserror::Error)]
pub enum SotfApiClientError {
    #[error("invalid SOTF API client configuration: {0}")]
    InvalidConfig(String),
    #[error("SOTF API request failed: {0}")]
    Request(reqwest::Error),
    #[error(
        "server certificate is not trusted; run `player-cli trust-server <HTTPS URL>` and verify the fingerprint"
    )]
    UnknownCertificate,
    #[error(
        "server certificate changed; run `player-cli trust-server <HTTPS URL>` and verify the replacement"
    )]
    ChangedCertificate,
    #[error("SOTF API returned HTTP {status}: {message}")]
    Api { status: u16, message: String },
    #[error("SOTF API returned invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl From<reqwest::Error> for SotfApiClientError {
    fn from(error: reqwest::Error) -> Self {
        let mut cause: Option<&(dyn std::error::Error + 'static)> = Some(&error);
        while let Some(current) = cause {
            let message = current.to_string();
            if message.contains(sotf_tls::client::TOFU_UNKNOWN_PREFIX) {
                return Self::UnknownCertificate;
            }
            if message.contains(sotf_tls::client::TOFU_CHANGED_PREFIX) {
                return Self::ChangedCertificate;
            }
            cause = current.source();
        }
        Self::Request(error)
    }
}
