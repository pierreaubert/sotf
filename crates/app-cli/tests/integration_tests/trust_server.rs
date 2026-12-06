use std::process::Command;
use std::sync::{Arc, RwLock};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_probe_approval_and_rotation_preserve_trust() {
    let directory = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (first, first_key) =
        sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let (second, second_key) =
        sotf_tls::cert_gen::generate_self_signed(&["localhost".into()], &[]).unwrap();
    let first_fp = sotf_tls::fingerprint(&first);
    let second_fp = sotf_tls::fingerprint(&second);
    let config = Arc::new(RwLock::new(
        sotf_tls::build_server_tls_config(first, first_key).unwrap(),
    ));
    let active = config.clone();
    let server = tokio::spawn(async move {
        loop {
            let (socket, _) = listener.accept().await.unwrap();
            let acceptor = TlsAcceptor::from(active.read().unwrap().clone());
            tokio::spawn(async move {
                let _ = acceptor.accept(socket).await;
            });
        }
    });
    let url = format!("https://{address}");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_player-cli"))
            .arg("trust-server")
            .arg(&url)
            .arg("--config-dir")
            .arg(directory.path())
            .args(args)
            .env("SOTF_CLI_LOG", directory.path().join("player.log"))
            .output()
            .unwrap()
    };
    let key = address.to_string();
    let inspect = run(&[]);
    assert!(inspect.status.success());
    assert!(String::from_utf8_lossy(&inspect.stdout).contains("Unknown certificate"));
    assert!(
        sotf_tls::TofuStore::load(directory.path())
            .unwrap()
            .list()
            .is_empty()
    );
    assert!(
        !run(&["--fingerprint", &vec!["00"; 32].join(":")])
            .status
            .success()
    );
    assert!(
        sotf_tls::TofuStore::load(directory.path())
            .unwrap()
            .list()
            .is_empty()
    );
    assert!(run(&["--fingerprint", &first_fp]).status.success());
    assert!(matches!(
        sotf_tls::TofuStore::load(directory.path())
            .unwrap()
            .check(&key, &first_fp),
        sotf_tls::TofuResult::Trusted
    ));
    *config.write().unwrap() = sotf_tls::build_server_tls_config(second, second_key).unwrap();
    let changed = run(&[]);
    assert!(changed.status.success());
    assert!(String::from_utf8_lossy(&changed.stdout).contains("Certificate changed"));
    assert!(!run(&["--fingerprint", &second_fp]).status.success());
    let wrong_old = vec!["00"; 32].join(":");
    assert!(
        !run(&["--fingerprint", &second_fp, "--replace", &wrong_old])
            .status
            .success()
    );
    assert!(matches!(
        sotf_tls::TofuStore::load(directory.path())
            .unwrap()
            .check(&key, &first_fp),
        sotf_tls::TofuResult::Trusted
    ));
    assert!(
        run(&["--fingerprint", &second_fp, "--replace", &first_fp])
            .status
            .success()
    );
    assert!(matches!(
        sotf_tls::TofuStore::load(directory.path())
            .unwrap()
            .check(&key, &second_fp),
        sotf_tls::TofuResult::Trusted
    ));
    server.abort();
}
