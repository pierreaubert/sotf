use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use sotf_tls::{TofuStore, TofuVerifier, build_server_tls_config, fingerprint};
use std::sync::{Arc, Mutex};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{TlsAcceptor, TlsConnector};

#[tokio::test]
async fn fingerprint_probe_completes_handshake_without_granting_trust() {
    let dir = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (certificate, key) =
        sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let expected = fingerprint(&certificate);
    let config = build_server_tls_config(certificate, key).unwrap();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        TlsAcceptor::from(config).accept(stream).await.unwrap();
    });
    let actual = sotf_tls::client::probe_server_fingerprint("127.0.0.1", port)
        .await
        .unwrap();
    server.await.unwrap();
    assert_eq!(actual, expected);
    assert!(TofuStore::load(dir.path()).unwrap().list().is_empty());
}

async fn handshake(
    listener: Arc<TcpListener>,
    certificate: CertificateDer<'static>,
    key: PrivateKeyDer<'static>,
    client: Arc<rustls::ClientConfig>,
) -> bool {
    let address = listener.local_addr().unwrap();
    let config = build_server_tls_config(certificate, key).unwrap();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let _ = TlsAcceptor::from(config).accept(stream).await;
    });
    let socket = TcpStream::connect(address).await.unwrap();
    let result = TlsConnector::from(client)
        .connect(
            ServerName::try_from("localhost").unwrap().to_owned(),
            socket,
        )
        .await
        .is_ok();
    server.await.unwrap();
    result
}

#[tokio::test]
async fn real_tls_requires_explicit_trust_and_refuses_unapproved_rotation() {
    let dir = tempfile::tempdir().unwrap();
    let listener = Arc::new(TcpListener::bind("127.0.0.1:0").await.unwrap());
    let port = listener.local_addr().unwrap().port();
    let (first, first_key) =
        sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let (second, second_key) =
        sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let store = Arc::new(Mutex::new(TofuStore::load(dir.path()).unwrap()));
    let verifier = Arc::new(TofuVerifier::with_port(store, port));
    let client = Arc::new(
        rustls::ClientConfig::builder_with_provider(sotf_tls::default_crypto_provider())
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_no_client_auth(),
    );
    assert!(
        !handshake(
            listener.clone(),
            first.clone(),
            first_key.clone_key(),
            client.clone()
        )
        .await
    );
    let key = format!("localhost:{port}");
    let mut approved = TofuStore::load(dir.path()).unwrap();
    approved
        .accept(&key, &fingerprint(&first), "local")
        .unwrap();
    assert!(
        handshake(
            listener.clone(),
            first.clone(),
            first_key.clone_key(),
            client.clone()
        )
        .await
    );
    assert!(
        !handshake(
            listener.clone(),
            second.clone(),
            second_key.clone_key(),
            client.clone()
        )
        .await
    );
    approved
        .accept(&key, &fingerprint(&second), "local")
        .unwrap();
    assert!(!handshake(listener.clone(), first, first_key, client.clone()).await);
    assert!(handshake(listener.clone(), second, second_key, client).await);
}
