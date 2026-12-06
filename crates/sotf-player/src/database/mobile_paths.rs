use crate::library::mobile_paths::MobileMusicRoot;
use rusqlite::{Result, params};
use std::path::Path;

use super::MusicDatabase;

impl MusicDatabase {
    pub(crate) fn rebase_mobile_music_paths(&mut self, root: &MobileMusicRoot) -> Result<()> {
        let transaction = self.conn.transaction()?;
        for (table, column, local_only) in [
            ("tracks", "path", false),
            ("albums", "album_art_path", false),
            ("scan_history", "directory", false),
            ("play_history", "track_path", false),
            ("playlist_tracks", "track_path", false),
            ("track_sources", "source_path", true),
            ("track_sources", "external_id", true),
        ] {
            let rows = {
                let source_filter = if local_only {
                    " AND source_id IN (SELECT id FROM library_sources WHERE source_type = 'local')"
                } else {
                    ""
                };
                let mut statement = transaction.prepare(&format!(
                    "SELECT id, {column} FROM {table} WHERE {column} IS NOT NULL{source_filter}"
                ))?;
                let rows = statement.query_map([], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                })?;
                rows.collect::<Result<Vec<_>>>()?
            };
            let mut statement =
                transaction.prepare(&format!("UPDATE {table} SET {column} = ?1 WHERE id = ?2"))?;
            for (id, path) in rows {
                if let Some(rebased) = root.rebase(Path::new(&path)) {
                    statement.execute(params![rebased.to_string_lossy(), id])?;
                }
            }
        }
        let sources = {
            let mut statement = transaction.prepare("SELECT id, audio_source_json FROM track_sources WHERE audio_source_json IS NOT NULL")?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<Vec<_>>>()?
        };
        for (id, json) in sources {
            if let Ok(sotf_audio::decoder::AudioSource::File(path)) = serde_json::from_str(&json)
                && let Some(rebased) = root.rebase(&path)
            {
                let json = serde_json::to_string(&sotf_audio::decoder::AudioSource::File(rebased))
                    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
                transaction.execute(
                    "UPDATE track_sources SET audio_source_json = ?1 WHERE id = ?2",
                    params![json, id],
                )?;
            }
        }
        transaction.commit()
    }
}
