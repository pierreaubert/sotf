use std::io::Write;
use std::net::TcpStream;
use std::path::Path;

#[test]
fn plain_worker_opens_authorization_and_rejects_wrong_state() {
    std::thread::spawn(|| {
        let mut service = sotf_service_spotify::SpotifyService::new();
        let mut opened = false;
        let error = service
            .login_with_oauth(Path::new("."), |url| {
                opened = true;
                assert!(url.starts_with("https://accounts.spotify.com/authorize?"));
                let mut stream = TcpStream::connect("127.0.0.1:8898").unwrap();
                stream
                    .write_all(
                        b"GET /login?code=unused&state=wrong HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
                    )
                    .unwrap();
            })
            .expect_err("a callback with an invalid state must fail");
        assert!(
            opened,
            "the authorization URL must reach the caller: {error}"
        );
        assert!(error.to_string().contains("state mismatch"), "{error}");
    })
    .join()
    .expect("the login worker must not panic");
}
