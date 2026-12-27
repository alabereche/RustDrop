use rustdrop_core::audio_convert;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatChoice {
    pub ext: String,
    pub label: String,
    pub category: String,
    pub needs_ffmpeg: bool,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileConvertInfo {
    pub path: String,
    pub file_name: String,
    pub ext: String,
    pub category: String, // "image" | "audio" | "video" | "document" | "other"
    pub category_label: String,
    pub size_bytes: u64,
    pub ffmpeg_available: bool,
    pub formats: Vec<FormatChoice>,
}

fn file_category(ext: &str) -> &'static str {
    match ext {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tif" | "tiff" | "gif" | "ico" | "avif"
        | "heic" => "image",
        "mp3" | "wav" | "ogg" | "opus" | "m4a" | "aac" | "flac" | "wma" => "audio",
        "mp4" | "mkv" | "webm" | "mov" | "avi" | "flv" | "ts" | "m4v" | "wmv" => "video",
        "txt" | "md" | "html" | "htm" | "json" | "csv" => "document",
        _ => "other",
    }
}

fn category_label_ar(cat: &str) -> &'static str {
    match cat {
        "image" => "صورة",
        "audio" => "ملف صوتي",
        "video" => "فيديو",
        "document" => "مستند",
        _ => "ملف",
    }
}

pub fn inspect_file_for_convert(path_str: &str, ffmpeg_available: bool) -> Result<FileConvertInfo, String> {
    let path = Path::new(path_str);
    if !path.exists() || !path.is_file() {
        return Err("الملف غير موجود".to_string());
    }
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let norm_ext = match ext.as_str() {
        "jpeg" => "jpg",
        "tif" => "tiff",
        "htm" => "html",
        other => other,
    };
    let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let cat = file_category(&ext);

    let raw_choices: Vec<(&str, &str, bool, &str)> = match cat {
        "image" => vec![
            ("jpg", "JPG", false, "جودة عالية وحجم صغير"),
            ("png", "PNG", false, "بدون فقد جودة + شفافية"),
            ("webp", "WEBP", false, "صيغة ويب حديثة وخفيفة"),
            ("pdf", "PDF", false, "مستند PDF جاهز للطباعة"),
            ("compress", "ضغط", false, "تصغير ذكي للواتساب والإرسال"),
            ("bmp", "BMP", false, "صورة نقطية غير مضغوطة"),
            ("tiff", "TIFF", false, "أرشفة عالية الدقة"),
            ("gif", "GIF", false, "صورة متوافقة مع كل المنصات"),
            ("ico", "ICO", false, "أيقونة ويندوز 256×256"),
        ],
        "audio" => vec![
            ("mp3", "MP3", false, "جودة 320kbps متوافقة مع الجميع"),
            ("wav", "WAV", false, "صوت نقي بدون ضغط"),
            ("ogg", "OGG", !matches!(ext.as_str(), "webm" | "opus"), "صيغة Opus/Vorbis مفتوحة"),
            ("m4a", "M4A", true, "صوت AAC (يتطلب FFmpeg)"),
            ("flac", "FLAC", true, "بدون فقد جودة (يتطلب FFmpeg)"),
            ("opus", "OPUS", true, "ضغط حديث ممتاز (يتطلب FFmpeg)"),
            ("aac", "AAC", true, "صوت قياسي للأجهزة (يتطلب FFmpeg)"),
        ],
        "video" => vec![
            ("mp3", "MP3", false, "استخراج الصوت بجودة عالية"),
            ("wav", "WAV", false, "استخراج صوت نقي بدون ضغط"),
            ("compress", "ضغط", true, "تقليص الحجم (H.264 CRF 28)"),
            ("mp4", "MP4", true, "متوافق مع جميع الأجهزة"),
            ("mkv", "MKV", true, "حاوية احترافية متعددة المسارات"),
            ("webm", "WEBM", true, "صيغة ويب حديثة"),
            ("gif", "GIF", true, "صورة متحركة من الفيديو"),
        ],
        "document" => vec![
            ("txt", "TXT", false, "نص صافي"),
            ("md", "MD", false, "تنسيق Markdown"),
            ("html", "HTML", false, "صفحة ويب أنيقة"),
            ("json", "JSON", false, "بيانات منظمة"),
            ("csv", "CSV", false, "جدول بيانات"),
        ],
        _ => vec![],
    };

    let mut formats: Vec<FormatChoice> = Vec::new();
    for (fext, label, needs_ff, desc) in raw_choices {
        if fext == norm_ext {
            continue;
        }
        formats.push(FormatChoice {
            ext: fext.to_string(),
            label: label.to_string(),
            category: cat.to_string(),
            needs_ffmpeg: needs_ff && !ffmpeg_available,
            desc: desc.to_string(),
        });
        if formats.len() >= 8 {
            break;
        }
    }

    Ok(FileConvertInfo {
        path: path_str.to_string(),
        file_name,
        ext,
        category: cat.to_string(),
        category_label: category_label_ar(cat).to_string(),
        size_bytes,
        ffmpeg_available,
        formats,
    })
}

fn unique_sibling_path(src: &Path, new_ext: &str) -> PathBuf {
    let parent = src.parent().unwrap_or_else(|| Path::new("."));
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "converted".to_string());
    let first = parent.join(format!("{stem}.{new_ext}"));
    if !first.exists() {
        return first;
    }
    for i in 1..999 {
        let p = parent.join(format!("{stem} ({i}).{new_ext}"));
        if !p.exists() {
            return p;
        }
    }
    parent.join(format!("{stem}_converted.{new_ext}"))
}

fn convert_document(src: &Path, dst: &Path, target_ext: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(src).map_err(|e| format!("تعذّر قراءة الملف النصي: {e}"))?;
    let title = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Document".into());

    let out = match target_ext {
        "html" => {
            let esc = |s: &str| {
                s.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;")
            };
            let escaped = esc(&text);
            let esc_title = esc(&title);
            format!(
                "<!doctype html><html lang=\"ar\" dir=\"auto\"><head><meta charset=\"utf-8\"><title>{esc_title}</title><style>body{{font-family:system-ui,sans-serif;max-width:860px;margin:40px auto;padding:0 20px;line-height:1.7;background:#0e1018;color:#f4f6fb}}pre{{white-space:pre-wrap;background:#171a26;padding:20px;border-radius:14px;border:1px solid rgba(255,255,255,.1)}}</style></head><body><pre>{escaped}</pre></body></html>"
            )
        }
        "json" => serde_json::json!({ "title": title, "content": text }).to_string(),
        _ => text,
    };
    std::fs::write(dst, out).map_err(|e| format!("تعذّر حفظ الملف: {e}"))
}

fn run_ffmpeg_convert(ffmpeg: &str, src: &Path, dst: &Path, target_ext: &str) -> Result<(), String> {
    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-y").arg("-i").arg(src);

    match target_ext {
        "mp3" => {
            cmd.args(["-vn", "-c:a", "libmp3lame", "-b:a", "320k"]);
        }
        "wav" => {
            cmd.args(["-vn", "-c:a", "pcm_s16le"]);
        }
        "ogg" => {
            cmd.args(["-vn", "-c:a", "libvorbis", "-q:a", "6"]);
        }
        "opus" => {
            cmd.args(["-vn", "-c:a", "libopus", "-b:a", "192k"]);
        }
        "m4a" | "aac" => {
            cmd.args(["-vn", "-c:a", "aac", "-b:a", "256k"]);
        }
        "flac" => {
            cmd.args(["-vn", "-c:a", "flac"]);
        }
        "compress" => {
            cmd.args([
                "-c:v", "libx264", "-preset", "veryfast", "-crf", "28",
                "-vf", "scale='min(1280,iw)':-2",
                "-c:a", "aac", "-b:a", "128k",
                "-movflags", "+faststart",
            ]);
        }
        "mp4" => {
            cmd.args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "22", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"]);
        }
        "webm" => {
            cmd.args(["-c:v", "libvpx-vp9", "-crf", "32", "-b:v", "0", "-c:a", "libopus"]);
        }
        "gif" => {
            cmd.args(["-vf", "fps=12,scale=640:-1:flags=lanczos", "-loop", "0"]);
        }
        _ => {}
    }

    cmd.arg(dst);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd.output().map_err(|e| format!("فشل تشغيل FFmpeg: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let last = stderr.lines().last().unwrap_or("خطأ في التحويل عبر FFmpeg");
        return Err(last.to_string());
    }
    Ok(())
}

pub fn convert_file_smart(
    input_path: &str,
    target_format: &str,
    ffmpeg_path: Option<&str>,
) -> Result<String, String> {
    let src = Path::new(input_path);
    if !src.exists() || !src.is_file() {
        return Err("الملف غير موجود".to_string());
    }
    let src_ext = src
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let target_ext = target_format.trim().trim_start_matches('.').to_lowercase();
    if target_ext.is_empty() {
        return Err("صيغة غير صالحة".to_string());
    }
    let cat = file_category(&src_ext);

    // Pure-Rust Smart Compress for images
    if cat == "image" && (target_ext == "compress" || target_ext.starts_with("compress:")) {
        let preset = target_ext.strip_prefix("compress:").unwrap_or("compact");
        return rustdrop_core::media_tools::compress_image_smart(input_path, preset, None)
            .map(|r| r.output_path)
            .map_err(|e| {
                rustdrop_core::diag::log_error("compress", &e);
                e
            });
    }

    let out_ext = if cat == "video" && target_ext == "compress" {
        "mp4"
    } else {
        target_ext.as_str()
    };
    let dst = if target_ext == "compress" {
        rustdrop_core::media_tools::unique_sibling_path(src, "_compressed", out_ext)
    } else {
        unique_sibling_path(src, out_ext)
    };
    let dst_str = dst.to_string_lossy().to_string();

    let res: Result<(), String> = match cat {
        "image" => {
            if let Err(e) = rustdrop_core::media_tools::convert_image_file(src, &dst, &target_ext) {
                if let Some(ff) = ffmpeg_path {
                    run_ffmpeg_convert(ff, src, &dst, &target_ext)
                } else {
                    Err(e)
                }
            } else {
                Ok(())
            }
        }
        "audio" | "video" => {
            let title = src
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            match target_ext.as_str() {
                "mp3" => {
                    let r = audio_convert::convert_to_mp3(input_path, &dst_str, 320, &title, "RustDrop", None);
                    if let Err(e) = r {
                        if let Some(ff) = ffmpeg_path {
                            run_ffmpeg_convert(ff, src, &dst, "mp3")
                        } else {
                            Err(format!("{e} (لتغطية كل الصيغ ثبّت FFmpeg)"))
                        }
                    } else {
                        Ok(())
                    }
                }
                "wav" => {
                    let r = audio_convert::convert_to_wav(input_path, &dst_str);
                    if let Err(e) = r {
                        if let Some(ff) = ffmpeg_path {
                            run_ffmpeg_convert(ff, src, &dst, "wav")
                        } else {
                            Err(format!("{e}"))
                        }
                    } else {
                        Ok(())
                    }
                }
                "ogg" if src_ext == "webm" || src_ext == "opus" => {
                    let r = audio_convert::remux_webm_opus_to_ogg(input_path, &dst_str, &title, "RustDrop");
                    if let Err(e) = r {
                        if let Some(ff) = ffmpeg_path {
                            run_ffmpeg_convert(ff, src, &dst, "ogg")
                        } else {
                            Err(format!("{e}"))
                        }
                    } else {
                        Ok(())
                    }
                }
                _ => {
                    let ff = ffmpeg_path.ok_or_else(|| {
                        if target_ext == "compress" {
                            "ضغط الفيديو يتطلب تثبيت FFmpeg من داخل RustDrop.".to_string()
                        } else {
                            format!(
                                "التحويل إلى {} يتطلب FFmpeg (ثبّته من زر FFmpeg في الشريط الجانبي)",
                                target_ext.to_uppercase()
                            )
                        }
                    });
                    match ff {
                        Ok(bin) => run_ffmpeg_convert(bin, src, &dst, &target_ext),
                        Err(e) => Err(e),
                    }
                }
            }
        }
        "document" => convert_document(src, &dst, &target_ext),
        _ => Err("هذا النوع من الملفات غير مدعوم للتحويل حالياً".to_string()),
    };

    if let Err(e) = res {
        rustdrop_core::diag::log_error("convert", &e);
        return Err(e);
    }

    Ok(dst_str)
}

pub fn batch_convert_files(
    paths: &[String],
    target_format: &str,
    ffmpeg_path: Option<&str>,
) -> rustdrop_core::media_tools::BatchConvertSummary {
    let mut items = Vec::with_capacity(paths.len());
    let mut succeeded = 0usize;
    let mut failed = 0usize;
    let mut total_orig = 0u64;
    let mut total_out = 0u64;

    for p in paths {
        let orig = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        total_orig = total_orig.saturating_add(orig);
        match convert_file_smart(p, target_format, ffmpeg_path) {
            Ok(out_path) => {
                let sz = std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
                succeeded += 1;
                total_out = total_out.saturating_add(sz);
                items.push(rustdrop_core::media_tools::BatchItemResult {
                    input_path: p.clone(),
                    output_path: Some(out_path),
                    ok: true,
                    error: None,
                    original_bytes: orig,
                    output_bytes: sz,
                });
            }
            Err(err) => {
                failed += 1;
                items.push(rustdrop_core::media_tools::BatchItemResult {
                    input_path: p.clone(),
                    output_path: None,
                    ok: false,
                    error: Some(err),
                    original_bytes: orig,
                    output_bytes: 0,
                });
            }
        }
    }

    rustdrop_core::media_tools::BatchConvertSummary {
        total: paths.len(),
        succeeded,
        failed,
        total_original_bytes: total_orig,
        total_output_bytes: total_out,
        items,
    }
}
