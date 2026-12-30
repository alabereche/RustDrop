use crate::error::RustDropError;
use librqbit::api::TorrentIdOrHash;
use librqbit::limits::LimitsConfig;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, PeerConnectionOptions, Session,
    SessionOptions, SessionPersistenceConfig, TorrentStatsState,
};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MAX_TORRENT_FILE_BYTES: u64 = 16 * 1024 * 1024; // 16 MB safety cap
const MAX_MAGNET_LEN: usize = 16 * 1024; // 16 KB safety cap
const MAX_SPEED_SAMPLES: usize = 24;
const MIB_BYTES: f64 = 1024.0 * 1024.0;
const TORRENT_SETTINGS_VERSION: u32 = 2;

/// Convert `librqbit`'s `Speed.mbps` (actually MiB/s: `bps / 1024 / 1024`) to bytes/second.
#[inline]
pub fn speed_mbps_to_bps(mib_per_sec: f64) -> u64 {
    if !mib_per_sec.is_finite() || mib_per_sec <= 0.0 {
        return 0;
    }
    (mib_per_sec * MIB_BYTES) as u64
}

const DEFAULT_PUBLIC_TRACKERS: &[&str] = &[
    "udp://tracker.opentrackr.org:1337/announce",
    "udp://open.stealth.si:80/announce",
    "udp://tracker.torrent.eu.org:451/announce",
    "udp://tracker.openbittorrent.com:6969/announce",
    "udp://exodus.desync.com:6969/announce",
    "udp://open.demonii.com:1337/announce",
    "https://tracker.tamersunion.org:443/announce",
];

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentSettings {
    /// Upload speed limit in KB/s (0 = unlimited; default = 200 KB/s to prevent BitTorrent choking).
    pub upload_limit_kbps: u32,
    /// Download speed limit in KB/s (0 = unlimited).
    pub download_limit_kbps: u32,
    /// Automatically pause seeding (0 KB/s upload) as soon as download hits 100%.
    pub stop_seeding_on_complete: bool,
    /// Maximum concurrent non-forced active torrents.
    pub max_active_torrents: usize,
    /// Auto-append curated public trackers to magnet links to speed up peer discovery.
    #[serde(default = "default_true")]
    pub boost_trackers: bool,
    /// Settings schema version for safe one-time default migrations.
    #[serde(default)]
    pub settings_version: u32,
    /// Default output directory for torrent files.
    pub output_dir: String,
    /// Persistence state directory (session.json / fastresume).
    pub state_dir: String,
}

impl Default for TorrentSettings {
    fn default() -> Self {
        Self {
            upload_limit_kbps: 200,
            download_limit_kbps: 0,
            stop_seeding_on_complete: true,
            max_active_torrents: 2,
            boost_trackers: true,
            settings_version: TORRENT_SETTINGS_VERSION,
            output_dir: String::new(),
            state_dir: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentFileEntry {
    pub index: usize,
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub downloaded_bytes: u64,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentPreview {
    pub info_hash: String,
    pub name: String,
    pub total_bytes: u64,
    pub files: Vec<TorrentFileEntry>,
    pub source_type: String, // "magnet" | "file"
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentItemSnapshot {
    pub id: usize,
    pub info_hash: String,
    pub name: String,
    pub state: String, // "initializing" | "downloading" | "seeding" | "paused" | "completed" | "queued" | "error"
    pub state_label: String,
    pub progress: f32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub uploaded_bytes: u64,
    pub down_speed_bps: u64,
    pub up_speed_bps: u64,
    pub peers_live: u64,
    pub peers_seen: u64,
    pub eta_seconds: u64,
    pub force_started: bool,
    pub finished: bool,
    pub output_folder: String,
    #[serde(default)]
    pub primary_file_path: Option<String>,
    #[serde(default)]
    pub speed_history: Vec<u64>,
    #[serde(default)]
    pub file_count: usize,
    pub error: Option<String>,
    pub files: Vec<TorrentFileEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddTorrentRequest {
    /// Either a `magnet:?...` URI or an absolute path to a local `.torrent` file.
    pub source: String,
    /// Optional custom output directory (falls back to session default).
    #[serde(default)]
    pub output_dir: Option<String>,
    /// File indices chosen by the user. Empty/None downloads all files.
    #[serde(default)]
    pub only_files: Option<Vec<usize>>,
    /// Bypass active torrent queue limits and start immediately.
    #[serde(default)]
    pub force_start: bool,
}

struct TorrentEngineState {
    session: Option<Arc<Session>>,
    settings: TorrentSettings,
    force_started: HashSet<usize>,
    queued_paused: HashSet<usize>,
    selected_files: HashMap<usize, HashSet<usize>>,
    output_folders: HashMap<usize, String>,
    primary_files: HashMap<usize, String>,
    speed_history: HashMap<usize, Vec<u64>>,
    monitor_started: bool,
    shutting_down: bool,
}

static ENGINE: Lazy<Mutex<TorrentEngineState>> = Lazy::new(|| {
    Mutex::new(TorrentEngineState {
        session: None,
        settings: TorrentSettings::default(),
        force_started: HashSet::new(),
        queued_paused: HashSet::new(),
        selected_files: HashMap::new(),
        output_folders: HashMap::new(),
        primary_files: HashMap::new(),
        speed_history: HashMap::new(),
        monitor_started: false,
        shutting_down: false,
    })
});

/// Strictly validate a `magnet:` URI before passing it to the torrent engine.
pub fn validate_magnet_uri(raw: &str) -> Result<String, RustDropError> {
    if raw.chars().any(|c| c.is_control()) {
        return Err(RustDropError::InvalidUrl);
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_MAGNET_LEN {
        return Err(RustDropError::InvalidUrl);
    }
    let lower = trimmed.to_lowercase();
    if !lower.starts_with("magnet:?") {
        return Err(RustDropError::InvalidUrl);
    }

    // Must contain a valid BitTorrent v1 (btih) or v2 (btmh) infohash
    let has_valid_xt = trimmed
        .split(['?', '&'])
        .filter_map(|p| p.strip_prefix("xt="))
        .any(|val| {
            let vl = val.to_lowercase();
            if let Some(hex_or_b32) = vl.strip_prefix("urn:btih:") {
                let is_hex40 =
                    hex_or_b32.len() == 40 && hex_or_b32.chars().all(|c| c.is_ascii_hexdigit());
                let is_b32_32 = hex_or_b32.len() == 32
                    && hex_or_b32
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() && c != '0' && c != '1' && c != '8' && c != '9');
                is_hex40 || is_b32_32
            } else if let Some(mh) = vl.strip_prefix("urn:btmh:1220") {
                mh.len() == 64 && mh.chars().all(|c| c.is_ascii_hexdigit())
            } else {
                false
            }
        });

    if !has_valid_xt {
        return Err(RustDropError::Internal(
            "رابط Magnet غير صالح (لا يحتوي على infohash صحيح)".into(),
        ));
    }

    Ok(trimmed.to_string())
}

/// Sanitize a torrent-provided relative path to block path traversal (`..`, roots, null bytes).
pub fn sanitize_relative_path(raw: &str) -> String {
    let cleaned = raw.replace('\0', "").replace('\\', "/");
    let mut parts: Vec<String> = Vec::new();
    for (idx, comp) in Path::new(&cleaned).components().enumerate() {
        match comp {
            Component::Normal(s) => {
                let seg = s.to_string_lossy().trim().to_string();
                // Strip Windows drive letter prefix (e.g. "C:") even when running on Linux/Android
                let is_drive = idx == 0
                    && seg.len() == 2
                    && seg.as_bytes()[0].is_ascii_alphabetic()
                    && seg.as_bytes()[1] == b':';
                if !seg.is_empty() && seg != "." && seg != ".." && !is_drive {
                    parts.push(seg);
                }
            }
            _ => {} // Ignore Prefix, RootDir, CurDir, ParentDir
        }
    }
    if parts.is_empty() {
        "file".to_string()
    } else {
        parts.join("/")
    }
}

fn read_torrent_file_safe(path_str: &str) -> Result<Vec<u8>, RustDropError> {
    use std::io::Read;
    let p = Path::new(path_str);
    if !p.exists() || !p.is_file() {
        return Err(RustDropError::Internal("ملف .torrent غير موجود".into()));
    }
    let meta = std::fs::metadata(p)?;
    if meta.len() == 0 {
        return Err(RustDropError::Internal("ملف .torrent فارغ".into()));
    }
    if meta.len() > MAX_TORRENT_FILE_BYTES {
        return Err(RustDropError::Internal(
            "ملف .torrent كبير جداً (الحد الأقصى 16 MB)".into(),
        ));
    }
    let file = std::fs::File::open(p)?;
    let mut bytes = Vec::new();
    file.take(MAX_TORRENT_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.is_empty() {
        return Err(RustDropError::Internal("ملف .torrent فارغ".into()));
    }
    if bytes.len() as u64 > MAX_TORRENT_FILE_BYTES {
        return Err(RustDropError::Internal(
            "ملف .torrent كبير جداً (الحد الأقصى 16 MB)".into(),
        ));
    }
    Ok(bytes)
}

fn make_limits(upload_kbps: u32, download_kbps: u32) -> LimitsConfig {
    let up = if upload_kbps > 0 {
        NonZeroU32::new(upload_kbps.saturating_mul(1024))
    } else {
        None
    };
    let down = if download_kbps > 0 {
        NonZeroU32::new(download_kbps.saturating_mul(1024))
    } else {
        None
    };
    LimitsConfig {
        upload_bps: up,
        download_bps: down,
    }
}

fn settings_file_path(state_dir: &str) -> PathBuf {
    PathBuf::from(state_dir).join("torrent_settings.json")
}

fn load_persisted_settings(state_dir: &str) -> Option<TorrentSettings> {
    let raw = std::fs::read_to_string(settings_file_path(state_dir)).ok()?;
    serde_json::from_str::<TorrentSettings>(&raw).ok()
}

fn save_persisted_settings(s: &TorrentSettings) {
    if s.state_dir.is_empty() {
        return;
    }
    let dir = PathBuf::from(&s.state_dir);
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(settings_file_path(&s.state_dir), json);
    }
}

fn state_label_ar(state: &str) -> &'static str {
    match state {
        "initializing" => "جاري الفحص...",
        "downloading" => "جاري التحميل",
        "completed" => "مكتمل (إيقاف الرفع)",
        "seeding" => "مكتمل (مشاركة)",
        "queued" => "في الانتظار",
        "paused" => "متوقف مؤقتاً",
        "error" => "خطأ",
        _ => "جاري التحضير",
    }
}

fn migrate_legacy_settings(saved: &mut TorrentSettings) -> bool {
    let mut changed = false;
    if saved.settings_version < TORRENT_SETTINGS_VERSION {
        // Older builds hardcoded 20 KB/s which causes BitTorrent Tit-for-Tat choking.
        // Upgrade only the untouched legacy default; custom limits (including 0) stay intact.
        if saved.upload_limit_kbps == 20 {
            saved.upload_limit_kbps = 200;
        }
        saved.settings_version = TORRENT_SETTINGS_VERSION;
        changed = true;
    }
    changed
}

/// Initialize the shared pure-Rust BitTorrent session cleanly (NO HTTP server / API ports opened).
pub async fn init_session(mut cfg: TorrentSettings) -> Result<TorrentSettings, RustDropError> {
    if cfg.output_dir.trim().is_empty() || cfg.state_dir.trim().is_empty() {
        return Err(RustDropError::Internal(
            "مسارات التورنت غير مهيأة".into(),
        ));
    }
    cfg.max_active_torrents = cfg.max_active_torrents.clamp(1, 20);
    cfg.settings_version = TORRENT_SETTINGS_VERSION;

    // Preserve user's saved torrent rate limits if already stored on disk
    if let Some(mut saved) = load_persisted_settings(&cfg.state_dir) {
        if !cfg.output_dir.is_empty() {
            saved.output_dir = cfg.output_dir.clone();
        }
        saved.state_dir = cfg.state_dir.clone();
        saved.max_active_torrents = saved.max_active_torrents.clamp(1, 20);
        let migrated = migrate_legacy_settings(&mut saved);
        cfg = saved;
        if migrated {
            save_persisted_settings(&cfg);
        }
    }

    let existing = ENGINE.lock().unwrap().session.clone();
    if existing.is_some() {
        ENGINE.lock().unwrap().settings = cfg.clone();
        save_persisted_settings(&cfg);
        return Ok(cfg);
    }

    let out_dir = PathBuf::from(&cfg.output_dir);
    let state_dir = PathBuf::from(&cfg.state_dir);
    std::fs::create_dir_all(&out_dir)?;
    std::fs::create_dir_all(&state_dir)?;

    let dht_file = state_dir.join("dht.json");
    let make_opts = |with_listener: bool| SessionOptions {
        fastresume: true,
        dht_config: Some(librqbit::dht::PersistentDhtConfig {
            config_filename: Some(dht_file.clone()),
            dump_interval: None,
        }),
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(state_dir.clone()),
        }),
        listen_port_range: if with_listener { Some(51413..51499) } else { None },
        enable_upnp_port_forwarding: with_listener,
        defer_writes_up_to: Some(64),
        concurrent_init_limit: Some(4),
        peer_opts: Some(PeerConnectionOptions {
            connect_timeout: Some(Duration::from_secs(6)),
            read_write_timeout: Some(Duration::from_secs(15)),
            keep_alive_interval: Some(Duration::from_secs(60)),
        }),
        ratelimits: make_limits(cfg.upload_limit_kbps, cfg.download_limit_kbps),
        ..Default::default()
    };

    let session = match Session::new_with_opts(out_dir.clone(), make_opts(true)).await {
        Ok(s) => s,
        Err(first_err) => {
            crate::diag::log_error("torrent", format!("listener init fallback: {first_err:#}"));
            Session::new_with_opts(out_dir, make_opts(false))
                .await
                .map_err(|e| RustDropError::Internal(format!("فشل تهيئة محرك التورنت: {e:#}")))?
        }
    };

    {
        let mut g = ENGINE.lock().unwrap();
        g.session = Some(session.clone());
        g.settings = cfg.clone();
        save_persisted_settings(&cfg);

        if !g.monitor_started {
            g.monitor_started = true;
            tokio::spawn(run_smart_monitor());
        }
    }

    Ok(cfg)
}

async fn ensure_session() -> Result<Arc<Session>, RustDropError> {
    let maybe = ENGINE.lock().unwrap().session.clone();
    if let Some(s) = maybe {
        return Ok(s);
    }
    let cfg = ENGINE.lock().unwrap().settings.clone();
    init_session(cfg).await?;
    ENGINE
        .lock()
        .unwrap()
        .session
        .clone()
        .ok_or_else(|| RustDropError::Internal("محرك التورنت غير مهيأ".into()))
}

pub fn get_settings() -> TorrentSettings {
    ENGINE.lock().unwrap().settings.clone()
}

pub fn update_settings(mut new_cfg: TorrentSettings) -> TorrentSettings {
    let mut g = ENGINE.lock().unwrap();
    if new_cfg.output_dir.trim().is_empty() {
        new_cfg.output_dir = g.settings.output_dir.clone();
    }
    if new_cfg.state_dir.trim().is_empty() {
        new_cfg.state_dir = g.settings.state_dir.clone();
    }
    new_cfg.max_active_torrents = new_cfg.max_active_torrents.clamp(1, 20);
    new_cfg.settings_version = TORRENT_SETTINGS_VERSION;
    // Apply speed limits IMMEDIATELY to live active torrents via ArcSwapOption!
    if let Some(ref session) = g.session {
        let lim = make_limits(new_cfg.upload_limit_kbps, new_cfg.download_limit_kbps);
        session.ratelimits.set_upload_bps(lim.upload_bps);
        session.ratelimits.set_download_bps(lim.download_bps);
    }
    g.settings = new_cfg.clone();
    save_persisted_settings(&new_cfg);
    new_cfg
}

/// Append curated, validated public trackers to a magnet URI (deduplicated) to accelerate peer discovery.
pub fn append_public_trackers(magnet: &str) -> String {
    let mut existing: HashSet<String> = HashSet::new();
    for part in magnet.split(['?', '&']) {
        if let Some(tr) = part.strip_prefix("tr=") {
            if let Ok(decoded) = percent_encoding::percent_decode_str(tr).decode_utf8() {
                existing.insert(decoded.trim().to_lowercase());
            } else {
                existing.insert(tr.trim().to_lowercase());
            }
        }
    }

    const TRACKER_ENCODE_SET: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');

    let mut out = magnet.to_string();
    for tracker in DEFAULT_PUBLIC_TRACKERS {
        let key = tracker.to_lowercase();
        if existing.contains(&key) {
            continue;
        }
        let encoded =
            percent_encoding::utf8_percent_encode(tracker, TRACKER_ENCODE_SET).to_string();
        if out.len() + 4 + encoded.len() > MAX_MAGNET_LEN {
            break;
        }
        out.push_str("&tr=");
        out.push_str(&encoded);
        existing.insert(key);
    }
    out
}

/// Smart background monitor enforcing:
/// 1) Auto-stop seeding (`pause`) at 100% when `stop_seeding_on_complete == true` (0 KB/s upload!)
/// 2) Active torrent queue count (`max_active_torrents`), always respecting `force_started`.
/// 3) Ring-buffer download speed samples for UI sparklines.
async fn run_smart_monitor() {
    loop {
        tokio::time::sleep(Duration::from_millis(1200)).await;
        let (session_opt, cfg, forced, queued, stopping) = {
            let g = ENGINE.lock().unwrap();
            (
                g.session.clone(),
                g.settings.clone(),
                g.force_started.clone(),
                g.queued_paused.clone(),
                g.shutting_down,
            )
        };
        if stopping {
            break;
        }
        let Some(session) = session_opt else {
            continue;
        };

        let all_handles: Vec<(usize, Arc<librqbit::ManagedTorrent>)> =
            session.with_torrents(|iter| iter.map(|(id, h)| (id, h.clone())).collect());

        let mut to_pause: Vec<Arc<librqbit::ManagedTorrent>> = Vec::new();
        let mut to_unpause_from_queue: Vec<usize> = Vec::new();
        let mut speed_updates: Vec<(usize, u64)> = Vec::new();
        let mut active_non_forced = 0usize;

        for (id, handle) in all_handles {
            let stats = handle.stats();
            let is_paused = handle.is_paused();
            let is_forced = forced.contains(&id);
            let down_bps = stats
                .live
                .as_ref()
                .map(|l| speed_mbps_to_bps(l.download_speed.mbps))
                .unwrap_or(0);
            speed_updates.push((id, down_bps));

            // Stop seeding immediately when complete (unless user explicitly force-started seeding)
            if cfg.stop_seeding_on_complete && stats.finished && !is_paused && !is_forced {
                to_pause.push(handle);
                continue;
            }

            if !is_paused && !stats.finished {
                if !is_forced {
                    active_non_forced += 1;
                }
            } else if is_paused && queued.contains(&id) && !stats.finished {
                to_unpause_from_queue.push(id);
            }
        }

        // Record speed samples for sparklines
        if !speed_updates.is_empty() {
            if let Ok(mut g) = ENGINE.lock() {
                for (id, bps) in speed_updates {
                    let hist = g.speed_history.entry(id).or_default();
                    if hist.len() >= MAX_SPEED_SAMPLES {
                        hist.remove(0);
                    }
                    hist.push(bps);
                }
            }
        }

        for h in to_pause {
            let _ = session.pause(&h).await;
        }

        // Promote queued torrents when a slot frees up
        while active_non_forced < cfg.max_active_torrents {
            let Some(next_id) = to_unpause_from_queue.first().copied() else {
                break;
            };
            to_unpause_from_queue.remove(0);
            if let Some(handle) = session.get(TorrentIdOrHash::Id(next_id)) {
                if session.unpause(&handle).await.is_ok() {
                    ENGINE.lock().unwrap().queued_paused.remove(&next_id);
                    active_non_forced += 1;
                }
            }
        }
    }
}

fn add_torrent_input(source: &str) -> Result<(AddTorrent<'static>, &'static str), RustDropError> {
    let trimmed = source.trim();
    if trimmed.to_lowercase().starts_with("magnet:?") {
        let valid = validate_magnet_uri(trimmed)?;
        let boost = ENGINE.lock().map(|g| g.settings.boost_trackers).unwrap_or(true);
        let final_url = if boost {
            append_public_trackers(&valid)
        } else {
            valid
        };
        Ok((AddTorrent::from_url(final_url), "magnet"))
    } else {
        let bytes = read_torrent_file_safe(trimmed)?;
        Ok((AddTorrent::from_bytes(bytes), "file"))
    }
}

/// Fetch torrent metadata and full file list WITHOUT downloading any payload (`list_only: true`).
pub async fn inspect_torrent(source: &str) -> Result<TorrentPreview, RustDropError> {
    let session = ensure_session().await?;
    let (input, src_type) = add_torrent_input(source)?;

    let opts = AddTorrentOptions {
        list_only: true,
        ..Default::default()
    };

    let resp = tokio::time::timeout(
        Duration::from_secs(45),
        session.add_torrent(input, Some(opts)),
    )
    .await
    .map_err(|_| RustDropError::Internal("انتهت مهلة جلب بيانات التورنت (لا يوجد Peers متاحون)".into()))?
    .map_err(|e| RustDropError::Internal(format!("تعذّر قراءة التورنت: {e}")))?;

    match resp {
        AddTorrentResponse::ListOnly(list) => {
            let info_hash = list.info_hash.as_string();
            let name = list
                .info
                .name
                .as_ref()
                .map(|b| sanitize_relative_path(&String::from_utf8_lossy(b.as_ref())))
                .unwrap_or_else(|| "Torrent".to_string());

            let mut files = Vec::new();
            let mut total = 0u64;
            let iter = list
                .info
                .iter_file_details()
                .map_err(|e| RustDropError::Internal(format!("تعذّر قراءة قائمة الملفات: {e}")))?;
            for (idx, fd) in iter.enumerate() {
                let raw_path = fd.filename.to_string().unwrap_or_else(|_| "file".to_string());
                let safe_path = sanitize_relative_path(&raw_path);
                let file_name = safe_path
                    .rsplit('/')
                    .next()
                    .unwrap_or(&safe_path)
                    .to_string();
                let len = fd.len;
                total = total.saturating_add(len);
                files.push(TorrentFileEntry {
                    index: idx,
                    name: file_name,
                    path: safe_path,
                    size_bytes: len,
                    downloaded_bytes: 0,
                    selected: true,
                });
            }

            Ok(TorrentPreview {
                info_hash,
                name,
                total_bytes: total,
                files,
                source_type: src_type.to_string(),
                source: source.trim().to_string(),
            })
        }
        AddTorrentResponse::AlreadyManaged(_, handle) => {
            let snap = snapshot_handle(
                handle.id(),
                &handle,
                &HashSet::new(),
                &HashSet::new(),
                &HashMap::new(),
                &HashMap::new(),
                "",
            );
            Ok(TorrentPreview {
                info_hash: snap.info_hash,
                name: snap.name,
                total_bytes: snap.total_bytes,
                files: snap.files,
                source_type: src_type.to_string(),
                source: source.trim().to_string(),
            })
        }
        AddTorrentResponse::Added(_, handle) => {
            let snap = snapshot_handle(
                handle.id(),
                &handle,
                &HashSet::new(),
                &HashSet::new(),
                &HashMap::new(),
                &HashMap::new(),
                "",
            );
            Ok(TorrentPreview {
                info_hash: snap.info_hash,
                name: snap.name,
                total_bytes: snap.total_bytes,
                files: snap.files,
                source_type: src_type.to_string(),
                source: source.trim().to_string(),
            })
        }
    }
}

/// Start (or queue) a torrent download with selective file indices and optional Force Start.
pub async fn add_torrent(req: AddTorrentRequest) -> Result<TorrentItemSnapshot, RustDropError> {
    let session = ensure_session().await?;
    let (input, _) = add_torrent_input(&req.source)?;
    let cfg = get_settings();

    let output_folder = req
        .output_dir
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| cfg.output_dir.clone());
    if !output_folder.is_empty() {
        let _ = std::fs::create_dir_all(&output_folder);
    }

    // Check active count for smart queueing unless Force Start is requested
    let active_count: usize = session.with_torrents(|iter| {
        iter.filter(|(_, h)| !h.is_paused() && !h.stats().finished)
            .count()
    });
    let should_queue = !req.force_start && active_count >= cfg.max_active_torrents;

    let only_files_clean = req.only_files.filter(|v| !v.is_empty());
    let opts = AddTorrentOptions {
        paused: should_queue,
        overwrite: true,
        output_folder: if output_folder.is_empty() {
            None
        } else {
            Some(output_folder.clone())
        },
        only_files: only_files_clean.clone(),
        ratelimits: make_limits(cfg.upload_limit_kbps, cfg.download_limit_kbps),
        ..Default::default()
    };

    let resp = session
        .add_torrent(input, Some(opts))
        .await
        .map_err(|e| RustDropError::Internal(format!("فشل إضافة التورنت: {e}")))?;

    let (id, handle) = match resp {
        AddTorrentResponse::Added(id, h) | AddTorrentResponse::AlreadyManaged(id, h) => (id, h),
        AddTorrentResponse::ListOnly(_) => {
            return Err(RustDropError::Internal("استجابة غير متوقعة".into()));
        }
    };

    {
        let mut g = ENGINE.lock().unwrap();
        if !output_folder.is_empty() {
            g.output_folders.insert(id, output_folder.clone());
        }
        if let Some(files) = only_files_clean {
            g.selected_files.insert(id, files.into_iter().collect());
        }
        if req.force_start {
            g.force_started.insert(id);
            g.queued_paused.remove(&id);
        } else if should_queue {
            g.queued_paused.insert(id);
        }
    }

    if req.force_start && handle.is_paused() {
        let _ = session.unpause(&handle).await;
    }

    let g = ENGINE.lock().unwrap();
    let folder = g
        .output_folders
        .get(&id)
        .map(|s| s.as_str())
        .unwrap_or(&g.settings.output_dir);
    Ok(snapshot_handle(
        id,
        &handle,
        &g.force_started,
        &g.queued_paused,
        &g.selected_files,
        &g.speed_history,
        folder,
    ))
}

fn resolve_primary_completed_file(
    output_folder: &str,
    files: &[TorrentFileEntry],
    torrent_name: &str,
) -> Option<String> {
    if output_folder.trim().is_empty() {
        return None;
    }
    let base = Path::new(output_folder);
    let mut best: Option<(u64, PathBuf)> = None;

    for f in files {
        if !f.selected || f.size_bytes == 0 || f.downloaded_bytes < f.size_bytes {
            continue;
        }
        let safe_rel = sanitize_relative_path(&f.path);
        let candidates = if files.len() > 1 {
            vec![base.join(sanitize_relative_path(torrent_name)).join(&safe_rel), base.join(&safe_rel)]
        } else {
            vec![base.join(&safe_rel)]
        };
        for cand in candidates {
            if cand.is_file() {
                if let (Ok(canon_base), Ok(canon_cand)) =
                    (std::fs::canonicalize(base), std::fs::canonicalize(&cand))
                {
                    if canon_cand.starts_with(&canon_base) {
                        let better = best
                            .as_ref()
                            .map(|(sz, _)| f.size_bytes > *sz)
                            .unwrap_or(true);
                        if better {
                            best = Some((f.size_bytes, canon_cand));
                        }
                        break;
                    }
                }
            }
        }
    }
    best.map(|(_, p)| p.to_string_lossy().to_string())
}

fn snapshot_handle(
    id: usize,
    handle: &Arc<librqbit::ManagedTorrent>,
    forced: &HashSet<usize>,
    queued: &HashSet<usize>,
    selected_map: &HashMap<usize, HashSet<usize>>,
    speed_map: &HashMap<usize, Vec<u64>>,
    output_folder: &str,
) -> TorrentItemSnapshot {
    let (snap, _) = snapshot_handle_ext(
        id,
        handle,
        forced,
        queued,
        selected_map,
        speed_map,
        None,
        output_folder,
        true,
    );
    snap
}

#[allow(clippy::too_many_arguments)]
fn snapshot_handle_ext(
    id: usize,
    handle: &Arc<librqbit::ManagedTorrent>,
    forced: &HashSet<usize>,
    queued: &HashSet<usize>,
    selected_map: &HashMap<usize, HashSet<usize>>,
    speed_map: &HashMap<usize, Vec<u64>>,
    primary_cache: Option<&HashMap<usize, String>>,
    output_folder: &str,
    include_files: bool,
) -> (TorrentItemSnapshot, Option<String>) {
    let stats = handle.stats();
    let is_paused = handle.is_paused();
    let is_forced = forced.contains(&id);
    let is_queued = queued.contains(&id);
    let info_hash = handle.info_hash().as_string();
    let name = handle
        .name()
        .map(|s| sanitize_relative_path(&s))
        .unwrap_or_else(|| info_hash.chars().take(12).collect());

    let (down_bps, up_bps, peers_live, peers_seen) = if let Some(ref live) = stats.live {
        let down = speed_mbps_to_bps(live.download_speed.mbps);
        let up = speed_mbps_to_bps(live.upload_speed.mbps);
        (
            down,
            up,
            live.snapshot.peer_stats.live as u64,
            live.snapshot.peer_stats.seen as u64,
        )
    } else {
        (0, 0, 0, 0)
    };

    let state_str = match stats.state {
        TorrentStatsState::Initializing { .. } => "initializing",
        TorrentStatsState::Error => "error",
        TorrentStatsState::Paused => {
            if stats.finished {
                "completed"
            } else if is_queued {
                "queued"
            } else {
                "paused"
            }
        }
        TorrentStatsState::Live => {
            if stats.finished {
                "seeding"
            } else if is_paused {
                "paused"
            } else {
                "downloading"
            }
        }
    };

    let total = stats.total_bytes;
    let prog_bytes = stats.progress_bytes;
    let progress = if stats.finished {
        1.0
    } else if total > 0 {
        (prog_bytes as f32 / total as f32).clamp(0.0, 0.999)
    } else {
        0.0
    };
    let eta = if !stats.finished && down_bps > 0 && total > prog_bytes {
        (total - prog_bytes) / down_bps
    } else {
        0
    };

    let cached_primary = if stats.finished {
        primary_cache.and_then(|m| m.get(&id).cloned())
    } else {
        None
    };
    let need_resolve_primary = stats.finished && cached_primary.is_none();

    let mut files = Vec::new();
    let mut file_count = 0usize;
    let mut newly_resolved_primary: Option<String> = None;
    let selected_set = selected_map.get(&id);

    if include_files || need_resolve_primary {
        let mut scan_files = Vec::new();
        let _ = handle.with_metadata(|meta| {
            if let Ok(iter) = meta.info.iter_file_details() {
                for (idx, fd) in iter.enumerate() {
                    let raw_path = fd.filename.to_string().unwrap_or_else(|_| "file".to_string());
                    let safe_path = sanitize_relative_path(&raw_path);
                    let file_name = safe_path
                        .rsplit('/')
                        .next()
                        .unwrap_or(&safe_path)
                        .to_string();
                    let dl = stats.file_progress.get(idx).copied().unwrap_or(0);
                    let sel = selected_set.map(|s| s.contains(&idx)).unwrap_or(true);
                    scan_files.push(TorrentFileEntry {
                        index: idx,
                        name: file_name,
                        path: safe_path,
                        size_bytes: fd.len,
                        downloaded_bytes: dl,
                        selected: sel,
                    });
                }
            }
        });
        file_count = scan_files.len();
        if need_resolve_primary {
            newly_resolved_primary =
                resolve_primary_completed_file(output_folder, &scan_files, &name);
        }
        if include_files {
            files = scan_files;
        }
    } else {
        let _ = handle.with_metadata(|meta| {
            file_count = meta
                .info
                .iter_file_details()
                .map(|it| it.count())
                .unwrap_or(0);
        });
    }

    let primary_file_path = if stats.finished {
        cached_primary.or_else(|| newly_resolved_primary.clone())
    } else {
        None
    };
    let speed_history = speed_map.get(&id).cloned().unwrap_or_default();

    (
        TorrentItemSnapshot {
            id,
            info_hash,
            name,
            state: state_str.to_string(),
            state_label: state_label_ar(state_str).to_string(),
            progress,
            downloaded_bytes: prog_bytes,
            total_bytes: total,
            uploaded_bytes: stats.uploaded_bytes,
            down_speed_bps: down_bps,
            up_speed_bps: up_bps,
            peers_live,
            peers_seen,
            eta_seconds: eta,
            force_started: is_forced,
            finished: stats.finished,
            output_folder: output_folder.to_string(),
            primary_file_path,
            speed_history,
            file_count,
            error: stats.error.clone(),
            files,
        },
        newly_resolved_primary,
    )
}

fn list_torrents_inner(include_files: bool) -> Vec<TorrentItemSnapshot> {
    let (session_opt, forced, queued, selected_map, speed_map, primary_cache, folders, default_dir) = {
        let g = ENGINE.lock().unwrap();
        (
            g.session.clone(),
            g.force_started.clone(),
            g.queued_paused.clone(),
            g.selected_files.clone(),
            g.speed_history.clone(),
            g.primary_files.clone(),
            g.output_folders.clone(),
            g.settings.output_dir.clone(),
        )
    };
    let Some(session) = session_opt else {
        return Vec::new();
    };
    let handles: Vec<(usize, Arc<librqbit::ManagedTorrent>)> =
        session.with_torrents(|iter| iter.map(|(id, h)| (id, h.clone())).collect());

    let mut new_primaries: Vec<(usize, String)> = Vec::new();
    let mut items: Vec<TorrentItemSnapshot> = handles
        .into_iter()
        .map(|(id, handle)| {
            let folder = folders
                .get(&id)
                .map(|s| s.as_str())
                .unwrap_or(default_dir.as_str());
            let (snap, resolved) = snapshot_handle_ext(
                id,
                &handle,
                &forced,
                &queued,
                &selected_map,
                &speed_map,
                Some(&primary_cache),
                folder,
                include_files,
            );
            if let Some(p) = resolved {
                new_primaries.push((id, p));
            }
            snap
        })
        .collect();

    if !new_primaries.is_empty() {
        if let Ok(mut g) = ENGINE.lock() {
            for (id, p) in new_primaries {
                g.primary_files.insert(id, p);
            }
        }
    }

    items.sort_by_key(|t| std::cmp::Reverse(t.id));
    items
}

pub fn list_torrents() -> Vec<TorrentItemSnapshot> {
    list_torrents_inner(true)
}

/// Lightweight snapshot list without per-file arrays for fast, low-overhead UI polling.
pub fn list_torrents_light() -> Vec<TorrentItemSnapshot> {
    list_torrents_inner(false)
}

/// Fetch full file list for a single torrent on demand (e.g. when opening the file picker).
pub fn get_torrent_files(id: usize) -> Result<Vec<TorrentFileEntry>, RustDropError> {
    let (session_opt, selected_set) = {
        let g = ENGINE.lock().unwrap();
        (g.session.clone(), g.selected_files.get(&id).cloned())
    };
    let session =
        session_opt.ok_or_else(|| RustDropError::Internal("محرك التورنت غير مهيأ".into()))?;
    let handle = session
        .get(TorrentIdOrHash::Id(id))
        .ok_or_else(|| RustDropError::Internal("التورنت غير موجود".into()))?;
    let stats = handle.stats();
    let mut files = Vec::new();
    let _ = handle.with_metadata(|meta| {
        if let Ok(iter) = meta.info.iter_file_details() {
            for (idx, fd) in iter.enumerate() {
                let raw_path = fd.filename.to_string().unwrap_or_else(|_| "file".to_string());
                let safe_path = sanitize_relative_path(&raw_path);
                let file_name = safe_path
                    .rsplit('/')
                    .next()
                    .unwrap_or(&safe_path)
                    .to_string();
                let dl = stats.file_progress.get(idx).copied().unwrap_or(0);
                let sel = selected_set
                    .as_ref()
                    .map(|s| s.contains(&idx))
                    .unwrap_or(true);
                files.push(TorrentFileEntry {
                    index: idx,
                    name: file_name,
                    path: safe_path,
                    size_bytes: fd.len,
                    downloaded_bytes: dl,
                    selected: sel,
                });
            }
        }
    });
    Ok(files)
}

pub async fn pause_torrent(id: usize) -> Result<(), RustDropError> {
    let session = ensure_session().await?;
    let handle = session
        .get(TorrentIdOrHash::Id(id))
        .ok_or_else(|| RustDropError::Internal("التورنت غير موجود".into()))?;
    {
        let mut g = ENGINE.lock().unwrap();
        g.force_started.remove(&id);
        g.queued_paused.remove(&id);
    }
    match tokio::time::timeout(Duration::from_secs(4), session.pause(&handle)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => {
            crate::diag::log_error("torrent", format!("pause #{id}: {e:#}"));
            Err(RustDropError::Internal(format!("فشل الإيقاف المؤقت: {e}")))
        }
        Err(_) => {
            // `handle.pause()` runs before disk persistence inside librqbit; if metadata flush
            // timed out under heavy I/O, the torrent is already paused in memory.
            crate::diag::log_error("torrent", format!("pause #{id}: persistence flush timed out"));
            Ok(())
        }
    }
}

pub async fn pause_all_torrents() -> Result<usize, RustDropError> {
    let session_opt = ENGINE.lock().unwrap().session.clone();
    let Some(session) = session_opt else {
        return Ok(0);
    };
    let handles: Vec<(usize, Arc<librqbit::ManagedTorrent>)> =
        session.with_torrents(|iter| iter.map(|(id, h)| (id, h.clone())).collect());
    let mut paused_count = 0usize;
    for (id, handle) in handles {
        if !handle.is_paused() && !handle.stats().finished {
            if matches!(
                tokio::time::timeout(Duration::from_secs(3), session.pause(&handle)).await,
                Ok(Ok(()))
            ) {
                paused_count += 1;
                let mut g = ENGINE.lock().unwrap();
                g.force_started.remove(&id);
                g.queued_paused.insert(id);
            }
        }
    }
    Ok(paused_count)
}

pub async fn resume_queued_after_wifi() -> Result<usize, RustDropError> {
    let (session_opt, cfg, queued) = {
        let g = ENGINE.lock().unwrap();
        (g.session.clone(), g.settings.clone(), g.queued_paused.clone())
    };
    let Some(session) = session_opt else {
        return Ok(0);
    };
    let mut resumed = 0usize;
    for id in queued.into_iter().take(cfg.max_active_torrents) {
        if let Some(handle) = session.get(TorrentIdOrHash::Id(id)) {
            if handle.is_paused() && !handle.stats().finished && session.unpause(&handle).await.is_ok()
            {
                ENGINE.lock().unwrap().queued_paused.remove(&id);
                resumed += 1;
            }
        }
    }
    Ok(resumed)
}

/// Gracefully flush DHT routing table, session JSON, and fastresume state before exiting,
/// strictly bounded with timeouts so hung trackers/peers or slow disk I/O can never block exit.
pub async fn shutdown_session() {
    let session_opt = {
        let mut g = ENGINE.lock().unwrap();
        g.shutting_down = true;
        save_persisted_settings(&g.settings);
        g.session.take()
    };
    if let Some(session) = session_opt {
        let handles: Vec<Arc<librqbit::ManagedTorrent>> =
            session.with_torrents(|iter| iter.map(|(_, h)| h.clone()).collect());
        let _ = tokio::time::timeout(Duration::from_millis(900), async {
            for h in handles {
                if !h.is_paused() {
                    let _ = session.pause(&h).await;
                }
            }
        })
        .await;
        let _ = tokio::time::timeout(Duration::from_millis(2500), session.stop()).await;
    }
}

pub async fn resume_torrent(id: usize, force_start: bool) -> Result<(), RustDropError> {
    let session = ensure_session().await?;
    let handle = session
        .get(TorrentIdOrHash::Id(id))
        .ok_or_else(|| RustDropError::Internal("التورنت غير موجود".into()))?;
    {
        let mut g = ENGINE.lock().unwrap();
        g.queued_paused.remove(&id);
        if force_start {
            g.force_started.insert(id);
        } else {
            g.force_started.remove(&id);
        }
    }
    match tokio::time::timeout(Duration::from_secs(4), session.unpause(&handle)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => {
            crate::diag::log_error("torrent", format!("resume #{id}: {e:#}"));
            Err(RustDropError::Internal(format!("فشل الاستئناف: {e}")))
        }
        Err(_) => {
            crate::diag::log_error("torrent", format!("resume #{id}: persistence flush timed out"));
            Ok(())
        }
    }
}

pub async fn update_torrent_files(id: usize, only_files: Vec<usize>) -> Result<(), RustDropError> {
    if only_files.is_empty() {
        return Err(RustDropError::Internal(
            "يجب تحديد ملف واحد على الأقل".into(),
        ));
    }
    let session = ensure_session().await?;
    let handle = session
        .get(TorrentIdOrHash::Id(id))
        .ok_or_else(|| RustDropError::Internal("التورنت غير موجود".into()))?;
    let set: HashSet<usize> = only_files.into_iter().collect();
    session
        .update_only_files(&handle, &set)
        .await
        .map_err(|e| {
            crate::diag::log_error("torrent", format!("update_files #{id}: {e:#}"));
            RustDropError::Internal(format!("فشل تحديث الملفات المحددة: {e}"))
        })?;
    let mut g = ENGINE.lock().unwrap();
    g.selected_files.insert(id, set);
    g.primary_files.remove(&id);
    Ok(())
}

pub async fn delete_torrent(id: usize, delete_files: bool) -> Result<(), RustDropError> {
    let session = ensure_session().await?;
    {
        let mut g = ENGINE.lock().unwrap();
        g.force_started.remove(&id);
        g.queued_paused.remove(&id);
        g.selected_files.remove(&id);
        g.output_folders.remove(&id);
        g.primary_files.remove(&id);
        g.speed_history.remove(&id);
    }
    session
        .delete(TorrentIdOrHash::Id(id), delete_files)
        .await
        .map_err(|e| {
            crate::diag::log_error("torrent", format!("delete #{id}: {e:#}"));
            RustDropError::Internal(format!("فشل حذف التورنت: {e}"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_librqbit_mib_speed_to_bytes_per_sec() {
        assert_eq!(speed_mbps_to_bps(0.0), 0);
        assert_eq!(speed_mbps_to_bps(-5.0), 0);
        assert_eq!(speed_mbps_to_bps(f64::NAN), 0);
        assert_eq!(speed_mbps_to_bps(f64::INFINITY), 0);
        assert_eq!(speed_mbps_to_bps(1.0), 1_048_576);
        assert_eq!(speed_mbps_to_bps(0.5), 524_288);
        assert_eq!(speed_mbps_to_bps(10.0), 10_485_760);
    }

    #[test]
    fn validates_magnet_uris_strictly() {
        let valid_hex = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=Ubuntu";
        assert!(validate_magnet_uri(valid_hex).is_ok());

        let valid_b32 = "magnet:?xt=urn:btih:ABCDEFGHIJKLMNOPQRSTUVWXYZ234567&dn=Linux";
        assert!(validate_magnet_uri(valid_b32).is_ok());

        assert!(validate_magnet_uri("https://example.com/file.mp4").is_err());
        assert!(validate_magnet_uri("magnet:?dn=NoHash").is_err());
        assert!(validate_magnet_uri("magnet:?xt=urn:btih:short").is_err());
        assert!(validate_magnet_uri("magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567\n").is_err());
    }

    #[test]
    fn appends_public_trackers_without_duplicates() {
        let base = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&tr=udp%3A%2F%2Ftracker.opentrackr.org%3A1337%2Fannounce";
        let boosted = append_public_trackers(base);
        assert!(boosted.contains("open.stealth.si"));
        assert!(boosted.contains("tracker.torrent.eu.org"));
        // Existing tracker must not be duplicated
        assert_eq!(boosted.to_lowercase().matches("tracker.opentrackr.org").count(), 1);
    }

    #[test]
    fn sanitizes_traversal_paths() {
        assert_eq!(sanitize_relative_path("../../etc/passwd"), "etc/passwd");
        assert_eq!(sanitize_relative_path(r"C:\Windows\System32\bad.exe"), "Windows/System32/bad.exe");
        assert_eq!(sanitize_relative_path("/movies/./clip\0.mp4"), "movies/clip.mp4");
        assert_eq!(sanitize_relative_path("../../../"), "file");
    }

    #[test]
    fn default_torrent_settings_prevent_choking_and_migrate_legacy_20() {
        let s = TorrentSettings::default();
        assert_eq!(s.upload_limit_kbps, 200);
        assert_eq!(s.settings_version, TORRENT_SETTINGS_VERSION);
        assert!(s.stop_seeding_on_complete);
        assert!(s.boost_trackers);
        assert_eq!(s.download_limit_kbps, 0);

        // Legacy untouched default (20 KB/s, no settings_version) migrates once to 200 KB/s
        let legacy_20 = r#"{"upload_limit_kbps":20,"download_limit_kbps":0,"stop_seeding_on_complete":true,"max_active_torrents":2,"output_dir":"","state_dir":""}"#;
        let mut parsed_20: TorrentSettings = serde_json::from_str(legacy_20).unwrap();
        assert_eq!(parsed_20.settings_version, 0);
        assert!(parsed_20.boost_trackers);
        assert!(migrate_legacy_settings(&mut parsed_20));
        assert_eq!(parsed_20.upload_limit_kbps, 200);
        assert_eq!(parsed_20.settings_version, TORRENT_SETTINGS_VERSION);

        // Custom limit (e.g. 0 or 15) stays untouched after migration
        let legacy_custom = r#"{"upload_limit_kbps":15,"download_limit_kbps":0,"stop_seeding_on_complete":true,"max_active_torrents":2,"output_dir":"","state_dir":""}"#;
        let mut parsed_custom: TorrentSettings = serde_json::from_str(legacy_custom).unwrap();
        assert!(migrate_legacy_settings(&mut parsed_custom));
        assert_eq!(parsed_custom.upload_limit_kbps, 15);

        // User intentionally saving 20 on v2 must NOT be overwritten
        let v2_20 = r#"{"upload_limit_kbps":20,"download_limit_kbps":0,"stop_seeding_on_complete":true,"max_active_torrents":2,"boost_trackers":true,"settings_version":2,"output_dir":"","state_dir":""}"#;
        let mut parsed_v2: TorrentSettings = serde_json::from_str(v2_20).unwrap();
        assert!(!migrate_legacy_settings(&mut parsed_v2));
        assert_eq!(parsed_v2.upload_limit_kbps, 20);
    }

    #[test]
    fn resolves_primary_completed_file_safely_inside_output_dir() {
        let tmp = std::env::temp_dir().join(format!("rustdrop_pf_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("album")).unwrap();
        let file_ok = tmp.join("album/video.mp4");
        std::fs::write(&file_ok, b"12345678").unwrap();

        let entries = vec![TorrentFileEntry {
            index: 0,
            name: "video.mp4".into(),
            path: "video.mp4".into(),
            size_bytes: 8,
            downloaded_bytes: 8,
            selected: true,
        }, TorrentFileEntry {
            index: 1,
            name: "evil.txt".into(),
            path: "../../etc/passwd".into(),
            size_bytes: 9999,
            downloaded_bytes: 9999,
            selected: true,
        }];
        let found = resolve_primary_completed_file(tmp.to_str().unwrap(), &entries, "album");
        assert!(found.unwrap().ends_with("album/video.mp4"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn initializes_session_with_explicit_dht_path() {
        let tmp = std::env::temp_dir().join(format!("rustdrop_tr_test_{}", std::process::id()));
        let out_dir = tmp.join("downloads");
        let state_dir = tmp.join("state");
        let _ = std::fs::remove_dir_all(&tmp);

        let rt = tokio::runtime::Runtime::new().unwrap();
        let res = rt.block_on(init_session(TorrentSettings {
            output_dir: out_dir.to_string_lossy().to_string(),
            state_dir: state_dir.to_string_lossy().to_string(),
            ..Default::default()
        }));
        assert!(res.is_ok(), "init_session failed: {:?}", res.err());
        assert!(state_dir.join("torrent_settings.json").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
