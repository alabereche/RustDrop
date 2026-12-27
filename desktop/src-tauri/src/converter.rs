use image::ImageFormat;
use rustdrop_core::audio_convert;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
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
            ("ogg", "OGG", ext != "webm", "صوت OGG (أو FFmpeg)"),
            ("mp4", "MP4", true, "متوافق مع جميع الأجهزة"),
            ("mkv", "MKV", true, "حاوية احترافية متعددة المسارات"),
            ("webm", "WEBM", true, "صيغة ويب حديثة"),
            ("mov", "MOV", true, "متوافق مع أجهزة Apple"),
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
        if formats.len() >= 7 {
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

/// Write a single-page valid PDF embedding a JPEG image (pure Rust, zero external deps).
fn write_jpeg_as_pdf(jpeg_bytes: &[u8], width: u32, height: u32, out_path: &Path) -> Result<(), String> {
    let w_pt = width.max(1) as f64 * 0.75;
    let h_pt = height.max(1) as f64 * 0.75;
    let content = format!("q\n{w_pt:.2} 0 0 {h_pt:.2} 0 0 cm\n/Im0 Do\nQ\n");

    let mut pdf: Vec<u8> = Vec::with_capacity(jpeg_bytes.len() + 1024);
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let mut offsets: Vec<usize> = vec![0];

    let push_obj = |buf: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(buf.len());
        buf.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        buf.extend_from_slice(body);
        buf.extend_from_slice(b"\nendobj\n");
    };

    push_obj(&mut pdf, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(&mut pdf, &mut offsets, 2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    let page = format!(
        "<< /Type /Page /Parent 2 0 R /Resources << /XObject << /Im0 4 0 R >> >> /MediaBox [0 0 {w_pt:.2} {h_pt:.2}] /Contents 5 0 R >>"
    );
    push_obj(&mut pdf, &mut offsets, 3, page.as_bytes());

    offsets.push(pdf.len());
    let img_head = format!(
        "4 0 obj\n<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
        jpeg_bytes.len()
    );
    pdf.extend_from_slice(img_head.as_bytes());
    pdf.extend_from_slice(jpeg_bytes);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");

    let c_obj = format!(
        "<< /Length {} >>\nstream\n{}endstream",
        content.len(),
        content
    );
    push_obj(&mut pdf, &mut offsets, 5, c_obj.as_bytes());

    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()).as_bytes());
    for off in &offsets[1..] {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );

    let mut f = File::create(out_path).map_err(|e| format!("تعذّر إنشاء ملف PDF: {e}"))?;
    f.write_all(&pdf).map_err(|e| format!("تعذّر كتابة ملف PDF: {e}"))?;
    Ok(())
}

fn convert_image_pure_rust(src: &Path, dst: &Path, target_ext: &str) -> Result<(), String> {
    let img = image::open(src).map_err(|e| format!("تعذّر قراءة الصورة: {e}"))?;

    match target_ext {
        "jpg" | "jpeg" => {
            let rgb = img.to_rgb8();
            let mut out = File::create(dst).map_err(|e| e.to_string())?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92);
            enc.encode_image(&image::DynamicImage::ImageRgb8(rgb))
                .map_err(|e| format!("فشل الترميز إلى JPG: {e}"))?;
        }
        "png" => {
            img.save_with_format(dst, ImageFormat::Png)
                .map_err(|e| format!("فشل الترميز إلى PNG: {e}"))?;
        }
        "webp" => {
            img.save_with_format(dst, ImageFormat::WebP)
                .map_err(|e| format!("فشل الترميز إلى WebP: {e}"))?;
        }
        "bmp" => {
            img.to_rgb8()
                .save_with_format(dst, ImageFormat::Bmp)
                .map_err(|e| format!("فشل الترميز إلى BMP: {e}"))?;
        }
        "tiff" | "tif" => {
            img.save_with_format(dst, ImageFormat::Tiff)
                .map_err(|e| format!("فشل الترميز إلى TIFF: {e}"))?;
        }
        "gif" => {
            img.save_with_format(dst, ImageFormat::Gif)
                .map_err(|e| format!("فشل الترميز إلى GIF: {e}"))?;
        }
        "ico" => {
            let resized = img.thumbnail(256, 256);
            let mut canvas = image::RgbaImage::new(256, 256);
            let x_off = (256 - resized.width()) / 2;
            let y_off = (256 - resized.height()) / 2;
            image::imageops::overlay(&mut canvas, &resized.to_rgba8(), x_off as i64, y_off as i64);
            image::DynamicImage::ImageRgba8(canvas)
                .save_with_format(dst, ImageFormat::Ico)
                .map_err(|e| format!("فشل إنشاء أيقونة ICO: {e}"))?;
        }
        "pdf" => {
            let rgb = img.to_rgb8();
            let (w, h) = (rgb.width(), rgb.height());
            let mut jpeg_buf: Vec<u8> = Vec::new();
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_buf, 92);
            enc.encode_image(&image::DynamicImage::ImageRgb8(rgb))
                .map_err(|e| format!("فشل تجهيز الصورة لملف PDF: {e}"))?;
            write_jpeg_as_pdf(&jpeg_buf, w, h, dst)?;
        }
        _ => return Err(format!("صيغة الصورة غير مدعومة: {target_ext}")),
    }

    Ok(())
}

fn convert_document(src: &Path, dst: &Path, target_ext: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(src).map_err(|e| format!("تعذّر قراءة الملف النصي: {e}"))?;
    let title = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Document".into());

    let out = match target_ext {
        "html" => {
            let escaped = text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            format!(
                "<!doctype html><html lang=\"ar\" dir=\"auto\"><head><meta charset=\"utf-8\"><title>{title}</title><style>body{{font-family:system-ui,sans-serif;max-width:860px;margin:40px auto;padding:0 20px;line-height:1.7;background:#0e1018;color:#f4f6fb}}pre{{white-space:pre-wrap;background:#171a26;padding:20px;border-radius:14px;border:1px solid rgba(255,255,255,.1)}}</style></head><body><pre>{escaped}</pre></body></html>"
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
    let dst = unique_sibling_path(src, &target_ext);
    let dst_str = dst.to_string_lossy().to_string();
    let cat = file_category(&src_ext);

    match cat {
        "image" => {
            if let Err(e) = convert_image_pure_rust(src, &dst, &target_ext) {
                if let Some(ff) = ffmpeg_path {
                    run_ffmpeg_convert(ff, src, &dst, &target_ext)?;
                } else {
                    return Err(e);
                }
            }
        }
        "audio" | "video" => {
            let title = src
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            match target_ext.as_str() {
                "mp3" => {
                    let res = audio_convert::convert_to_mp3(input_path, &dst_str, 320, &title, "RustDrop", None);
                    if let Err(e) = res {
                        if let Some(ff) = ffmpeg_path {
                            run_ffmpeg_convert(ff, src, &dst, "mp3")?;
                        } else {
                            return Err(format!("{e} (لتغطية كل الصيغ ثبّت FFmpeg)"));
                        }
                    }
                }
                "wav" => {
                    let res = audio_convert::convert_to_wav(input_path, &dst_str);
                    if let Err(e) = res {
                        if let Some(ff) = ffmpeg_path {
                            run_ffmpeg_convert(ff, src, &dst, "wav")?;
                        } else {
                            return Err(format!("{e}"));
                        }
                    }
                }
                "ogg" if src_ext == "webm" || src_ext == "opus" => {
                    let res = audio_convert::remux_webm_opus_to_ogg(input_path, &dst_str, &title, "RustDrop");
                    if let Err(e) = res {
                        if let Some(ff) = ffmpeg_path {
                            run_ffmpeg_convert(ff, src, &dst, "ogg")?;
                        } else {
                            return Err(format!("{e}"));
                        }
                    }
                }
                _ => {
                    let ff = ffmpeg_path.ok_or_else(|| {
                        format!(
                            "التحويل إلى {} يتطلب FFmpeg (ثبّته بأمر: winget install Gyan.FFmpeg)",
                            target_ext.to_uppercase()
                        )
                    })?;
                    run_ffmpeg_convert(ff, src, &dst, &target_ext)?;
                }
            }
        }
        "document" => {
            convert_document(src, &dst, &target_ext)?;
        }
        _ => {
            return Err("هذا النوع من الملفات غير مدعوم للتحويل حالياً".to_string());
        }
    }

    Ok(dst_str)
}
