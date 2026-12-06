#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteServerProbeStatus {
    Testing,
    AwaitingCertificateApproval(String),
    Reachable {
        friendly_name: String,
        version: String,
        auth_required: bool,
        api_version: u32,
        media_range: bool,
        events: bool,
    },
    Failed(String),
}

impl RemoteServerProbeStatus {
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Testing => "testing".to_string(),
            Self::AwaitingCertificateApproval(fingerprint) => {
                let mut grouped = String::with_capacity(fingerprint.len() + 3);
                for (index, character) in fingerprint.chars().enumerate() {
                    if index > 0 && index % 24 == 0 {
                        grouped.push(' ');
                    }
                    grouped.push(character);
                }
                format!("Verify this SHA-256 fingerprint with the server, then approve: {grouped}")
            }
            Self::Reachable {
                version,
                auth_required,
                media_range,
                events,
                ..
            } => {
                let media = if *media_range { "media" } else { "no media" };
                let live = if *events { "events" } else { "polling" };
                if *auth_required {
                    format!("reachable, auth required ({version}, {media}, {live})")
                } else {
                    format!("reachable ({version}, {media}, {live})")
                }
            }
            Self::Failed(err) => format!("failed: {err}"),
        }
    }
}
