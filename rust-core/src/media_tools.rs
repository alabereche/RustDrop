use image::ImageFormat;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressPreset {
    pub id: String,
    pub label: String,
    pub max_edge: u32,
    pub jpeg_quality: u8,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressResult {
    pub input_path: String,
    pub output_path: String,
    pub original_bytes: u64,
    pub compressed_bytes: u64,
    pub saved_percent: f32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchItemResult {
    pub input_path: String,
    pub output_path: Option<String>,
    pub ok: bool,
    pub error: Option<String>,
    pub original_bytes: u64,
    pub output_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchConvertSummary {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub total_original_bytes: u64,
    pub total_output_bytes: u64,
    pub items: Vec<BatchItemResult>,
}

pub fn compress_presets() -> Vec<CompressPreset> {
    vec![
        CompressPreset {
            id: "balanced".into(),
            label: "متوازن (جودة عالية)".into(),
            max_edge: 1920,
            jpeg_quality: 78,
            desc: "أقصى بُعد 1920px وجودة ممتازة للصور الشخصية والشاشات".into(),
        },
        CompressPreset {
            id: "compact".into(),
            label: "مضغوط (موفّر للمساحة)".into(),
            max_edge: 1280,
            jpeg_quality: 64,
            desc: "أقصى بُعد 1280px — تقليص كبير بالحجم بدون تشويه واضح".into(),
        },
        CompressPreset {
            id: "whatsapp".into(),
            label: "خفيف (واتساب / تيليجرام)".into(),
            max_edge: 1080,
            jpeg_quality: 54,
            desc: "مناسب للإرسال السريع عبر تطبيقات المحادثة".into(),
        },
    ]
}

pub fn preset_by_id(id: &str) -> CompressPreset {
    let presets = compress_presets();
    presets
        .into_iter()
        .find(|p| p.id.eq_ignore_ascii_case(id.trim()))
        .unwrap_or_else(|| compress_presets()[0].clone())
}

pub fn is_supported_image_ext(ext: &str) -> bool {
    matches!(
        ext.to_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tif" | "tiff" | "gif" | "ico"
    )
}

pub fn unique_sibling_path(src: &Path, suffix: &str, new_ext: &str) -> PathBuf {
    let parent = src.parent().unwrap_or_else(|| Path::new("."));
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "output".to_string());
    let clean_ext = new_ext.trim().trim_start_matches('.').to_lowercase();
    let first = parent.join(format!("{stem}{suffix}.{clean_ext}"));
    if !first.exists() {
        return first;
    }
    for i in 1..999 {
        let p = parent.join(format!("{stem}{suffix} ({i}).{clean_ext}"));
        if !p.exists() {
            return p;
        }
    }
    parent.join(format!("{stem}{suffix}_new.{clean_ext}"))
}

/// Write a single-page valid PDF embedding a JPEG image (pure Rust, zero external deps).
pub fn write_jpeg_as_pdf(
    jpeg_bytes: &[u8],
    width: u32,
    height: u32,
    out_path: &Path,
) -> Result<(), String> {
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

    let c_obj = format!("<< /Length {} >>\nstream\n{}endstream", content.len(), content);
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
    f.write_all(&pdf)
        .map_err(|e| format!("تعذّر كتابة ملف PDF: {e}"))?;
    Ok(())
}

/// Convert any supported image file into JPG / PNG / WEBP / BMP / TIFF / GIF / ICO / PDF.
pub fn convert_image_file(src: &Path, dst: &Path, target_ext: &str) -> Result<(), String> {
    if !src.exists() || !src.is_file() {
        return Err("ملف الصورة غير موجود".to_string());
    }
    let img = image::open(src).map_err(|e| format!("تعذّر قراءة الصورة: {e}"))?;
    let target = target_ext.trim().trim_start_matches('.').to_lowercase();

    match target.as_str() {
        "jpg" | "jpeg" => {
            let rgb = img.to_rgb8();
            let mut out = File::create(dst).map_err(|e| e.to_string())?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90);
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
            let ox = (256 - resized.width()) / 2;
            let oy = (256 - resized.height()) / 2;
            image::imageops::overlay(&mut canvas, &resized.to_rgba8(), ox as i64, oy as i64);
            image::DynamicImage::ImageRgba8(canvas)
                .save_with_format(dst, ImageFormat::Ico)
                .map_err(|e| format!("فشل إنشاء أيقونة ICO: {e}"))?;
        }
        "pdf" => {
            let rgb = img.to_rgb8();
            let (w, h) = (rgb.width(), rgb.height());
            let mut jpeg_buf: Vec<u8> = Vec::new();
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_buf, 88);
            enc.encode_image(&image::DynamicImage::ImageRgb8(rgb))
                .map_err(|e| format!("فشل تحضير PDF: {e}"))?;
            write_jpeg_as_pdf(&jpeg_buf, w, h, dst)?;
        }
        other => return Err(format!("صيغة الصورة '{other}' غير مدعومة")),
    }
    Ok(())
}

/// Smartly compress an image (resize max edge + JPEG quality) saving next to the original.
pub fn compress_image_smart(
    input_path: &str,
    preset_id: &str,
    custom_output_dir: Option<&str>,
) -> Result<CompressResult, String> {
    let src = Path::new(input_path);
    if !src.exists() || !src.is_file() {
        return Err("ملف الصورة غير موجود".to_string());
    }
    let original_bytes = std::fs::metadata(src).map(|m| m.len()).unwrap_or(0);
    let preset = preset_by_id(preset_id);
    let img = image::open(src).map_err(|e| format!("تعذّر قراءة الصورة: {e}"))?;

    let resized = if img.width() > preset.max_edge || img.height() > preset.max_edge {
        img.resize(
            preset.max_edge,
            preset.max_edge,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img
    };
    let (w, h) = (resized.width(), resized.height());

    let dst = match custom_output_dir.filter(|s| !s.trim().is_empty()) {
        Some(dir) => {
            let d = Path::new(dir);
            let _ = std::fs::create_dir_all(d);
            let stem = src
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "compressed".to_string());
            let mut candidate = d.join(format!("{stem}_compressed.jpg"));
            let mut idx = 1;
            while candidate.exists() && idx < 999 {
                candidate = d.join(format!("{stem}_compressed ({idx}).jpg"));
                idx += 1;
            }
            candidate
        }
        None => unique_sibling_path(src, "_compressed", "jpg"),
    };

    let rgb = resized.to_rgb8();
    let mut out = File::create(&dst).map_err(|e| format!("تعذّر إنشاء الملف المضغوط: {e}"))?;
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, preset.jpeg_quality);
    enc.encode_image(&image::DynamicImage::ImageRgb8(rgb))
        .map_err(|e| format!("فشل ضغط الصورة: {e}"))?;
    drop(out);

    let compressed_bytes = std::fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
    let saved_percent = if original_bytes > 0 && compressed_bytes < original_bytes {
        ((original_bytes - compressed_bytes) as f32 / original_bytes as f32) * 100.0
    } else {
        0.0
    };

    Ok(CompressResult {
        input_path: input_path.to_string(),
        output_path: dst.to_string_lossy().to_string(),
        original_bytes,
        compressed_bytes,
        saved_percent,
        width: w,
        height: h,
    })
}

/// Convert or compress a batch of images in place (or into an optional output directory).
pub fn batch_process_images(
    inputs: &[String],
    target_format: &str,
    output_dir: Option<&str>,
) -> BatchConvertSummary {
    let target = target_format.trim().to_lowercase();
    let is_compress = target.starts_with("compress:");
    let preset_id = target.strip_prefix("compress:").unwrap_or("balanced");

    let mut items = Vec::with_capacity(inputs.len());
    let mut succeeded = 0usize;
    let mut failed = 0usize;
    let mut total_orig = 0u64;
    let mut total_out = 0u64;

    for inp in inputs {
        let p = Path::new(inp);
        let orig = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        total_orig = total_orig.saturating_add(orig);

        let res = if is_compress {
            compress_image_smart(inp, preset_id, output_dir)
                .map(|r| (r.output_path, r.compressed_bytes))
        } else {
            let dst = match output_dir.filter(|s| !s.trim().is_empty()) {
                Some(dir) => {
                    let d = Path::new(dir);
                    let _ = std::fs::create_dir_all(d);
                    let stem = p
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "converted".to_string());
                    let mut c = d.join(format!("{stem}.{target}"));
                    let mut i = 1;
                    while c.exists() && i < 999 {
                        c = d.join(format!("{stem} ({i}).{target}"));
                        i += 1;
                    }
                    c
                }
                None => unique_sibling_path(p, "", &target),
            };
            convert_image_file(p, &dst, &target).map(|()| {
                let sz = std::fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
                (dst.to_string_lossy().to_string(), sz)
            })
        };

        match res {
            Ok((out_path, out_sz)) => {
                succeeded += 1;
                total_out = total_out.saturating_add(out_sz);
                items.push(BatchItemResult {
                    input_path: inp.clone(),
                    output_path: Some(out_path),
                    ok: true,
                    error: None,
                    original_bytes: orig,
                    output_bytes: out_sz,
                });
            }
            Err(err) => {
                failed += 1;
                items.push(BatchItemResult {
                    input_path: inp.clone(),
                    output_path: None,
                    ok: false,
                    error: Some(err),
                    original_bytes: orig,
                    output_bytes: 0,
                });
            }
        }
    }

    BatchConvertSummary {
        total: inputs.len(),
        succeeded,
        failed,
        total_original_bytes: total_orig,
        total_output_bytes: total_out,
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_png(path: &Path, w: u32, h: u32) {
        let mut img = image::RgbaImage::new(w, h);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = image::Rgba([(x % 255) as u8, (y % 255) as u8, ((x + y) % 255) as u8, 255]);
        }
        img.save_with_format(path, ImageFormat::Png).unwrap();
    }

    #[test]
    fn converts_and_compresses_image_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("rustdrop_img_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let src = tmp.join("sample.png");
        make_test_png(&src, 1600, 1200);

        let webp = tmp.join("sample.webp");
        convert_image_file(&src, &webp, "webp").unwrap();
        assert!(webp.exists() && std::fs::metadata(&webp).unwrap().len() > 0);

        let pdf = tmp.join("sample.pdf");
        convert_image_file(&src, &pdf, "pdf").unwrap();
        let pdf_head = std::fs::read(&pdf).unwrap();
        assert!(pdf_head.starts_with(b"%PDF-1.4"));

        let comp = compress_image_smart(src.to_str().unwrap(), "whatsapp", None).unwrap();
        assert!(Path::new(&comp.output_path).exists());
        assert!(comp.width <= 1080 && comp.height <= 1080);
        assert!(comp.compressed_bytes < comp.original_bytes);

        let summary = batch_process_images(
            &[src.to_string_lossy().to_string()],
            "jpg",
            None,
        );
        assert_eq!(summary.total, 1);
        assert_eq!(summary.succeeded, 1);
        assert_eq!(summary.failed, 0);

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
