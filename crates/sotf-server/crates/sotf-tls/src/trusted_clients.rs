//! Trusted client certificate store for mutual TLS.
//!
//! Servers persist SHA-256 fingerprints of paired client certificates.
//! This is the server-side equivalent of TOFU: the admin pins known clients
//! instead of relying on a CA.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

/// A trusted client entry persisted in `trusted_clients.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrustedClient {
    pub fingerprint: String,
    pub name: String,
    pub paired_at: String,
}

/// Server-side store of trusted client certificate fingerprints.
///
/// Stored as `{config_dir}/tls/trusted_clients.toml`.
#[derive(Debug)]
pub struct TrustedClientStore {
    path: PathBuf,
    clients: BTreeMap<String, TrustedClient>,
}

impl TrustedClientStore {
    /// Load the trusted client store from disk, creating an empty one if it doesn't exist.
    ///
    /// # Errors
    /// Returns an error if the file exists but cannot be read or parsed.
    pub fn load(config_dir: &Path) -> Result<Self, String> {
        let path = config_dir.join("tls").join("trusted_clients.toml");

        let clients = read_clients(&path)?;

        Ok(Self { path, clients })
    }

    /// Check whether a client fingerprint is trusted.
    #[must_use]
    pub fn contains(&self, fingerprint: &str) -> bool {
        self.clients.contains_key(fingerprint)
    }

    /// Add or update a trusted client.
    ///
    /// # Errors
    /// Returns an error if the store cannot be written to disk.
    pub fn add(&mut self, fingerprint: &str, name: &str) -> Result<(), String> {
        let _lock = self.lock_store()?;
        let previous = self.clients.clone();
        self.clients = read_clients(&self.path)?;
        let now = chrono::Utc::now().format("%Y-%m-%d").to_string();

        let entry = TrustedClient {
            fingerprint: fingerprint.to_string(),
            name: name.to_string(),
            paired_at: now,
        };
        self.clients.insert(fingerprint.to_string(), entry);
        if let Err(error) = self.save() {
            self.clients = previous;
            return Err(error);
        }
        Ok(())
    }

    /// Remove a client from the trust store.
    ///
    /// # Errors
    /// Returns an error if the store cannot be written to disk after removal.
    pub fn remove(&mut self, fingerprint: &str) -> Result<bool, String> {
        let _lock = self.lock_store()?;
        let previous = self.clients.clone();
        self.clients = read_clients(&self.path)?;
        let removed = self.clients.remove(fingerprint).is_some();
        if removed {
            if let Err(error) = self.save() {
                self.clients = previous;
                return Err(error);
            }
        }
        Ok(removed)
    }

    /// List all trusted clients.
    #[must_use]
    pub fn list(&self) -> Vec<&TrustedClient> {
        self.clients.values().collect()
    }

    /// Return the number of trusted clients.
    #[must_use]
    pub fn len(&self) -> usize {
        self.clients.len()
    }

    /// True if no clients are trusted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.clients.is_empty()
    }

    /// Collect all fingerprints into a `HashSet` for use with `PinnedClientVerifier`.
    #[must_use]
    pub fn fingerprint_set(&self) -> std::collections::HashSet<String> {
        self.clients.keys().cloned().collect()
    }

    fn lock_store(&self) -> Result<std::fs::File, String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create tls dir: {e}"))?;
        }
        let mut options = std::fs::OpenOptions::new();
        options.read(true).write(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options
            .open(self.path.with_extension("lock"))
            .map_err(|e| format!("open trusted_clients lock: {e}"))?;
        file.lock()
            .map_err(|e| format!("lock trusted_clients: {e}"))?;
        Ok(file)
    }

    fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create tls dir: {e}"))?;
        }
        let content = toml::to_string_pretty(&self.clients)
            .map_err(|e| format!("serialize trusted_clients: {e}"))?;

        // Atomic save: write to a tmp file then rename
        let tmp_path = self.path.with_extension("toml.tmp");
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let _ = opts.mode(0o600);
        };
        let mut f = opts
            .open(&tmp_path)
            .map_err(|e| format!("open trusted_clients tmp: {e}"))?;
        f.write_all(content.as_bytes())
            .map_err(|e| format!("write trusted_clients tmp: {e}"))?;
        f.sync_all()
            .map_err(|e| format!("sync trusted_clients tmp: {e}"))?;
        std::fs::rename(&tmp_path, &self.path)
            .map_err(|e| format!("rename trusted_clients: {e}"))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}

fn read_clients(path: &Path) -> Result<BTreeMap<String, TrustedClient>, String> {
    match std::fs::read_to_string(path) {
        Ok(content) => toml::from_str(&content).map_err(|e| format!("parse trusted_clients: {e}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(format!("read trusted_clients: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_writes_do_not_grant_or_revoke_in_memory_and_stores_merge() {
        let tmp = tempfile::tempdir().unwrap();
        let mut first = TrustedClientStore::load(tmp.path()).unwrap();
        let mut second = TrustedClientStore::load(tmp.path()).unwrap();
        first.add("first", "first").unwrap();
        second.add("second", "second").unwrap();
        let stored = TrustedClientStore::load(tmp.path()).unwrap();
        assert!(stored.contains("first") && stored.contains("second"));
        let blocked = tmp.path().join("tls/trusted_clients.toml.tmp");
        std::fs::create_dir(&blocked).unwrap();
        assert!(second.add("third", "third").is_err());
        assert!(!second.contains("third"));
        assert!(second.remove("second").is_err());
        assert!(second.contains("second"));
        let stored = TrustedClientStore::load(tmp.path()).unwrap();
        assert!(stored.contains("first") && stored.contains("second"));
        assert!(!stored.contains("third"));
    }

    #[test]
    fn test_empty_store() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        let store = TrustedClientStore::load(tmp.path()).expect("load");
        assert!(store.is_empty());
        assert!(!store.contains("AA:BB:CC"));
        assert_eq!(store.list(), [] as [&TrustedClient; 0]);
    }

    #[test]
    fn test_add_contains_list() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        let mut store = TrustedClientStore::load(tmp.path()).expect("load");

        store.add("AA:BB:CC", "iPhone").expect("add");
        assert!(store.contains("AA:BB:CC"));
        assert!(!store.contains("DD:EE:FF"));
        assert_eq!(store.len(), 1);

        let list = store.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "iPhone");
        assert_eq!(list[0].fingerprint, "AA:BB:CC");
    }

    #[test]
    fn test_remove() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        let mut store = TrustedClientStore::load(tmp.path()).expect("load");

        store.add("AA:BB:CC", "iPhone").expect("add");
        assert!(store.remove("AA:BB:CC").expect("remove"));
        assert!(!store.contains("AA:BB:CC"));
        assert!(!store.remove("AA:BB:CC").expect("remove again"));
    }

    #[test]
    fn test_persistence() {
        let tmp = tempfile::tempdir().expect("tmpdir");

        {
            let mut store = TrustedClientStore::load(tmp.path()).expect("load");
            store.add("FF:00", "Persistent").expect("add");
        };

        // Reload from disk
        let store = TrustedClientStore::load(tmp.path()).expect("reload");
        assert!(store.contains("FF:00"));
        let list = store.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Persistent");
    }

    #[test]
    fn test_fingerprint_set() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        let mut store = TrustedClientStore::load(tmp.path()).expect("load");

        store.add("AA", "Alpha").expect("add");
        store.add("BB", "Beta").expect("add");

        let set = store.fingerprint_set();
        assert_eq!(set.len(), 2);
        assert!(set.contains("AA"));
        assert!(set.contains("BB"));
    }

    #[test]
    fn test_update_existing_client() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        let mut store = TrustedClientStore::load(tmp.path()).expect("load");

        store.add("AA:BB", "Old Name").expect("add");
        store.add("AA:BB", "New Name").expect("update");

        let list = store.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "New Name");
    }

    #[test]
    fn test_invalid_or_malformed_fingerprints_are_not_trusted() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        let mut store = TrustedClientStore::load(tmp.path()).expect("load");

        // Only exact string matches count; a malformed/shortened variant must
        // not be accepted.
        store.add("AA:BB:CC:DD", "Valid").expect("add");
        assert!(!store.contains("AA:BB:CC"));
        assert!(!store.contains("aa:bb:cc:dd")); // case-sensitive
        assert!(!store.contains("not-a-fingerprint"));
        assert!(store.contains("AA:BB:CC:DD"));
    }

    #[test]
    fn test_revoked_client_is_removed_and_persisted() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        {
            let mut store = TrustedClientStore::load(tmp.path()).expect("load");
            store.add("REVOKED", "To Revoke").expect("add");
            assert!(store.contains("REVOKED"));
            assert!(store.remove("REVOKED").expect("remove"));
            assert!(!store.contains("REVOKED"));
        };

        // Reload from disk and confirm the revocation persisted.
        let store = TrustedClientStore::load(tmp.path()).expect("reload");
        assert!(!store.contains("REVOKED"));
    }
}
