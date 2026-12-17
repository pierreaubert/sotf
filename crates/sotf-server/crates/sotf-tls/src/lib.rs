pub mod cert_gen;
pub mod cert_store;
pub mod client;
pub mod client_cert_gen;
pub mod server;
pub mod tofu;
pub mod trusted_clients;

pub use cert_gen::fingerprint;
pub use cert_store::CertStore;
#[allow(
    deprecated,
    reason = "re-exporting deprecated TOFU helpers for backwards compatibility"
)]
pub use client::{
    AutoAcceptTofuVerifier, TofuVerifier, build_auto_accept_client_tls_config_for_port,
    build_client_tls_config, build_client_tls_config_with_cert,
};
pub use client_cert_gen::{
    client_cert_path, client_key_path, generate_client_cert, load_or_generate_client_cert,
};
pub use server::{build_server_tls_config, build_server_tls_config_mtls, tls_accept};
pub use tofu::{TofuResult, TofuStore, TrustedHost};
pub use trusted_clients::{TrustedClient, TrustedClientStore};

/// Return the process-wide `rustls` crypto provider, installing `aws-lc-rs` as
/// the default if none has been installed yet.
#[must_use]
pub fn default_crypto_provider() -> std::sync::Arc<rustls::crypto::CryptoProvider> {
    if let Some(provider) = rustls::crypto::CryptoProvider::get_default() {
        return std::sync::Arc::clone(provider);
    }
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    rustls::crypto::CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| std::sync::Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
}
