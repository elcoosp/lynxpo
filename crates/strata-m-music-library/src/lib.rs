//! `strata-m-music-library` — the portable core for the `music-library`
//! module.
//!
//! The core owns album/song record parsing, per-album filtering, and
//! duration totals. Permission snapshots reuse `strata-m-contacts`;
//! native shims query the platform media stores.
//!
//! The module spec (`spec/music-library.spec.ts`) maps:
//! - `getAlbums()` → [`parse_albums`],
//! - `getSongs(albumId)` → [`parse_songs`] + [`songs_for_album`],
//! - `getPermissions()` / `requestPermissions()` →
//!   [`strata_m_contacts::PermissionSnapshot`].
//!
//! Legacy contract preserved: missing string fields read as `""`,
//! negative durations clamp to `0`, and an empty `albumId` returns all
//! songs (the playground's `getSongs('')` and the Android demo tracks).
//!
//! No panics: every input is normalized into a total mapping.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// One album as reported to JS (`{id, title, artist}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub artist: String,
}

/// One song as reported to JS (`{id, title, artist, duration, albumId}`),
/// with `duration` in whole seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: i64,
    pub album_id: String,
}

/// Raw album row from a native enumeration.
pub type RawAlbum = (Option<String>, Option<String>, Option<String>);

/// Raw song row from a native enumeration.
pub type RawSong = (
    Option<String>,
    Option<String>,
    Option<String>,
    i64,
    Option<String>,
);

/// Parse raw `(id, title, artist)` triples; missing fields read as `""`.
#[must_use]
pub fn parse_albums(raw: &[RawAlbum]) -> Vec<Album> {
    raw.iter()
        .map(|(id, title, artist)| Album {
            id: id.clone().unwrap_or_default(),
            title: title.clone().unwrap_or_default(),
            artist: artist.clone().unwrap_or_default(),
        })
        .collect()
}

/// Parse raw `(id, title, artist, duration_secs, album_id)` rows;
/// missing strings read as `""` and negative durations clamp to `0`.
#[must_use]
pub fn parse_songs(raw: &[RawSong]) -> Vec<Song> {
    raw.iter()
        .map(|(id, title, artist, duration, album_id)| Song {
            id: id.clone().unwrap_or_default(),
            title: title.clone().unwrap_or_default(),
            artist: artist.clone().unwrap_or_default(),
            duration_secs: (*duration).max(0),
            album_id: album_id.clone().unwrap_or_default(),
        })
        .collect()
}

/// Songs belonging to `album_id`. An empty `album_id` returns every
/// song, matching the legacy `getSongs('')` callers.
#[must_use]
pub fn songs_for_album(songs: &[Song], album_id: &str) -> Vec<Song> {
    if album_id.is_empty() {
        return songs.to_vec();
    }
    songs
        .iter()
        .filter(|song| song.album_id == album_id)
        .cloned()
        .collect()
}

/// Total duration in seconds across `songs` (saturating).
#[must_use]
pub fn total_duration_secs(songs: &[Song]) -> i64 {
    songs.iter().fold(0_i64, |total, song| {
        total.saturating_add(song.duration_secs)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_song(id: &str, album: &str, duration: i64) -> RawSong {
        (
            Some(id.to_string()),
            Some(format!("Track {id}")),
            Some("LynxPo".to_string()),
            duration,
            Some(album.to_string()),
        )
    }

    #[test]
    fn album_parsing_defaults_missing_fields() {
        let albums = parse_albums(&[
            (Some("a1".to_string()), Some("First".to_string()), None),
            (None, None, None),
        ]);
        assert_eq!(albums[0].id, "a1");
        assert_eq!(albums[0].title, "First");
        assert_eq!(albums[0].artist, "");
        assert_eq!(albums[1].id, "");
        assert_eq!(albums[1].title, "");
    }

    #[test]
    fn song_parsing_clamps_negative_durations() {
        let songs = parse_songs(&[raw_song("1", "a1", -30)]);
        assert_eq!(songs[0].duration_secs, 0);
        assert_eq!(songs[0].album_id, "a1");
    }

    #[test]
    fn album_filtering_empty_returns_all() {
        let songs = parse_songs(&[
            raw_song("1", "a1", 180),
            raw_song("2", "a1", 212),
            raw_song("3", "a2", 95),
        ]);
        assert_eq!(songs_for_album(&songs, "").len(), 3);

        let filtered = songs_for_album(&songs, "a1");
        let a1: Vec<&str> = filtered.iter().map(|song| song.id.as_str()).collect();
        assert_eq!(a1, vec!["1", "2"]);
        assert!(songs_for_album(&songs, "unknown").is_empty());
    }

    #[test]
    fn duration_totals() {
        let songs = parse_songs(&[raw_song("1", "a1", 180), raw_song("2", "a1", 212)]);
        assert_eq!(total_duration_secs(&songs), 392);
        assert_eq!(total_duration_secs(&[]), 0);
        assert_eq!(
            total_duration_secs(&parse_songs(&[
                raw_song("x", "", i64::MAX),
                raw_song("y", "", 1)
            ])),
            i64::MAX
        );
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Undetermined);
        assert_eq!(snapshot.to_record(), ("undetermined", false));
        assert!(snapshot.status.needs_request());
    }
}
