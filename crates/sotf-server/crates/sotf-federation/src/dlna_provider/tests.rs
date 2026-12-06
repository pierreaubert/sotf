use super::browse_source::BrowseSource;
use super::browse_source::paginate_browse;
use super::extract::extract_browse_result;
use super::extract::extract_content_directory_control_url;
use super::extract::extract_xml_attr;
use super::extract::extract_xml_text;
use super::misc::mime_to_format_hint;
use super::parse::parse_didl_containers;
use super::parse::parse_didl_items;
use super::parse::parse_http_url;
use super::parse::parse_upnp_duration;
use super::types::BrowsePage;
use crate::provider::ProviderError;

#[test]
fn test_parse_upnp_duration() {
    assert_eq!(parse_upnp_duration("00:06:22.500"), Some(382.5));
    assert_eq!(parse_upnp_duration("01:00:00.000"), Some(3600.0));
    assert_eq!(parse_upnp_duration("invalid"), None);
}

#[test]
fn test_extract_xml_text() {
    let xml = r#"<dc:title>My Song</dc:title>"#;
    assert_eq!(
        extract_xml_text(xml, "dc:title"),
        Some("My Song".to_string())
    );
}

#[test]
fn test_extract_xml_attr() {
    let xml = r#"<container id="album-1" parentID="0">"#;
    assert_eq!(extract_xml_attr(xml, "id"), Some("album-1".to_string()));
    assert_eq!(extract_xml_attr(xml, "parentID"), Some("0".to_string()));
}

#[test]
fn test_parse_didl_containers() {
    let didl = r#"<DIDL-Lite><container id="1" parentID="0" childCount="5"><dc:title>The Wall</dc:title></container><container id="2" parentID="0" childCount="3"><dc:title>OK Computer</dc:title></container></DIDL-Lite>"#;
    let containers = parse_didl_containers(didl);
    assert_eq!(containers.len(), 2);
    assert_eq!(containers[0], ("1".to_string(), "The Wall".to_string()));
    assert_eq!(containers[1], ("2".to_string(), "OK Computer".to_string()));
}

#[test]
fn test_parse_didl_items() {
    let didl = r#"<DIDL-Lite><item id="track-1" parentID="1"><dc:title>Comfortably Numb</dc:title><dc:creator>Pink Floyd</dc:creator><upnp:originalTrackNumber>6</upnp:originalTrackNumber><res protocolInfo="http-get:*:audio/flac:*" duration="00:06:22.500" sampleFrequency="44100" nrAudioChannels="2">http://server/track1.flac</res></item></DIDL-Lite>"#;
    let items = parse_didl_items(didl);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].title, "Comfortably Numb");
    assert_eq!(items[0].artist.as_deref(), Some("Pink Floyd"));
    assert_eq!(items[0].track_number, Some(6));
    assert_eq!(items[0].resource_url, "http://server/track1.flac");
    assert_eq!(items[0].mime_type, "audio/flac");
    assert!((items[0].duration_secs.unwrap() - 382.5).abs() < 0.01);
    assert_eq!(items[0].sample_rate, Some(44100));
    assert_eq!(items[0].channels, Some(2));
}

#[test]
fn test_extract_content_directory_url() {
    let xml = r#"<service>
            <serviceType>urn:schemas-upnp-org:service:ContentDirectory:1</serviceType>
            <controlURL>/ContentDirectory/control</controlURL>
        </service>"#;
    assert_eq!(
        extract_content_directory_control_url(xml),
        Some("/ContentDirectory/control".to_string())
    );
}

#[test]
fn test_extract_browse_result() {
    let soap = r#"<BrowseResponse><Result>&lt;DIDL-Lite&gt;&lt;container id="1"&gt;&lt;/container&gt;&lt;/DIDL-Lite&gt;</Result></BrowseResponse>"#;
    let result = extract_browse_result(soap).unwrap();
    assert!(result.contains("<DIDL-Lite>"));
    assert!(result.contains("<container id=\"1\">"));
}

#[test]
fn test_mime_to_format_hint() {
    assert_eq!(mime_to_format_hint("audio/flac"), Some("flac".to_string()));
    assert_eq!(mime_to_format_hint("audio/mpeg"), Some("mp3".to_string()));
    assert_eq!(mime_to_format_hint("unknown/type"), None);
}

#[test]
fn test_parse_http_url_rejects_non_http() {
    let err = parse_http_url("https://example.com:80/cd").unwrap_err();
    assert!(err.to_string().contains("not an HTTP URL"), "got: {}", err);
}

#[test]
fn test_parse_http_url_rejects_invalid_port() {
    let err = parse_http_url("http://example.com:99999/cd").unwrap_err();
    assert!(err.to_string().contains("invalid port"), "got: {}", err);

    let err = parse_http_url("http://example.com:abc/cd").unwrap_err();
    assert!(err.to_string().contains("invalid port"), "got: {}", err);
}

#[test]
fn test_parse_http_url_error_does_not_leak_secret_path() {
    let err = parse_http_url("https://example.com:80/secret-token/path").unwrap_err();
    // Even on failure, the error message must not echo attacker-supplied
    // sensitive-looking path components.
    assert!(!err.to_string().contains("secret-token"), "got: {}", err);
}

#[test]
fn test_parse_http_url_rejects_empty_location_url() {
    let err = parse_http_url("").unwrap_err();
    assert!(err.to_string().contains("not an HTTP URL"), "got: {}", err);
}

#[test]
fn test_parse_http_url_default_port_80() {
    let (host, port, path) = parse_http_url("http://example.com/cd").unwrap();
    assert_eq!(host, "example.com");
    assert_eq!(port, 80);
    assert_eq!(path, "/cd");
}

#[test]
fn test_extract_content_directory_url_scoped_to_service_block() {
    // ConnectionManager appears FIRST with a controlURL, and the document
    // has a comment mentioning "ContentDirectory" before the right block.
    // A naive substring search would return the ConnectionManager URL.
    let xml = r#"
        <root>
          <!-- The ContentDirectory service is configured below -->
          <serviceList>
            <service>
              <serviceType>urn:schemas-upnp-org:service:ConnectionManager:1</serviceType>
              <controlURL>/connection/control</controlURL>
            </service>
            <service>
              <serviceType>urn:schemas-upnp-org:service:ContentDirectory:1</serviceType>
              <controlURL>/contentdir/control</controlURL>
            </service>
          </serviceList>
        </root>"#;
    assert_eq!(
        extract_content_directory_control_url(xml),
        Some("/contentdir/control".to_string())
    );
}

#[test]
fn test_extract_content_directory_url_no_match_when_only_other_services() {
    let xml = r#"<serviceList>
            <service>
                <serviceType>urn:schemas-upnp-org:service:ConnectionManager:1</serviceType>
                <controlURL>/connection/control</controlURL>
            </service>
        </serviceList>"#;
    assert_eq!(extract_content_directory_control_url(xml), None);
}

#[test]
fn test_extract_content_directory_url_case_insensitive_service_type() {
    let xml = r#"<service>
            <serviceType>urn:schemas-upnp-org:service:contentDirectory:2</serviceType>
            <controlURL>/v2/cd</controlURL>
        </service>"#;
    assert_eq!(
        extract_content_directory_control_url(xml),
        Some("/v2/cd".to_string())
    );
}

/// Stub that always returns the same page of containers and ignores the
/// `start` index — i.e., a buggy DLNA server. The pagination loop MUST
/// terminate in finite time on this.
struct StuckBrowseStub {
    page_size: u32,
    call_count: std::cell::Cell<u32>,
}

impl BrowseSource for StuckBrowseStub {
    fn browse_page(&mut self, _start: u32, _count: u32) -> Result<BrowsePage, ProviderError> {
        self.call_count.set(self.call_count.get() + 1);
        let containers: Vec<(String, String)> = (0..self.page_size)
            .map(|i| (format!("id-{i}"), format!("title-{i}")))
            .collect();
        Ok(BrowsePage {
            containers,
            // A repeated page must not become an authoritative snapshot.
            number_returned: Some(self.page_size),
            total_matches: Some(u32::MAX),
        })
    }
}

#[test]
fn test_paginate_browse_terminates_on_stuck_server() {
    let mut stub = StuckBrowseStub {
        page_size: 100,
        call_count: std::cell::Cell::new(0),
    };
    assert!(paginate_browse(&mut stub, 100).is_err());
    assert_eq!(stub.call_count.get(), 2);
}

/// Stub that returns NumberReturned == 0 after the first page.
struct ZeroAfterFirstStub {
    call_count: std::cell::Cell<u32>,
}

impl BrowseSource for ZeroAfterFirstStub {
    fn browse_page(&mut self, _start: u32, _count: u32) -> Result<BrowsePage, ProviderError> {
        let n = self.call_count.get();
        self.call_count.set(n + 1);
        if n == 0 {
            Ok(BrowsePage {
                containers: vec![("a".into(), "A".into()), ("b".into(), "B".into())],
                number_returned: Some(2),
                total_matches: Some(4),
            })
        } else {
            // The zero count contradicts the nonempty page and total.
            Ok(BrowsePage {
                containers: vec![("ghost".into(), "GHOST".into())],
                number_returned: Some(0),
                total_matches: Some(4),
            })
        }
    }
}

#[test]
fn test_paginate_browse_terminates_on_number_returned_zero() {
    let mut stub = ZeroAfterFirstStub {
        call_count: std::cell::Cell::new(0),
    };
    assert!(paginate_browse(&mut stub, 2).is_err());
    assert_eq!(stub.call_count.get(), 2);
}

/// Stub that respects TotalMatches: returns just enough to satisfy it.
struct TotalMatchesStub {
    call_count: std::cell::Cell<u32>,
}

impl BrowseSource for TotalMatchesStub {
    fn browse_page(&mut self, start: u32, count: u32) -> Result<BrowsePage, ProviderError> {
        self.call_count.set(self.call_count.get() + 1);
        let total = 3u32;
        let remaining = total.saturating_sub(start);
        let take = remaining.min(count);
        let containers: Vec<(String, String)> = (0..take)
            .map(|i| {
                let id = start + i;
                (format!("id-{id}"), format!("t-{id}"))
            })
            .collect();
        Ok(BrowsePage {
            containers,
            number_returned: Some(take),
            total_matches: Some(total),
        })
    }
}

#[test]
fn test_paginate_browse_terminates_on_total_matches() {
    let mut stub = TotalMatchesStub {
        call_count: std::cell::Cell::new(0),
    };
    // Page size larger than total → one short page → natural termination.
    let result = paginate_browse(&mut stub, 10).expect("must not error");
    assert_eq!(result.len(), 3);
}

#[test]
fn test_paginate_browse_exact_page_size_reaches_total() {
    let mut stub = TotalMatchesStub {
        call_count: std::cell::Cell::new(0),
    };
    // Total 3, page size 2: page0 (id-0,id-1), page1 (id-2), then
    // TotalMatches termination stops the loop.
    let result = paginate_browse(&mut stub, 2).expect("must not error");
    assert_eq!(result.len(), 3);
    assert_eq!(stub.call_count.get(), 2);
    assert_eq!(result[0].0, "id-0");
    assert_eq!(result[2].0, "id-2");
}

#[test]
fn test_paginate_browse_empty_first_page() {
    struct EmptyStub;
    impl BrowseSource for EmptyStub {
        fn browse_page(&mut self, _start: u32, _count: u32) -> Result<BrowsePage, ProviderError> {
            Ok(BrowsePage {
                containers: vec![],
                number_returned: Some(0),
                total_matches: Some(0),
            })
        }
    }

    let mut stub = EmptyStub;
    let result = paginate_browse(&mut stub, 10).expect("must not error");
    assert!(result.is_empty());
}

#[test]
fn test_pagination_advances_by_server_count_and_drains_short_pages() {
    let mut starts = Vec::new();
    let result = super::browse_source::paginate(
        100,
        |start, _| {
            starts.push(start);
            match start {
                0 => Ok((vec!["first"], Some(2), Some(3))),
                2 => Ok((vec!["last"], Some(1), Some(3))),
                _ => unreachable!(),
            }
        },
        |item| item.to_string(),
    )
    .unwrap();
    assert_eq!(starts, [0, 2]);
    assert_eq!(result, ["first", "last"]);
}

#[test]
fn test_pagination_rejects_missing_or_changing_total() {
    assert!(
        super::browse_source::paginate::<String>(
            10,
            |_, _| { Ok((vec![], Some(0), None)) },
            Clone::clone
        )
        .is_err()
    );
    assert!(
        super::browse_source::paginate(
            10,
            |start, _| {
                if start == 0 {
                    Ok((vec!["a"], Some(1), Some(2)))
                } else {
                    Ok((vec!["b"], Some(1), Some(3)))
                }
            },
            |item| item.to_string()
        )
        .is_err()
    );
}

#[test]
#[ignore = "requires permission to bind a loopback socket"]
fn test_http_snapshot_paginates_album_tracks() {
    check_http_snapshot(false);
}

#[test]
#[ignore = "requires permission to bind a loopback socket"]
fn test_http_snapshot_rejects_changed_update_id() {
    check_http_snapshot(true);
}

fn check_http_snapshot(changed: bool) {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        for request_index in 0..4 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                headers.push_str(&line);
            }
            let length = headers
                .lines()
                .find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    key.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let request = String::from_utf8(body).unwrap();
            let response = match request_index {
                0 => "<service><serviceType>urn:schemas-upnp-org:service:ContentDirectory:1</serviceType><controlURL>/control</controlURL></service>".to_string(),
                1 => {
                    assert!(request.contains("<ObjectID>0</ObjectID>"));
                    "<Result><container id=\"album\"><dc:title>Album</dc:title></container></Result><NumberReturned>1</NumberReturned><TotalMatches>1</TotalMatches>".to_string()
                },
                2 | 3 => {
                    assert!(request.contains("<ObjectID>album</ObjectID>"));
                    let start = request_index - 2;
                    assert!(request.contains(&format!("<StartingIndex>{start}</StartingIndex>")));
                    let update = if changed { format!("<UpdateID>{start}</UpdateID>") } else { String::new() };
                    format!("<Result><item id=\"track-{start}\"><dc:title>Track</dc:title><res protocolInfo=\"http-get:*:audio/flac:*\">http://example.test/{start}</res></item></Result><NumberReturned>1</NumberReturned><TotalMatches>2</TotalMatches>{update}")
                },
                _ => unreachable!(),
            };
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response.len(),
                response
            )
            .unwrap();
        }
    });
    let result =
        super::http_browse_source::fetch_all_albums_blocking(&format!("http://{addr}/device"));
    server.join().unwrap();
    if changed {
        assert!(result.is_err());
        return;
    }
    let albums = result.unwrap();
    assert_eq!(albums.len(), 1);
    assert_eq!(albums[0].tracks.len(), 2);
    assert_eq!(albums[0].tracks[1].external_id, "track-1");
}

#[test]
fn test_browse_rejects_changed_update_id_even_with_equal_totals() {
    use super::http_browse_source::check_update_id;
    let mut expected = None;
    check_update_id(&mut expected, Some("10".into())).unwrap();
    check_update_id(&mut expected, None).unwrap();
    assert!(check_update_id(&mut expected, Some("11".into())).is_err());
}
