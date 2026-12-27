use futures_util::StreamExt;
use once_cell::sync::Lazy;
use rustdrop_core::session::stream_client;
use serde::Serialize;
use serde_json::Value;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::Semaphore;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Primary fast GitHub CDN mirror for Gyan's official FFmpeg Essentials build (~3x faster than gyan.dev).
pub const URL_ESSENTIALS_GH_FALLBACK: &str =
    "https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip";
pub const URL_ESSENTIALS_ORIGIN: &str =
    "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
pub const URL_FULL_GPL: &str =
    "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip";

const PARALLEL_WORKERS: usize = 8;
const CHUNK_SIZE: u64 = 4 * 1024 * 1024; // 4 MB chunks

#[derive(Debug, Clone, Serialize)]
pub struct FfmpegOptionInfo {
    pub id: String,
    pub title: String,
    pub badge: String,
    pub download_size: String,
    pub description: String,
    pub source_label: String,
    pub recommended: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct FfmpegInstallState {
    pub status: String, // "idle" | "downloading" | "extracting" | "installing_winget" | "completed" | "failed" | "cancelled"
    pub variant: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub progress: f32,
    pub speed_bps: u64,
    pub message: String,
    pub error: Option<String>,
}

impl Default for FfmpegInstallState {
    fn default() -> Self {
        Self {
            status: "idle".to_string(),
            variant: String::new(),
            downloaded_bytes: 0,
            total_bytes: 0,
            progress: 0.0,
            speed_bps: 0,
            message: String::new(),
            error: None,
        }
    }
}

static STATE: Lazy<Mutex<FfmpegInstallState>> =
    Lazy::new(|| Mutex::new(FfmpegInstallState::default()));
static CANCEL_FLAG: Lazy<Arc<AtomicBool>> = Lazy::new(|| Arc::new(AtomicBool::new(false)));

pub fn get_options() -> Vec<FfmpegOptionInfo> {
    vec![
        FfmpegOptionInfo {
            id: "essentials".to_string(),
            title: "النسخة الخفيفة (Essentials)".to_string(),
            badge: "موصى بها • سريع ×8".to_string(),
            download_size: "~114 MB".to_string(),
            description: "تضم كل ما تحتاجه: دمج 1080p/4K داخل MP4 واحد، قص المقاطع، وتحويل MP4/MKV/WEBM/MOV/GIF وFLAC/M4A/AAC/OPUS.".to_string(),
            source_label: "GitHub CDN • GyanD/codexffmpeg (8 اتصالات متوازية)".to_string(),
            recommended: true,
        },
        FfmpegOptionInfo {
            id: "full".to_string(),
            title: "النسخة الكاملة (Full GPL)".to_string(),
            badge: "للمحترفين • سريع ×8".to_string(),
            download_size: "~198 MB".to_string(),
            description: "أحدث نسخة شاملة لكل الترميزات والفلاتر النادرة والمتقدمة (مفيدة لمن يتعامل مع صيغ بث واستوديو خاصة).".to_string(),
            source_label: "GitHub CDN • BtbN/FFmpeg-Builds (8 اتصالات متوازية)".to_string(),
            recommended: false,
        },
        FfmpegOptionInfo {
            id: "winget".to_string(),
            title: "تثبيت نظامي عبر Windows (winget)".to_string(),
            badge: "على النظام".to_string(),
            download_size: "~115 MB".to_string(),
            description: "يثبّت Gyan.FFmpeg رسمياً داخل نظام Windows ليصبح متاحاً لكل البرامج على جهازك، وليس داخل RustDrop فقط.".to_string(),
            source_label: "Windows Package Manager".to_string(),
            recommended: false,
        },
    ]
}

pub fn get_state() -> FfmpegInstallState {
    STATE.lock().map(|g| g.clone()).unwrap_or_default()
}

pub fn cancel_install() {
    CANCEL_FLAG.store(true, Ordering::Relaxed);
}

pub fn managed_ffmpeg_path(app_data_dir: &Path) -> PathBuf {
    let name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    app_data_dir.join("bin").join(name)
}

pub fn remove_managed_ffmpeg(app_data_dir: &Path) -> Result<(), String> {
    let p = managed_ffmpeg_path(app_data_dir);
    if p.exists() {
        fs::remove_file(&p).map_err(|e| format!("تعذّر إزالة FFmpeg: {e}"))?;
    }
    if let Ok(mut g) = STATE.lock() {
        *g = FfmpegInstallState::default();
    }
    Ok(())
}

fn update_state<F: FnOnce(&mut FfmpegInstallState)>(f: F) {
    if let Ok(mut g) = STATE.lock() {
        f(&mut g);
    }
}

async fn resolve_essentials_url() -> String {
    // Query latest GyanD/codexffmpeg release on GitHub CDN; fall back cleanly to 9.1 CDN URL.
    let res = stream_client()
        .get("https://api.github.com/repos/GyanD/codexffmpeg/releases/latest")
        .header("User-Agent", "RustDrop/1.3.2")
        .timeout(Duration::from_secs(6))
        .send()
        .await;

    if let Ok(resp) = res {
        if resp.status().is_success() {
            if let Ok(json) = resp.json::<Value>().await {
                if let Some(assets) = json.get("assets").and_then(|a| a.as_array()) {
                    for asset in assets {
                        let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        if name.ends_with("essentials_build.zip") {
                            if let Some(u) = asset
                                .get("browser_download_url")
                                .and_then(|v| v.as_str())
                                .filter(|s| s.starts_with("https://"))
                            {
                                return u.to_string();
                            }
                        }
                    }
                }
            }
        }
    }
    URL_ESSENTIALS_GH_FALLBACK.to_string()
}

fn extract_ffmpeg_from_zip(zip_path: &Path, dest_bin: &Path) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|e| format!("تعذّر فتح الأرشيف: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("ملف الأرشيف غير صالح: {e}"))?;

    let target_name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };

    let mut found_idx: Option<usize> = None;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().replace('\\', "/").to_lowercase();
            if name.ends_with(&format!("/bin/{target_name}")) || name == target_name {
                found_idx = Some(i);
                break;
            }
        }
    }

    let idx = found_idx.ok_or_else(|| "لم يتم العثور على ffmpeg.exe داخل الأرشيف".to_string())?;
    if let Some(parent) = dest_bin.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("تعذّر إنشاء مجلد bin: {e}"))?;
    }

    let mut entry = archive.by_index(idx).map_err(|e| e.to_string())?;
    let tmp_out = dest_bin.with_extension("tmp");
    {
        let mut out_file = File::create(&tmp_out).map_err(|e| e.to_string())?;
        io::copy(&mut entry, &mut out_file)
            .map_err(|e| format!("تعذّر استخراج FFmpeg: {e}"))?;
    }
    if dest_bin.exists() {
        let _ = fs::remove_file(dest_bin);
    }
    fs::rename(&tmp_out, dest_bin).map_err(|e| format!("تعذّر حفظ FFmpeg: {e}"))?;
    Ok(())
}

pub fn start_install(variant: String, app_data_dir: PathBuf) -> Result<(), String> {
    {
        let cur = get_state();
        if matches!(
            cur.status.as_str(),
            "downloading" | "extracting" | "installing_winget"
        ) {
            return Err("التثبيت جارٍ بالفعل".to_string());
        }
    }

    CANCEL_FLAG.store(false, Ordering::Relaxed);
    update_state(|s| {
        s.status = if variant == "winget" {
            "installing_winget".to_string()
        } else {
            "downloading".to_string()
        };
        s.variant = variant.clone();
        s.downloaded_bytes = 0;
        s.total_bytes = 0;
        s.progress = 0.0;
        s.speed_bps = 0;
        s.error = None;
        s.message = if variant == "winget" {
            "جاري التثبيت عبر Windows (winget)... قد يستغرق دقيقة".to_string()
        } else {
            "جاري اختيار أسرع سيرفر GitHub CDN...".to_string()
        };
    });

    rustdrop_core::runtime().spawn(async move {
        if variant == "winget" {
            let res = tokio::task::spawn_blocking(run_winget_install)
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
            match res {
                Ok(()) => update_state(|s| {
                    s.status = "completed".to_string();
                    s.progress = 1.0;
                    s.speed_bps = 0;
                    s.message = "تم تثبيت FFmpeg بنجاح على نظام Windows!".to_string();
                }),
                Err(e) => update_state(|s| {
                    s.status = "failed".to_string();
                    s.speed_bps = 0;
                    s.error = Some(e.clone());
                    s.message = e;
                }),
            }
            return;
        }

        let candidates = if variant == "full" {
            vec![URL_FULL_GPL.to_string()]
        } else {
            let fast = resolve_essentials_url().await;
            let mut list = vec![fast];
            if !list.iter().any(|u| u == URL_ESSENTIALS_GH_FALLBACK) {
                list.push(URL_ESSENTIALS_GH_FALLBACK.to_string());
            }
            list.push(URL_ESSENTIALS_ORIGIN.to_string());
            list
        };

        let mut last_err = String::from("تعذّر تحميل FFmpeg");
        let mut succeeded = false;

        for url in candidates {
            if CANCEL_FLAG.load(Ordering::Relaxed) {
                last_err = "__CANCELLED__".to_string();
                break;
            }
            match download_and_extract_zip(&url, &app_data_dir).await {
                Ok(()) => {
                    succeeded = true;
                    break;
                }
                Err(e) if e == "__CANCELLED__" => {
                    last_err = e;
                    break;
                }
                Err(e) => {
                    last_err = e;
                }
            }
        }

        if succeeded {
            update_state(|s| {
                s.status = "completed".to_string();
                s.progress = 1.0;
                s.speed_bps = 0;
                s.message = "تم تثبيت FFmpeg بنجاح وهو جاهز للدمج والقص والتحويل!".to_string();
            });
        } else if last_err == "__CANCELLED__" {
            update_state(|s| {
                s.status = "cancelled".to_string();
                s.speed_bps = 0;
                s.message = "تم إلغاء التحميل".to_string();
            });
        } else {
            update_state(|s| {
                s.status = "failed".to_string();
                s.speed_bps = 0;
                s.error = Some(last_err.clone());
                s.message = last_err;
            });
        }
    });

    Ok(())
}

async fn probe_range_support(url: &str) -> Option<(String, u64)> {
    let resp = stream_client()
        .get(url)
        .header("User-Agent", "RustDrop/1.3.2")
        .header("Range", "bytes=0-0")
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .ok()?;

    if resp.status().as_u16() != 206 {
        return None;
    }

    let final_url = resp.url().as_str().to_string();
    let total = resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.rsplit('/').next())
        .and_then(|n| n.trim().parse::<u64>().ok())?;

    if total > 0 {
        Some((final_url, total))
    } else {
        None
    }
}

async fn download_parallel_range(
    url: &str,
    total_size: u64,
    dest_path: &Path,
) -> Result<(), String> {
    // Pre-allocate destination file so all workers write directly to their byte offsets.
    let f = tokio::fs::File::create(dest_path)
        .await
        .map_err(|e| format!("تعذّر إنشاء الملف المؤقت: {e}"))?;
    f.set_len(total_size)
        .await
        .map_err(|e| format!("تعذّر تخصيص المساحة: {e}"))?;
    drop(f);

    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut off = 0u64;
    while off < total_size {
        let end = (off + CHUNK_SIZE - 1).min(total_size - 1);
        ranges.push((off, end));
        off = end + 1;
    }

    update_state(|s| {
        s.total_bytes = total_size;
        s.message = format!("تحميل سريع ({PARALLEL_WORKERS} اتصالات متوازية)...");
    });

    let downloaded = Arc::new(AtomicU64::new(0));
    let cancel = CANCEL_FLAG.clone();
    let sem = Arc::new(Semaphore::new(PARALLEL_WORKERS));
    let path_arc = Arc::new(dest_path.to_path_buf());
    let url_arc = Arc::new(url.to_string());

    // Background speed/progress sampler (EMA smoothed)
    let dl_mon = downloaded.clone();
    let cancel_mon = cancel.clone();
    let stop_mon = Arc::new(AtomicBool::new(false));
    let stop_mon_c = stop_mon.clone();
    let mon_handle = tokio::spawn(async move {
        let mut last_bytes = 0u64;
        let mut last_time = Instant::now();
        let mut ema_bps = 0.0_f64;
        while !stop_mon_c.load(Ordering::Relaxed) && !cancel_mon.load(Ordering::Relaxed) {
            tokio::time::sleep(Duration::from_millis(220)).await;
            let now = Instant::now();
            let cur = dl_mon.load(Ordering::Relaxed);
            let dt = now.duration_since(last_time).as_secs_f64().max(0.05);
            let inst = cur.saturating_sub(last_bytes) as f64 / dt;
            ema_bps = if ema_bps == 0.0 {
                inst
            } else {
                ema_bps * 0.65 + inst * 0.35
            };
            last_bytes = cur;
            last_time = now;

            let prog = (cur as f32 / total_size as f32).clamp(0.0, 0.99);
            update_state(|s| {
                s.downloaded_bytes = cur.min(total_size);
                s.total_bytes = total_size;
                s.progress = prog * 0.88;
                s.speed_bps = ema_bps.max(0.0) as u64;
            });
        }
    });

    let mut handles = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        let permit = sem
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| e.to_string())?;
        if cancel.load(Ordering::Relaxed) {
            drop(permit);
            break;
        }

        let dl_c = downloaded.clone();
        let cancel_c = cancel.clone();
        let path_c = path_arc.clone();
        let url_c = url_arc.clone();

        handles.push(tokio::spawn(async move {
            let _permit = permit;
            let mut last_err = String::new();
            for attempt in 0..3 {
                if cancel_c.load(Ordering::Relaxed) {
                    return Err("__CANCELLED__".to_string());
                }
                let mut written_this_attempt = 0u64;
                let req = stream_client()
                    .get(url_c.as_str())
                    .header("User-Agent", "RustDrop/1.3.2")
                    .header("Range", format!("bytes={start}-{end}"))
                    .send()
                    .await;

                let resp = match req {
                    Ok(r) if r.status().as_u16() == 206 || r.status().is_success() => r,
                    Ok(r) => {
                        last_err = format!("HTTP {}", r.status().as_u16());
                        tokio::time::sleep(Duration::from_millis(350 * (attempt + 1))).await;
                        continue;
                    }
                    Err(e) => {
                        last_err = e.to_string();
                        tokio::time::sleep(Duration::from_millis(350 * (attempt + 1))).await;
                        continue;
                    }
                };

                let mut file = match tokio::fs::OpenOptions::new()
                    .write(true)
                    .open(path_c.as_path())
                    .await
                {
                    Ok(f) => f,
                    Err(e) => return Err(format!("خطأ فتح الملف: {e}")),
                };
                if let Err(e) = file.seek(SeekFrom::Start(start)).await {
                    return Err(format!("خطأ تموضع الملف: {e}"));
                }

                let mut stream = resp.bytes_stream();
                let mut ok = true;
                while let Some(chunk_res) = stream.next().await {
                    if cancel_c.load(Ordering::Relaxed) {
                        return Err("__CANCELLED__".to_string());
                    }
                    match chunk_res {
                        Ok(chunk) => {
                            if let Err(e) = file.write_all(&chunk).await {
                                return Err(format!("خطأ كتابة: {e}"));
                            }
                            let len = chunk.len() as u64;
                            written_this_attempt += len;
                            dl_c.fetch_add(len, Ordering::Relaxed);
                        }
                        Err(e) => {
                            last_err = e.to_string();
                            // Roll back progress counter before retrying chunk
                            dl_c.fetch_sub(written_this_attempt, Ordering::Relaxed);
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    let _ = file.flush().await;
                    return Ok(());
                }
                tokio::time::sleep(Duration::from_millis(350 * (attempt + 1))).await;
            }
            Err(format!("فشل أحد الأجزاء: {last_err}"))
        }));
    }

    let mut first_err: Option<String> = None;
    for h in handles {
        match h.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
                cancel.store(true, Ordering::Relaxed);
            }
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(e.to_string());
                }
            }
        }
    }

    stop_mon.store(true, Ordering::Relaxed);
    let _ = mon_handle.await;

    if let Some(err) = first_err {
        let _ = tokio::fs::remove_file(dest_path).await;
        return Err(err);
    }
    if CANCEL_FLAG.load(Ordering::Relaxed) {
        let _ = tokio::fs::remove_file(dest_path).await;
        return Err("__CANCELLED__".to_string());
    }
    Ok(())
}

async fn download_single_stream(url: &str, dest_path: &Path) -> Result<(), String> {
    let resp = stream_client()
        .get(url)
        .header("User-Agent", "RustDrop/1.3.2")
        .send()
        .await
        .map_err(|e| format!("تعذّر الاتصال بالمصدر: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("استجابة غير صالحة (HTTP {})", resp.status().as_u16()));
    }

    let total = resp.content_length().unwrap_or(0);
    update_state(|s| {
        s.total_bytes = total;
        s.message = "جاري تحميل FFmpeg...".to_string();
    });

    let mut file = tokio::fs::File::create(dest_path)
        .await
        .map_err(|e| format!("تعذّر إنشاء الملف المؤقت: {e}"))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let started = Instant::now();
    let mut last_tick = Instant::now();

    while let Some(chunk_res) = stream.next().await {
        if CANCEL_FLAG.load(Ordering::Relaxed) {
            drop(file);
            let _ = tokio::fs::remove_file(dest_path).await;
            return Err("__CANCELLED__".to_string());
        }
        let chunk = chunk_res.map_err(|e| format!("انقطع التحميل: {e}"))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("تعذّر الكتابة على القرص: {e}"))?;
        downloaded += chunk.len() as u64;

        if last_tick.elapsed().as_millis() >= 200 {
            let elapsed = started.elapsed().as_secs_f64().max(0.1);
            let bps = (downloaded as f64 / elapsed) as u64;
            let prog = if total > 0 {
                (downloaded as f32 / total as f32).clamp(0.0, 0.99)
            } else {
                0.0
            };
            update_state(|s| {
                s.downloaded_bytes = downloaded;
                s.total_bytes = total;
                s.progress = prog * 0.88;
                s.speed_bps = bps;
            });
            last_tick = Instant::now();
        }
    }

    file.flush().await.map_err(|e| e.to_string())?;
    Ok(())
}

async fn download_and_extract_zip(url: &str, app_data_dir: &Path) -> Result<(), String> {
    let _ = tokio::fs::create_dir_all(app_data_dir).await;
    let tmp_zip = app_data_dir.join("ffmpeg_download.zip.part");

    // Fast path: 8-connection parallel Range download against resolved CDN URL
    let dl_res = match probe_range_support(url).await {
        Some((final_url, total_size)) => {
            download_parallel_range(&final_url, total_size, &tmp_zip).await
        }
        None => download_single_stream(url, &tmp_zip).await,
    };

    if let Err(e) = dl_res {
        let _ = tokio::fs::remove_file(&tmp_zip).await;
        return Err(e);
    }

    update_state(|s| {
        s.status = "extracting".to_string();
        s.progress = 0.92;
        s.speed_bps = 0;
        s.message = "جاري استخراج ffmpeg.exe وتنظيف الملفات المؤقتة...".to_string();
    });

    let dest_bin = managed_ffmpeg_path(app_data_dir);
    let zip_clone = tmp_zip.clone();
    let extract_res =
        tokio::task::spawn_blocking(move || extract_ffmpeg_from_zip(&zip_clone, &dest_bin))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));

    let _ = tokio::fs::remove_file(&tmp_zip).await;
    extract_res
}

fn run_winget_install() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("winget");
        cmd.args([
            "install",
            "--id",
            "Gyan.FFmpeg",
            "-e",
            "--silent",
            "--accept-source-agreements",
            "--accept-package-agreements",
        ]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        let out = cmd.output().map_err(|_| {
            "أداة winget غير متوفرة — اختر النسخة الخفيفة (Essentials) للتحميل السريع".to_string()
        })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            let msg = if !stderr.trim().is_empty() {
                stderr.trim()
            } else {
                stdout.trim()
            };
            return Err(format!(
                "فشل winget: {}",
                msg.lines().last().unwrap_or("خطأ غير معروف")
            ));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("التثبيت عبر winget متاح على Windows فقط".to_string())
    }
}
