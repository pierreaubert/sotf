use super::album::Album;
use super::album::extract_metadata;
use super::album::folder_album_key;
use super::album::group_and_merge_albums;
use super::build::build_directory_info;
use super::build::build_directory_shallow;
use super::compute::compute_aggregate_stats_for_path;
use super::compute::compute_directory_stats;
use super::consts::SUPPORTED_AUDIO_EXTENSIONS;
use super::find::find_and_generate_album_thumbnail;
use super::is::is_supported_audio_extension;
use super::is::is_supported_audio_path;
use super::misc::capitalize_words;
use super::misc::clean_album_title;
use super::misc::get_file_mtime;
use super::normalize::tagged_album_key;
use super::track::Track;
use super::types::AlbumChannelType;
use super::types::ChannelFilter;
use super::types::DirectoryInfo;
use super::types::LibrarySortOrder;
use super::types::load_children_from_disk;
use crate::database::MusicDatabase;
use crate::library_stats::LibraryStats;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Instant, SystemTime};
use walkdir::WalkDir;

#[derive(Debug, Default)]
pub struct MusicLibrary {
    pub directories: Vec<DirectoryInfo>,
    pub albums: Vec<Album>,
    last_played_by_track: HashMap<PathBuf, u64>,
    pub(super) db: Option<MusicDatabase>,
    /// Cached directory stats for lazy loading of subdirectories.
    /// Per directory we store `(track_count, album_keys)` — the set of unique
    /// album keys whose tracks live directly in that directory. Aggregating
    /// stats for a parent path then becomes a union of the sets across all
    /// matching subdirectories, which correctly dedupes albums whose tracks
    /// span multiple subdirectories.
    pub(super) dir_stats_cache: HashMap<PathBuf, (usize, std::collections::HashSet<String>)>,
    stats_cache: LibraryStats,
}

impl MusicLibrary {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn rebase_directory(
        directory: &mut DirectoryInfo,
        root: &super::mobile_paths::MobileMusicRoot,
    ) {
        if let Some(path) = root.rebase(&directory.path) {
            directory.path = path;
        }
        for child in &mut directory.subdirectories {
            Self::rebase_directory(child, root);
        }
    }

    fn merge_directory(existing: &mut DirectoryInfo, incoming: DirectoryInfo) {
        existing.file_count = existing.file_count.max(incoming.file_count);
        existing.album_count = existing.album_count.max(incoming.album_count);
        existing.last_scanned = existing.last_scanned.max(incoming.last_scanned);
        existing.expanded |= incoming.expanded;
        existing.children_loaded |= incoming.children_loaded;
        for child in incoming.subdirectories {
            if let Some(previous) = existing
                .subdirectories
                .iter_mut()
                .find(|item| item.path == child.path)
            {
                Self::merge_directory(previous, child);
            } else {
                existing.subdirectories.push(child);
            }
        }
    }

    fn check_scan_cancel_or_pause(
        cancellation_token: Option<&Arc<AtomicBool>>,
        pause_flag: Option<&Arc<AtomicBool>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if cancellation_token.is_some_and(|token| token.load(Ordering::Relaxed)) {
            return Err("Scan cancelled".into());
        }
        if let Some(pf) = pause_flag {
            while pf.load(Ordering::Relaxed) {
                if cancellation_token.is_some_and(|token| token.load(Ordering::Relaxed)) {
                    return Err("Scan cancelled".into());
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }
        Ok(())
    }

    /// Relocate the app-owned mobile Music directory after a container change.
    ///
    /// Updates matching local paths in the database and the loaded library.
    /// Unrelated roots remain unchanged. Existing IDs and history are retained.
    /// Returns whether the configured directory roots changed.
    ///
    /// # Errors
    /// Returns an error for an invalid container path, conflicting stored paths,
    /// or a database failure. Conflicts leave the database and library unchanged.
    pub fn set_mobile_music_directory(
        &mut self,
        current: PathBuf,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let root = super::mobile_paths::MobileMusicRoot::new(current.clone())?;
        let mut albums = self.albums.clone();
        let mut destinations = HashMap::<PathBuf, PathBuf>::new();
        for album in &mut albums {
            if let Some(path) = &mut album.album_art_path
                && let Some(rebased) = root.rebase(path)
            {
                *path = rebased;
            }
            for track in &mut album.tracks {
                let old = track.path.clone();
                if let Some(rebased) = root.rebase(&old) {
                    track.path = rebased;
                }
                if let Some(previous) = destinations.insert(track.path.clone(), old.clone())
                    && previous != old
                {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::AlreadyExists,
                        "Multiple library tracks map to the same mobile path",
                    )
                    .into());
                }
                if let Some(sotf_audio::decoder::AudioSource::File(path)) = &mut track.source
                    && let Some(rebased) = root.rebase(path)
                {
                    *path = rebased;
                }
            }
        }
        let old_roots: Vec<_> = self
            .directories
            .iter()
            .map(|directory| directory.path.clone())
            .collect();
        let mut directories: Vec<DirectoryInfo> = Vec::new();
        for mut directory in self.directories.clone() {
            Self::rebase_directory(&mut directory, &root);
            if let Some(existing) = directories
                .iter_mut()
                .find(|item| item.path == directory.path)
            {
                Self::merge_directory(existing, directory);
            } else {
                directories.push(directory);
            }
        }
        if !directories
            .iter()
            .any(|directory| directory.path == current)
        {
            directories.push(build_directory_info(current));
        }
        let roots_changed = old_roots
            != directories
                .iter()
                .map(|directory| directory.path.clone())
                .collect::<Vec<_>>();
        let mut history = HashMap::new();
        for (path, timestamp) in &self.last_played_by_track {
            let path = root.rebase(path).unwrap_or_else(|| path.clone());
            history
                .entry(path)
                .and_modify(|value: &mut u64| *value = (*value).max(*timestamp))
                .or_insert(*timestamp);
        }
        let stats = LibraryStats::compute(&albums);
        let directory_stats = compute_directory_stats(&albums);
        if let Some(database) = &mut self.db {
            database.rebase_mobile_music_paths(&root)?;
        }
        self.albums = albums;
        self.directories = directories;
        self.last_played_by_track = history;
        self.stats_cache = stats;
        self.dir_stats_cache = directory_stats;
        Ok(roots_changed)
    }

    pub fn album_count(&self) -> usize {
        self.albums.len()
    }

    /// Playback-recency order, independent of popularity and release year.
    /// This uses cached history only; callers may use it during presentation.
    pub fn recently_played_albums(&self) -> Vec<&Album> {
        let mut albums = self
            .albums
            .iter()
            .filter_map(|album| {
                album
                    .tracks
                    .iter()
                    .filter_map(|track| self.last_played_by_track.get(&track.path))
                    .max()
                    .copied()
                    .map(|timestamp| (timestamp, album))
            })
            .collect::<Vec<_>>();
        albums.sort_by(|(a_time, a), (b_time, b)| {
            b_time
                .cmp(a_time)
                .then_with(|| a.title.cmp(&b.title))
                .then_with(|| a.id.cmp(&b.id))
        });
        albums.into_iter().map(|(_, album)| album).collect()
    }

    #[cfg(feature = "dev-api")]
    pub fn set_playback_history_fixture(&mut self, history: HashMap<PathBuf, u64>) {
        self.last_played_by_track = history;
    }

    /// Persist a qualified listen and update the in-memory presentation data.
    /// Returns false when no database is attached or the listen is too short.
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn record_play(&mut self, path: &Path, duration_secs: u64) -> rusqlite::Result<bool> {
        if duration_secs < 30 {
            return Ok(false);
        }
        let Some(db) = &self.db else {
            return Ok(false);
        };
        let Some(timestamp) = db.record_play_timestamp(path, duration_secs)? else {
            return Ok(false);
        };
        self.last_played_by_track
            .insert(path.to_path_buf(), timestamp);
        for album in &mut self.albums {
            let mut matched = false;
            for track in &mut album.tracks {
                if track.path == path {
                    track.play_count = track.play_count.saturating_add(1);
                    matched = true;
                }
            }
            if matched {
                album.play_count = album.play_count.saturating_add(1);
            }
        }
        self.invalidate_stats_cache();
        Ok(true)
    }

    pub fn stats(&mut self) -> &LibraryStats {
        if !self.stats_cache.valid {
            self.refresh_stats_cache();
        }
        &self.stats_cache
    }

    pub fn refresh_stats_cache(&mut self) {
        self.stats_cache = LibraryStats::compute(&self.albums);
    }

    pub fn invalidate_stats_cache(&mut self) {
        self.stats_cache.valid = false;
    }

    #[cfg(test)]
    pub fn set_stats_cache_for_test(&mut self, stats: LibraryStats) {
        self.stats_cache = stats;
    }

    /// Create a new library with database persistence.
    /// The backup runs on a background thread so it does not block startup.
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn with_database() -> Result<Self, Box<dyn std::error::Error>> {
        let db_path =
            MusicDatabase::default_path().ok_or("Could not determine config directory")?;

        // Open the database first (creates WAL, runs migrations).
        let db = MusicDatabase::open(&db_path)?;

        // Spawn backup AFTER open completes — the DB is now in a consistent
        // post-migration state. Running fs::copy concurrently with open would
        // risk copying a partially-written file (WAL creation + migrations).
        let backup_path = db_path.clone();
        std::thread::Builder::new()
            .name("db-backup".into())
            .spawn(move || {
                let t0 = std::time::Instant::now();
                if let Err(e) = crate::database::backup_existing_database(&backup_path) {
                    log::warn!("[startup] Database backup failed: {e}");
                } else {
                    log::info!(
                        "[startup] Database backup completed in {:.1}ms",
                        t0.elapsed().as_secs_f64() * 1000.0
                    );
                }
            })?;

        Ok(Self {
            db: Some(db),
            ..Default::default()
        })
    }

    /// Create a new library for a secondary (read-only-intent) instance.
    /// Skips backup, WAL pragma, and schema migration.
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn with_database_secondary() -> Result<Self, Box<dyn std::error::Error>> {
        let db_path =
            MusicDatabase::default_path().ok_or("Could not determine config directory")?;

        let db = MusicDatabase::open_secondary(&db_path)?;

        Ok(Self {
            db: Some(db),
            ..Default::default()
        })
    }

    /// Create a new library with database persistence at a custom path (for testing)
    ///
    /// This method is primarily intended for testing but is available in all builds.
    /// For production use, prefer `with_database()` which uses the default database location.
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn with_custom_database<P: AsRef<std::path::Path>>(
        db_path: P,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let db = MusicDatabase::open(db_path)?;

        Ok(Self {
            db: Some(db),
            ..Default::default()
        })
    }

    /// Create a new library with database persistence at a custom path, bypassing security checks.
    ///
    /// This method is only available in test builds and allows creating a database
    /// in any location (e.g., temp directories) for unit testing.
    ///
    /// # Errors
    /// Returns an error if opening or initializing the SQLite database fails.
    #[cfg(any(test, feature = "testing"))]
    pub fn with_custom_database_for_testing<P: AsRef<std::path::Path>>(
        db_path: P,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let db = MusicDatabase::open_for_testing(db_path)?;

        Ok(Self {
            db: Some(db),
            ..Default::default()
        })
    }

    /// Get a reference to the database
    pub fn get_database(&self) -> Option<&MusicDatabase> {
        self.db.as_ref()
    }

    /// Get a mutable reference to the database.
    pub fn get_database_mut(&mut self) -> Option<&mut MusicDatabase> {
        self.db.as_mut()
    }

    /// Load library from database
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn load_from_database(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let t_total = std::time::Instant::now();
        if let Some(db) = &self.db {
            let albums = db.load_library()?;
            let last_played_by_track = db.get_all_track_last_played()?;
            let stats_cache = LibraryStats::compute(&albums);
            let dir_stats_cache = compute_directory_stats(&albums);
            let scanned_dirs = db.get_scanned_directories()?;

            let mut scan_times: HashMap<PathBuf, u64> = HashMap::new();
            for (path, _, _, time) in scanned_dirs {
                let path = path.canonicalize().unwrap_or(path);
                scan_times
                    .entry(path)
                    .and_modify(|last| *last = (*last).max(time))
                    .or_insert(time);
            }

            // Saved roots are authoritative when supplied. Scan history is a
            // fallback for callers that have no independent configuration.
            let mut roots: Vec<(PathBuf, PathBuf)> = if self.directories.is_empty() {
                scan_times
                    .keys()
                    .filter(|path| path.exists())
                    .map(|path| (path.clone(), path.clone()))
                    .collect()
            } else {
                self.directories
                    .iter()
                    .map(|directory| {
                        let original = directory.path.clone();
                        let canonical =
                            original.canonicalize().unwrap_or_else(|_| original.clone());
                        (canonical, original)
                    })
                    .collect()
            };
            roots.sort_by(|(left, _), (right, _)| {
                left.components()
                    .count()
                    .cmp(&right.components().count())
                    .then(left.cmp(right))
            });
            let mut directories = Vec::new();
            let mut retained_paths: Vec<PathBuf> = Vec::new();
            for (canonical, original) in roots {
                if retained_paths
                    .iter()
                    .any(|parent| canonical.starts_with(parent))
                {
                    continue;
                }
                let (tracks, albums) =
                    compute_aggregate_stats_for_path(&canonical, &dir_stats_cache);
                let last_scanned = scan_times
                    .get(&canonical)
                    .map(|time| std::time::UNIX_EPOCH + std::time::Duration::from_secs(*time));
                directories.push(build_directory_shallow(
                    original,
                    tracks,
                    albums,
                    last_scanned,
                ));
                retained_paths.push(canonical);
            }
            self.albums = albums;
            self.last_played_by_track = last_played_by_track;
            self.stats_cache = stats_cache;
            self.dir_stats_cache = dir_stats_cache;
            self.directories = directories;
            log::info!(
                "[startup] load_from_database: {:.1}ms ({} albums, {} dirs)",
                t_total.elapsed().as_secs_f64() * 1000.0,
                self.albums.len(),
                self.directories.len(),
            );
        }
        Ok(())
    }

    /// Add directory.
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn add_directory(&mut self, path: PathBuf) -> Result<bool, String> {
        // Check if this exact path already exists
        if self.directories.iter().any(|d| d.path == path) {
            return Ok(false); // Already exists, no scan needed
        }

        // Check if this path is a subtree of an existing directory
        for existing in &self.directories {
            if path.starts_with(&existing.path) {
                return Err(format!(
                    "Directory is already covered by existing directory: {}",
                    existing.path.display()
                ));
            }
        }

        // Check if any existing directories are subtrees of this new path
        // If so, we should remove them since this new path covers them
        let to_remove: Vec<PathBuf> = self
            .directories
            .iter()
            .filter(|d| d.path.starts_with(&path))
            .map(|d| d.path.clone())
            .collect();

        if !to_remove.is_empty() {
            log::info!(
                "New directory {} covers {} existing directories, removing them",
                path.display(),
                to_remove.len()
            );
            self.directories.retain(|d| !to_remove.contains(&d.path));
        }

        self.directories.push(build_directory_info(path));

        Ok(true) // New directory added, scan needed
    }

    /// Toggle a directory's expanded state, lazily loading children on first expand.
    pub fn toggle_directory_expanded(&mut self, target_path: &Path) -> bool {
        fn toggle_recursive(
            directories: &mut [DirectoryInfo],
            target_path: &Path,
            stats_map: &HashMap<PathBuf, (usize, std::collections::HashSet<String>)>,
        ) -> bool {
            for dir in directories {
                if dir.path == target_path {
                    dir.expanded = !dir.expanded;
                    if dir.expanded && !dir.children_loaded {
                        load_children_from_disk(dir, stats_map);
                    }
                    return true;
                }
                if dir.expanded && toggle_recursive(&mut dir.subdirectories, target_path, stats_map)
                {
                    return true;
                }
            }
            false
        }

        toggle_recursive(&mut self.directories, target_path, &self.dir_stats_cache)
    }

    /// Return the number of local tracks currently recorded in SQLite, or 0 if unavailable.
    #[must_use]
    pub fn known_local_track_count(&self) -> usize {
        self.db
            .as_ref()
            .and_then(|db| db.count_local_tracks().ok())
            .unwrap_or(0)
    }

    /// Refresh the directory stats cache (e.g., after a scan).
    pub fn refresh_dir_stats_cache(&mut self) {
        self.dir_stats_cache = compute_directory_stats(&self.albums);
        self.refresh_stats_cache();
    }

    /// Get filtered, filtered, merged, and sorted albums
    pub fn get_filtered_albums(
        &self,
        query: &str,
        sort_order: LibrarySortOrder,
        channel_filter: ChannelFilter,
        show_favorites_only: bool,
    ) -> Vec<Album> {
        // 1. Search
        let mut albums: Vec<&Album> = if query.is_empty() {
            self.albums.iter().collect()
        } else {
            self.search_albums(query)
        };

        // 2. Channel Filter
        albums.retain(|album| match channel_filter {
            ChannelFilter::All => true,
            ChannelFilter::Mono => album.uniform_channel_count() == Some(1),
            ChannelFilter::Stereo => album.uniform_channel_count() == Some(2),
            ChannelFilter::Surround => {
                // 5.0 (5 channels) or 5.1 (6 channels)
                matches!(album.uniform_channel_count(), Some(5 | 6))
            }
            ChannelFilter::Surround71 => album.uniform_channel_count() == Some(8),
            ChannelFilter::SurroundPlus => {
                // More than 8 channels
                album.uniform_channel_count().is_some_and(|ch| ch > 8)
            }
            ChannelFilter::Mixed => matches!(album.channel_type(), Some(AlbumChannelType::Mixed)),
            ChannelFilter::Specific(n) => album.uniform_channel_count() == Some(n),
        });

        // 2b. Favorites filter
        if show_favorites_only {
            albums.retain(|album| album.is_favorite);
        }

        // 3. Merge (Consolidated logic as requested)
        let mut merged_albums = group_and_merge_albums(albums);

        // 4. Sort
        match sort_order {
            LibrarySortOrder::Year => {
                merged_albums.sort_by_cached_key(|a| {
                    (std::cmp::Reverse(a.year), a.artist(), a.title.clone())
                });
            }
            LibrarySortOrder::Genre => {
                merged_albums.sort_by_cached_key(|album| {
                    (
                        album
                            .tracks
                            .first()
                            .and_then(|track| track.genre.as_ref())
                            .map(|genre| genre.to_lowercase()),
                        album.artist(),
                        album.title.clone(),
                    )
                });
            }
            LibrarySortOrder::Artist => {
                merged_albums.sort_by_cached_key(|a| {
                    (a.artist(), std::cmp::Reverse(a.year), a.title.clone())
                });
            }
            LibrarySortOrder::Album => {
                merged_albums.sort_by(|a, b| a.title.cmp(&b.title));
            }
            LibrarySortOrder::Tracks => {
                merged_albums.sort_by_cached_key(|a| {
                    (
                        std::cmp::Reverse(a.tracks.len()),
                        a.artist(),
                        a.title.clone(),
                    )
                });
            }
            LibrarySortOrder::Composer => {
                merged_albums.sort_by_cached_key(|album| {
                    (
                        album
                            .tracks
                            .first()
                            .and_then(|track| track.composer.as_ref())
                            .map(|composer| composer.to_lowercase()),
                        album.artist().clone(),
                        album.title.clone(),
                    )
                });
            }
            LibrarySortOrder::Popularity => {
                merged_albums.sort_by_cached_key(|album| {
                    (
                        std::cmp::Reverse(album.play_count),
                        album.artist().clone(),
                        album.title.clone(),
                    )
                });
            }
        }

        merged_albums
    }

    /// Get flattened directory tree for display (Recursive)
    pub fn get_directory_tree_items(&self) -> Vec<(PathBuf, usize, bool)> {
        fn add_recursive(
            items: &mut Vec<(PathBuf, usize, bool)>,
            dir_info: &DirectoryInfo,
            level: usize,
        ) {
            items.push((dir_info.path.clone(), level, dir_info.expanded));

            if dir_info.expanded {
                for subdir in &dir_info.subdirectories {
                    add_recursive(items, subdir, level + 1);
                }
            }
        }

        let mut items = Vec::new();

        for dir_info in &self.directories {
            add_recursive(&mut items, dir_info, 0);
        }
        items
    }

    pub fn remove_directory(&mut self, index: usize) -> Option<PathBuf> {
        (index < self.directories.len()).then(|| {
            let removed = self.directories.remove(index);
            let path = removed.path.clone();

            // Clean up database: remove all tracks from this directory
            if let Some(db) = &mut self.db {
                match db.remove_tracks_from_directory(&path) {
                    Ok(count) => {
                        if count > 0 {
                            log::info!(
                                "Cleaned up {} tracks from removed directory: {}",
                                count,
                                path.display()
                            );
                        }
                    }
                    Err(e) => {
                        log::warn!(
                            "Failed to clean up tracks from removed directory {}: {}",
                            path.display(),
                            e
                        );
                    }
                }
            }

            // Also remove albums that came from this directory from memory
            self.albums
                .retain(|album| !album.tracks.iter().all(|t| t.path.starts_with(&path)));

            path
        })
    }

    #[allow(
        dead_code,
        reason = "Diagnostic and compatibility helpers are retained across platform and feature configurations"
    )]
    /// Scan.
    ///
    /// # Errors
    /// Returns an error if directory scanning or database persistence fails, or the scan is cancelled.
    pub fn scan(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.scan_incremental(false)
    }

    /// Scan directories with progress callback
    /// The callback is called periodically with (`tracks_scanned`, `albums_found`)
    ///
    /// # Errors
    /// Returns an error if directory scanning or database persistence fails, or the scan is cancelled.
    pub fn scan_with_progress<F>(
        &mut self,
        progress_callback: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnMut(usize, usize),
    {
        self.scan_incremental_with_progress(false, None, progress_callback)
    }

    /// Scan directories with optional incremental mode
    /// If incremental is true, only scan new or modified files
    #[allow(
        dead_code,
        reason = "Diagnostic and compatibility helpers are retained across platform and feature configurations"
    )]
    ///
    /// # Errors
    /// Returns an error if directory scanning or database persistence fails, or the scan is cancelled.
    pub fn scan_incremental(
        &mut self,
        incremental: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.scan_incremental_with_progress(incremental, None, |_, _| {})
    }

    /// Scan directories with optional incremental mode and progress reporting
    ///
    /// If `incremental` is true, only scan new or modified files (based on mtime).
    /// If `incremental` is false, scan all files regardless of modification time.
    /// `ReplayGain` values are preserved in the database (not overwritten during scan).
    ///
    /// # Errors
    /// Returns an error if directory scanning or database persistence fails, or the scan is cancelled.
    pub fn scan_incremental_with_progress<F>(
        &mut self,
        incremental: bool,
        cancellation_token: Option<Arc<AtomicBool>>,
        mut progress_callback: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnMut(usize, usize),
    {
        self.scan_incremental_with_progress_and_pause(
            incremental,
            cancellation_token,
            None,
            &mut progress_callback,
        )
    }

    /// Scan directories with optional incremental mode, progress reporting, and pause support
    ///
    /// # Errors
    /// Returns an error if directory scanning or database persistence fails, or the scan is cancelled.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Album dynamic range is an average over track measurements"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "Incremental scanning coordinates one cancellation-aware filesystem and database lifecycle"
    )]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "The public scan API owns cancellation and pause handles for the entire scan lifecycle "
    )]
    pub fn scan_incremental_with_progress_and_pause<F>(
        &mut self,
        incremental: bool,
        cancellation_token: Option<Arc<AtomicBool>>,
        pause_flag: Option<Arc<AtomicBool>>,
        progress_callback: &mut F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnMut(usize, usize),
    {
        let mut album_map: HashMap<String, Album> = HashMap::new();
        let mut total_tracks = 0;
        let mut scanned_tracks = 0;
        let scan_time = SystemTime::now();

        // Create a map of directory path to (file count, album count)
        let mut dir_stats: HashMap<PathBuf, (usize, std::collections::HashSet<String>)> =
            HashMap::new();

        // Collect every supported audio file seen on disk so the reverse pass
        // can delete DB tracks that no longer exist without calling
        // `path.exists()` once per track.
        let mut discovered_paths: HashSet<PathBuf> = HashSet::new();

        let scan_start = Instant::now();

        // Log directories being scanned
        log::info!(
            "Scanning {} directories: {:?}",
            self.directories.len(),
            self.directories
                .iter()
                .map(|d| d.path.display().to_string())
                .collect::<Vec<_>>()
        );

        let known_mtimes = if incremental {
            self.db
                .as_ref()
                .and_then(|db| db.get_all_track_mtimes().ok())
        } else {
            None
        };

        for dir_info in &self.directories {
            // We need to scan recursively and aggregate stats
            // But scan_directory already does a recursive walk
            // We need scan_directory to return stats per subdirectory?
            // Or we can just scan the whole tree and then attribute files to directories?

            // Actually, scan_directory walks the whole tree.
            // We can modify scan_directory to return a map of directory -> stats?
            // Or just let it return total stats and we figure out the rest?

            // The issue is we want to show stats for each subdirectory in the tree.
            // So we need to know how many tracks/albums are in each subdirectory.

            // Let's modify scan_directory to take a mutable map of directory stats
            let (tracks, scanned) = self.scan_directory(
                &dir_info.path,
                &mut album_map,
                incremental,
                known_mtimes.as_ref(),
                &mut dir_stats,
                &mut discovered_paths,
                cancellation_token.clone(),
                pause_flag.clone(),
                total_tracks,
                progress_callback,
            )?;

            // Check cancellation after each directory
            if let Some(token) = &cancellation_token {
                if token.load(Ordering::Relaxed) {
                    return Err("Scan cancelled".into());
                }
            }

            total_tracks += tracks;
            scanned_tracks += scanned;

            progress_callback(total_tracks, album_map.len());
        }

        // Final progress report
        progress_callback(total_tracks, album_map.len());
        log::info!(
            "[scan] forward directory walk finished in {} ms ({} tracks, {} albums)",
            scan_start.elapsed().as_millis(),
            total_tracks,
            album_map.len()
        );
        log::info!(
            "[scan] configured directories: {:?}",
            self.directories
                .iter()
                .map(|d| d.path.clone())
                .collect::<Vec<_>>()
        );
        for (i, path) in discovered_paths.iter().take(3).enumerate() {
            log::info!("[scan] discovered sample [{}]: {}", i, path.display());
        }

        if let Some(db) = &mut self.db {
            let t0 = Instant::now();
            let missing = db.clean_missing_files_against_paths(&discovered_paths)?;
            log::info!(
                "[scan] clean missing files took {} ms (removed {})",
                t0.elapsed().as_millis(),
                missing
            );

            let t0 = Instant::now();
            let unsupported = db.clean_unsupported_extensions(SUPPORTED_AUDIO_EXTENSIONS)?;
            log::info!(
                "[scan] clean unsupported extensions took {} ms (removed {})",
                t0.elapsed().as_millis(),
                unsupported
            );
        }

        let mut changed_paths: HashSet<PathBuf> = if incremental && self.db.is_some() {
            album_map
                .values()
                .flat_map(|album| album.tracks.iter().map(|track| track.path.clone()))
                .collect()
        } else {
            HashSet::new()
        };

        // Merge with existing albums if we have a database
        if let Some(db) = &self.db
            && incremental
        {
            let t0 = Instant::now();
            progress_callback(total_tracks, album_map.len());
            // Load existing albums from database
            let existing_albums = db.load_library()?;

            // Merge existing albums that weren't updated
            for mut existing_album in existing_albums {
                existing_album.tracks.retain(|track| {
                    is_supported_audio_path(&track.path) && !changed_paths.contains(&track.path)
                });
                if existing_album.tracks.is_empty() {
                    continue;
                }

                let title_key =
                    tagged_album_key(&existing_album.title, existing_album.edition.as_deref());
                let folder_key = folder_album_key(&existing_album);
                let merge_key = if album_map.contains_key(&title_key) {
                    title_key
                } else {
                    folder_key.unwrap_or(title_key)
                };

                match album_map.get_mut(&merge_key) {
                    Some(album) => {
                        if album.id.is_none() {
                            album.id = existing_album.id;
                        }
                        if album.album_art_path.is_none() {
                            album
                                .album_art_path
                                .clone_from(&existing_album.album_art_path);
                        }
                        if album.album_art_thumbnail.is_none() {
                            album
                                .album_art_thumbnail
                                .clone_from(&existing_album.album_art_thumbnail);
                        }
                        album.tracks.extend(existing_album.tracks);
                    }
                    None => {
                        album_map.insert(merge_key, existing_album);
                    }
                }
            }
            log::info!(
                "[scan] merge with existing albums took {} ms",
                t0.elapsed().as_millis()
            );
        }

        self.albums = album_map.into_values().collect();
        self.refresh_stats_cache();
        progress_callback(total_tracks, self.albums.len());

        // Sort tracks within each album and generate album art thumbnails
        let t0 = Instant::now();
        for album in &mut self.albums {
            if album.tracks.is_empty() {
                log::warn!("Found empty album (no tracks): {}", album.title);
            }
            album.sort_tracks();

            let previous_art_path = album.album_art_path.clone();
            let previous_art_thumbnail = album.album_art_thumbnail.clone();

            // Find album art and generate thumbnail if not already present
            find_and_generate_album_thumbnail(album);
            if incremental
                && (album.album_art_path != previous_art_path
                    || album.album_art_thumbnail != previous_art_thumbnail)
                && let Some(track) = album.tracks.first()
            {
                changed_paths.insert(track.path.clone());
            }

            // Calculate dynamic range (average replay gain)
            let gains: Vec<f64> = album.tracks.iter().filter_map(|t| t.replay_gain).collect();
            if !gains.is_empty() {
                let sum: f64 = gains.iter().sum();
                album.dynamic_range = Some(sum / gains.len() as f64);
            }
        }
        log::info!(
            "[scan] album post-processing took {} ms",
            t0.elapsed().as_millis()
        );

        // Sort albums by artist (computed from tracks) and title
        let t0 = Instant::now();
        self.albums
            .sort_by_cached_key(|a| (a.artist(), a.title.clone()));
        log::info!("[scan] sort albums took {} ms", t0.elapsed().as_millis());

        // Compute directory stats from the final album set, after incremental
        // scans have merged skipped DB tracks back in.
        let t0 = Instant::now();
        dir_stats = compute_directory_stats(&self.albums);
        for dir_info in &mut self.directories {
            let (tracks, albums) = compute_aggregate_stats_for_path(&dir_info.path, &dir_stats);
            dir_info.file_count = tracks;
            dir_info.album_count = albums;
            dir_info.last_scanned = Some(scan_time);
            // Reset children so they get fresh stats on next expand
            dir_info.subdirectories.clear();
            dir_info.children_loaded = false;
        }
        log::info!(
            "[scan] directory stats computation took {} ms",
            t0.elapsed().as_millis()
        );

        // Update the stats cache for lazy loading
        self.dir_stats_cache = dir_stats;

        // Save to database if available
        if let Some(db) = &mut self.db {
            progress_callback(total_tracks, self.albums.len());

            let t0 = Instant::now();
            let saved_tracks = if incremental {
                db.save_album_changes(&self.albums, &changed_paths)?
            } else {
                db.save_albums(&self.albums)?;
                self.albums.iter().map(|album| album.tracks.len()).sum()
            };
            log::info!(
                "[scan] save albums took {} ms (wrote {} tracks)",
                t0.elapsed().as_millis(),
                saved_tracks
            );

            if incremental {
                log::info!(
                    "[scan] skipped full FTS rebuild for incremental scan; SQLite triggers updated changed rows"
                );
            } else {
                // Sync FTS index to ensure search works correctly after scan.
                // Full scans rewrite every row, so rebuild once from the final state.
                let t0 = Instant::now();
                if let Err(e) = db.sync_fts_index() {
                    log::warn!("Failed to sync FTS index after scan: {e}");
                }
                log::info!("[scan] sync FTS index took {} ms", t0.elapsed().as_millis());
            }

            // Record scan history for each directory
            let t0 = Instant::now();
            for dir_info in &self.directories {
                db.record_scan(&dir_info.path, dir_info.file_count, dir_info.album_count)?;
            }
            log::info!(
                "[scan] record scan history took {} ms",
                t0.elapsed().as_millis()
            );

            // Checkpoint the WAL to prevent unbounded growth during scanning.
            // Without this, the WAL grows indefinitely when other connections
            // (e.g., the TUI read connection) hold read snapshots.
            let t0 = Instant::now();
            if let Err(e) = db.checkpoint_wal() {
                log::warn!("Failed to checkpoint WAL after scan: {e}");
            }
            log::info!("[scan] checkpoint WAL took {} ms", t0.elapsed().as_millis());
        }

        log::info!(
            "Scan complete: {} tracks ({} scanned), {} albums, total {} ms",
            total_tracks,
            scanned_tracks,
            self.albums.len(),
            scan_start.elapsed().as_millis()
        );

        // Log album titles for debugging (at debug level to avoid spam)
        if log::log_enabled!(log::Level::Debug) {
            for album in &self.albums {
                log::debug!("  Album: {} ({} tracks)", album.title, album.tracks.len());
            }
        }

        Ok(())
    }

    /// Clean up database by removing tracks for files that no longer exist
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn clean_database(&mut self) -> Result<usize, Box<dyn std::error::Error>> {
        self.clean_database_with_progress(|_, _| {})
    }

    /// Clean up database with progress callback
    /// The callback is called periodically with (checked, total)
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn clean_database_with_progress<F>(
        &mut self,
        progress_callback: F,
    ) -> Result<usize, Box<dyn std::error::Error>>
    where
        F: FnMut(usize, usize),
    {
        if let Some(db) = &mut self.db {
            let removed = db.clean_missing_files_with_progress(progress_callback)?;
            // Reload library after cleanup
            self.load_from_database()?;
            Ok(removed)
        } else {
            Ok(0)
        }
    }

    /// Clear all persisted library albums/tracks and reset the in-memory view.
    ///
    /// # Errors
    /// Returns an error if library filesystem access, scanning, or database operations fail.
    pub fn clear_library_content(&mut self) -> Result<usize, Box<dyn std::error::Error>> {
        let removed = if let Some(db) = &mut self.db {
            db.clear_library_content()?
        } else {
            self.albums.iter().map(|album| album.tracks.len()).sum()
        };

        self.albums.clear();
        self.directories.clear();
        self.dir_stats_cache.clear();
        self.invalidate_stats_cache();

        Ok(removed)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "The operation accepts the complete plugin or scan context explicitly"
    )]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "The public scan API owns cancellation and pause handles for the entire scan lifecycle "
    )]
    pub(super) fn scan_directory<F>(
        &self,
        dir: &Path,
        album_map: &mut HashMap<String, Album>,
        incremental: bool,
        known_mtimes: Option<&HashMap<PathBuf, u64>>,
        dir_stats: &mut HashMap<PathBuf, (usize, std::collections::HashSet<String>)>,
        discovered_paths: &mut HashSet<PathBuf>,
        cancellation_token: Option<Arc<AtomicBool>>,
        pause_flag: Option<Arc<AtomicBool>>,
        progress_base_tracks: usize,
        progress_callback: &mut F,
    ) -> Result<(usize, usize), Box<dyn std::error::Error>>
    where
        F: FnMut(usize, usize),
    {
        let mut total_tracks = 0;
        let mut scanned_tracks = 0;

        // We need to track albums found in each directory to avoid double counting
        // But an album might be split across directories?
        // For simplicity, let's count unique albums found in this directory (non-recursive)
        // We'll use a local map for this directory's albums

        for entry in WalkDir::new(dir).follow_links(true) {
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => {
                    // Fail fast when a configured root directory itself is
                    // unavailable (e.g. an unmounted NAS share) so the reverse
                    // cleanup pass never mistakes an unmounted volume for
                    // deleted tracks. Skip broken symlinks and unreadable
                    // child entries beneath a reachable root.
                    if err.depth() == 0 {
                        return Err(Box::new(err));
                    }
                    log::warn!(
                        "Skipping unreadable entry while scanning {}: {err}",
                        dir.display()
                    );
                    continue;
                }
            };
            let path = entry.path();

            Self::check_scan_cancel_or_pause(cancellation_token.as_ref(), pause_flag.as_ref())?;

            if !entry.file_type().is_file() {
                continue;
            }

            if let Some(ext) = path.extension() {
                let ext = ext.to_string_lossy().to_lowercase();
                if is_supported_audio_extension(&ext) {
                    total_tracks += 1;
                    progress_callback(progress_base_tracks + total_tracks, album_map.len());

                    // Record that this file still exists on disk. The reverse
                    // cleanup pass uses this set to delete DB tracks that were
                    // not seen during the directory walk, avoiding one
                    // `path.exists()` syscall per track.
                    discovered_paths.insert(path.to_path_buf());

                    // Update stats for the parent directory of this file.
                    // Album keys are stitched in below (post-scan) once each
                    // track has been associated with an album in `album_map`.
                    if let Some(parent) = path.parent() {
                        let stats = dir_stats.entry(parent.to_path_buf()).or_default();
                        stats.0 += 1;
                    }

                    // Check if we should skip this file in incremental mode
                    if incremental {
                        let file_mtime = get_file_mtime(path).unwrap_or(0);
                        let db_mtime = match known_mtimes {
                            Some(map) => map.get(path).copied(),
                            None => self
                                .db
                                .as_ref()
                                .and_then(|db| db.get_track_mtime(path).ok().flatten()),
                        };
                        if let Some(db_mtime) = db_mtime
                            && file_mtime <= db_mtime
                        {
                            continue;
                        }
                    }

                    scanned_tracks += 1;

                    match extract_metadata(path) {
                        Ok(metadata) => {
                            // When a track has no album tag, create a standalone
                            // single-track album keyed by file path so that loose
                            // files are not all lumped into one giant "Unknown Album".
                            let has_album_tag = metadata
                                .album
                                .as_ref()
                                .is_some_and(|album| !album.trim().is_empty());

                            let raw_album_title = if has_album_tag {
                                metadata.album.clone().unwrap()
                            } else {
                                // Use parent folder name as album title so all untagged
                                // files in the same directory are grouped together.
                                path.parent().and_then(|p| p.file_name()).map_or_else(
                                    || "Unknown Album".to_string(),
                                    |n| n.to_string_lossy().to_string(),
                                )
                            };

                            let album_title = clean_album_title(&raw_album_title);

                            let key = if has_album_tag {
                                // Albums are keyed by title only - artist comes from tracks
                                // Include edition in key to separate versions
                                tagged_album_key(&album_title, metadata.edition.as_deref())
                            } else {
                                // Group by folder path so all untagged files in the same
                                // directory become one album.
                                let folder = path
                                    .parent()
                                    .map_or_default(|p| p.to_string_lossy().to_string());
                                format!("__folder__|{folder}")
                            };

                            let album = album_map.entry(key).or_insert_with(|| {
                                // Capitalize first letter of each word for nice display
                                let display_title = capitalize_words(&album_title);

                                Album {
                                    id: None,
                                    title: display_title,
                                    year: metadata.year,
                                    tracks: Vec::new(),
                                    album_art_path: None,
                                    album_art_thumbnail: None,
                                    play_count: 0,
                                    edition: metadata.edition.clone(),
                                    dynamic_range: None,
                                    is_favorite: false,
                                    uuid: None,
                                }
                            });

                            let track = Track::from_metadata(path.to_path_buf(), metadata);
                            album.tracks.push(track);
                        }
                        Err(e) => {
                            log::warn!("Failed to extract metadata from {}: {}", path.display(), e);
                        }
                    }
                }
            }
        }

        // Post-process to count unique albums per directory
        // This is expensive if we iterate everything again.
        // Maybe we can just iterate the album_map at the end?
        // For each album, look at its tracks, find their parent directories, and update the set of albums for that directory.

        // Let's do that in scan_incremental_with_progress instead of here.
        // So here we just update track counts.

        Ok((total_tracks, scanned_tracks))
    }

    /// Search albums with FTS5 prefix matching, in-memory substring matching,
    /// and a typo-tolerant fuzzy fallback (e.g. `"avolnation"` -> `"AWOLNATION"`).
    pub fn search_albums(&self, query: &str) -> Vec<&Album> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return self.albums.iter().collect();
        }

        let mut results = Vec::new();
        let mut indexed_ids = HashSet::new();
        let mut fts_succeeded = false;

        // Use FTS5 search if database is available
        if let Some(db) = &self.db
            && let Ok(album_ids) = db.search_library(trimmed)
        {
            indexed_ids.extend(album_ids);
            fts_succeeded = true;
        }

        let query_lower = trimmed.to_lowercase();
        let run_full_in_memory = !fts_succeeded || indexed_ids.is_empty();

        for album in &self.albums {
            let indexed_match = album
                .id
                .is_some_and(|album_id| fts_succeeded && indexed_ids.contains(&album_id));
            if indexed_match {
                results.push(album);
                continue;
            }
            let matched = if run_full_in_memory || album.id.is_none() {
                Self::album_matches_search_query(album, &query_lower)
            } else {
                // Even when FTS5 returned hits for other albums, check core
                // metadata substrings in memory so mid-word substrings (e.g.
                // "nation" -> "AWOLNATION") and compilation track artists are
                // never hidden by prefix-only FTS5 matching.
                Self::album_matches_metadata_substring(album, &query_lower)
            };
            if matched {
                results.push(album);
            }
        }

        if !results.is_empty() || query_lower.chars().count() < 3 {
            return results;
        }

        // Typo-tolerant fuzzy fallback when exact FTS5 and substring search
        // produced no hits (e.g. "avolnation" for "AWOLNATION").
        let mut fuzzy_matches: Vec<(f64, usize, &Album)> = self
            .albums
            .iter()
            .enumerate()
            .filter_map(|(idx, album)| {
                Self::album_fuzzy_search_score(album, &query_lower)
                    .map(|score| (score, idx, album))
            })
            .collect();
        fuzzy_matches.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then_with(|| a.1.cmp(&b.1))
        });
        fuzzy_matches
            .into_iter()
            .map(|(_, _, album)| album)
            .collect()
    }

    fn album_matches_metadata_substring(album: &Album, query_lower: &str) -> bool {
        if album.title.to_lowercase().contains(query_lower) {
            return true;
        }
        if album.artist().to_lowercase().contains(query_lower) {
            return true;
        }
        for track in &album.tracks {
            if let Some(title) = &track.title
                && title.to_lowercase().contains(query_lower)
            {
                return true;
            }
            if let Some(artist) = &track.artist
                && artist.to_lowercase().contains(query_lower)
            {
                return true;
            }
        }
        false
    }

    fn fuzzy_word_score(query_word: &str, candidate_word: &str) -> Option<f64> {
        if candidate_word.contains(query_word) {
            return Some(1.0);
        }
        let q_len = query_word.chars().count();
        if q_len < 4 {
            return None;
        }
        let c_len = candidate_word.chars().count();
        let max_edits = if q_len >= 7 { 2 } else { 1 };

        let mut best: Option<f64> = None;

        // Full-word comparison (handles typos like "avolnation" -> "awolnation").
        if q_len.abs_diff(c_len) <= max_edits {
            let dist = strsim::damerau_levenshtein(query_word, candidate_word);
            if dist <= max_edits {
                let sim = strsim::jaro_winkler(query_word, candidate_word);
                if sim >= 0.82 {
                    best = Some(sim);
                }
            }
        }

        // Prefix comparison (handles live typing with a typo, e.g. "avoln" -> "awolnation").
        if c_len > q_len {
            let prefix: String = candidate_word.chars().take(q_len).collect();
            let dist = strsim::damerau_levenshtein(query_word, &prefix);
            if dist <= 1 {
                let sim = strsim::jaro_winkler(query_word, &prefix);
                if sim >= 0.84 {
                    best = Some(best.map_or(sim, |prev| prev.max(sim)));
                }
            }
        }

        best
    }

    fn fuzzy_text_score(text: &str, query_words: &[&str]) -> Option<f64> {
        if query_words.is_empty() {
            return None;
        }
        let text_lower = text.to_lowercase();
        let candidate_words: Vec<&str> = text_lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        if candidate_words.is_empty() {
            return None;
        }

        let mut total = 0.0;
        for &qw in query_words {
            let best = candidate_words
                .iter()
                .filter_map(|&cw| Self::fuzzy_word_score(qw, cw))
                .fold(0.0_f64, f64::max);
            if best == 0.0 {
                return None;
            }
            total += best;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "Query word count is small and used only for search ranking"
        )]
        Some(total / query_words.len() as f64)
    }

    pub(crate) fn fuzzy_text_matches_query(text: &str, query_lower: &str) -> bool {
        let query_words: Vec<&str> = query_lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        Self::fuzzy_text_score(text, &query_words).is_some()
    }

    fn album_fuzzy_search_score(album: &Album, query_lower: &str) -> Option<f64> {
        let query_words: Vec<&str> = query_lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        if query_words.is_empty() {
            return None;
        }

        let mut best: Option<f64> = None;
        let mut consider = |text: &str| {
            if let Some(score) = Self::fuzzy_text_score(text, &query_words) {
                best = Some(best.map_or(score, |prev| prev.max(score)));
            }
        };

        consider(&album.title);
        consider(&album.artist());
        for track in &album.tracks {
            if let Some(title) = &track.title {
                consider(title);
            }
            if let Some(artist) = &track.artist {
                consider(artist);
            }
        }
        // Multi-word queries can span artist + album title (e.g. "avolnation megalythic").
        if best.is_none() && query_words.len() > 1 {
            let combined = format!("{} {}", album.artist(), album.title);
            best = Self::fuzzy_text_score(&combined, &query_words);
        }

        best
    }

    pub(super) fn album_matches_search_query(album: &Album, query_lower: &str) -> bool {
        // Match album title
        if album.title.to_lowercase().contains(query_lower) {
            return true;
        }
        // Match album artist
        if album.artist().to_lowercase().contains(query_lower) {
            return true;
        }
        // Match channel labels so "5.0", "5.1", "10ch", etc. work in search.
        if let Some(channels) = album.uniform_channel_count() {
            let channel_label = crate::library_stats::format_channel_count(channels).to_lowercase();
            if channel_label.contains(query_lower) || channels.to_string() == query_lower {
                return true;
            }
        }
        // Match track titles, artists, and filenames
        for track in &album.tracks {
            if let Some(title) = &track.title {
                if title.to_lowercase().contains(query_lower) {
                    return true;
                }
            }
            // Match track artist
            if let Some(artist) = &track.artist {
                if artist.to_lowercase().contains(query_lower) {
                    return true;
                }
            }
            // Match track filename (for files with no metadata tags)
            if let Some(filename) = track.path.file_stem() {
                if filename
                    .to_string_lossy()
                    .to_lowercase()
                    .contains(query_lower)
                {
                    return true;
                }
            }
            // Match parent directory names for tagged albums whose display title differs
            // from their on-disk QA/source folder.
            if track.path.ancestors().any(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().to_lowercase().contains(query_lower))
            }) {
                return true;
            }
        }
        false
    }

    /// Update directory scan times from database
    pub fn update_directory_scan_times(&mut self) {
        if let Some(db) = &self.db {
            for dir_info in &mut self.directories {
                if let Ok(Some(scan_time)) = db.get_last_scan_time(&dir_info.path) {
                    dir_info.last_scanned =
                        Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(scan_time));
                }
            }
        }
    }
}

#[cfg(test)]
mod scan_resilience_tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn scan_skips_broken_symlinks_instead_of_aborting() {
        let dir = tempfile::tempdir().unwrap();
        let broken_link = dir.path().join("dangling.flac");
        std::os::unix::fs::symlink(dir.path().join("does-not-exist.flac"), &broken_link).unwrap();

        let mut library = MusicLibrary::new();
        library.add_directory(dir.path().to_path_buf()).unwrap();
        library
            .scan()
            .expect("broken symlink must be skipped instead of aborting scan");
    }
}
