use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccount {
    pub uid: u64,
    pub login: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub has_plus: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistRef {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub album_id: Option<u64>,
    pub album_title: Option<String>,
    pub title: String,
    pub artist: String,
    pub artist_id: Option<u64>,
    #[serde(default)]
    pub artists: Vec<ArtistRef>,
    pub artwork_url: Option<String>,
    pub duration_ms: u64,
    #[serde(default)]
    pub liked: bool,
    #[serde(default)]
    pub disliked: bool,
    #[serde(default)]
    pub available: bool,
    pub content_warning: Option<String>,
}

impl Track {
    pub fn track_album_key(&self) -> String {
        match self.album_id {
            Some(aid) => format!("{}:{aid}", self.id),
            None => self.id.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistSummary {
    pub id: u64,
    pub name: String,
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub likes_count: u64,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub liked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumSummary {
    pub id: u64,
    pub title: String,
    pub artist: String,
    pub artist_id: Option<u64>,
    #[serde(default)]
    pub artists: Vec<ArtistRef>,
    pub artwork_url: Option<String>,
    pub year: Option<u32>,
    pub track_count: usize,
    pub album_type: Option<String>, // "single", "album", "compilation"
    #[serde(default)]
    pub liked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistSummary {
    pub owner_uid: u64,
    pub kind: u64,
    pub title: String,
    pub owner_name: String,
    pub artwork_url: Option<String>,
    pub track_count: usize,
    pub description: Option<String>,
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub editable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistDetail {
    pub summary: PlaylistSummary,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumDetail {
    pub summary: AlbumSummary,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistProfileData {
    pub artist: ArtistSummary,
    pub track_count: usize,
    pub album_count: usize,
    pub popular_tracks: Vec<Track>,
    pub albums: Vec<AlbumSummary>,
    pub similar_artists: Vec<ArtistSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricLine {
    pub time_ms: Option<u64>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackLyrics {
    pub is_synced: bool,
    pub lines: Vec<LyricLine>,
    pub full_text: String,
    pub writers: Vec<String>,
    pub source: Option<String>,
    pub needs_auth: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackArtistRef {
    pub id: u64,
    pub name: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackDetail {
    pub track: Track,
    pub cover_hd_url: Option<String>,
    pub artists: Vec<TrackArtistRef>,
    pub album: Option<AlbumSummary>,
    pub release_date: Option<String>,
    pub year: Option<u32>,
    pub genre: Option<String>,
    pub labels: Vec<String>,
    pub major: Option<String>,
    pub track_position: Option<u32>,
    pub album_track_count: Option<usize>,
    pub chart_position: Option<u32>,
    pub chart_listeners: Option<u64>,
    pub loudness_lufs: Option<f64>,
    pub accent_color: Option<String>,
    pub average_color: Option<String>,
    pub has_sync_lyrics: bool,
    pub has_text_lyrics: bool,
    pub lyrics: Option<TrackLyrics>,
    pub similar_tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeData {
    pub personal_playlists: Vec<PlaylistSummary>,
    pub new_releases: Vec<AlbumSummary>,
    pub chart_tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveBatch {
    pub batch_id: Option<String>,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveSettings {
    pub diversity: String,
    pub mood_energy: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PagedResult<T> {
    pub items: Vec<T>,
    pub has_more: bool,
    pub next_page: usize,
    pub total: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalHistoryEntry {
    pub played_at_ms: u64,
    pub track: Track,
}

#[derive(Debug, Clone)]
pub struct ResolvedAudio {
    pub url: String,
    pub codec: String,
    pub bitrate_kbps: u32,
    pub is_preview: bool,
}

/// Convert Yandex Music `coverUri` / `ogImage` (`.../%%`) into a full crisp HTTPS URL.
pub fn format_cover_uri(raw: Option<&str>, size: &str) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    let replaced = if s.contains("%%") {
        s.replace("%%", size)
    } else {
        s.to_string()
    };
    if replaced.starts_with("http://") || replaced.starts_with("https://") {
        Some(replaced)
    } else {
        Some(format!("https://{replaced}"))
    }
}

pub fn json_id_to_string(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

pub fn json_id_to_u64(v: &serde_json::Value) -> Option<u64> {
    match v {
        serde_json::Value::Number(n) => n.as_u64(),
        serde_json::Value::String(s) => s.trim().parse::<u64>().ok(),
        _ => None,
    }
}
