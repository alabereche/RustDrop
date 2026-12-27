use crate::error::RustDropError;
use librqbit::api::TorrentIdOrHash;
use librqbit::limits::LimitsConfig;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, Session, SessionOptions,
    SessionPersistenceConfig, TorrentStatsState,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentSettings {
    /// Upload speed limit in KB/s (0 = unlimited; default = 20 KB/s Smart Low-Upload).
    pub upload_limit_kbps: u32,
    /// Download speed limit in KB/s (0 = unlimited).
    pub download_limit_kbps: u32,
    /// Automatically pause seeding (0 KB/s upload) as soon as download hits 100%.
    pub stop_seeding_on_complete: bool,
    /// Maximum concurrent non-forced active torrents.
    pub max_active_torrents: usize,
    /// Default output directory for torrent files.
    pub output_dir: String,
    /// Persistence state directory (session.json / fastresume).
    pub state_dir: String,
}

impl Default for TorrentSettings {
    fn default() -> Self {
        Self {
            upload_limit_kbps: 20,
            download_limit_kbps: 0,
            stop_seeding_on_complete: true,
            max_active_torrents: 2,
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
    monitor_started: bool,
}

static ENGINE: Lazy<Mutex<TorrentEngineState>> = Lazy::new(|| {
    Mutex::new(TorrentEngineState {
        session: None,
        settings: TorrentSettings::default(),
        force_started: HashSet::new(),
        queued_paused: HashSet::new(),
        selected_files: HashMap::new(),
        output_folders: HashMap::new(),
        monitor_started: false,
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

/// Initialize the shared pure-Rust BitTorrent session cleanly (NO HTTP server / API ports opened).
pub async fn init_session(mut cfg: TorrentSettings) -> Result<TorrentSettings, RustDropError> {
    if cfg.output_dir.trim().is_empty() || cfg.state_dir.trim().is_empty() {
        return Err(RustDropError::Internal(
            "مسارات التورنت غير مهيأة".into(),
        ));
    }
    cfg.max_active_torrents = cfg.max_active_torrents.clamp(1, 20);

    // Preserve user's saved torrent rate limits if already stored on disk
    if let Some(mut saved) = load_persisted_settings(&cfg.state_dir) {
        if !cfg.output_dir.is_empty() {
            saved.output_dir = cfg.output_dir.clone();
        }
        saved.state_dir = cfg.state_dir.clone();
        saved.max_active_torrents = saved.max_active_torrents.clamp(1, 20);
        cfg = saved;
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
    let opts = SessionOptions {
        fastresume: true,
        dht_config: Some(librqbit::dht::PersistentDhtConfig {
            config_filename: Some(dht_file),
            dump_interval: None,
        }),
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(state_dir),
        }),
        ratelimits: make_limits(cfg.upload_limit_kbps, cfg.download_limit_kbps),
        ..Default::default()
    };

    let session = Session::new_with_opts(out_dir, opts)
        .await
        .map_err(|e| RustDropError::Internal(format!("فشل تهيئة محرك التورنت: {e:#}")))?;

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
    g.settings = new_cfg.clone();
    save_persisted_settings(&new_cfg);
    new_cfg
}

/// Smart background monitor enforcing:
/// 1) Auto-stop seeding (`pause`) at 100% when `stop_seeding_on_complete == true` (0 KB/s upload!)
/// 2) Active torrent queue count (`max_active_torrents`), always respecting `force_started`.
async fn run_smart_monitor() {
    loop {
        tokio::time::sleep(Duration::from_millis(1200)).await;
        let (session_opt, cfg, forced, queued) = {
            let g = ENGINE.lock().unwrap();
            (
                g.session.clone(),
                g.settings.clone(),
                g.force_started.clone(),
                g.queued_paused.clone(),
            )
        };
        let Some(session) = session_opt else {
            continue;
        };

        let all_handles: Vec<(usize, Arc<librqbit::ManagedTorrent>)> =
            session.with_torrents(|iter| iter.map(|(id, h)| (id, h.clone())).collect());

        let mut to_pause: Vec<Arc<librqbit::ManagedTorrent>> = Vec::new();
        let mut to_unpause_from_queue: Vec<usize> = Vec::new();
        let mut active_non_forced = 0usize;

        for (id, handle) in all_handles {
            let stats = handle.stats();
            let is_paused = handle.is_paused();
            let is_forced = forced.contains(&id);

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
        Ok((AddTorrent::from_url(valid), "magnet"))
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
        folder,
    ))
}

fn snapshot_handle(
    id: usize,
    handle: &Arc<librqbit::ManagedTorrent>,
    forced: &HashSet<usize>,
    queued: &HashSet<usize>,
    selected_map: &HashMap<usize, HashSet<usize>>,
    output_folder: &str,
) -> TorrentItemSnapshot {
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
        let down = (live.download_speed.mbps * 125_000.0).max(0.0) as u64;
        let up = (live.upload_speed.mbps * 125_000.0).max(0.0) as u64;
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

    let mut files = Vec::new();
    let selected_set = selected_map.get(&id);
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
        error: stats.error.clone(),
        files,
    }
}

pub fn list_torrents() -> Vec<TorrentItemSnapshot> {
    let (session_opt, forced, queued, selected_map, folders, default_dir) = {
        let g = ENGINE.lock().unwrap();
        (
            g.session.clone(),
            g.force_started.clone(),
            g.queued_paused.clone(),
            g.selected_files.clone(),
            g.output_folders.clone(),
            g.settings.output_dir.clone(),
        )
    };
    let Some(session) = session_opt else {
        return Vec::new();
    };
    let handles: Vec<(usize, Arc<librqbit::ManagedTorrent>)> =
        session.with_torrents(|iter| iter.map(|(id, h)| (id, h.clone())).collect());
    let mut items: Vec<TorrentItemSnapshot> = handles
        .into_iter()
        .map(|(id, handle)| {
            let folder = folders
                .get(&id)
                .map(|s| s.as_str())
                .unwrap_or(default_dir.as_str());
            snapshot_handle(id, &handle, &forced, &queued, &selected_map, folder)
        })
        .collect();
    items.sort_by_key(|t| std::cmp::Reverse(t.id));
    items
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
    session
        .pause(&handle)
        .await
        .map_err(|e| RustDropError::Internal(format!("فشل الإيقاف المؤقت: {e}")))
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
    session
        .unpause(&handle)
        .await
        .map_err(|e| RustDropError::Internal(format!("فشل الاستئناف: {e}")))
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
        .map_err(|e| RustDropError::Internal(format!("فشل تحديث الملفات المحددة: {e}")))?;
    ENGINE.lock().unwrap().selected_files.insert(id, set);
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
    }
    session
        .delete(TorrentIdOrHash::Id(id), delete_files)
        .await
        .map_err(|e| RustDropError::Internal(format!("فشل حذف التورنت: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn sanitizes_traversal_paths() {
        assert_eq!(sanitize_relative_path("../../etc/passwd"), "etc/passwd");
        assert_eq!(sanitize_relative_path(r"C:\Windows\System32\bad.exe"), "Windows/System32/bad.exe");
        assert_eq!(sanitize_relative_path("/movies/./clip\0.mp4"), "movies/clip.mp4");
        assert_eq!(sanitize_relative_path("../../../"), "file");
    }

    #[test]
    fn default_torrent_settings_use_smart_low_upload() {
        let s = TorrentSettings::default();
        assert_eq!(s.upload_limit_kbps, 20);
        assert!(s.stop_seeding_on_complete);
        assert_eq!(s.download_limit_kbps, 0);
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
