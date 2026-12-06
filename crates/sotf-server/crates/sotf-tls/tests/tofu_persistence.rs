use rustls::client::danger::ServerCertVerifier;
use rustls::pki_types::{ServerName, UnixTime};
use sotf_tls::{TofuResult, TofuStore, fingerprint};
use std::sync::{Arc, Barrier, Mutex};

#[test]
fn failed_writes_do_not_change_live_trust_or_remove_existing_pins() {
    let dir = tempfile::tempdir().unwrap();
    let (first, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let (second, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let first = fingerprint(&first);
    let second = fingerprint(&second);
    let mut store = TofuStore::load(dir.path()).unwrap();
    store.accept("localhost:443", &first, "local").unwrap();
    std::fs::create_dir(dir.path().join("tls/known_hosts.toml.tmp")).unwrap();

    assert!(store.accept("new:443", &second, "new").is_err());
    assert!(matches!(
        store.check("new:443", &second),
        TofuResult::Unknown { .. }
    ));
    assert!(
        store
            .accept("localhost:443", &second, "replacement")
            .is_err()
    );
    assert_eq!(store.check("localhost:443", &first), TofuResult::Trusted);
    assert!(store.remove("localhost:443").is_err());
    assert_eq!(store.check("localhost:443", &first), TofuResult::Trusted);
    let restored = TofuStore::load(dir.path()).unwrap();
    assert_eq!(restored.check("localhost:443", &first), TofuResult::Trusted);
}

#[test]
fn independent_loaded_stores_do_not_erase_each_others_pins() {
    let dir = tempfile::tempdir().unwrap();
    let (cert, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let fp = fingerprint(&cert);
    let mut first = TofuStore::load(dir.path()).unwrap();
    let mut second = TofuStore::load(dir.path()).unwrap();
    first.accept("one:443", &fp, "one").unwrap();
    second.accept("two:443", &fp, "two").unwrap();
    let saved = TofuStore::load(dir.path()).unwrap();
    assert!(matches!(saved.check("one:443", &fp), TofuResult::Trusted));
    assert!(matches!(saved.check("two:443", &fp), TofuResult::Trusted));
}

#[test]
fn concurrent_first_use_never_replaces_an_existing_pin() {
    let dir = tempfile::tempdir().unwrap();
    let (first, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let (second, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let first_store = Arc::new(Mutex::new(TofuStore::load(dir.path()).unwrap()));
    let second_store = Arc::new(Mutex::new(TofuStore::load(dir.path()).unwrap()));
    let barrier = Arc::new(Barrier::new(2));
    let verify =
        |store, certificate: rustls::pki_types::CertificateDer<'static>, barrier: Arc<Barrier>| {
            std::thread::spawn(move || {
                let verifier = sotf_tls::AutoAcceptTofuVerifier::with_port(store, 443);
                barrier.wait();
                verifier
                    .verify_server_cert(
                        &certificate,
                        &[],
                        &ServerName::try_from("localhost").unwrap(),
                        &[],
                        UnixTime::now(),
                    )
                    .is_ok()
            })
        };
    let a = verify(first_store, first.clone(), barrier.clone());
    let b = verify(second_store, second.clone(), barrier);
    let a = a.join().unwrap();
    let b = b.join().unwrap();
    assert_ne!(a, b);
    let saved = TofuStore::load(dir.path()).unwrap();
    let winner = if a { &first } else { &second };
    assert!(matches!(
        saved.check("localhost:443", &fingerprint(winner)),
        TofuResult::Trusted
    ));
}

#[test]
fn strict_verifier_observes_explicit_trust_and_rotation() {
    let dir = tempfile::tempdir().unwrap();
    let (first, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let (second, _) = sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let store = Arc::new(Mutex::new(TofuStore::load(dir.path()).unwrap()));
    let verifier = sotf_tls::TofuVerifier::with_port(store, 443);
    let check = |cert| {
        verifier
            .verify_server_cert(
                cert,
                &[],
                &ServerName::try_from("localhost").unwrap(),
                &[],
                UnixTime::now(),
            )
            .is_ok()
    };
    assert!(!check(&first));
    let mut operator = TofuStore::load(dir.path()).unwrap();
    operator
        .accept("localhost:443", &fingerprint(&first), "local")
        .unwrap();
    assert!(check(&first));
    assert!(!check(&second));
    operator
        .accept("localhost:443", &fingerprint(&second), "local")
        .unwrap();
    assert!(!check(&first));
    assert!(check(&second));
    operator.remove("localhost:443").unwrap();
    assert!(!check(&second));
}
