use crate::config::local_history_path;
use crate::models::*;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use md5::{Digest, Md5};
use rand::Rng;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT_LANGUAGE, AUTHORIZATION, USER_AGENT};
use reqwest::Client;
use serde_json::Value;
use sha2::Sha256;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use url::Url;

const API_BASE: &str = "https://api.music.yandex.net";
const CLIENT_HEADER_VALUE: &str = "YandexMusicAndroid/24023621";
const DOWNLOAD_SIGN_SALT: &str = "XGRlBW9FXlekgbPrRHuSiA";
const LYRICS_SIGN_KEY: &str = "p93jhgh689SBReK6ghtw62";

type HmacSha256 = Hmac<Sha256>;

fn sign_lyrics_request(track_id: &str, timestamp: u64) -> String {
    let mut mac =
        HmacSha256::new_from_slice(LYRICS_SIGN_KEY.as_bytes()).expect("HMAC accepts any key size");
    mac.update(format!("{track_id}{timestamp}").as_bytes());
    let bytes = mac.finalize().into_bytes();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn now_iso8601_utc() -> String {
    // Simple RFC3339 timestamp without extra chrono crate
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, m, d, hh, mm, ss) = unix_secs_to_ymd_hms(secs);
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}.000Z")
}

fn unix_secs_to_ymd_hms(secs: u64) -> (i64, u32, u32, u32, u32, u32) {
    let ss = (secs % 60) as u32;
    let mins = secs / 60;
    let mm = (mins % 60) as u32;
    let hours = mins / 60;
    let hh = (hours % 24) as u32;
    let days = (hours / 24) as i64;
    // Howard Hinnant civil_from_days algorithm
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m, d, hh, mm, ss)
}

fn random_play_id() -> String {
    let mut rng = rand::thread_rng();
    let a: u32 = rng.gen();
    let b: u32 = rng.gen();
    let c: u32 = rng.gen();
    format!("{a:08x}-{b:08x}-{c:08x}")
}

fn load_persisted_history() -> VecDeque<LocalHistoryEntry> {
    let path = local_history_path();
    if let Ok(content) = std::fs::read_to_string(path) {
        if let Ok(list) = serde_json::from_str::<Vec<LocalHistoryEntry>>(&content) {
            return VecDeque::from(list);
        }
    }
    VecDeque::new()
}

fn save_persisted_history_owned(entries: Vec<LocalHistoryEntry>) {
    let path = local_history_path();
    if let Ok(json) = serde_json::to_string(&entries) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, &json).is_ok() {
            if std::fs::rename(&tmp, &path).is_err() {
                let _ = std::fs::write(&path, &json);
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }
}

fn persist_history_async(entries: Vec<LocalHistoryEntry>) {
    tokio::task::spawn_blocking(move || {
        save_persisted_history_owned(entries);
    });
}

#[derive(Debug, Clone)]
pub struct AccountSyncSets {
    pub liked_ids: Vec<String>,
    pub disliked_ids: Vec<String>,
    pub liked_artist_ids: Vec<u64>,
    pub liked_album_ids: Vec<u64>,
}

#[derive(Clone)]
pub struct YandexMusicClient {
    http: Client,
    token: Arc<RwLock<Option<String>>>,
    language: Arc<RwLock<String>>,
    audio_quality: Arc<RwLock<String>>,
    account: Arc<RwLock<Option<UserAccount>>>,
    liked_track_ids_ordered: Arc<RwLock<Vec<String>>>,
    liked_track_ids: Arc<RwLock<HashSet<String>>>,
    disliked_track_ids_ordered: Arc<RwLock<Vec<String>>>,
    disliked_track_ids: Arc<RwLock<HashSet<String>>>,
    liked_artist_ids: Arc<RwLock<HashSet<u64>>>,
    liked_album_ids: Arc<RwLock<HashSet<u64>>>,
    local_history: Arc<RwLock<VecDeque<LocalHistoryEntry>>>,
}

impl YandexMusicClient {
    pub fn new(initial_token: Option<String>, initial_lang: String) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static("Yandex-Music-API"));
        headers.insert(
            "X-Yandex-Music-Client",
            HeaderValue::from_static(CLIENT_HEADER_VALUE),
        );

        let http = Client::builder()
            .default_headers(headers)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .expect("Failed to initialize HTTP client");

        Self {
            http,
            token: Arc::new(RwLock::new(initial_token)),
            language: Arc::new(RwLock::new(initial_lang)),
            audio_quality: Arc::new(RwLock::new("high".to_string())),
            account: Arc::new(RwLock::new(None)),
            liked_track_ids_ordered: Arc::new(RwLock::new(Vec::new())),
            liked_track_ids: Arc::new(RwLock::new(HashSet::new())),
            disliked_track_ids_ordered: Arc::new(RwLock::new(Vec::new())),
            disliked_track_ids: Arc::new(RwLock::new(HashSet::new())),
            liked_artist_ids: Arc::new(RwLock::new(HashSet::new())),
            liked_album_ids: Arc::new(RwLock::new(HashSet::new())),
            local_history: Arc::new(RwLock::new(load_persisted_history())),
        }
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    pub async fn set_audio_quality(&self, quality: &str) {
        let norm = match quality.trim().to_ascii_lowercase().as_str() {
            "max" => "max",
            "medium" => "medium",
            "low" => "low",
            _ => "high",
        };
        *self.audio_quality.write().await = norm.to_string();
    }

    pub async fn clear_local_history(&self) {
        {
            let mut hist = self.local_history.write().await;
            hist.clear();
        }
        persist_history_async(Vec::new());
    }

    pub async fn set_language(&self, lang: &str) {
        *self.language.write().await = if lang == "en" { "en" } else { "ru" }.to_string();
    }

    pub async fn set_token(&self, token: Option<String>) {
        *self.token.write().await = token.clone();
        if token.is_none() {
            *self.account.write().await = None;
            self.liked_track_ids_ordered.write().await.clear();
            self.liked_track_ids.write().await.clear();
            self.disliked_track_ids_ordered.write().await.clear();
            self.disliked_track_ids.write().await.clear();
            self.liked_artist_ids.write().await.clear();
            self.liked_album_ids.write().await.clear();
        }
    }

    pub async fn has_token(&self) -> bool {
        self.token.read().await.is_some()
    }

    pub async fn current_account(&self) -> Option<UserAccount> {
        self.account.read().await.clone()
    }

    pub async fn liked_track_id_list(&self) -> Vec<String> {
        self.liked_track_ids_ordered.read().await.clone()
    }

    pub async fn disliked_track_id_list(&self) -> Vec<String> {
        self.disliked_track_ids_ordered.read().await.clone()
    }

    pub async fn liked_artist_id_list(&self) -> Vec<u64> {
        self.liked_artist_ids.read().await.iter().copied().collect()
    }

    pub async fn liked_album_id_list(&self) -> Vec<u64> {
        self.liked_album_ids.read().await.iter().copied().collect()
    }

    async fn auth_header(&self) -> Option<HeaderValue> {
        let tok = self.token.read().await.clone()?;
        HeaderValue::from_str(&format!("OAuth {tok}")).ok()
    }

    async fn lang_header(&self) -> HeaderValue {
        let l = self.language.read().await.clone();
        HeaderValue::from_str(&l).unwrap_or_else(|_| HeaderValue::from_static("ru"))
    }

    async fn api_get(&self, path_and_query: &str) -> Result<Value, String> {
        let url = if path_and_query.starts_with("http") {
            path_and_query.to_string()
        } else {
            format!("{API_BASE}{path_and_query}")
        };
        let mut req = self.http.get(&url).header(ACCEPT_LANGUAGE, self.lang_header().await);
        if let Some(auth) = self.auth_header().await {
            req = req.header(AUTHORIZATION, auth);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("Network error: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("Yandex Music API error {status}: {}", truncate(&body, 180)));
        }

        let val: Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse JSON: {e}"))?;

        if let Some(err) = val.get("error") {
            let msg = err
                .get("message")
                .and_then(|v| v.as_str())
                .or_else(|| err.get("name").and_then(|v| v.as_str()))
                .unwrap_or("API error");
            return Err(format!("Yandex Music: {msg}"));
        }

        Ok(val.get("result").cloned().unwrap_or(val))
    }

    async fn api_post_form(
        &self,
        path_and_query: &str,
        form: &[(&str, String)],
    ) -> Result<Value, String> {
        let url = format!("{API_BASE}{path_and_query}");
        let mut req = self
            .http
            .post(&url)
            .header(ACCEPT_LANGUAGE, self.lang_header().await)
            .form(form);
        if let Some(auth) = self.auth_header().await {
            req = req.header(AUTHORIZATION, auth);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("Network error: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("Yandex Music API error {status}: {}", truncate(&body, 180)));
        }

        let val: Value = resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse JSON: {e}"))?;
        Ok(val.get("result").cloned().unwrap_or(val))
    }

    async fn api_post_json(&self, path_and_query: &str, body: &Value) -> Result<Value, String> {
        let url = format!("{API_BASE}{path_and_query}");
        let mut req = self
            .http
            .post(&url)
            .header(ACCEPT_LANGUAGE, self.lang_header().await)
            .json(body);
        if let Some(auth) = self.auth_header().await {
            req = req.header(AUTHORIZATION, auth);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("Network error: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("Yandex Music API error {status}: {}", truncate(&body, 180)));
        }

        let text = resp.text().await.unwrap_or_default();
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        let val: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        Ok(val.get("result").cloned().unwrap_or(val))
    }

    // --- Account & Sync ---

    pub async fn fetch_account(&self) -> Result<UserAccount, String> {
        if !self.has_token().await {
            return Err("Not signed in".into());
        }
        let res = self.api_get("/account/status").await?;
        let acc = res
            .get("account")
            .ok_or_else(|| "Invalid Yandex account payload".to_string())?;
        let uid = acc
            .get("uid")
            .and_then(json_id_to_u64)
            .ok_or_else(|| "Session is not authenticated".to_string())?;
        if uid == 0 {
            return Err("Invalid Yandex UID".into());
        }

        let login = acc
            .get("login")
            .and_then(|v| v.as_str())
            .unwrap_or("yandex_user")
            .to_string();
        let display_name = acc
            .get("displayName")
            .and_then(|v| v.as_str())
            .or_else(|| acc.get("fullName").and_then(|v| v.as_str()))
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| login.clone());

        let has_plus = res
            .get("plus")
            .and_then(|p| p.get("hasPlus"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let avatar_url = acc
            .get("avatarHash")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|h| format!("https://avatars.yandex.net/get-yapic/{h}/islands-200"));

        let profile = UserAccount {
            uid,
            login,
            display_name,
            avatar_url,
            has_plus,
        };
        *self.account.write().await = Some(profile.clone());

        let this = self.clone();
        tokio::spawn(async move {
            let _ = this.sync_account_sets().await;
        });

        Ok(profile)
    }

    pub async fn sync_account_sets(&self) -> Result<AccountSyncSets, String> {
        let Some(acc) = self.current_account().await else {
            return Ok(AccountSyncSets {
                liked_ids: Vec::new(),
                disliked_ids: Vec::new(),
                liked_artist_ids: Vec::new(),
                liked_album_ids: Vec::new(),
            });
        };

        // 1. Liked track IDs (ordered newest-first by Yandex Music)
        if let Ok(res) = self
            .api_get(&format!("/users/{}/likes/tracks", acc.uid))
            .await
        {
            if let Some(arr) = res
                .get("library")
                .and_then(|l| l.get("tracks"))
                .and_then(|t| t.as_array())
            {
                let mut ordered = Vec::with_capacity(arr.len());
                let mut set = HashSet::with_capacity(arr.len());
                for item in arr {
                    if let Some(id) = item.get("id").and_then(json_id_to_string) {
                        if set.insert(id.clone()) {
                            ordered.push(id);
                        }
                    }
                }
                *self.liked_track_ids_ordered.write().await = ordered;
                *self.liked_track_ids.write().await = set;
            }
        }

        // 2. Disliked track IDs (ordered newest-first by Yandex Music)
        if let Ok(res) = self
            .api_get(&format!("/users/{}/dislikes/tracks", acc.uid))
            .await
        {
            let arr_opt = res
                .get("library")
                .and_then(|l| l.get("tracks"))
                .and_then(|t| t.as_array())
                .or_else(|| res.get("tracks").and_then(|t| t.as_array()))
                .or_else(|| res.as_array());
            if let Some(arr) = arr_opt {
                let mut ordered = Vec::with_capacity(arr.len());
                let mut set = HashSet::with_capacity(arr.len());
                for item in arr {
                    let raw_id = item
                        .get("id")
                        .and_then(json_id_to_string)
                        .or_else(|| json_id_to_string(item));
                    if let Some(raw) = raw_id {
                        let base = raw.split(':').next().unwrap_or(&raw).trim().to_string();
                        if !base.is_empty() && set.insert(base.clone()) {
                            ordered.push(base);
                        }
                    }
                }
                *self.disliked_track_ids_ordered.write().await = ordered;
                *self.disliked_track_ids.write().await = set;
            }
        }

        // 3. Liked artist IDs
        if let Ok(res) = self
            .api_get(&format!("/users/{}/likes/artists", acc.uid))
            .await
        {
            if let Some(arr) = res.as_array() {
                let mut set = HashSet::with_capacity(arr.len());
                for item in arr {
                    if let Some(id) = item.get("id").and_then(json_id_to_u64) {
                        set.insert(id);
                    }
                }
                *self.liked_artist_ids.write().await = set;
            }
        }

        // 4. Liked album IDs
        if let Ok(res) = self
            .api_get(&format!("/users/{}/likes/albums", acc.uid))
            .await
        {
            if let Some(arr) = res.as_array() {
                let mut set = HashSet::with_capacity(arr.len());
                for item in arr {
                    let id = item
                        .get("id")
                        .and_then(json_id_to_u64)
                        .or_else(|| item.get("album").and_then(|a| a.get("id")).and_then(json_id_to_u64));
                    if let Some(aid) = id {
                        set.insert(aid);
                    }
                }
                *self.liked_album_ids.write().await = set;
            }
        }

        Ok(AccountSyncSets {
            liked_ids: self.liked_track_id_list().await,
            disliked_ids: self.disliked_track_id_list().await,
            liked_artist_ids: self.liked_artist_id_list().await,
            liked_album_ids: self.liked_album_id_list().await,
        })
    }

    async fn annotate_liked_tracks(&self, tracks: &mut [Track]) {
        let liked = self.liked_track_ids.read().await;
        let disliked = self.disliked_track_ids.read().await;
        for t in tracks.iter_mut() {
            t.liked = liked.contains(&t.id);
            t.disliked = disliked.contains(&t.id);
        }
    }

    async fn fetch_tracks_by_ids(&self, ids: &[String]) -> Result<Vec<Track>, String> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut by_id: HashMap<String, Track> = HashMap::new();
        for chunk in ids.chunks(50) {
            let joined = chunk.join(",");
            let res = self
                .api_post_form("/tracks", &[("track-ids", joined)])
                .await?;
            if let Some(arr) = res.as_array() {
                for item in arr {
                    if let Some(t) = parse_track(item) {
                        by_id.insert(t.id.clone(), t);
                    }
                }
            }
        }

        let mut out = Vec::with_capacity(ids.len());
        for raw_id in ids {
            let base_id = raw_id.split(':').next().unwrap_or(raw_id);
            if let Some(t) = by_id.remove(base_id) {
                out.push(t);
            }
        }
        self.annotate_liked_tracks(&mut out).await;
        Ok(out)
    }

    // --- Likes (Direct Two-Way Read & Write!) ---

    pub async fn get_likes(&self, page: usize) -> Result<PagedResult<Track>, String> {
        if self.current_account().await.is_none() {
            return Err("Sign in to Yandex Music first".into());
        }

        // Refresh full liked ID list on page 0 so external browser/mobile likes appear immediately
        if page == 0 || self.liked_track_ids_ordered.read().await.is_empty() {
            let _ = self.sync_account_sets().await;
        }

        let page_size = 50usize;
        let (slice_ids, total, has_more) = {
            let all = self.liked_track_ids_ordered.read().await;
            let total = all.len();
            let start = page * page_size;
            if start >= total {
                (Vec::new(), total, false)
            } else {
                let end = (start + page_size).min(total);
                (all[start..end].to_vec(), total, end < total)
            }
        };

        let mut tracks = self.fetch_tracks_by_ids(&slice_ids).await?;
        for t in tracks.iter_mut() {
            t.liked = true;
        }

        Ok(PagedResult {
            items: tracks,
            has_more,
            next_page: page + 1,
            total: Some(total),
        })
    }

    pub async fn toggle_like(
        &self,
        track_id: &str,
        album_id: Option<u64>,
        like: bool,
    ) -> Result<bool, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку, чтобы ставить лайки".to_string())?;

        let endpoint = if like {
            format!("/users/{}/likes/tracks/add-multiple", acc.uid)
        } else {
            format!("/users/{}/likes/tracks/remove", acc.uid)
        };
        let key = match album_id {
            Some(aid) => format!("{track_id}:{aid}"),
            None => track_id.to_string(),
        };

        self.api_post_form(&endpoint, &[("track-ids", key.clone())])
            .await?;

        let was_disliked = if like {
            let mut dset = self.disliked_track_ids.write().await;
            let removed = dset.remove(track_id);
            if removed {
                self.disliked_track_ids_ordered
                    .write()
                    .await
                    .retain(|x| x != track_id);
            }
            removed
        } else {
            false
        };
        if was_disliked {
            let _ = self
                .api_post_form(
                    &format!("/users/{}/dislikes/tracks/remove", acc.uid),
                    &[("track-ids", key)],
                )
                .await;
        }

        {
            let mut set = self.liked_track_ids.write().await;
            let mut ordered = self.liked_track_ids_ordered.write().await;
            if like {
                set.insert(track_id.to_string());
                ordered.retain(|x| x != track_id);
                ordered.insert(0, track_id.to_string());
            } else {
                set.remove(track_id);
                ordered.retain(|x| x != track_id);
            }
        }
        Ok(like)
    }

    pub async fn get_dislikes(&self, page: usize) -> Result<PagedResult<Track>, String> {
        if self.current_account().await.is_none() {
            return Err("Sign in to Yandex Music first".into());
        }

        if page == 0 || self.disliked_track_ids_ordered.read().await.is_empty() {
            let _ = self.sync_account_sets().await;
        }

        let page_size = 50usize;
        let (slice_ids, total, has_more) = {
            let all = self.disliked_track_ids_ordered.read().await;
            let total = all.len();
            let start = page * page_size;
            if start >= total {
                (Vec::new(), total, false)
            } else {
                let end = (start + page_size).min(total);
                (all[start..end].to_vec(), total, end < total)
            }
        };

        let mut tracks = self.fetch_tracks_by_ids(&slice_ids).await?;
        for t in tracks.iter_mut() {
            t.disliked = true;
        }

        Ok(PagedResult {
            items: tracks,
            has_more,
            next_page: page + 1,
            total: Some(total),
        })
    }

    pub async fn toggle_dislike(
        &self,
        track_id: &str,
        album_id: Option<u64>,
        dislike: bool,
    ) -> Result<bool, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку, чтобы ставить дизлайки".to_string())?;

        let endpoint = if dislike {
            format!("/users/{}/dislikes/tracks/add-multiple", acc.uid)
        } else {
            format!("/users/{}/dislikes/tracks/remove", acc.uid)
        };
        let key = match album_id {
            Some(aid) => format!("{track_id}:{aid}"),
            None => track_id.to_string(),
        };

        self.api_post_form(&endpoint, &[("track-ids", key.clone())])
            .await?;

        let was_liked = if dislike {
            let mut lset = self.liked_track_ids.write().await;
            let removed = lset.remove(track_id);
            if removed {
                self.liked_track_ids_ordered
                    .write()
                    .await
                    .retain(|x| x != track_id);
            }
            removed
        } else {
            false
        };
        if was_liked {
            let _ = self
                .api_post_form(
                    &format!("/users/{}/likes/tracks/remove", acc.uid),
                    &[("track-ids", key)],
                )
                .await;
        }

        {
            let mut set = self.disliked_track_ids.write().await;
            let mut ordered = self.disliked_track_ids_ordered.write().await;
            if dislike {
                set.insert(track_id.to_string());
                ordered.retain(|x| x != track_id);
                ordered.insert(0, track_id.to_string());
            } else {
                set.remove(track_id);
                ordered.retain(|x| x != track_id);
            }
        }
        Ok(dislike)
    }

    pub async fn toggle_artist_like(&self, artist_id: u64, like: bool) -> Result<bool, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку, чтобы подписываться".to_string())?;

        let endpoint = if like {
            format!("/users/{}/likes/artists/add-multiple", acc.uid)
        } else {
            format!("/users/{}/likes/artists/remove", acc.uid)
        };

        self.api_post_form(&endpoint, &[("artist-ids", artist_id.to_string())])
            .await?;

        let mut set = self.liked_artist_ids.write().await;
        if like {
            set.insert(artist_id);
        } else {
            set.remove(&artist_id);
        }
        Ok(like)
    }

    pub async fn get_liked_artists(&self) -> Result<Vec<ArtistSummary>, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Sign in to Yandex Music first".to_string())?;

        let res = self
            .api_get(&format!("/users/{}/likes/artists", acc.uid))
            .await?;
        let mut artists = Vec::new();
        let mut set = HashSet::new();
        if let Some(arr) = res.as_array() {
            for item in arr {
                let artist_val = item.get("artist").unwrap_or(item);
                if let Some(mut a) = parse_artist_summary(artist_val) {
                    a.liked = true;
                    set.insert(a.id);
                    artists.push(a);
                }
            }
        }
        *self.liked_artist_ids.write().await = set;
        Ok(artists)
    }

    pub async fn get_liked_albums(&self) -> Result<Vec<AlbumSummary>, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Sign in to Yandex Music first".to_string())?;

        let res = self
            .api_get(&format!("/users/{}/likes/albums", acc.uid))
            .await?;
        let mut albums = Vec::new();
        let mut stub_ids: Vec<u64> = Vec::new();
        let mut set = HashSet::new();

        if let Some(arr) = res.as_array() {
            for item in arr {
                let alb_val = item.get("album").unwrap_or(item);
                if let Some(mut a) = parse_album_summary(alb_val) {
                    a.liked = true;
                    set.insert(a.id);
                    albums.push(a);
                } else if let Some(aid) = item.get("id").and_then(json_id_to_u64) {
                    set.insert(aid);
                    stub_ids.push(aid);
                }
            }
        }

        if !stub_ids.is_empty() {
            let mut by_id: HashMap<u64, AlbumSummary> = HashMap::new();
            for chunk in stub_ids.chunks(50) {
                let joined = chunk
                    .iter()
                    .map(|id| id.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                if let Ok(full_res) = self
                    .api_post_form("/albums", &[("album-ids", joined)])
                    .await
                {
                    if let Some(arr) = full_res.as_array() {
                        for item in arr {
                            if let Some(mut a) = parse_album_summary(item) {
                                a.liked = true;
                                by_id.insert(a.id, a);
                            }
                        }
                    }
                }
            }
            for id in stub_ids {
                if let Some(a) = by_id.remove(&id) {
                    albums.push(a);
                }
            }
        }

        *self.liked_album_ids.write().await = set;
        Ok(albums)
    }

    pub async fn toggle_album_like(&self, album_id: u64, like: bool) -> Result<bool, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку, чтобы сохранять альбомы".to_string())?;

        let endpoint = if like {
            format!("/users/{}/likes/albums/add-multiple", acc.uid)
        } else {
            format!("/users/{}/likes/albums/remove", acc.uid)
        };
        self.api_post_form(&endpoint, &[("album-ids", album_id.to_string())])
            .await?;

        let mut set = self.liked_album_ids.write().await;
        if like {
            set.insert(album_id);
        } else {
            set.remove(&album_id);
        }
        Ok(like)
    }

    // --- Home / Chart / Personal Playlists ---

    pub async fn get_home(&self) -> Result<HomeData, String> {
        let mut personal_playlists = Vec::new();
        let mut new_releases = Vec::new();
        let mut chart_tracks = Vec::new();

        if self.has_token().await {
            if let Ok(res) = self
                .api_get("/landing3?blocks=personalplaylists,new-releases,chart")
                .await
            {
                if let Some(blocks) = res.get("blocks").and_then(|b| b.as_array()) {
                    for block in blocks {
                        let btype = block.get("type").and_then(|v| v.as_str()).unwrap_or("");
                        let Some(entities) = block.get("entities").and_then(|e| e.as_array()) else {
                            continue;
                        };
                        match btype {
                            "personal-playlists" => {
                                for ent in entities {
                                    if let Some(pl_val) =
                                        ent.get("data").and_then(|d| d.get("data"))
                                    {
                                        if let Some(sum) = parse_playlist_summary(pl_val) {
                                            personal_playlists.push(sum);
                                        }
                                    }
                                }
                            }
                            "new-releases" => {
                                for ent in entities {
                                    if let Some(alb_val) = ent.get("data") {
                                        if let Some(sum) = parse_album_summary(alb_val) {
                                            new_releases.push(sum);
                                        }
                                    }
                                }
                            }
                            "chart" => {
                                for ent in entities {
                                    if let Some(tr_val) =
                                        ent.get("data").and_then(|d| d.get("track"))
                                    {
                                        if let Some(t) = parse_track(tr_val) {
                                            chart_tracks.push(t);
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        // Fallback / Guest chart
        if chart_tracks.is_empty() {
            if let Ok(res) = self.api_get("/landing3/chart").await {
                if let Some(arr) = res
                    .get("chart")
                    .and_then(|c| c.get("tracks"))
                    .and_then(|t| t.as_array())
                {
                    for item in arr {
                        let tr_val = item.get("track").unwrap_or(item);
                        if let Some(t) = parse_track(tr_val) {
                            chart_tracks.push(t);
                        }
                    }
                }
            }
        }

        self.annotate_liked_tracks(&mut chart_tracks).await;
        Ok(HomeData {
            personal_playlists,
            new_releases,
            chart_tracks,
        })
    }

    // --- My Wave & Track/Album/Artist Waves (Rotor) ---

    pub fn normalize_wave_diversity(raw: &str) -> &'static str {
        match raw.trim().to_ascii_lowercase().as_str() {
            "favorite" => "favorite",
            "popular" => "popular",
            "discover" => "discover",
            _ => "default",
        }
    }

    pub fn normalize_wave_mood(raw: &str) -> &'static str {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" => "active",
            "fun" => "fun",
            "calm" => "calm",
            "sad" => "sad",
            _ => "all",
        }
    }

    pub fn normalize_wave_language(raw: &str) -> &'static str {
        match raw.trim().to_ascii_lowercase().as_str() {
            "russian" => "russian",
            "not-russian" => "not-russian",
            "without-words" => "without-words",
            _ => "any",
        }
    }

    pub async fn get_wave_settings(&self) -> Option<WaveSettings> {
        if !self.has_token().await {
            return None;
        }
        let res = self
            .api_get("/rotor/station/user:onyourwave/info")
            .await
            .ok()?;
        let s2 = res
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("settings2"))?;
        let div = s2
            .get("diversity")
            .and_then(|v| v.as_str())
            .map(Self::normalize_wave_diversity)
            .unwrap_or("default");
        let mood = s2
            .get("moodEnergy")
            .and_then(|v| v.as_str())
            .map(Self::normalize_wave_mood)
            .unwrap_or("all");
        let lang = s2
            .get("language")
            .and_then(|v| v.as_str())
            .map(Self::normalize_wave_language)
            .unwrap_or("any");
        Some(WaveSettings {
            diversity: div.to_string(),
            mood_energy: mood.to_string(),
            language: lang.to_string(),
        })
    }

    pub async fn set_wave_settings(
        &self,
        diversity: &str,
        mood_energy: &str,
        language: &str,
    ) -> Result<WaveSettings, String> {
        let div = Self::normalize_wave_diversity(diversity);
        let mood = Self::normalize_wave_mood(mood_energy);
        let lang = Self::normalize_wave_language(language);
        if self.has_token().await {
            let body = serde_json::json!({
                "diversity": div,
                "moodEnergy": mood,
                "language": lang,
            });
            self.api_post_json("/rotor/station/user:onyourwave/settings2", &body)
                .await?;
        }
        Ok(WaveSettings {
            diversity: div.to_string(),
            mood_energy: mood.to_string(),
            language: lang.to_string(),
        })
    }

    pub async fn get_wave_tracks(
        &self,
        station: &str,
        last_track_id: Option<&str>,
    ) -> Result<WaveBatch, String> {
        let st = if station.trim().is_empty() {
            "user:onyourwave"
        } else {
            station.trim()
        };
        let ep = match last_track_id {
            Some(tid) if !tid.is_empty() => {
                format!("/rotor/station/{st}/tracks?settings2=true&queue={tid}")
            }
            _ => format!("/rotor/station/{st}/tracks?settings2=true"),
        };

        let res = self.api_get(&ep).await?;
        let batch_id = res
            .get("batchId")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let mut tracks = Vec::new();
        if let Some(seq) = res.get("sequence").and_then(|s| s.as_array()) {
            for item in seq {
                if let Some(tr_val) = item.get("track") {
                    if let Some(t) = parse_track(tr_val) {
                        tracks.push(t);
                    }
                }
            }
        }
        self.annotate_liked_tracks(&mut tracks).await;
        tracks.retain(|t| !t.disliked);
        Ok(WaveBatch { batch_id, tracks })
    }

    pub async fn send_wave_feedback(
        &self,
        station: &str,
        batch_id: Option<&str>,
        event_type: &str,
        track: Option<&Track>,
        played_secs: Option<f64>,
    ) {
        if !self.has_token().await {
            return;
        }
        let st = if station.trim().is_empty() {
            "user:onyourwave"
        } else {
            station.trim()
        };
        let ep = match batch_id {
            Some(bid) if !bid.is_empty() => {
                format!("/rotor/station/{st}/feedback?batch-id={bid}")
            }
            _ => format!("/rotor/station/{st}/feedback"),
        };

        let mut body = serde_json::json!({
            "type": event_type,
            "timestamp": now_iso8601_utc(),
        });
        if event_type == "radioStarted" {
            body["from"] = Value::String("desktop_win-home-rup_main-radio-default".into());
        }
        if let Some(tr) = track {
            body["trackId"] = Value::String(tr.track_album_key());
        }
        if let Some(secs) = played_secs {
            body["totalPlayedSeconds"] = serde_json::json!(secs.max(0.0));
        }

        let _ = self.api_post_json(&ep, &body).await;
    }

    // --- Playlists & Albums ---

    pub async fn get_user_playlists(&self) -> Result<Vec<PlaylistSummary>, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Sign in to Yandex Music first".to_string())?;

        let mut playlists = Vec::new();
        let mut seen = HashSet::new();

        // Own playlists
        if let Ok(res) = self
            .api_get(&format!("/users/{}/playlists/list", acc.uid))
            .await
        {
            if let Some(arr) = res.as_array() {
                for item in arr {
                    if let Some(mut sum) = parse_playlist_summary(item) {
                        sum.editable = sum.owner_uid == acc.uid && sum.kind != 3;
                        if seen.insert((sum.owner_uid, sum.kind)) {
                            playlists.push(sum);
                        }
                    }
                }
            }
        }

        // Liked playlists
        if let Ok(res) = self
            .api_get(&format!("/users/{}/likes/playlists", acc.uid))
            .await
        {
            if let Some(arr) = res.as_array() {
                for item in arr {
                    let pl_val = item.get("playlist").unwrap_or(item);
                    if let Some(mut sum) = parse_playlist_summary(pl_val) {
                        sum.editable = sum.owner_uid == acc.uid && sum.kind != 3;
                        if seen.insert((sum.owner_uid, sum.kind)) {
                            playlists.push(sum);
                        }
                    }
                }
            }
        }

        Ok(playlists)
    }

    pub async fn get_own_playlists(&self) -> Result<Vec<PlaylistSummary>, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Sign in to Yandex Music first".to_string())?;
        let res = self
            .api_get(&format!("/users/{}/playlists/list", acc.uid))
            .await?;
        let mut out = Vec::new();
        if let Some(arr) = res.as_array() {
            for item in arr {
                if let Some(mut sum) = parse_playlist_summary(item) {
                    if sum.owner_uid == acc.uid && sum.kind != 3 {
                        sum.editable = true;
                        out.push(sum);
                    }
                }
            }
        }
        Ok(out)
    }

    pub async fn create_playlist(&self, title: &str) -> Result<PlaylistSummary, String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку, чтобы создавать плейлисты".to_string())?;
        let clean = title.trim();
        if clean.is_empty() {
            return Err("Введите название плейлиста".into());
        }
        let res = self
            .api_post_form(
                &format!("/users/{}/playlists/create", acc.uid),
                &[
                    ("title", clean.to_string()),
                    ("visibility", "private".to_string()),
                ],
            )
            .await?;
        let mut sum = parse_playlist_summary(&res)
            .ok_or_else(|| "Не удалось создать плейлист".to_string())?;
        sum.editable = true;
        Ok(sum)
    }

    pub async fn delete_playlist(&self, kind: u64) -> Result<(), String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку".to_string())?;
        if kind == 3 {
            return Err("Нельзя удалить системный плейлист".into());
        }
        self.api_post_form(&format!("/users/{}/playlists/{kind}/delete", acc.uid), &[])
            .await?;
        Ok(())
    }

    pub async fn add_track_to_playlist(
        &self,
        kind: u64,
        track_id: &str,
        album_id: Option<u64>,
    ) -> Result<(), String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку".to_string())?;
        let cur = self
            .api_get(&format!("/users/{}/playlists/{kind}", acc.uid))
            .await?;
        let revision = cur.get("revision").and_then(|v| v.as_u64()).unwrap_or(1);
        let mut tr_obj = serde_json::json!({ "id": track_id });
        if let Some(aid) = album_id {
            tr_obj["albumId"] = Value::String(aid.to_string());
        }
        let diff = serde_json::json!([{
            "op": "insert",
            "at": 0,
            "tracks": [tr_obj]
        }])
        .to_string();
        self.api_post_form(
            &format!("/users/{}/playlists/{kind}/change", acc.uid),
            &[("revision", revision.to_string()), ("diff", diff)],
        )
        .await?;
        Ok(())
    }

    pub async fn remove_track_from_playlist(
        &self,
        kind: u64,
        index: usize,
        track_id: &str,
        album_id: Option<u64>,
    ) -> Result<(), String> {
        let acc = self
            .current_account()
            .await
            .ok_or_else(|| "Войдите в Яндекс Музыку".to_string())?;
        let cur = self
            .api_get(&format!("/users/{}/playlists/{kind}", acc.uid))
            .await?;
        let revision = cur.get("revision").and_then(|v| v.as_u64()).unwrap_or(1);
        let mut tr_obj = serde_json::json!({ "id": track_id });
        if let Some(aid) = album_id {
            tr_obj["albumId"] = Value::String(aid.to_string());
        }
        let diff = serde_json::json!([{
            "op": "delete",
            "from": index,
            "to": index + 1,
            "tracks": [tr_obj]
        }])
        .to_string();
        self.api_post_form(
            &format!("/users/{}/playlists/{kind}/change", acc.uid),
            &[("revision", revision.to_string()), ("diff", diff)],
        )
        .await?;
        Ok(())
    }

    pub async fn get_playlist_detail(
        &self,
        owner_uid: u64,
        kind: u64,
    ) -> Result<PlaylistDetail, String> {
        let res = self
            .api_get(&format!("/users/{owner_uid}/playlists/{kind}"))
            .await?;
        let mut summary = parse_playlist_summary(&res)
            .ok_or_else(|| "Invalid playlist response".to_string())?;
        if let Some(acc) = self.current_account().await {
            summary.editable = summary.owner_uid == acc.uid && summary.kind != 3;
        }

        let mut tracks = Vec::new();
        let mut stub_ids = Vec::new();

        if let Some(arr) = res.get("tracks").and_then(|t| t.as_array()) {
            for item in arr {
                if let Some(tr_val) = item.get("track") {
                    if let Some(t) = parse_track(tr_val) {
                        tracks.push(t);
                        continue;
                    }
                }
                if let Some(id) = item.get("id").and_then(json_id_to_string) {
                    stub_ids.push(id);
                }
            }
        }

        if tracks.is_empty() && !stub_ids.is_empty() {
            tracks = self.fetch_tracks_by_ids(&stub_ids).await?;
        } else {
            self.annotate_liked_tracks(&mut tracks).await;
        }

        Ok(PlaylistDetail { summary, tracks })
    }

    pub async fn get_album_detail(&self, album_id: u64) -> Result<AlbumDetail, String> {
        let res = self
            .api_get(&format!("/albums/{album_id}/with-tracks"))
            .await?;
        let mut summary = parse_album_summary(&res)
            .ok_or_else(|| "Invalid album response".to_string())?;
        summary.liked = self.liked_album_ids.read().await.contains(&summary.id);

        let mut tracks = Vec::new();
        if let Some(vols) = res.get("volumes").and_then(|v| v.as_array()) {
            for vol in vols {
                if let Some(arr) = vol.as_array() {
                    for item in arr {
                        if let Some(mut t) = parse_track(item) {
                            if t.artwork_url.is_none() {
                                t.artwork_url = summary.artwork_url.clone();
                            }
                            if t.album_id.is_none() {
                                t.album_id = Some(summary.id);
                            }
                            if t.album_title.is_none() {
                                t.album_title = Some(summary.title.clone());
                            }
                            tracks.push(t);
                        }
                    }
                }
            }
        }
        self.annotate_liked_tracks(&mut tracks).await;
        Ok(AlbumDetail { summary, tracks })
    }

    // --- Artist Profile & Paginated Discography ---

    pub async fn get_artist_profile(&self, artist_id: u64) -> Result<ArtistProfileData, String> {
        let res = self
            .api_get(&format!("/artists/{artist_id}/brief-info"))
            .await?;
        let artist_val = res
            .get("artist")
            .ok_or_else(|| "Artist not found".to_string())?;
        let mut artist = parse_artist_summary(artist_val)
            .ok_or_else(|| "Invalid artist payload".to_string())?;
        artist.liked = self.liked_artist_ids.read().await.contains(&artist_id);

        let track_count = artist_val
            .get("counts")
            .and_then(|c| c.get("tracks"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let album_count = artist_val
            .get("counts")
            .and_then(|c| c.get("directAlbums"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;

        let mut popular_tracks = Vec::new();
        if let Some(arr) = res.get("popularTracks").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(t) = parse_track(item) {
                    popular_tracks.push(t);
                }
            }
        }
        self.annotate_liked_tracks(&mut popular_tracks).await;

        let mut albums = Vec::new();
        if let Some(arr) = res.get("albums").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(a) = parse_album_summary(item) {
                    albums.push(a);
                }
            }
        }

        let liked_artists = self.liked_artist_ids.read().await;
        let mut similar_artists = Vec::new();
        if let Some(arr) = res.get("similarArtists").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(mut a) = parse_artist_summary(item) {
                    a.liked = liked_artists.contains(&a.id);
                    similar_artists.push(a);
                }
            }
        }

        Ok(ArtistProfileData {
            artist,
            track_count,
            album_count,
            popular_tracks,
            albums,
            similar_artists,
        })
    }

    pub async fn get_artist_tracks(
        &self,
        artist_id: u64,
        page: usize,
    ) -> Result<PagedResult<Track>, String> {
        let page_size = 40usize;
        let res = self
            .api_get(&format!(
                "/artists/{artist_id}/tracks?page={page}&page-size={page_size}"
            ))
            .await?;

        let mut tracks = Vec::new();
        if let Some(arr) = res.get("tracks").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(t) = parse_track(item) {
                    tracks.push(t);
                }
            }
        }
        self.annotate_liked_tracks(&mut tracks).await;

        let total = res
            .get("pager")
            .and_then(|p| p.get("total"))
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let has_more = match total {
            Some(tot) => (page + 1) * page_size < tot,
            None => tracks.len() >= page_size,
        };

        Ok(PagedResult {
            items: tracks,
            has_more,
            next_page: page + 1,
            total,
        })
    }

    pub async fn get_artist_albums(
        &self,
        artist_id: u64,
        page: usize,
    ) -> Result<PagedResult<AlbumSummary>, String> {
        let page_size = 24usize;
        let res = self
            .api_get(&format!(
                "/artists/{artist_id}/direct-albums?page={page}&page-size={page_size}&sort-by=year"
            ))
            .await?;

        let mut albums = Vec::new();
        if let Some(arr) = res.get("albums").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(a) = parse_album_summary(item) {
                    albums.push(a);
                }
            }
        }

        let total = res
            .get("pager")
            .and_then(|p| p.get("total"))
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let has_more = match total {
            Some(tot) => (page + 1) * page_size < tot,
            None => albums.len() >= page_size,
        };

        Ok(PagedResult {
            items: albums,
            has_more,
            next_page: page + 1,
            total,
        })
    }

    // --- Search (All + Infinite Paginated Tracks) ---

    pub async fn search_all(
        &self,
        query: &str,
    ) -> Result<
        (
            PagedResult<Track>,
            Vec<ArtistSummary>,
            Vec<AlbumSummary>,
            Vec<PlaylistSummary>,
        ),
        String,
    > {
        let q = query.trim();
        if q.is_empty() {
            return Ok((
                PagedResult {
                    items: Vec::new(),
                    has_more: false,
                    next_page: 1,
                    total: Some(0),
                },
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ));
        }

        let mut url = Url::parse(&format!("{API_BASE}/search"))
            .map_err(|e| format!("Invalid search URL: {e}"))?;
        url.query_pairs_mut()
            .append_pair("text", q)
            .append_pair("type", "all")
            .append_pair("page", "0")
            .append_pair("nocorrect", "false");

        let res = self.api_get(url.as_str()).await?;

        let mut tracks = Vec::new();
        let mut total_tracks = None;
        let mut per_page = 20usize;
        if let Some(tb) = res.get("tracks") {
            total_tracks = tb.get("total").and_then(|v| v.as_u64()).map(|n| n as usize);
            per_page = tb
                .get("perPage")
                .and_then(|v| v.as_u64())
                .unwrap_or(20) as usize;
            if let Some(arr) = tb.get("results").and_then(|v| v.as_array()) {
                for item in arr {
                    if let Some(t) = parse_track(item) {
                        tracks.push(t);
                    }
                }
            }
        }
        self.annotate_liked_tracks(&mut tracks).await;

        let liked_artists = self.liked_artist_ids.read().await;
        let mut artists = Vec::new();
        if let Some(arr) = res
            .get("artists")
            .and_then(|a| a.get("results"))
            .and_then(|v| v.as_array())
        {
            for item in arr {
                if let Some(mut a) = parse_artist_summary(item) {
                    a.liked = liked_artists.contains(&a.id);
                    artists.push(a);
                }
            }
        }

        let mut albums = Vec::new();
        if let Some(arr) = res
            .get("albums")
            .and_then(|a| a.get("results"))
            .and_then(|v| v.as_array())
        {
            for item in arr {
                if let Some(a) = parse_album_summary(item) {
                    albums.push(a);
                }
            }
        }

        let mut playlists = Vec::new();
        if let Some(arr) = res
            .get("playlists")
            .and_then(|p| p.get("results"))
            .and_then(|v| v.as_array())
        {
            for item in arr {
                if let Some(p) = parse_playlist_summary(item) {
                    playlists.push(p);
                }
            }
        }

        let has_more = match total_tracks {
            Some(tot) => per_page < tot && !tracks.is_empty(),
            None => tracks.len() >= per_page,
        };

        Ok((
            PagedResult {
                items: tracks,
                has_more,
                next_page: 1,
                total: total_tracks,
            },
            artists,
            albums,
            playlists,
        ))
    }

    pub async fn search_tracks_page(
        &self,
        query: &str,
        page: usize,
    ) -> Result<PagedResult<Track>, String> {
        let mut url = Url::parse(&format!("{API_BASE}/search"))
            .map_err(|e| format!("Invalid search URL: {e}"))?;
        url.query_pairs_mut()
            .append_pair("text", query.trim())
            .append_pair("type", "track")
            .append_pair("page", &page.to_string())
            .append_pair("nocorrect", "false");

        let res = self.api_get(url.as_str()).await?;
        let mut tracks = Vec::new();
        let mut total_tracks = None;
        let mut per_page = 20usize;

        if let Some(tb) = res.get("tracks") {
            total_tracks = tb.get("total").and_then(|v| v.as_u64()).map(|n| n as usize);
            per_page = tb
                .get("perPage")
                .and_then(|v| v.as_u64())
                .unwrap_or(20) as usize;
            if let Some(arr) = tb.get("results").and_then(|v| v.as_array()) {
                for item in arr {
                    if let Some(t) = parse_track(item) {
                        tracks.push(t);
                    }
                }
            }
        }
        self.annotate_liked_tracks(&mut tracks).await;
        let has_more = match total_tracks {
            Some(tot) => (page + 1) * per_page < tot && !tracks.is_empty(),
            None => tracks.len() >= per_page,
        };

        Ok(PagedResult {
            items: tracks,
            has_more,
            next_page: page + 1,
            total: total_tracks,
        })
    }

    // --- Play Reporting & Cross-Device History ---

    pub async fn record_play(&self, track: Track) {
        let now = now_unix_ms();
        let snapshot: Vec<LocalHistoryEntry> = {
            let mut hist = self.local_history.write().await;
            hist.retain(|e| e.track.id != track.id);
            hist.push_front(LocalHistoryEntry {
                played_at_ms: now,
                track: track.clone(),
            });
            while hist.len() > 200 {
                hist.pop_back();
            }
            hist.iter().take(200).cloned().collect()
        };
        persist_history_async(snapshot);

        // Report directly to Yandex Music `/play-audio` so plays sync to Yandex account & My Wave!
        if let Some(acc) = self.current_account().await {
            let this = self.clone();
            tokio::spawn(async move {
                let dur_secs = ((track.duration_ms as f64) / 1000.0).max(1.0);
                let mut form: Vec<(&str, String)> = vec![
                    ("track-id", track.id.clone()),
                    ("from-cache", "false".into()),
                    ("from", "desktop_win-home-playlist_of_the_day-playlist-default".into()),
                    ("play-id", random_play_id()),
                    ("uid", acc.uid.to_string()),
                    ("timestamp", now_iso8601_utc()),
                    ("track-length-seconds", format!("{dur_secs:.1}")),
                    ("total-played-seconds", "0.1".into()),
                    ("end-position-seconds", "0.1".into()),
                ];
                if let Some(aid) = track.album_id {
                    form.push(("album-id", aid.to_string()));
                }
                let _ = this.api_post_form("/play-audio", &form).await;
            });
        }
    }

    /// Merge persisted local Onda plays with recent cross-device Yandex Music queues (`/queues`)
    /// so tracks played in browser / phone / Onda all appear in History!
    pub async fn get_history(&self) -> Result<Vec<Track>, String> {
        let mut seen = HashSet::new();
        let mut tracks = Vec::new();

        // 1. Local persisted plays (most recent first)
        for entry in self.local_history.read().await.iter() {
            if seen.insert(entry.track.id.clone()) {
                tracks.push(entry.track.clone());
            }
        }

        // 2. Pull recent cross-device queue tracks from Yandex Music cloud (`/queues`)
        if self.has_token().await {
            if let Ok(queues_res) = self.api_get("/queues").await {
                if let Some(qlist) = queues_res.get("queues").and_then(|v| v.as_array()) {
                    let mut cloud_track_ids = Vec::new();
                    for q in qlist.iter().take(2) {
                        let Some(qid) = q.get("id").and_then(|v| v.as_str()) else {
                            continue;
                        };
                        if let Ok(qdetail) = self.api_get(&format!("/queues/{qid}")).await {
                            let cur_idx = qdetail
                                .get("currentIndex")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0) as usize;
                            if let Some(arr) = qdetail.get("tracks").and_then(|v| v.as_array()) {
                                // Current track and recent played tracks around currentIndex
                                let end = (cur_idx + 1).min(arr.len());
                                for item in arr[..end].iter().rev().take(25) {
                                    if let Some(tid) =
                                        item.get("trackId").and_then(json_id_to_string)
                                    {
                                        if !seen.contains(&tid) {
                                            cloud_track_ids.push(tid);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !cloud_track_ids.is_empty() {
                        cloud_track_ids.truncate(40);
                        if let Ok(hydrated) = self.fetch_tracks_by_ids(&cloud_track_ids).await {
                            for tr in hydrated {
                                if seen.insert(tr.id.clone()) {
                                    tracks.push(tr);
                                }
                            }
                        }
                    }
                }
            }
        }

        self.annotate_liked_tracks(&mut tracks).await;
        Ok(tracks)
    }

    // --- Track Detail, Lyrics (LRC / TEXT / Supplement) & Similar Tracks ---

    async fn fetch_signed_lyrics(
        &self,
        track_id: &str,
        format: &str,
    ) -> Result<TrackLyrics, String> {
        let ts = now_unix_secs();
        let sign = sign_lyrics_request(track_id, ts);
        let mut url = Url::parse(&format!("{API_BASE}/tracks/{track_id}/lyrics"))
            .map_err(|e| format!("Invalid lyrics URL: {e}"))?;
        url.query_pairs_mut()
            .append_pair("format", format)
            .append_pair("timeStamp", &ts.to_string())
            .append_pair("sign", &sign);

        let res = self.api_get(url.as_str()).await?;
        let download_url = res
            .get("downloadUrl")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "Lyrics downloadUrl missing".to_string())?;

        let raw_text = self
            .http
            .get(download_url)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch lyrics text: {e}"))?
            .text()
            .await
            .map_err(|e| format!("Failed to read lyrics text: {e}"))?;

        let writers: Vec<String> = res
            .get("writers")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|w| w.as_str().map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let source = res
            .get("major")
            .and_then(|m| m.get("prettyName").or_else(|| m.get("name")))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "-");

        if format.eq_ignore_ascii_case("LRC") {
            let lines = parse_lrc_lines(&raw_text);
            if !lines.is_empty() {
                let full_text = lines
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                return Ok(TrackLyrics {
                    is_synced: lines.iter().any(|l| l.time_ms.is_some()),
                    lines,
                    full_text,
                    writers,
                    source,
                    needs_auth: false,
                });
            }
        }

        let lines = parse_plain_lyrics(&raw_text);
        let full_text = raw_text.trim().to_string();
        if lines.is_empty() && full_text.is_empty() {
            return Err("Empty lyrics payload".into());
        }

        Ok(TrackLyrics {
            is_synced: false,
            lines,
            full_text,
            writers,
            source,
            needs_auth: false,
        })
    }

    pub async fn get_track_lyrics(
        &self,
        track_id: &str,
        prefer_sync: bool,
        allow_text: bool,
    ) -> TrackLyrics {
        let base_id = track_id.split(':').next().unwrap_or(track_id);
        let authed = self.has_token().await;

        if authed {
            if prefer_sync {
                if let Ok(lyr) = self.fetch_signed_lyrics(base_id, "LRC").await {
                    if !lyr.lines.is_empty() {
                        return lyr;
                    }
                }
            }
            if allow_text || !prefer_sync {
                if let Ok(lyr) = self.fetch_signed_lyrics(base_id, "TEXT").await {
                    if !lyr.lines.is_empty() {
                        return lyr;
                    }
                }
            }
        }

        // Fallback to `/tracks/{id}/supplement` (works even without auth on many tracks)
        if let Ok(sup) = self.api_get(&format!("/tracks/{base_id}/supplement")).await {
            if let Some(lyr_obj) = sup.get("lyrics") {
                let raw = lyr_obj
                    .get("fullLyrics")
                    .and_then(|v| v.as_str())
                    .or_else(|| lyr_obj.get("lyrics").and_then(|v| v.as_str()))
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty());

                if let Some(text) = raw {
                    let lines = parse_plain_lyrics(text);
                    if !lines.is_empty() {
                        return TrackLyrics {
                            is_synced: false,
                            lines,
                            full_text: text.to_string(),
                            writers: Vec::new(),
                            source: Some("Яндекс Музыка".into()),
                            needs_auth: false,
                        };
                    }
                }
            }
        }

        TrackLyrics {
            is_synced: false,
            lines: Vec::new(),
            full_text: String::new(),
            writers: Vec::new(),
            source: None,
            needs_auth: !authed && (prefer_sync || allow_text),
        }
    }

    pub async fn get_autoplay_tracks(&self, seed_track_id: &str) -> Vec<Track> {
        let base_id = seed_track_id.split(':').next().unwrap_or(seed_track_id);
        let station = format!("track:{base_id}");
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        seen.insert(base_id.to_string());

        if self.has_token().await {
            let mut last_id: Option<String> = None;
            for _ in 0..2 {
                let Ok(batch) = self.get_wave_tracks(&station, last_id.as_deref()).await else {
                    break;
                };
                let mut added = 0usize;
                for tr in batch.tracks {
                    if seen.insert(tr.id.clone()) {
                        last_id = Some(tr.id.clone());
                        out.push(tr);
                        added += 1;
                    }
                }
                if added == 0 || out.len() >= 10 {
                    break;
                }
            }
        }

        if out.is_empty() {
            for tr in self.get_similar_tracks(base_id).await {
                if !tr.disliked && seen.insert(tr.id.clone()) {
                    out.push(tr);
                }
            }
        }

        out
    }

    pub async fn get_similar_tracks(&self, track_id: &str) -> Vec<Track> {
        let base_id = track_id.split(':').next().unwrap_or(track_id);
        let mut tracks = Vec::new();
        if let Ok(res) = self.api_get(&format!("/tracks/{base_id}/similar")).await {
            if let Some(arr) = res.get("similarTracks").and_then(|v| v.as_array()) {
                for item in arr.iter().take(12) {
                    if let Some(t) = parse_track(item) {
                        tracks.push(t);
                    }
                }
            }
        }
        self.annotate_liked_tracks(&mut tracks).await;
        tracks
    }

    pub async fn get_track_detail(&self, track_id: &str) -> Result<TrackDetail, String> {
        let base_id = track_id.split(':').next().unwrap_or(track_id);
        let res = self.api_get(&format!("/tracks/{base_id}")).await?;
        let raw = res
            .as_array()
            .and_then(|arr| arr.first())
            .unwrap_or(&res);

        let mut track =
            parse_track(raw).ok_or_else(|| "Track not found on Yandex Music".to_string())?;
        track.liked = self.liked_track_ids.read().await.contains(&track.id);
        track.disliked = self.disliked_track_ids.read().await.contains(&track.id);

        let first_album = raw
            .get("albums")
            .and_then(|a| a.as_array())
            .and_then(|a| a.first());

        let cover_raw = raw
            .get("coverUri")
            .and_then(|s| s.as_str())
            .or_else(|| raw.get("ogImage").and_then(|s| s.as_str()))
            .or_else(|| first_album.and_then(|a| a.get("coverUri")).and_then(|s| s.as_str()));
        let cover_hd_url = format_cover_uri(cover_raw, "1000x1000");

        let artists: Vec<TrackArtistRef> = raw
            .get("artists")
            .and_then(|a| a.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| {
                        let id = a.get("id").and_then(json_id_to_u64)?;
                        let name = a.get("name").and_then(|s| s.as_str())?.to_string();
                        let av_raw = a
                            .get("cover")
                            .and_then(|c| c.get("uri"))
                            .and_then(|s| s.as_str())
                            .or_else(|| a.get("ogImage").and_then(|s| s.as_str()));
                        Some(TrackArtistRef {
                            id,
                            name,
                            avatar_url: format_cover_uri(av_raw, "200x200"),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let album = first_album.and_then(parse_album_summary);
        let release_date = first_album
            .and_then(|a| a.get("releaseDate"))
            .and_then(|v| v.as_str())
            .map(|s| s.split('T').next().unwrap_or(s).trim().to_string())
            .filter(|s| !s.is_empty());
        let year = first_album
            .and_then(|a| a.get("year"))
            .and_then(|v| v.as_u64())
            .map(|y| y as u32);
        let genre = first_album
            .and_then(|a| a.get("genre"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let labels: Vec<String> = first_album
            .and_then(|a| a.get("labels"))
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|l| {
                        l.as_str()
                            .or_else(|| l.get("name").and_then(|n| n.as_str()))
                            .map(|s| s.trim().to_string())
                    })
                    .filter(|s| !s.is_empty() && s != "-")
                    .collect()
            })
            .unwrap_or_default();
        let major = raw
            .get("major")
            .and_then(|m| m.get("name"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "-");
        let track_position = first_album
            .and_then(|a| a.get("trackPosition"))
            .and_then(|p| p.get("index"))
            .and_then(|v| v.as_u64())
            .map(|n| n as u32);
        let album_track_count = first_album
            .and_then(|a| a.get("trackCount"))
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);

        let chart_position = raw
            .get("chart")
            .and_then(|c| c.get("position"))
            .and_then(|v| v.as_u64())
            .map(|n| n as u32);
        let chart_listeners = raw
            .get("chart")
            .and_then(|c| c.get("listeners"))
            .and_then(|v| v.as_u64());
        let loudness_lufs = raw
            .get("r128")
            .and_then(|r| r.get("i"))
            .and_then(|v| v.as_f64());

        let accent_color = raw
            .get("derivedColors")
            .and_then(|c| c.get("accent").or_else(|| c.get("miniPlayer")))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let average_color = raw
            .get("derivedColors")
            .and_then(|c| c.get("average"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let has_sync_lyrics = raw
            .get("lyricsInfo")
            .and_then(|l| l.get("hasAvailableSyncLyrics"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let has_text_lyrics = raw
            .get("lyricsInfo")
            .and_then(|l| l.get("hasAvailableTextLyrics"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
            || raw
                .get("lyricsAvailable")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

        let (lyrics, similar_tracks) = tokio::join!(
            self.get_track_lyrics(&track.id, has_sync_lyrics, has_text_lyrics),
            self.get_similar_tracks(&track.id)
        );

        let lyrics_opt = if !lyrics.lines.is_empty() || lyrics.needs_auth {
            Some(lyrics)
        } else {
            None
        };

        Ok(TrackDetail {
            track,
            cover_hd_url,
            artists,
            album,
            release_date,
            year,
            genre,
            labels,
            major,
            track_position,
            album_track_count,
            chart_position,
            chart_listeners,
            loudness_lufs,
            accent_color,
            average_color,
            has_sync_lyrics,
            has_text_lyrics,
            lyrics: lyrics_opt,
            similar_tracks,
        })
    }

    // --- Direct Audio Stream Resolution (`download-info` + MD5 signature) ---

    pub async fn resolve_audio(&self, track_id: &str) -> Result<ResolvedAudio, String> {
        let info_list = self
            .api_get(&format!("/tracks/{track_id}/download-info"))
            .await?;

        let arr = info_list
            .as_array()
            .filter(|a| !a.is_empty())
            .ok_or_else(|| "Нет доступных аудиопотоков для этого трека".to_string())?;

        #[derive(Clone)]
        struct Candidate {
            codec: String,
            bitrate: u32,
            preview: bool,
            url: String,
        }

        let mut candidates: Vec<Candidate> = arr
            .iter()
            .filter_map(|v| {
                let url = v.get("downloadInfoUrl")?.as_str()?.to_string();
                let codec = v
                    .get("codec")
                    .and_then(|c| c.as_str())
                    .unwrap_or("mp3")
                    .to_string();
                let bitrate = v
                    .get("bitrateInKbps")
                    .and_then(|b| b.as_u64())
                    .unwrap_or(192) as u32;
                let preview = v.get("preview").and_then(|p| p.as_bool()).unwrap_or(false);
                Some(Candidate {
                    codec,
                    bitrate,
                    preview,
                    url,
                })
            })
            .collect();

        if candidates.is_empty() {
            return Err("Не удалось получить ссылку на аудиопоток".into());
        }

        // Prefer non-preview, respecting user's audio_quality preference
        let quality_pref = self.audio_quality.read().await.clone();
        candidates.sort_by(|a, b| {
            a.preview.cmp(&b.preview).then_with(|| {
                let codec_rank = |c: &str| match (quality_pref.as_str(), c) {
                    ("max", "flac") => 0,
                    ("max", "mp3") => 1,
                    ("max", "aac") => 2,
                    (_, "mp3") => 0,
                    (_, "aac") => 1,
                    (_, "flac") => 2,
                    _ => 3,
                };
                match quality_pref.as_str() {
                    "low" => {
                        let score = |br: u32| (br as i32 - 128).abs();
                        score(a.bitrate)
                            .cmp(&score(b.bitrate))
                            .then_with(|| codec_rank(&a.codec).cmp(&codec_rank(&b.codec)))
                    }
                    "medium" => {
                        let score = |br: u32| (br as i32 - 192).abs();
                        score(a.bitrate)
                            .cmp(&score(b.bitrate))
                            .then_with(|| codec_rank(&a.codec).cmp(&codec_rank(&b.codec)))
                    }
                    "max" => b
                        .bitrate
                        .cmp(&a.bitrate)
                        .then_with(|| codec_rank(&a.codec).cmp(&codec_rank(&b.codec))),
                    _ => {
                        // "high": prefer 320k MP3/AAC (fast decode & crisp quality)
                        let cap_a = a.bitrate.min(320);
                        let cap_b = b.bitrate.min(320);
                        cap_b
                            .cmp(&cap_a)
                            .then_with(|| codec_rank(&a.codec).cmp(&codec_rank(&b.codec)))
                    }
                }
            })
        });

        let chosen = &candidates[0];
        let sep = if chosen.url.contains('?') { "&" } else { "?" };
        let storage_url = format!("{}{sep}format=json", chosen.url);
        let storage: Value = self
            .http
            .get(&storage_url)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch storage info: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Failed to parse storage info: {e}"))?;

        let host = storage
            .get("host")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing storage host".to_string())?;
        let path = storage
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing storage path".to_string())?;
        let ts = storage
            .get("ts")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing storage ts".to_string())?;
        let s = storage
            .get("s")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing storage salt".to_string())?;

        let trimmed_path = path.strip_prefix('/').unwrap_or(path);
        let sign_input = format!("{DOWNLOAD_SIGN_SALT}{trimmed_path}{s}");
        let digest = Md5::digest(sign_input.as_bytes());
        let sign: String = digest.iter().map(|b| format!("{b:02x}")).collect();

        let direct_url = format!(
            "https://{host}/get-{}/{sign}/{ts}/{trimmed_path}",
            chosen.codec
        );

        Ok(ResolvedAudio {
            url: direct_url,
            codec: chosen.codec.clone(),
            bitrate_kbps: chosen.bitrate,
            is_preview: chosen.preview,
        })
    }
}

// --- JSON Parsers ---

fn parse_track(v: &Value) -> Option<Track> {
    let id = v.get("id").and_then(json_id_to_string)?;
    let title = v.get("title").and_then(|s| s.as_str())?.to_string();
    let version = v
        .get("version")
        .and_then(|s| s.as_str())
        .filter(|s| !s.trim().is_empty());
    let full_title = match version {
        Some(ver) => format!("{title} ({ver})"),
        None => title,
    };

    let artists_arr = v.get("artists").and_then(|a| a.as_array());
    let artists: Vec<ArtistRef> = artists_arr
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    let id = a.get("id").and_then(json_id_to_u64)?;
                    let name = a.get("name").and_then(|n| n.as_str())?.trim().to_string();
                    if name.is_empty() {
                        return None;
                    }
                    Some(ArtistRef { id, name })
                })
                .collect()
        })
        .unwrap_or_default();
    let artist_names: Vec<&str> = artists_arr
        .map(|arr| {
            arr.iter()
                .filter_map(|a| a.get("name").and_then(|n| n.as_str()))
                .collect()
        })
        .unwrap_or_default();
    let artist = if artist_names.is_empty() {
        "Unknown Artist".to_string()
    } else {
        artist_names.join(", ")
    };
    let artist_id = artists.first().map(|a| a.id).or_else(|| {
        artists_arr
            .and_then(|arr| arr.first())
            .and_then(|a| a.get("id"))
            .and_then(json_id_to_u64)
    });

    let first_album = v
        .get("albums")
        .and_then(|a| a.as_array())
        .and_then(|a| a.first());
    let album_id = first_album.and_then(|a| a.get("id")).and_then(json_id_to_u64);
    let album_title = first_album
        .and_then(|a| a.get("title"))
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());

    let cover_raw = v
        .get("coverUri")
        .and_then(|s| s.as_str())
        .or_else(|| v.get("ogImage").and_then(|s| s.as_str()))
        .or_else(|| first_album.and_then(|a| a.get("coverUri")).and_then(|s| s.as_str()));
    let artwork_url = format_cover_uri(cover_raw, "400x400");

    let duration_ms = v.get("durationMs").and_then(|d| d.as_u64()).unwrap_or(0);
    let available = v.get("available").and_then(|b| b.as_bool()).unwrap_or(true);
    let content_warning = v
        .get("contentWarning")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());

    Some(Track {
        id,
        album_id,
        album_title,
        title: full_title,
        artist,
        artist_id,
        artists,
        artwork_url,
        duration_ms,
        liked: false,
        disliked: false,
        available,
        content_warning,
    })
}

fn parse_artist_summary(v: &Value) -> Option<ArtistSummary> {
    let id = v.get("id").and_then(json_id_to_u64)?;
    let name = v.get("name").and_then(|s| s.as_str())?.to_string();
    let cover_raw = v
        .get("cover")
        .and_then(|c| c.get("uri"))
        .and_then(|s| s.as_str())
        .or_else(|| v.get("ogImage").and_then(|s| s.as_str()));
    let avatar_url = format_cover_uri(cover_raw, "400x400");
    let likes_count = v.get("likesCount").and_then(|n| n.as_u64()).unwrap_or(0);
    let genres = v
        .get("genres")
        .and_then(|g| g.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .take(3)
                .collect()
        })
        .unwrap_or_default();

    Some(ArtistSummary {
        id,
        name,
        avatar_url,
        likes_count,
        genres,
        liked: false,
    })
}

fn parse_album_summary(v: &Value) -> Option<AlbumSummary> {
    let id = v.get("id").and_then(json_id_to_u64)?;
    let title = v.get("title").and_then(|s| s.as_str())?.to_string();
    let artists_arr = v.get("artists").and_then(|a| a.as_array());
    let artists: Vec<ArtistRef> = artists_arr
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    let id = a.get("id").and_then(json_id_to_u64)?;
                    let name = a.get("name").and_then(|n| n.as_str())?.trim().to_string();
                    if name.is_empty() {
                        return None;
                    }
                    Some(ArtistRef { id, name })
                })
                .collect()
        })
        .unwrap_or_default();
    let artist = artists_arr
        .map(|arr| {
            arr.iter()
                .filter_map(|a| a.get("name").and_then(|n| n.as_str()))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Various Artists".into());
    let artist_id = artists.first().map(|a| a.id).or_else(|| {
        artists_arr
            .and_then(|arr| arr.first())
            .and_then(|a| a.get("id"))
            .and_then(json_id_to_u64)
    });
    let cover_raw = v
        .get("coverUri")
        .and_then(|s| s.as_str())
        .or_else(|| v.get("ogImage").and_then(|s| s.as_str()));
    let artwork_url = format_cover_uri(cover_raw, "400x400");
    let year = v.get("year").and_then(|y| y.as_u64()).map(|y| y as u32);
    let track_count = v.get("trackCount").and_then(|c| c.as_u64()).unwrap_or(0) as usize;
    let album_type = v
        .get("type")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());

    Some(AlbumSummary {
        id,
        title,
        artist,
        artist_id,
        artists,
        artwork_url,
        year,
        track_count,
        album_type,
        liked: false,
    })
}

fn parse_playlist_summary(v: &Value) -> Option<PlaylistSummary> {
    let owner_uid = v
        .get("uid")
        .or_else(|| v.get("owner").and_then(|o| o.get("uid")))
        .and_then(json_id_to_u64)?;
    let kind = v.get("kind").and_then(json_id_to_u64)?;
    let title = v.get("title").and_then(|s| s.as_str())?.to_string();
    let owner_name = v
        .get("owner")
        .and_then(|o| {
            o.get("name")
                .and_then(|s| s.as_str())
                .or_else(|| o.get("login").and_then(|s| s.as_str()))
        })
        .unwrap_or("Яндекс Музыка")
        .to_string();

    let cover_raw = v
        .get("cover")
        .and_then(|c| {
            c.get("uri")
                .and_then(|s| s.as_str())
                .or_else(|| {
                    c.get("itemsUri")
                        .and_then(|a| a.as_array())
                        .and_then(|a| a.first())
                        .and_then(|s| s.as_str())
                })
        })
        .or_else(|| v.get("ogImage").and_then(|s| s.as_str()))
        .or_else(|| v.get("coverWithoutText").and_then(|c| c.get("uri")).and_then(|s| s.as_str()));
    let artwork_url = format_cover_uri(cover_raw, "400x400");
    let track_count = v.get("trackCount").and_then(|c| c.as_u64()).unwrap_or(0) as usize;
    let revision = v.get("revision").and_then(|r| r.as_u64()).unwrap_or(1);
    let description = v
        .get("description")
        .and_then(|s| s.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string());

    Some(PlaylistSummary {
        owner_uid,
        kind,
        title,
        owner_name,
        artwork_url,
        track_count,
        description,
        revision,
        editable: false,
    })
}

fn parse_plain_lyrics(raw: &str) -> Vec<LyricLine> {
    raw.lines()
        .map(|l| LyricLine {
            time_ms: None,
            text: l.trim_end().to_string(),
        })
        .collect()
}

pub fn parse_lrc_lines(raw: &str) -> Vec<LyricLine> {
    let mut synced: Vec<(u64, String)> = Vec::new();

    for raw_line in raw.lines() {
        let mut rest = raw_line.trim();
        if rest.is_empty() {
            continue;
        }
        let mut timestamps = Vec::new();
        while rest.starts_with('[') {
            let Some(close) = rest.find(']') else {
                break;
            };
            let tag = &rest[1..close];
            if let Some(ms) = parse_lrc_timestamp(tag) {
                timestamps.push(ms);
                rest = rest[close + 1..].trim_start();
            } else {
                // Metadata tag like [ar:...], [ti:...], [offset:...]
                rest = "";
                break;
            }
        }
        if timestamps.is_empty() {
            continue;
        }
        let text = rest.trim().to_string();
        for ms in timestamps {
            synced.push((ms, text.clone()));
        }
    }

    synced.sort_by_key(|(ms, _)| *ms);
    synced
        .into_iter()
        .map(|(ms, text)| LyricLine {
            time_ms: Some(ms),
            text,
        })
        .collect()
}

fn parse_lrc_timestamp(tag: &str) -> Option<u64> {
    let (min_str, sec_part) = tag.split_once(':')?;
    let mins: u64 = min_str.trim().parse().ok()?;
    let (sec_str, frac_ms) = if let Some((s, f)) = sec_part.split_once('.') {
        let f_clean = f.trim();
        let ms = match f_clean.len() {
            0 => 0,
            1 => f_clean.parse::<u64>().ok()? * 100,
            2 => f_clean.parse::<u64>().ok()? * 10,
            _ => f_clean[..3].parse::<u64>().ok()?,
        };
        (s, ms)
    } else {
        (sec_part, 0)
    };
    let secs: u64 = sec_str.trim().parse().ok()?;
    Some((mins * 60 + secs) * 1000 + frac_ms)
}

fn truncate(s: &str, max: usize) -> &str {
    if s.len() <= max {
        s
    } else {
        let mut end = max;
        while end > 0 && !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    }
}
