use futures_util::StreamExt;
use once_cell::sync::Lazy;
use rustdrop_core::session::stream_client;
use serde::Serialize;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use tokio::io::AsyncWriteExt;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const URL_ESSENTIALS: &str =
    "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";
pub const URL_FULL_GPL: &str =
    "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip";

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
static CANCEL_FLAG: AtomicBool = AtomicBool::new(false);

pub fn get_options() -> Vec<FfmpegOptionInfo> {
    vec![
        FfmpegOptionInfo {
            id: "essentials".to_string(),
            title: "النسخة الخفيفة (Essentials)".to_string(),
            badge: "موصى بها".to_string(),
            download_size: "~114 MB".to_string(),
            description: "تضم كل ما تحتاجه تقريباً: دمج 1080p/4K داخل MP4 واحد، قص المقاطع، وتحويل MP4/MKV/WEBM/MOV/GIF وFLAC/M4A/AAC/OPUS.".to_string(),
            source_label: "gyan.dev الرسمي (FFmpeg 9.1)".to_string(),
            recommended: true,
        },
        FfmpegOptionInfo {
            id: "full".to_string(),
            title: "النسخة الكاملة (Full GPL)".to_string(),
            badge: "للمحترفين".to_string(),
            download_size: "~198 MB".to_string(),
            description: "أحدث نسخة شاملة لكل الترميزات والفلاتر النادرة والمتقدمة (مفيدة إذا كنت تتعامل مع صيغ بث واستوديو خاصة).".to_string(),
            source_label: "BtbN/FFmpeg-Builds (GitHub)".to_string(),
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
            "جاري الاتصال بالمصدر الرسمي...".to_string()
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

        let url = match variant.as_str() {
            "full" => URL_FULL_GPL,
            _ => URL_ESSENTIALS,
        };

        let res = download_and_extract_zip(url, &app_data_dir).await;
        match res {
            Ok(()) => update_state(|s| {
                s.status = "completed".to_string();
                s.progress = 1.0;
                s.speed_bps = 0;
                s.message = "تم تثبيت FFmpeg بنجاح وهو جاهز للدمج والقص والتحويل!".to_string();
            }),
            Err(e) if e == "__CANCELLED__" => update_state(|s| {
                s.status = "cancelled".to_string();
                s.speed_bps = 0;
                s.message = "تم إلغاء التحميل".to_string();
            }),
            Err(e) => update_state(|s| {
                s.status = "failed".to_string();
                s.speed_bps = 0;
                s.error = Some(e.clone());
                s.message = e;
            }),
        }
    });

    Ok(())
}

async fn download_and_extract_zip(url: &str, app_data_dir: &Path) -> Result<(), String> {
    let _ = tokio::fs::create_dir_all(app_data_dir).await;
    let tmp_zip = app_data_dir.join("ffmpeg_download.zip.part");

    let resp = stream_client()
        .get(url)
        .header("User-Agent", "RustDrop/1.3.1")
        .send()
        .await
        .map_err(|e| format!("تعذّر الاتصال بالمصدر: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("استجابة غير صالحة من المصدر (HTTP {})", resp.status().as_u16()));
    }

    let total = resp.content_length().unwrap_or(0);
    update_state(|s| {
        s.total_bytes = total;
        s.message = "جاري تحميل FFmpeg...".to_string();
    });

    let mut file = tokio::fs::File::create(&tmp_zip)
        .await
        .map_err(|e| format!("تعذّر إنشاء الملف المؤقت: {e}"))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let started = Instant::now();
    let mut last_tick = Instant::now();

    while let Some(chunk_res) = stream.next().await {
        if CANCEL_FLAG.load(Ordering::Relaxed) {
            drop(file);
            let _ = tokio::fs::remove_file(&tmp_zip).await;
            return Err("__CANCELLED__".to_string());
        }
        let chunk = chunk_res.map_err(|e| format!("انقطع التحميل: {e}"))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("تعذّر الكتابة على القرص: {e}"))?;
        downloaded += chunk.len() as u64;

        if last_tick.elapsed().as_millis() >= 180 {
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
                s.progress = prog * 0.88; // reserve 12% for extraction
                s.speed_bps = bps;
            });
            last_tick = Instant::now();
        }
    }

    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);

    update_state(|s| {
        s.status = "extracting".to_string();
        s.downloaded_bytes = downloaded;
        s.progress = 0.92;
        s.speed_bps = 0;
        s.message = "جاري استخراج ffmpeg.exe وتنظيف الملفات المؤقتة...".to_string();
    });

    let dest_bin = managed_ffmpeg_path(app_data_dir);
    let zip_clone = tmp_zip.clone();
    let extract_res = tokio::task::spawn_blocking(move || extract_ffmpeg_from_zip(&zip_clone, &dest_bin))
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
        let out = cmd
            .output()
            .map_err(|_| "أداة winget غير متوفرة — اختر النسخة الخفيفة (Essentials) للتحميل المباشر".to_string())?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            let msg = if !stderr.trim().is_empty() {
                stderr.trim()
            } else {
                stdout.trim()
            };
            return Err(format!("فشل winget: {}", msg.lines().last().unwrap_or("خطأ غير معروف")));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("التثبيت عبر winget متاح على Windows فقط".to_string())
    }
}
