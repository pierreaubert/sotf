use sotf_federation::{LibraryProvider, LocalFilesProvider, LocalProviderConfig};

#[tokio::test]
async fn local_provider_does_not_claim_an_authoritative_empty_snapshot() {
    let provider = LocalFilesProvider::new(LocalProviderConfig {
        directories: vec![],
    });
    assert!(provider.fetch_all_albums().await.is_err());
}
