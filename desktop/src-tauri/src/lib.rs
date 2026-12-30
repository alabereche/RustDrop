mod converter;
mod ffmpeg_installer;

use once_cell::sync::Lazy;
use rustdrop_core::models::{DownloadRequest, FormatOption, ResolveOptions};
use rustdrop_core::url_parser::sanitize_filename;
use rustdrop_core::{
    convert_audio_json, download_caption_json, download_thumbnail_json, downloader,
    engine_version, refresh_remote_config_json, remote_config, resolve_url_json,
    start_download_json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn default_language() -> String {
    "en".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopSettings {
    pub download_dir: String,
    pub default_quality: String,
    pub concurrency: usize,
    pub auto_paste: bool,
    pub embed_cover_art: bool,
    pub theme: String, // "system" | "dark" | "light"
    #[serde(default = "default_language")]
    pub language: String, // "ar" | "en"
    pub preferred_client: Option<String>,
    pub cookies: Option<String>,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            download_dir: default_downloads_dir(),
            default_quality: "1080".to_string(),
            concurrency: 4,
            auto_paste: true,
            embed_cover_art: true,
            theme: "system".to_string(),
            language: default_language(),
            preferred_client: None,
            cookies: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopTask {
    pub task_id: String,
    pub title: String,
    pub author: String,
    pub platform: String,
    pub thumbnail_url: String,
    pub source_url: String,
    pub video_id: String,
    pub format_label: String,
    pub ext: String,
    pub is_audio: bool,
    pub status: String, // "downloading" | "processing" | "completed" | "paused" | "cancelled" | "failed"
    pub phase: String,  // "video" | "audio" | "hls" | "muxing" | "converting" | "trimming" | "done"
    pub phase_label: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub progress: f32,
    pub speed_bps: u64,
    pub eta_seconds: u64,
    pub output_path: Option<String>,
    pub audio_path: Option<String>,
    pub note: Option<String>,
    pub error: Option<String>,
    pub created_at: u64,
    #[serde(default)]
    pub output_dir: String,
    #[serde(default)]
    pub base_file_name: String,
    #[serde(default)]
    pub format: Option<FormatOption>,
    #[serde(default)]
    pub trim_start: Option<String>,
    #[serde(default)]
    pub trim_end: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StartDownloadPayload {
    pub source_url: String,
    pub video_id: String,
    pub title: String,
    pub author: String,
    pub platform: String,
    pub thumbnail_url: String,
    pub best_thumbnail_url: Option<String>,
    pub format: FormatOption,
    pub trim_start: Option<String>,
    pub trim_end: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DesktopInfo {
    pub engine_version: String,
    pub app_version: String,
    pub config_label: String,
    pub ffmpeg_available: bool,
    pub ffmpeg_managed: bool,
    pub ffmpeg_version: String,
    pub default_download_dir: String,
    pub os_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FfmpegStatus {
    pub available: bool,
    pub managed: bool,
    pub version: String,
    pub path: Option<String>,
}

static TASKS: Lazy<Mutex<HashMap<String, DesktopTask>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static APP_DATA_DIR: Lazy<Mutex<Option<PathBuf>>> = Lazy::new(|| Mutex::new(None));

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn default_downloads_dir() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let p = PathBuf::from(profile).join("Downloads").join("RustDrop");
            return p.to_string_lossy().to_string();
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(home) = std::env::var("HOME") {
            let p = PathBuf::from(home).join("Downloads").join("RustDrop");
            return p.to_string_lossy().to_string();
        }
    }
    "RustDrop".to_string()
}

fn data_dir_path() -> PathBuf {
    APP_DATA_DIR
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_else(|| PathBuf::from(".rustdrop"))
}

fn settings_path() -> PathBuf {
    data_dir_path().join("settings.json")
}

fn history_path() -> PathBuf {
    data_dir_path().join("history.json")
}

fn clients_cache_path() -> PathBuf {
    data_dir_path().join("clients.json")
}

fn load_settings_internal() -> DesktopSettings {
    let p = settings_path();
    if let Ok(raw) = std::fs::read_to_string(&p) {
        if let Ok(mut s) = serde_json::from_str::<DesktopSettings>(&raw) {
            if s.download_dir.trim().is_empty() {
                s.download_dir = default_downloads_dir();
            }
            s.concurrency = s.concurrency.clamp(1, 8);
            return s;
        }
    }
    DesktopSettings::default()
}

fn save_settings_internal(s: &DesktopSettings) -> Result<(), String> {
    let dir = data_dir_path();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    std::fs::write(settings_path(), json).map_err(|e| e.to_string())
}

fn load_history_internal() {
    if let Ok(raw) = std::fs::read_to_string(history_path()) {
        if let Ok(mut list) = serde_json::from_str::<Vec<DesktopTask>>(&raw) {
            if let Ok(mut guard) = TASKS.lock() {
                for mut item in list.drain(..) {
                    if item.status == "downloading" || item.status == "processing" {
                        item.status = "paused".to_string();
                        item.phase_label = "متوقف مؤقتاً".to_string();
                        item.speed_bps = 0;
                        item.eta_seconds = 0;
                    }
                    guard.insert(item.task_id.clone(), item);
                }
            }
        }
    }
}

fn persist_history_internal() {
    let snapshot: Vec<DesktopTask> = match TASKS.lock() {
        Ok(guard) => {
            let mut items: Vec<DesktopTask> = guard.values().cloned().collect();
            items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            items.truncate(150);
            items
        }
        Err(_) => return,
    };
    let dir = data_dir_path();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(&snapshot) {
        let _ = std::fs::write(history_path(), json);
    }
}

static FFMPEG_CACHE: Lazy<Mutex<Option<(std::time::Instant, Option<String>)>>> =
    Lazy::new(|| Mutex::new(None));

fn invalidate_ffmpeg_cache() {
    if let Ok(mut g) = FFMPEG_CACHE.lock() {
        *g = None;
    }
}

fn find_ffmpeg_in_path(exe_name: &str) -> Option<String> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    None
}

fn resolve_ffmpeg_path() -> Option<String> {
    // Fast cache hit (avoids redundant disk/PATH walks when opening radial wheel repeatedly)
    if let Ok(g) = FFMPEG_CACHE.lock() {
        if let Some((at, ref val)) = *g {
            if at.elapsed() < Duration::from_secs(30) {
                return val.clone();
            }
        }
    }

    let exe_name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };

    // 1) Check managed one-click install inside app_data_dir/bin/
    let managed = ffmpeg_installer::managed_ffmpeg_path(&data_dir_path());
    let found = if managed.is_file() {
        Some(managed.to_string_lossy().to_string())
    } else if let Ok(cur) = std::env::current_exe() {
        // 2) Check next to our own executable (portable FFmpeg support)
        let side = cur.parent().map(|p| p.join(exe_name)).filter(|c| c.is_file());
        if let Some(c) = side {
            Some(c.to_string_lossy().to_string())
        } else {
            // 3) Check system PATH directly (zero process spawn — instant!)
            find_ffmpeg_in_path(exe_name)
        }
    } else {
        find_ffmpeg_in_path(exe_name)
    };

    if let Ok(mut g) = FFMPEG_CACHE.lock() {
        *g = Some((std::time::Instant::now(), found.clone()));
    }
    found
}

fn probe_ffmpeg() -> FfmpegStatus {
    invalidate_ffmpeg_cache();
    let managed_path = ffmpeg_installer::managed_ffmpeg_path(&data_dir_path());
    let is_managed = managed_path.is_file();
    if let Some(path) = resolve_ffmpeg_path() {
        let mut cmd = Command::new(&path);
        cmd.arg("-version");
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let version = cmd
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().next().map(|l| l.trim().to_string()))
            .unwrap_or_else(|| "FFmpeg متوفر".to_string());
        FfmpegStatus {
            available: true,
            managed: is_managed,
            version,
            path: Some(path),
        }
    } else {
        FfmpegStatus {
            available: false,
            managed: false,
            version: "غير مثبت".to_string(),
            path: None,
        }
    }
}

fn run_ffmpeg(args: &[String]) -> Result<(), String> {
    let bin = resolve_ffmpeg_path().ok_or_else(|| "FFmpeg غير مثبت".to_string())?;
    let mut cmd = Command::new(bin);
    cmd.args(args);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd.output().map_err(|e| format!("فشل تشغيل FFmpeg: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let last = stderr.lines().last().unwrap_or("خطأ غير معروف في FFmpeg");
        return Err(last.to_string());
    }
    Ok(())
}

fn unique_output_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let clean_stem = sanitize_filename(stem);
    let candidate = dir.join(format!("{clean_stem}.{ext}"));
    if !candidate.exists() {
        return candidate;
    }
    for idx in 1..999 {
        let p = dir.join(format!("{clean_stem} ({idx}).{ext}"));
        if !p.exists() {
            return p;
        }
    }
    dir.join(format!("{clean_stem}_{}.{}", now_epoch_ms(), ext))
}

fn normalize_timestamp(input: Option<&String>) -> Option<String> {
    let s = input?.trim();
    if s.is_empty() {
        return None;
    }
    // Accept SS, MM:SS, HH:MM:SS
    if s.chars().all(|c| c.is_ascii_digit() || c == ':') {
        Some(s.to_string())
    } else {
        None
    }
}

fn phase_label_ar(phase: &str, status: &str) -> String {
    match status {
        "completed" => "مكتمل".to_string(),
        "paused" => "متوقف مؤقتاً".to_string(),
        "cancelled" => "ملغى".to_string(),
        "failed" => "فشل التحميل".to_string(),
        _ => match phase {
            "hls" => "بث HLS".to_string(),
            "audio" => "تحميل الصوت".to_string(),
            "muxing" => "دمج الفيديو والصوت...".to_string(),
            "converting" => "تحويل الصوت مع الغلاف...".to_string(),
            "trimming" => "قص المقطع...".to_string(),
            _ => "تحميل الفيديو".to_string(),
        },
    }
}

fn spawn_task_monitor(
    task_id: String,
    req_format: FormatOption,
    title: String,
    author: String,
    thumb_url: String,
    output_dir: String,
    base_name: String,
    trim_start: Option<String>,
    trim_end: Option<String>,
    embed_cover_art: bool,
) {
    let rt = rustdrop_core::runtime();
    let tid = Arc::new(task_id);
    rt.spawn(async move {
        let mut last_persist = std::time::Instant::now();
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let snap = match downloader::get_snapshot(&tid) {
                Some(s) => s,
                None => break,
            };

            match snap.status.as_str() {
                "downloading" => {
                    if let Ok(mut guard) = TASKS.lock() {
                        if let Some(t) = guard.get_mut(tid.as_str()) {
                            t.status = "downloading".to_string();
                            t.phase = snap.phase.clone();
                            t.phase_label = phase_label_ar(&snap.phase, "downloading");
                            t.downloaded_bytes = snap.downloaded_bytes;
                            t.total_bytes = snap.total_bytes;
                            t.progress = snap.progress;
                            t.speed_bps = snap.speed_bps;
                            t.eta_seconds = snap.eta_seconds;
                            if snap.video_path.is_some() {
                                t.output_path = snap.video_path.clone();
                            }
                            if snap.audio_path.is_some() {
                                t.audio_path = snap.audio_path.clone();
                            }
                        }
                    }
                    if last_persist.elapsed() > Duration::from_secs(5) {
                        persist_history_internal();
                        last_persist = std::time::Instant::now();
                    }
                }
                "paused" | "cancelled" | "failed" => {
                    if let Ok(mut guard) = TASKS.lock() {
                        if let Some(t) = guard.get_mut(tid.as_str()) {
                            t.status = snap.status.clone();
                            t.phase = snap.phase.clone();
                            t.phase_label = phase_label_ar(&snap.phase, &snap.status);
                            t.downloaded_bytes = snap.downloaded_bytes;
                            t.total_bytes = snap.total_bytes;
                            t.progress = snap.progress;
                            t.speed_bps = 0;
                            t.eta_seconds = 0;
                            t.error = snap.error.clone();
                        }
                    }
                    persist_history_internal();
                    break;
                }
                "ready_to_mux" | "completed" => {
                    let mut final_video = snap.video_path.clone();
                    let mut audio_path = snap.audio_path.clone();
                    let mut note: Option<String> = None;
                    let final_error: Option<String> = None;

                    let out_dir = PathBuf::from(&output_dir);
                    let _ = std::fs::create_dir_all(&out_dir);

                    // 1) Adaptive Video + Audio Muxing (FFmpeg lossless copy if available)
                    if snap.status == "ready_to_mux" {
                        if let (Some(vp), Some(ap)) = (final_video.clone(), audio_path.clone()) {
                            if let Ok(mut guard) = TASKS.lock() {
                                if let Some(t) = guard.get_mut(tid.as_str()) {
                                    t.status = "processing".to_string();
                                    t.phase = "muxing".to_string();
                                    t.phase_label = phase_label_ar("muxing", "processing");
                                    t.speed_bps = 0;
                                    t.eta_seconds = 0;
                                    t.progress = 0.96;
                                }
                            }
                            let target = unique_output_path(&out_dir, &base_name, "mp4");
                            let args = vec![
                                "-y".to_string(),
                                "-i".to_string(),
                                vp.clone(),
                                "-i".to_string(),
                                ap.clone(),
                                "-c".to_string(),
                                "copy".to_string(),
                                "-movflags".to_string(),
                                "+faststart".to_string(),
                                target.to_string_lossy().to_string(),
                            ];
                            let mux_res = tokio::task::spawn_blocking(move || run_ffmpeg(&args))
                                .await
                                .unwrap_or_else(|e| Err(e.to_string()));
                            match mux_res {
                                Ok(()) => {
                                    let _ = std::fs::remove_file(&vp);
                                    let _ = std::fs::remove_file(&ap);
                                    final_video = Some(target.to_string_lossy().to_string());
                                    audio_path = None;
                                }
                                Err(_) => {
                                    // Graceful fallback: keep downloaded video + audio files
                                    note = Some(
                                        "تم حفظ الفيديو والصوت كملفين منفصلين. ثبّت FFmpeg للدمج التلقائي داخل ملف MP4 واحد."
                                            .to_string(),
                                    );
                                }
                            }
                        }
                    }

                    // 2) Pure-Rust Audio Transcode (MP3 with ID3v2.3 + cover art, OGG Opus, WAV)
                    if let Some(target_fmt) = req_format.transcode_to.clone() {
                        if let Some(src_path) = final_video.clone() {
                            if let Ok(mut guard) = TASKS.lock() {
                                if let Some(t) = guard.get_mut(tid.as_str()) {
                                    t.status = "processing".to_string();
                                    t.phase = "converting".to_string();
                                    t.phase_label = format!("تحويل إلى {}...", target_fmt.to_uppercase());
                                    t.speed_bps = 0;
                                    t.eta_seconds = 0;
                                    t.progress = 0.94;
                                }
                            }
                            let target = unique_output_path(&out_dir, &base_name, &target_fmt);
                            let target_str = target.to_string_lossy().to_string();
                            let br = req_format.target_bitrate.unwrap_or(192);
                            let cover = if embed_cover_art {
                                thumb_url.clone()
                            } else {
                                String::new()
                            };
                            let title_c = title.clone();
                            let author_c = author.clone();
                            let src_c = src_path.clone();
                            let conv_raw = tokio::task::spawn_blocking(move || {
                                convert_audio_json(
                                    &src_c,
                                    &target_str,
                                    &target_fmt,
                                    br,
                                    &title_c,
                                    &author_c,
                                    &cover,
                                )
                            })
                            .await
                            .unwrap_or_else(|e| format!(r#"{{"ok":false,"error":"{e}"}}"#));

                            let parsed: Value = serde_json::from_str(&conv_raw).unwrap_or(Value::Null);
                            if parsed.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                                if src_path != target.to_string_lossy() {
                                    let _ = std::fs::remove_file(&src_path);
                                }
                                final_video = Some(target.to_string_lossy().to_string());
                            } else {
                                let err_msg = parsed
                                    .get("error")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("تعذّر التحويل، تم الاحتفاظ بالملف الأصلي");
                                note = Some(format!("تم حفظ الملف الأصلي ({err_msg})"));
                            }
                        }
                    }

                    // 3) Optional Clip Trimming via FFmpeg (-c copy)
                    let t_start = normalize_timestamp(trim_start.as_ref());
                    let t_end = normalize_timestamp(trim_end.as_ref());
                    if (t_start.is_some() || t_end.is_some()) && final_video.is_some() {
                        let src_path = final_video.clone().unwrap();
                        if resolve_ffmpeg_path().is_some() {
                            if let Ok(mut guard) = TASKS.lock() {
                                if let Some(t) = guard.get_mut(tid.as_str()) {
                                    t.status = "processing".to_string();
                                    t.phase = "trimming".to_string();
                                    t.phase_label = phase_label_ar("trimming", "processing");
                                    t.progress = 0.98;
                                }
                            }
                            let ext = Path::new(&src_path)
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("mp4");
                            let trimmed = unique_output_path(&out_dir, &format!("{base_name}_clip"), ext);
                            let mut args = vec!["-y".to_string()];
                            if let Some(s) = &t_start {
                                args.push("-ss".to_string());
                                args.push(s.clone());
                            }
                            if let Some(e) = &t_end {
                                args.push("-to".to_string());
                                args.push(e.clone());
                            }
                            args.push("-i".to_string());
                            args.push(src_path.clone());
                            args.push("-c".to_string());
                            args.push("copy".to_string());
                            args.push(trimmed.to_string_lossy().to_string());
                            let trim_res = tokio::task::spawn_blocking(move || run_ffmpeg(&args))
                                .await
                                .unwrap_or_else(|e| Err(e.to_string()));
                            match trim_res {
                                Ok(()) => {
                                    let _ = std::fs::remove_file(&src_path);
                                    final_video = Some(trimmed.to_string_lossy().to_string());
                                }
                                Err(e) => {
                                    note = Some(format!("تعذّر قص المقطع ({e})، تم حفظ الملف كاملاً"));
                                }
                            }
                        } else {
                            note = Some("ميزة قص المقطع تتطلب وجود FFmpeg؛ تم حفظ الملف كاملاً.".to_string());
                        }
                    }

                    // Finalize task
                    if let Ok(mut guard) = TASKS.lock() {
                        if let Some(t) = guard.get_mut(tid.as_str()) {
                            if let Some(fp) = &final_video {
                                if let Ok(meta) = std::fs::metadata(fp) {
                                    t.total_bytes = meta.len();
                                    t.downloaded_bytes = meta.len();
                                }
                                if let Some(ext) = Path::new(fp).extension().and_then(|e| e.to_str()) {
                                    t.ext = ext.to_lowercase();
                                }
                            }
                            t.status = if final_error.is_some() {
                                "failed".to_string()
                            } else {
                                "completed".to_string()
                            };
                            t.phase = "done".to_string();
                            t.phase_label = phase_label_ar("done", &t.status);
                            t.progress = 1.0;
                            t.speed_bps = 0;
                            t.eta_seconds = 0;
                            t.output_path = final_video;
                            t.audio_path = audio_path;
                            t.note = note;
                            t.error = final_error;
                        }
                    }
                    persist_history_internal();
                    break;
                }
                _ => {}
            }
        }
    });
}

#[tauri::command]
fn get_desktop_info() -> DesktopInfo {
    let ff = probe_ffmpeg();
    DesktopInfo {
        engine_version: engine_version().to_string(),
        app_version: "1.5.8".to_string(),
        config_label: remote_config::current_config_label(),
        ffmpeg_available: ff.available,
        ffmpeg_managed: ff.managed,
        ffmpeg_version: ff.version,
        default_download_dir: default_downloads_dir(),
        os_name: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
fn check_ffmpeg() -> FfmpegStatus {
    probe_ffmpeg()
}

#[tauri::command]
fn load_settings() -> DesktopSettings {
    load_settings_internal()
}

#[tauri::command]
fn save_settings(settings: DesktopSettings) -> Result<DesktopSettings, String> {
    let mut clean = settings;
    if clean.download_dir.trim().is_empty() {
        clean.download_dir = default_downloads_dir();
    }
    clean.language = if clean.language.eq_ignore_ascii_case("en") {
        "en".to_string()
    } else {
        "ar".to_string()
    };
    clean.concurrency = clean.concurrency.clamp(1, 8);
    let _ = std::fs::create_dir_all(&clean.download_dir);
    save_settings_internal(&clean)?;
    Ok(clean)
}

#[tauri::command]
async fn resolve_url(url: String, preferred_client: Option<String>, cookies: Option<String>) -> Result<String, String> {
    let settings = load_settings_internal();
    let opts = ResolveOptions {
        cookies: cookies.or(settings.cookies).filter(|s| !s.trim().is_empty()),
        hl: if settings.language == "ar" { "ar".to_string() } else { "en".to_string() },
        gl: "DZ".to_string(),
        preferred_client: preferred_client
            .or(settings.preferred_client)
            .filter(|s| !s.trim().is_empty() && s != "auto"),
    };
    let opts_json = serde_json::to_string(&opts).unwrap_or_default();
    tokio::task::spawn_blocking(move || resolve_url_json(&url, &opts_json))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn start_download(payload: StartDownloadPayload) -> Result<DesktopTask, String> {
    let settings = load_settings_internal();
    let out_dir = PathBuf::from(&settings.download_dir);
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("تعذّر إنشاء مجلد التحميل: {e}"))?;

    let task_id = format!("rd_{}", now_epoch_ms());
    let base_name = sanitize_filename(&payload.title);
    let base_name = if base_name.is_empty() {
        format!("rustdrop_{}", payload.video_id)
    } else {
        base_name
    };

    let display_ext = payload
        .format
        .transcode_to
        .clone()
        .unwrap_or_else(|| payload.format.ext.clone());

    let req = DownloadRequest {
        task_id: task_id.clone(),
        source_url: payload.source_url.clone(),
        video_id: payload.video_id.clone(),
        output_dir: out_dir.to_string_lossy().to_string(),
        file_name: base_name.clone(),
        format: payload.format.clone(),
        concurrency: settings.concurrency.clamp(1, 8),
        cookies: settings.cookies.clone().filter(|s| !s.trim().is_empty()),
        hl: Some("ar".to_string()),
        gl: Some("DZ".to_string()),
    };

    let req_json = serde_json::to_string(&req).map_err(|e| e.to_string())?;
    let resp_raw = start_download_json(&req_json);
    let resp: Value = serde_json::from_str(&resp_raw).unwrap_or(Value::Null);
    if resp.get("ok").and_then(|v| v.as_bool()) != Some(true) {
        return Err(resp
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("فشل بدء التحميل")
            .to_string());
    }

    let task = DesktopTask {
        task_id: task_id.clone(),
        title: payload.title.clone(),
        author: payload.author.clone(),
        platform: payload.platform.clone(),
        thumbnail_url: payload.thumbnail_url.clone(),
        source_url: payload.source_url.clone(),
        video_id: payload.video_id.clone(),
        format_label: payload.format.label.clone(),
        ext: display_ext,
        is_audio: payload.format.is_audio_only,
        status: "downloading".to_string(),
        phase: if payload.format.protocol == "hls" {
            "hls".to_string()
        } else if payload.format.is_audio_only {
            "audio".to_string()
        } else {
            "video".to_string()
        },
        phase_label: phase_label_ar(
            if payload.format.is_audio_only {
                "audio"
            } else {
                "video"
            },
            "downloading",
        ),
        downloaded_bytes: 0,
        total_bytes: payload.format.total_size,
        progress: 0.0,
        speed_bps: 0,
        eta_seconds: 0,
        output_path: None,
        audio_path: None,
        note: None,
        error: None,
        created_at: now_epoch_ms(),
        output_dir: out_dir.to_string_lossy().to_string(),
        base_file_name: base_name.clone(),
        format: Some(payload.format.clone()),
        trim_start: payload.trim_start.clone(),
        trim_end: payload.trim_end.clone(),
    };

    if let Ok(mut guard) = TASKS.lock() {
        guard.insert(task_id.clone(), task.clone());
    }
    persist_history_internal();

    let best_thumb = payload
        .best_thumbnail_url
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| payload.thumbnail_url.clone());

    spawn_task_monitor(
        task_id,
        payload.format,
        payload.title,
        payload.author,
        best_thumb,
        out_dir.to_string_lossy().to_string(),
        base_name,
        payload.trim_start,
        payload.trim_end,
        settings.embed_cover_art,
    );

    Ok(task)
}

#[tauri::command]
async fn get_tasks() -> Vec<DesktopTask> {
    tokio::task::spawn_blocking(|| {
        let mut items: Vec<DesktopTask> = TASKS
            .lock()
            .map(|g| g.values().cloned().collect())
            .unwrap_or_default();
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        items
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
fn pause_task(task_id: String) {
    downloader::pause_task(&task_id);
    if let Ok(mut guard) = TASKS.lock() {
        if let Some(t) = guard.get_mut(&task_id) {
            if t.status == "downloading" {
                t.status = "paused".to_string();
                t.phase_label = "متوقف مؤقتاً".to_string();
                t.speed_bps = 0;
                t.eta_seconds = 0;
            }
        }
    }
    persist_history_internal();
}

#[tauri::command]
fn resume_task(task_id: String) -> Result<DesktopTask, String> {
    let existing = TASKS
        .lock()
        .ok()
        .and_then(|g| g.get(&task_id).cloned())
        .ok_or_else(|| "المهمة غير موجودة".to_string())?;
    let fmt = existing
        .format
        .clone()
        .ok_or_else(|| "تعذّر استئناف هذه المهمة".to_string())?;
    let settings = load_settings_internal();
    let out_dir = if existing.output_dir.is_empty() {
        settings.download_dir.clone()
    } else {
        existing.output_dir.clone()
    };
    let base_name = if existing.base_file_name.is_empty() {
        sanitize_filename(&existing.title)
    } else {
        existing.base_file_name.clone()
    };

    let req = DownloadRequest {
        task_id: task_id.clone(),
        source_url: existing.source_url.clone(),
        video_id: existing.video_id.clone(),
        output_dir: out_dir.clone(),
        file_name: base_name.clone(),
        format: fmt.clone(),
        concurrency: settings.concurrency.clamp(1, 8),
        cookies: settings.cookies.clone().filter(|s| !s.trim().is_empty()),
        hl: Some("ar".to_string()),
        gl: Some("DZ".to_string()),
    };

    let req_json = serde_json::to_string(&req).map_err(|e| e.to_string())?;
    let _ = start_download_json(&req_json);

    let updated = if let Ok(mut guard) = TASKS.lock() {
        if let Some(t) = guard.get_mut(&task_id) {
            t.status = "downloading".to_string();
            t.error = None;
            t.phase_label = "جاري الاستئناف...".to_string();
            t.clone()
        } else {
            existing.clone()
        }
    } else {
        existing.clone()
    };

    spawn_task_monitor(
        task_id,
        fmt,
        existing.title,
        existing.author,
        existing.thumbnail_url,
        out_dir,
        base_name,
        existing.trim_start,
        existing.trim_end,
        settings.embed_cover_art,
    );

    Ok(updated)
}

#[tauri::command]
fn cancel_task(task_id: String) {
    downloader::cancel_task(&task_id);
    if let Ok(mut guard) = TASKS.lock() {
        if let Some(t) = guard.get_mut(&task_id) {
            t.status = "cancelled".to_string();
            t.phase_label = "ملغى".to_string();
            t.speed_bps = 0;
            t.eta_seconds = 0;
        }
    }
    persist_history_internal();
}

#[tauri::command]
fn remove_task(task_id: String) {
    downloader::cancel_task(&task_id);
    downloader::remove_task(&task_id);
    if let Ok(mut guard) = TASKS.lock() {
        guard.remove(&task_id);
    }
    persist_history_internal();
}

#[tauri::command]
fn clear_completed_tasks() {
    if let Ok(mut guard) = TASKS.lock() {
        guard.retain(|_, v| v.status != "completed" && v.status != "cancelled");
    }
    persist_history_internal();
}

#[tauri::command]
async fn download_caption(url: String, format: String, title: String, lang: String) -> Result<String, String> {
    let settings = load_settings_internal();
    let dir = PathBuf::from(&settings.download_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem = format!("{}_{}", sanitize_filename(&title), sanitize_filename(&lang));
    let out_path = unique_output_path(&dir, &stem, &format);
    let out_str = out_path.to_string_lossy().to_string();
    let raw = tokio::task::spawn_blocking(move || download_caption_json(&url, &format, &out_str))
        .await
        .map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
        Ok(v.get("data").and_then(|x| x.as_str()).unwrap_or("").to_string())
    } else {
        Err(v.get("error").and_then(|x| x.as_str()).unwrap_or("فشل تحميل الترجمة").to_string())
    }
}

#[tauri::command]
async fn download_thumbnail(url: String, title: String) -> Result<String, String> {
    let settings = load_settings_internal();
    let dir = PathBuf::from(&settings.download_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let out_path = unique_output_path(&dir, &format!("{title}_cover"), "jpg");
    let out_str = out_path.to_string_lossy().to_string();
    let raw = tokio::task::spawn_blocking(move || download_thumbnail_json(&url, &out_str))
        .await
        .map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
        Ok(v.get("data").and_then(|x| x.as_str()).unwrap_or("").to_string())
    } else {
        Err(v.get("error").and_then(|x| x.as_str()).unwrap_or("فشل حفظ الغلاف").to_string())
    }
}

#[tauri::command]
async fn refresh_clients_config() -> Result<String, String> {
    let cache = clients_cache_path().to_string_lossy().to_string();
    let raw = tokio::task::spawn_blocking(move || refresh_remote_config_json(&cache))
        .await
        .map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
        Ok(v.get("data").and_then(|x| x.as_str()).unwrap_or("تم التحديث").to_string())
    } else {
        Err(v.get("error").and_then(|x| x.as_str()).unwrap_or("تعذّر التحديث").to_string())
    }
}

#[tauri::command]
fn open_file(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    if !p.exists() {
        return Err("الملف غير موجود على القرص".to_string());
    }
    let canonical = std::fs::canonicalize(p).map_err(|e| e.to_string())?;
    let clean = canonical.to_string_lossy().to_string();
    #[cfg(target_os = "windows")]
    {
        let display_path = clean.strip_prefix(r"\\?\").unwrap_or(&clean);
        let mut cmd = Command::new("rundll32");
        cmd.args(["shell32.dll,ShellExec_RunDLL", display_path]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("xdg-open").arg(&clean).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    if p.is_file() {
        #[cfg(target_os = "windows")]
        {
            let mut cmd = Command::new("explorer");
            cmd.arg(format!("/select,{}", path));
            cmd.spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
        #[cfg(not(target_os = "windows"))]
        {
            if let Some(parent) = p.parent() {
                Command::new("xdg-open").arg(parent).spawn().map_err(|e| e.to_string())?;
                return Ok(());
            }
        }
    }
    let dir = if p.is_dir() {
        path
    } else {
        load_settings_internal().download_dir
    };
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer").arg(&dir).spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("xdg-open").arg(&dir).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("رابط غير مدعوم".to_string());
    }
    if trimmed
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '`'))
    {
        return Err("رابط يحتوي على أحرف غير صالحة".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("rundll32");
        cmd.args(["url.dll,FileProtocolHandler", trimmed]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("xdg-open").arg(trimmed).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

static WHEEL_TARGET_PATH: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

#[cfg(target_os = "windows")]
const CONTEXT_MENU_KEY: &str = r"HKCU\Software\Classes\*\shell\RustDropConvert";

#[tauri::command]
fn inspect_file(path: String) -> Result<converter::FileConvertInfo, String> {
    let ff = resolve_ffmpeg_path().is_some();
    converter::inspect_file_for_convert(&path, ff)
}

#[tauri::command]
async fn convert_file(path: String, target_format: String) -> Result<String, String> {
    let ff = resolve_ffmpeg_path();
    tokio::task::spawn_blocking(move || {
        converter::convert_file_smart(&path, &target_format, ff.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_wheel_target() -> Option<String> {
    WHEEL_TARGET_PATH.lock().ok().and_then(|g| g.clone())
}

#[tauri::command]
fn close_wheel_window(app: AppHandle) {
    let is_standalone = WHEEL_TARGET_PATH.lock().ok().and_then(|g| g.clone()).is_some();
    if is_standalone {
        app.exit(0);
    } else if let Some(w) = app.get_webview_window("wheel") {
        let _ = w.close();
    }
}

#[tauri::command]
fn get_context_menu_status() -> bool {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("reg");
        cmd.args(["query", CONTEXT_MENU_KEY]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        return cmd.output().map(|o| o.status.success()).unwrap_or(false);
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[tauri::command]
fn set_context_menu_enabled(enabled: bool) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe_str = exe.to_string_lossy().to_string();
            let cmd_val = format!(r#""{exe_str}" --convert "%1""#);
            let icon_val = format!(r#""{exe_str}",0"#);

            let mut c1 = Command::new("reg");
            c1.args([
                "add",
                CONTEXT_MENU_KEY,
                "/ve",
                "/t",
                "REG_SZ",
                "/d",
                "تحويل الصيغة بـ RustDrop",
                "/f",
            ]);
            c1.creation_flags(CREATE_NO_WINDOW);
            if !c1.output().map_err(|e| e.to_string())?.status.success() {
                return Err("تعذّر تسجيل قائمة كليك يمين".to_string());
            }

            let mut c2 = Command::new("reg");
            c2.args([
                "add",
                CONTEXT_MENU_KEY,
                "/v",
                "Icon",
                "/t",
                "REG_SZ",
                "/d",
                &icon_val,
                "/f",
            ]);
            c2.creation_flags(CREATE_NO_WINDOW);
            let _ = c2.output();

            let cmd_key = format!(r"{CONTEXT_MENU_KEY}\command");
            let mut c3 = Command::new("reg");
            c3.args([
                "add",
                &cmd_key,
                "/ve",
                "/t",
                "REG_SZ",
                "/d",
                &cmd_val,
                "/f",
            ]);
            c3.creation_flags(CREATE_NO_WINDOW);
            if !c3.output().map_err(|e| e.to_string())?.status.success() {
                return Err("تعذّر تسجيل أمر التحويل".to_string());
            }
            Ok(true)
        } else {
            let mut c = Command::new("reg");
            c.args(["delete", CONTEXT_MENU_KEY, "/f"]);
            c.creation_flags(CREATE_NO_WINDOW);
            let _ = c.output();
            Ok(false)
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Err("قائمة كليك يمين مدعومة على Windows فقط".to_string())
    }
}

fn parse_convert_arg() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    for i in 1..args.len() {
        if args[i] == "--convert" {
            if let Some(p) = args.get(i + 1) {
                let cleaned = p.trim().trim_matches('"').to_string();
                if !cleaned.is_empty() {
                    return Some(cleaned);
                }
            }
        }
    }
    None
}

static PENDING_EXTERNAL_TORRENT: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

fn parse_external_torrent_from_slice(args: &[String]) -> Option<String> {
    for raw in args.iter().skip(1) {
        let cleaned = raw.trim().trim_matches('"');
        if cleaned.is_empty() || cleaned.starts_with('-') {
            continue;
        }
        let lower = cleaned.to_ascii_lowercase();
        if lower.starts_with("magnet:?")
            && cleaned.len() <= 16_384
            && !cleaned.chars().any(|c| c.is_control())
        {
            return Some(cleaned.to_string());
        }
        if lower.ends_with(".torrent") {
            let p = Path::new(cleaned);
            if p.is_file() {
                if let Ok(meta) = std::fs::metadata(p) {
                    if meta.len() > 0 && meta.len() <= 16 * 1024 * 1024 {
                        let canonical = std::fs::canonicalize(p)
                            .map(|cp| {
                                let s = cp.to_string_lossy().to_string();
                                s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
                            })
                            .unwrap_or_else(|_| cleaned.to_string());
                        return Some(canonical);
                    }
                }
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn reg_add_sz(key: &str, value_name: Option<&str>, data: &str) -> Result<(), String> {
    let mut cmd = Command::new("reg");
    cmd.args(["add", key]);
    if let Some(name) = value_name {
        cmd.args(["/v", name]);
    } else {
        cmd.arg("/ve");
    }
    cmd.args(["/t", "REG_SZ", "/d", data, "/f"]);
    cmd.creation_flags(CREATE_NO_WINDOW);
    let status = cmd.output().map_err(|e| e.to_string())?.status;
    if status.success() {
        Ok(())
    } else {
        Err(format!("تعذّر تحديث سجل Windows للمفتاح {key}"))
    }
}

#[cfg(target_os = "windows")]
fn reg_delete_key(key: &str) {
    let mut cmd = Command::new("reg");
    cmd.args(["delete", key, "/f"]);
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.output();
}

#[cfg(target_os = "windows")]
fn reg_delete_value(key: &str, name: &str) {
    let mut cmd = Command::new("reg");
    cmd.args(["delete", key, "/v", name, "/f"]);
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.output();
}

#[tauri::command]
fn get_magnet_handler_status() -> bool {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("reg");
        cmd.args([
            "query",
            r"HKCU\Software\Classes\RustDrop.Magnet\shell\open\command",
        ]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        let registered = cmd.output().map(|o| o.status.success()).unwrap_or(false);
        if registered {
            return true;
        }
        let mut c2 = Command::new("reg");
        c2.args(["query", r"HKCU\Software\Classes\magnet\shell\open\command"]);
        c2.creation_flags(CREATE_NO_WINDOW);
        if let Ok(out) = c2.output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
                return text.contains("rustdrop");
            }
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[tauri::command]
fn set_magnet_handler_enabled(enabled: bool) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe_str = exe.to_string_lossy().to_string();
            let cmd_val = format!(r#""{exe_str}" "%1""#);
            let icon_val = format!(r#""{exe_str}",0"#);

            // 1) Direct HKCU\Software\Classes\magnet handler (used when no UserChoice lock exists)
            reg_add_sz(r"HKCU\Software\Classes\magnet", None, "URL:Magnet Protocol")?;
            reg_add_sz(r"HKCU\Software\Classes\magnet", Some("URL Protocol"), "")?;
            reg_add_sz(r"HKCU\Software\Classes\magnet\DefaultIcon", None, &icon_val)?;
            reg_add_sz(
                r"HKCU\Software\Classes\magnet\shell\open\command",
                None,
                &cmd_val,
            )?;

            // 2) Named ProgIDs for Windows 10/11 Default Apps picker
            reg_add_sz(
                r"HKCU\Software\Classes\RustDrop.Magnet",
                None,
                "URL:RustDrop Magnet Link",
            )?;
            reg_add_sz(
                r"HKCU\Software\Classes\RustDrop.Magnet",
                Some("URL Protocol"),
                "",
            )?;
            reg_add_sz(
                r"HKCU\Software\Classes\RustDrop.Magnet\DefaultIcon",
                None,
                &icon_val,
            )?;
            reg_add_sz(
                r"HKCU\Software\Classes\RustDrop.Magnet\shell\open\command",
                None,
                &cmd_val,
            )?;

            reg_add_sz(r"HKCU\Software\Classes\.torrent", None, "RustDrop.Torrent")?;
            reg_add_sz(
                r"HKCU\Software\Classes\.torrent",
                Some("Content Type"),
                "application/x-bittorrent",
            )?;
            reg_add_sz(
                r"HKCU\Software\Classes\RustDrop.Torrent",
                None,
                "RustDrop Torrent File",
            )?;
            reg_add_sz(
                r"HKCU\Software\Classes\RustDrop.Torrent\DefaultIcon",
                None,
                &icon_val,
            )?;
            reg_add_sz(
                r"HKCU\Software\Classes\RustDrop.Torrent\shell\open\command",
                None,
                &cmd_val,
            )?;

            // 3) Official Windows RegisteredApplications + Capabilities entry
            reg_add_sz(
                r"HKCU\Software\RustDrop\Capabilities",
                Some("ApplicationName"),
                "RustDrop",
            )?;
            reg_add_sz(
                r"HKCU\Software\RustDrop\Capabilities",
                Some("ApplicationDescription"),
                "RustDrop — محمّل الفيديو والتورنت الذكي",
            )?;
            reg_add_sz(
                r"HKCU\Software\RustDrop\Capabilities\URLAssociations",
                Some("magnet"),
                "RustDrop.Magnet",
            )?;
            reg_add_sz(
                r"HKCU\Software\RustDrop\Capabilities\FileAssociations",
                Some(".torrent"),
                "RustDrop.Torrent",
            )?;
            reg_add_sz(
                r"HKCU\Software\RegisteredApplications",
                Some("RustDrop"),
                r"Software\RustDrop\Capabilities",
            )?;
            Ok(true)
        } else {
            // Only remove keys owned by RustDrop (don't clobber another client if it overwrote magnet)
            let mut c_check = Command::new("reg");
            c_check.args(["query", r"HKCU\Software\Classes\magnet\shell\open\command"]);
            c_check.creation_flags(CREATE_NO_WINDOW);
            if let Ok(out) = c_check.output() {
                if String::from_utf8_lossy(&out.stdout)
                    .to_ascii_lowercase()
                    .contains("rustdrop")
                {
                    reg_delete_key(r"HKCU\Software\Classes\magnet");
                }
            }
            let mut t_check = Command::new("reg");
            t_check.args(["query", r"HKCU\Software\Classes\.torrent"]);
            t_check.creation_flags(CREATE_NO_WINDOW);
            if let Ok(out) = t_check.output() {
                if String::from_utf8_lossy(&out.stdout)
                    .to_ascii_lowercase()
                    .contains("rustdrop.torrent")
                {
                    reg_delete_key(r"HKCU\Software\Classes\.torrent");
                }
            }
            reg_delete_key(r"HKCU\Software\Classes\RustDrop.Magnet");
            reg_delete_key(r"HKCU\Software\Classes\RustDrop.Torrent");
            reg_delete_key(r"HKCU\Software\RustDrop\Capabilities");
            reg_delete_value(r"HKCU\Software\RegisteredApplications", "RustDrop");
            Ok(false)
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Err("تسجيل روابط Magnet مدعوم على Windows فقط".to_string())
    }
}

#[tauri::command]
fn open_windows_default_apps() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("rundll32");
        cmd.args(["url.dll,FileProtocolHandler", "ms-settings:defaultapps"]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("متوفر على Windows فقط".to_string())
    }
}

#[tauri::command]
fn take_pending_external_torrent() -> Option<String> {
    PENDING_EXTERNAL_TORRENT.lock().ok().and_then(|mut g| g.take())
}

fn init_app_state(app: &AppHandle) {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from(".rustdrop"));
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut guard) = APP_DATA_DIR.lock() {
        *guard = Some(dir.clone());
    }
    load_history_internal();
    let cache = dir.join("clients.json").to_string_lossy().to_string();
    remote_config::load_cached(&cache);

    // Warm tokio runtime and silently refresh remote InnerTube client config
    rustdrop_core::runtime().spawn(async move {
        let _ = remote_config::refresh_remote_config(Some(&cache)).await;
    });
}

#[tauri::command]
fn get_ffmpeg_options() -> Vec<ffmpeg_installer::FfmpegOptionInfo> {
    ffmpeg_installer::get_options()
}

#[tauri::command]
fn start_ffmpeg_install(variant: String) -> Result<(), String> {
    ffmpeg_installer::start_install(variant, data_dir_path())
}

#[tauri::command]
fn get_ffmpeg_install_state() -> ffmpeg_installer::FfmpegInstallState {
    ffmpeg_installer::get_state()
}

#[tauri::command]
fn cancel_ffmpeg_install() {
    ffmpeg_installer::cancel_install();
}

#[tauri::command]
fn remove_managed_ffmpeg() -> Result<(), String> {
    let res = ffmpeg_installer::remove_managed_ffmpeg(&data_dir_path());
    invalidate_ffmpeg_cache();
    res
}

fn default_torrent_settings() -> rustdrop_core::torrent::TorrentSettings {
    let dl_dir = PathBuf::from(load_settings_internal().download_dir).join("Torrents");
    let state_dir = data_dir_path().join("torrent_state");
    rustdrop_core::torrent::TorrentSettings {
        output_dir: dl_dir.to_string_lossy().to_string(),
        state_dir: state_dir.to_string_lossy().to_string(),
        ..Default::default()
    }
}

fn unwrap_core_api_json(raw: &str) -> Result<Value, String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| format!("استجابة غير صالحة: {e}"))?;
    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
        Ok(v.get("data").cloned().unwrap_or(Value::Null))
    } else {
        Err(v
            .get("error")
            .and_then(|x| x.as_str())
            .unwrap_or("حدث خطأ في محرك التورنت")
            .to_string())
    }
}

#[tauri::command]
async fn torrent_init() -> Result<Value, String> {
    let cfg = default_torrent_settings();
    let cfg_json = serde_json::to_string(&cfg).map_err(|e| e.to_string())?;
    let raw = tokio::task::spawn_blocking(move || rustdrop_core::torrent_init_json(&cfg_json))
        .await
        .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_inspect(source: String) -> Result<Value, String> {
    let cfg_json = serde_json::to_string(&default_torrent_settings()).map_err(|e| e.to_string())?;
    let raw = tokio::task::spawn_blocking(move || {
        let _ = rustdrop_core::torrent_init_json(&cfg_json);
        rustdrop_core::torrent_inspect_json(&source)
    })
    .await
    .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_add(
    source: String,
    output_dir: Option<String>,
    only_files: Option<Vec<usize>>,
    force_start: bool,
) -> Result<Value, String> {
    let def_cfg = default_torrent_settings();
    let cfg_json = serde_json::to_string(&def_cfg).map_err(|e| e.to_string())?;
    let target_dir = output_dir
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| def_cfg.output_dir.clone());
    let req_json = serde_json::json!({
        "source": source,
        "output_dir": target_dir,
        "only_files": only_files,
        "force_start": force_start,
    })
    .to_string();

    let raw = tokio::task::spawn_blocking(move || {
        let _ = rustdrop_core::torrent_init_json(&cfg_json);
        rustdrop_core::torrent_add_json(&req_json)
    })
    .await
    .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_list() -> Result<Value, String> {
    let raw = tokio::task::spawn_blocking(rustdrop_core::torrent_list_light_json)
        .await
        .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_get_files(id: usize) -> Result<Value, String> {
    let raw = tokio::task::spawn_blocking(move || rustdrop_core::torrent_get_files_json(id))
        .await
        .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_pause(id: usize) -> Result<Value, String> {
    let raw = tokio::task::spawn_blocking(move || rustdrop_core::torrent_pause_json(id))
        .await
        .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_resume(id: usize, force_start: bool) -> Result<Value, String> {
    let raw =
        tokio::task::spawn_blocking(move || rustdrop_core::torrent_resume_json(id, force_start))
            .await
            .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_update_files(id: usize, only_files: Vec<usize>) -> Result<Value, String> {
    let files_json = serde_json::to_string(&only_files).map_err(|e| e.to_string())?;
    let raw = tokio::task::spawn_blocking(move || {
        rustdrop_core::torrent_update_files_json(id, &files_json)
    })
    .await
    .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_delete(id: usize, delete_files: bool) -> Result<Value, String> {
    let raw =
        tokio::task::spawn_blocking(move || rustdrop_core::torrent_delete_json(id, delete_files))
            .await
            .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
fn torrent_get_settings() -> rustdrop_core::torrent::TorrentSettings {
    let cur = rustdrop_core::torrent::get_settings();
    if cur.state_dir.is_empty() {
        default_torrent_settings()
    } else {
        cur
    }
}

#[tauri::command]
fn torrent_save_settings(
    settings: rustdrop_core::torrent::TorrentSettings,
) -> Result<Value, String> {
    let mut cfg = settings;
    let def = default_torrent_settings();
    if cfg.output_dir.trim().is_empty() {
        cfg.output_dir = def.output_dir;
    }
    if cfg.state_dir.trim().is_empty() {
        cfg.state_dir = def.state_dir;
    }
    let cfg_json = serde_json::to_string(&cfg).map_err(|e| e.to_string())?;
    let raw = rustdrop_core::torrent_update_settings_json(&cfg_json);
    unwrap_core_api_json(&raw)
}

fn init_app_data_dir_only(app: &AppHandle) -> PathBuf {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from(".rustdrop"));
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut guard) = APP_DATA_DIR.lock() {
        *guard = Some(dir.clone());
    }
    dir
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let is_convert_mode = parse_convert_arg().is_some();
    let mut builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());

    // Keep right-click Radial Wheel (--convert) standalone & instant;
    // enable Single-Instance forwarding for normal launches, magnet: links, and .torrent files.
    if !is_convert_mode {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            use tauri::Emitter;
            open_main_from_bubble(app.clone());
            if let Some(src) = parse_external_torrent_from_slice(&args) {
                let _ = app.emit("rustdrop://external-torrent", src);
            }
        }));
    }

    builder
        .setup(|app| {
            if let Some(target_file) = parse_convert_arg() {
                // ULTRA-FAST PATH: Skip history load, remote config, and hidden main WebView2!
                let _ = init_app_data_dir_only(app.handle());
                if let Ok(mut g) = WHEEL_TARGET_PATH.lock() {
                    *g = Some(target_file.clone());
                }

                // Precompute compatible formats right here for zero-IPC first-frame render
                let ff = resolve_ffmpeg_path().is_some();
                let preload_script = match converter::inspect_file_for_convert(&target_file, ff) {
                    Ok(info) => match serde_json::to_string(&info) {
                        Ok(json) => format!("window.__WHEEL_PRELOAD__ = {json};"),
                        Err(_) => String::new(),
                    },
                    Err(_) => String::new(),
                };

                let wheel_size = 430.0_f64;
                let mut builder = tauri::WebviewWindowBuilder::new(
                    app,
                    "wheel",
                    tauri::WebviewUrl::App("wheel.html".into()),
                )
                .title("RustDrop Convert")
                .inner_size(wheel_size, wheel_size)
                .resizable(false)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .visible(true)
                .focused(true);

                if !preload_script.is_empty() {
                    builder = builder.initialization_script(&preload_script);
                }

                if let Ok(cursor) = app.cursor_position() {
                    let mut x = cursor.x - (wheel_size / 2.0);
                    let mut y = cursor.y - (wheel_size / 2.0);
                    if let Ok(Some(mon)) = app.primary_monitor() {
                        let scale = mon.scale_factor();
                        let sw = mon.size().width as f64 / scale;
                        let sh = mon.size().height as f64 / scale;
                        x = (cursor.x / scale - wheel_size / 2.0)
                            .clamp(8.0, (sw - wheel_size - 8.0).max(8.0));
                        y = (cursor.y / scale - wheel_size / 2.0)
                            .clamp(8.0, (sh - wheel_size - 8.0).max(8.0));
                    }
                    builder = builder.position(x, y);
                } else {
                    builder = builder.center();
                }

                let _ = builder.build();
            } else {
                // Capture magnet:/file.torrent startup argument before UI mounts (zero race condition)
                let cli_args: Vec<String> = std::env::args().collect();
                if let Some(src) = parse_external_torrent_from_slice(&cli_args) {
                    if let Ok(mut g) = PENDING_EXTERNAL_TORRENT.lock() {
                        *g = Some(src);
                    }
                }
                // Normal launch: initialize full app state and create main window from config
                init_app_state(app.handle());
                if let Some(win_cfg) = app.config().app.windows.first() {
                    if let Ok(main_win) =
                        tauri::WebviewWindowBuilder::from_config(app.handle(), win_cfg)
                            .and_then(|b| b.build())
                    {
                        let _ = main_win.center();
                        let _ = main_win.show();
                        let _ = main_win.set_focus();
                        let app_handle_close = app.handle().clone();
                        main_win.on_window_event(move |ev| {
                            if matches!(ev, tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed) {
                                static WATCHDOG_STARTED: std::sync::atomic::AtomicBool =
                                    std::sync::atomic::AtomicBool::new(false);
                                if !WATCHDOG_STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
                                    // Guarantee process terminates cleanly even if WebView2 or a tracker socket stalls
                                    std::thread::spawn(|| {
                                        std::thread::sleep(std::time::Duration::from_millis(4500));
                                        std::process::exit(0);
                                    });
                                    let _ = std::thread::spawn(|| {
                                        let _ = rustdrop_core::torrent_shutdown_json();
                                    });
                                }
                                if let Some(b) = app_handle_close.get_webview_window("drop-bubble") {
                                    let _ = b.close();
                                }
                            }
                        });
                    }
                }
                // Auto-register Explorer context menu on first run (HKCU, no admin needed)
                #[cfg(target_os = "windows")]
                {
                    let flag_file = data_dir_path().join(".ctx_registered");
                    if !flag_file.exists() {
                        if set_context_menu_enabled(true).is_ok() {
                            let _ = std::fs::write(&flag_file, "1");
                        }
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_desktop_info,
            check_ffmpeg,
            load_settings,
            save_settings,
            resolve_url,
            start_download,
            get_tasks,
            pause_task,
            resume_task,
            cancel_task,
            remove_task,
            clear_completed_tasks,
            download_caption,
            download_thumbnail,
            refresh_clients_config,
            open_file,
            open_folder,
            open_external_url,
            inspect_file,
            convert_file,
            batch_convert_files,
            get_compress_presets,
            compress_image,
            get_wheel_target,
            close_wheel_window,
            get_context_menu_status,
            set_context_menu_enabled,
            get_magnet_handler_status,
            set_magnet_handler_enabled,
            open_windows_default_apps,
            take_pending_external_torrent,
            get_ffmpeg_options,
            start_ffmpeg_install,
            get_ffmpeg_install_state,
            cancel_ffmpeg_install,
            remove_managed_ffmpeg,
            torrent_init,
            torrent_inspect,
            torrent_add,
            torrent_list,
            torrent_get_files,
            torrent_pause,
            torrent_pause_all,
            torrent_resume,
            torrent_update_files,
            torrent_delete,
            torrent_get_settings,
            torrent_save_settings,
            get_diag_logs,
            clear_diag_logs,
            check_app_update,
            get_drop_bubble_status,
            set_drop_bubble_enabled,
            close_drop_bubble,
            open_main_from_bubble,
            drop_bubble_dispatch
        ])
        .build(tauri::generate_context!())
        .expect("error while building RustDrop desktop")
        .run(|app_handle, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                if let Some(w) = app_handle.get_webview_window("drop-bubble") {
                    let _ = w.close();
                }
                let _ = rustdrop_core::torrent_shutdown_json();
                std::process::exit(0);
            }
        });
}

#[tauri::command]
async fn batch_convert_files(paths: Vec<String>, target_format: String) -> Result<Value, String> {
    let ff = resolve_ffmpeg_path();
    let summary = tokio::task::spawn_blocking(move || {
        converter::batch_convert_files(&paths, &target_format, ff.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?;
    serde_json::to_value(summary).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_compress_presets() -> Result<Value, String> {
    unwrap_core_api_json(&rustdrop_core::get_compress_presets_json())
}

#[tauri::command]
async fn compress_image(path: String, preset_id: String) -> Result<Value, String> {
    let raw = tokio::task::spawn_blocking(move || {
        rustdrop_core::compress_image_json(&path, &preset_id, "")
    })
    .await
    .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
async fn torrent_pause_all() -> Result<Value, String> {
    let raw = tokio::task::spawn_blocking(rustdrop_core::torrent_pause_all_json)
        .await
        .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
fn get_diag_logs() -> Result<Value, String> {
    unwrap_core_api_json(&rustdrop_core::diag_get_logs_json())
}

#[tauri::command]
fn clear_diag_logs() -> Result<Value, String> {
    unwrap_core_api_json(&rustdrop_core::diag_clear_logs_json())
}

#[tauri::command]
async fn check_app_update() -> Result<Value, String> {
    let raw = tokio::task::spawn_blocking(|| {
        rustdrop_core::check_update_json("1.5.8", "windows")
    })
    .await
    .map_err(|e| e.to_string())?;
    unwrap_core_api_json(&raw)
}

#[tauri::command]
fn get_drop_bubble_status(app: AppHandle) -> bool {
    app.get_webview_window("drop-bubble")
        .map(|w| w.is_visible().unwrap_or(true))
        .unwrap_or(false)
}

#[tauri::command]
async fn set_drop_bubble_enabled(app: AppHandle, enabled: bool) -> Result<bool, String> {
    use tauri::Emitter;
    if enabled {
        if let Some(w) = app.get_webview_window("drop-bubble") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_always_on_top(true);
            let _ = app.emit("rustdrop://bubble-state", true);
            return Ok(true);
        }
        let mut builder = tauri::WebviewWindowBuilder::new(
            &app,
            "drop-bubble",
            tauri::WebviewUrl::App("drop.html".into()),
        )
        .title("RustDrop Drop Bubble")
        .inner_size(88.0, 88.0)
        .min_inner_size(88.0, 88.0)
        .max_inner_size(88.0, 88.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(false);

        if let Ok(Some(mon)) = app.primary_monitor() {
            let scale = mon.scale_factor();
            let ox = mon.position().x as f64 / scale;
            let oy = mon.position().y as f64 / scale;
            let sw = mon.size().width as f64 / scale;
            let sh = mon.size().height as f64 / scale;
            builder = builder.position(
                ox + (sw - 120.0).max(20.0),
                oy + (sh - 170.0).max(20.0),
            );
        } else {
            builder = builder.center();
        }
        let win = builder
            .build()
            .map_err(|e| format!("تعذّر فتح كرة السحب: {e}"))?;
        let _ = win.set_always_on_top(true);
        let _ = win.show();
        let app_clone = app.clone();
        win.on_window_event(move |ev| {
            if matches!(ev, tauri::WindowEvent::Destroyed) {
                let _ = app_clone.emit("rustdrop://bubble-state", false);
            }
        });
        let _ = app.emit("rustdrop://bubble-state", true);
        Ok(true)
    } else {
        if let Some(w) = app.get_webview_window("drop-bubble") {
            let _ = w.close();
        }
        let _ = app.emit("rustdrop://bubble-state", false);
        Ok(false)
    }
}

#[tauri::command]
fn close_drop_bubble(app: AppHandle) {
    use tauri::Emitter;
    if let Some(w) = app.get_webview_window("drop-bubble") {
        let _ = w.close();
    }
    let _ = app.emit("rustdrop://bubble-state", false);
}

#[tauri::command]
fn open_main_from_bubble(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn drop_bubble_dispatch(app: AppHandle, payload: String, is_file: bool) {
    use tauri::Emitter;
    open_main_from_bubble(app.clone());
    let _ = app.emit(
        "rustdrop://bubble-drop",
        serde_json::json!({ "payload": payload, "is_file": is_file }),
    );
}
