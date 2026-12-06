use std::path::{Path, PathBuf};

/// File extensions that the library should import as playable local audio.
///
/// Keep this in sync with `sotf-engine`'s decoder support. Symphonia can
/// parse Ogg/MP4 Opus containers, but this build does not include an Opus
/// decoder, so `.opus` is intentionally absent here.
pub const SUPPORTED_AUDIO_EXTENSIONS: &[&str] = &[
    "flac",
    "mp3",
    "m4a",
    "mp4",
    "aac",
    "ogg",
    "oga",
    "wav",
    "aiff",
    "aif",
    "wv",
    "wvp",
    "wavpack",
    #[cfg(feature = "iamf")]
    "iamf",
];

/// Waveform samples stored on a track. The scanner/database contract uses a
/// fixed 128-bin waveform, so keep the in-memory shape thin and explicit.
pub const TRACK_WAVEFORM_SAMPLES: usize = 128;

/// Common album art file names to look for (case-insensitive)
pub(super) const ALBUM_ART_FILENAMES: &[&str] = &[
    "cover.jpg",
    "cover.jpeg",
    "cover.png",
    "folder.jpg",
    "folder.jpeg",
    "folder.png",
    "front.jpg",
    "front.jpeg",
    "front.png",
    "album.jpg",
    "album.jpeg",
    "album.png",
    "artwork.jpg",
    "artwork.jpeg",
    "artwork.png",
];

/// Thumbnail size in pixels (160x160 for crisp display on high-DPI screens)
pub(super) const THUMBNAIL_SIZE: u32 = 160;

/// Move a corrupt image file aside by appending `.bak` to its name.
///
/// If `<path>.bak` already exists, appends `.bak.1`, `.bak.2`, etc.
/// Returns the path the file was moved to, or `None` if the move failed.
fn move_to_bak(path: &Path) -> Option<PathBuf> {
    let mut dest = path.as_os_str().to_os_string();
    dest.push(".bak");
    let mut dest = PathBuf::from(dest);

    let mut counter = 1;
    while dest.exists() {
        let mut candidate = path.as_os_str().to_os_string();
        candidate.push(format!(".bak.{counter}"));
        dest = PathBuf::from(candidate);
        counter += 1;
    }

    if let Err(e) = std::fs::rename(path, &dest) {
        log::warn!(
            "Failed to move corrupt image {} to {}: {}",
            path.display(),
            dest.display(),
            e
        );
        return None;
    }

    Some(dest)
}

/// Generate a PNG thumbnail from an image file
///
/// PNG format is used instead of JPEG for several reasons:
/// - Lossless compression preserves quality
/// - Standardized format ensures consistent stride/pitch for rendering
/// - Better compatibility with GPUI's image rendering pipeline
/// - Supports alpha channel if needed
pub(super) fn generate_thumbnail(image_path: &Path) -> Option<Vec<u8>> {
    use image::ImageReader;
    use std::io::Cursor;

    // Load the image, guessing the real format from the file contents rather
    // than relying on the extension. This handles cover files that are named
    // e.g. `cover.png` but actually contain JPEG data.
    let img = match ImageReader::open(image_path).and_then(image::ImageReader::with_guessed_format)
    {
        Ok(reader) => match reader.decode() {
            Ok(img) => img,
            Err(e) => {
                log::warn!("Failed to decode image {}: {}", image_path.display(), e);
                if let Some(backup) = move_to_bak(image_path) {
                    log::info!("Moved corrupt image to {}", backup.display());
                }
                return None;
            }
        },
        Err(e) => {
            log::warn!("Failed to open image {}: {}", image_path.display(), e);
            if let Some(backup) = move_to_bak(image_path) {
                log::info!("Moved corrupt image to {}", backup.display());
            }
            return None;
        }
    };

    // Resize to thumbnail size using Lanczos3 for quality
    let thumbnail = img.thumbnail(THUMBNAIL_SIZE, THUMBNAIL_SIZE);

    // Encode as PNG (lossless, standardized format)
    let mut buffer = Cursor::new(Vec::new());
    if let Err(e) = thumbnail.write_to(&mut buffer, image::ImageFormat::Png) {
        log::warn!(
            "Failed to encode thumbnail for {}: {}",
            image_path.display(),
            e
        );
        return None;
    }

    Some(buffer.into_inner())
}
