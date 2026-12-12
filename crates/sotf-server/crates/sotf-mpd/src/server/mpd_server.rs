use super::line_read::handle_session;
use super::misc::wait_for_cancel;
use super::mpd_server_config::MpdServerConfig;
use super::types::MpdAuthMode;
use crate::handler::PlayerAdapter;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

/// Maximum number of concurrent MPD client sessions accepted by the server.
const MAX_CONCURRENT_CONNECTIONS: usize = 64;

#[cfg(feature = "tls")]
pub(super) fn trusted_peer(
    certificates: Option<&[tokio_rustls::rustls::pki_types::CertificateDer<'_>]>,
    trusted: &std::sync::Mutex<std::collections::HashSet<String>>,
) -> bool {
    let Some(leaf) = certificates.and_then(|chain| chain.first()) else {
        return false;
    };
    let fingerprint = sotf_tls::cert_gen::fingerprint(leaf);
    trusted.lock().is_ok_and(|pins| pins.contains(&fingerprint))
}

/// The MPD protocol server.
pub struct MpdServer {
    pub(super) config: MpdServerConfig,
    pub(super) adapter: Arc<dyn PlayerAdapter>,
    #[cfg(feature = "tls")]
    pub(super) tls_acceptor: Option<tokio_rustls::TlsAcceptor>,
}

impl std::fmt::Debug for MpdServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MpdServer")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl MpdServer {
    #[must_use]
    pub fn new(adapter: Arc<dyn PlayerAdapter>) -> Self {
        Self {
            config: MpdServerConfig::default(),
            adapter,
            #[cfg(feature = "tls")]
            tls_acceptor: None,
        }
    }

    #[must_use]
    pub fn with_config(config: MpdServerConfig, adapter: Arc<dyn PlayerAdapter>) -> Self {
        Self {
            config,
            adapter,
            #[cfg(feature = "tls")]
            tls_acceptor: None,
        }
    }

    /// Set the TLS acceptor for encrypted connections.
    ///
    /// When set and `config.tls_enabled` is true, all connections are TLS-wrapped.
    #[cfg(feature = "tls")]
    pub fn set_tls_acceptor(&mut self, acceptor: tokio_rustls::TlsAcceptor) {
        self.tls_acceptor = Some(acceptor);
    }

    fn validate_startup_config(&self, addr: &str) -> Result<(), String> {
        if self.config.auth_mode == MpdAuthMode::Certificate && !self.config.tls_enabled {
            return Err("MPD certificate authentication requires TLS".into());
        }
        if self.config.auth_mode == MpdAuthMode::Password
            && self.config.password.as_deref().is_none_or(str::is_empty)
        {
            return Err("MPD password authentication requires a non-empty password".into());
        }
        #[cfg(not(feature = "tls"))]
        if self.config.tls_enabled {
            return Err("MPD TLS is enabled but the tls feature is not compiled".into());
        }

        // Refuse to start in a misconfigured TLS state: if the integrator asked
        // for TLS (`tls_enabled = true`) but never installed an acceptor, every
        // connection would silently fall through to plaintext while the
        // surrounding configuration suggests otherwise. That is the worst
        // failure mode for a network-facing service, so bail out instead of
        // silently accepting cleartext on `0.0.0.0:6600`.
        #[cfg(feature = "tls")]
        if self.config.tls_enabled && self.tls_acceptor.is_none() {
            return Err(format!(
                "MPD configured with tls_enabled=true but no TLS acceptor installed; \
                 refusing to bind {addr} to avoid silently accepting plaintext. \
                 Call MpdServer::set_tls_acceptor() before run(), or set tls_enabled=false."
            ));
        }
        #[cfg(not(feature = "tls"))]
        let _ = addr;

        Ok(())
    }

    /// Start the MPD server. This runs until the cancellation token is triggered.
    ///
    /// # Errors
    /// Returns an error if the server cannot bind to the configured address.
    pub async fn run(&self, cancel: tokio::sync::watch::Receiver<bool>) -> Result<(), String> {
        let addr = format!("{}:{}", self.config.bind_address, self.config.port);
        self.validate_startup_config(&addr)?;

        let listener = TcpListener::bind(&addr)
            .await
            .map_err(|e| format!("Failed to bind to {addr}: {e}"))?;

        let tls_mode = self.tls_mode_label();
        log::info!("[MPD] Listening on {addr} ({tls_mode})");
        let connection_limit = Arc::new(Semaphore::new(MAX_CONCURRENT_CONNECTIONS));

        loop {
            tokio::select! {
                accept_result = listener.accept() => {
                    match accept_result {
                        Ok((stream, peer)) => {
                            let Ok(permit) = Arc::clone(&connection_limit).try_acquire_owned() else {
                                log::warn!(
                                    "[MPD] Rejecting connection from {peer}: concurrent connection limit ({MAX_CONCURRENT_CONNECTIONS}) reached"
                                );
                                drop(stream);
                                continue;
                            };
                            log::debug!("[MPD] New connection from {peer}");
                            let adapter = Arc::clone(&self.adapter);
                            let cancel = cancel.clone();
                            let password = if self.config.auth_mode == MpdAuthMode::Certificate {
                                None
                            } else {
                                self.config.password.clone()
                            };

                            #[cfg(feature = "tls")]
                            let required_client_pins = (self.config.auth_mode == MpdAuthMode::Certificate)
                                .then(|| Arc::clone(&self.config.trusted_client_fingerprints));
                            #[cfg(feature = "tls")]
                            let tls_acceptor = if self.config.tls_enabled {
                                self.tls_acceptor.clone()
                            } else {
                                None
                            };

                            tokio::spawn(async move {
                                let _permit = permit;
                                let result = {
                                    #[cfg(feature = "tls")]
                                    {
                                        if let Some(acceptor) = tls_acceptor {
                                            match sotf_tls::tls_accept(&acceptor, stream).await {
                                                Ok(tls_stream) => {
                                                    if let Some(pins) = &required_client_pins
                                                        && !trusted_peer(tls_stream.get_ref().1.peer_certificates(), pins)
                                                    {
                                                        log::debug!("[MPD] No trusted client certificate from {peer}");
                                                        return;
                                                    }
                                                    let (reader, writer) = tokio::io::split(tls_stream);
                                                    handle_session(reader, writer, adapter, cancel, password).await
                                                }
                                                Err(e) => {
                                                    log::debug!("[MPD] TLS handshake failed from {peer}: {e}");
                                                    return;
                                                }
                                            }
                                        } else {
                                            let (reader, writer) = stream.into_split();
                                            handle_session(reader, writer, adapter, cancel, password).await
                                        }
                                    }
                                    #[cfg(not(feature = "tls"))]
                                    {
                                        let (reader, writer) = stream.into_split();
                                        handle_session(reader, writer, adapter, cancel, password).await
                                    }
                                };

                                if let Err(e) = result {
                                    log::debug!("[MPD] Session error from {peer}: {e}");
                                }
                                log::debug!("[MPD] Connection closed from {peer}");
                            });
                        }
                        Err(e) => {
                            log::warn!("[MPD] Accept error: {e}");
                        }
                    }
                }
                () = wait_for_cancel(&cancel) => {
                    log::info!("[MPD] Server shutting down");
                    break;
                }
            }
        }

        Ok(())
    }

    #[cfg_attr(
        not(feature = "tls"),
        expect(
            clippy::unused_self,
            reason = "The TLS feature reads this server configuration"
        )
    )]
    pub(super) fn tls_mode_label(&self) -> &'static str {
        #[cfg(feature = "tls")]
        {
            if self.config.tls_enabled && self.tls_acceptor.is_some() {
                return "TLS";
            }
        }
        "plain"
    }
}
