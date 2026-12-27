use crate::error::RustDropError;
use crate::session::stream_client;
use once_cell::sync::Lazy;
use regex::Regex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;
use tokio::sync::Semaphore;
use url::Url;

static ATTR_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"([A-Z0-9-]+)=("[^"]*"|[^,]*)"#).expect("valid HLS attribute regex")
});

#[derive(Debug, Clone)]
pub struct HlsVariant {
    pub url: String,
    pub bandwidth: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub codecs: String,
    pub audio_group: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HlsAudioRendition {
    pub group_id: String,
    pub name: String,
    pub language: Option<String>,
    pub url: String,
    pub is_default: bool,
}

#[derive(Debug, Clone)]
pub struct HlsMasterPlaylist {
    pub variants: Vec<HlsVariant>,
    pub audio_renditions: Vec<HlsAudioRendition>,
}

#[derive(Debug, Clone)]
pub struct HlsMediaPlaylist {
    pub init_segment_url: Option<String>,
    pub segments: Vec<String>,
    pub total_duration: f64,
    pub is_fmp4: bool,
}

pub fn resolve_url(base: &str, relative: &str) -> String {
    if relative.starts_with("http://") || relative.starts_with("https://") {
        return relative.to_string();
    }
    Url::parse(base)
        .ok()
        .and_then(|b| b.join(relative).ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| relative.to_string())
}

fn parse_attrs(line: &str) -> Vec<(String, String)> {
    ATTR_RE
        .captures_iter(line)
        .map(|cap| {
            let k = cap[1].to_string();
            let v = cap[2].trim_matches('"').to_string();
            (k, v)
        })
        .collect()
}

pub fn is_master_playlist(content: &str) -> bool {
    content.contains("#EXT-X-STREAM-INF")
}

pub fn parse_master_playlist(base_url: &str, content: &str) -> HlsMasterPlaylist {
    let mut variants = Vec::new();
    let mut audio_renditions = Vec::new();
    let lines: Vec<&str> = content.lines().map(str::trim).collect();

    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(rest) = line.strip_prefix("#EXT-X-MEDIA:") {
            let attrs = parse_attrs(rest);
            let get = |key: &str| {
                attrs
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
            };
            if get("TYPE").as_deref() == Some("AUDIO") {
                if let Some(uri) = get("URI") {
                    audio_renditions.push(HlsAudioRendition {
                        group_id: get("GROUP-ID").unwrap_or_default(),
                        name: get("NAME").unwrap_or_else(|| "Audio".into()),
                        language: get("LANGUAGE"),
                        url: resolve_url(base_url, &uri),
                        is_default: get("DEFAULT").as_deref() == Some("YES"),
                    });
                }
            }
        } else if let Some(rest) = line.strip_prefix("#EXT-X-STREAM-INF:") {
            let attrs = parse_attrs(rest);
            let get = |key: &str| {
                attrs
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
            };
            let bandwidth = get("BANDWIDTH")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let (width, height) = get("RESOLUTION")
                .and_then(|res| {
                    let mut it = res.split('x');
                    let w = it.next()?.parse::<u32>().ok()?;
                    let h = it.next()?.parse::<u32>().ok()?;
                    Some((w, h))
                })
                .unwrap_or((0, 0));
            let fps = get("FRAME-RATE")
                .and_then(|s| s.parse::<f64>().ok())
                .map(|f| f.round() as u32)
                .unwrap_or(30);
            let codecs = get("CODECS").unwrap_or_default();
            let audio_group = get("AUDIO");

            // Next non-empty non-comment line is the variant URL
            let mut j = i + 1;
            while j < lines.len() {
                if !lines[j].is_empty() && !lines[j].starts_with('#') {
                    variants.push(HlsVariant {
                        url: resolve_url(base_url, lines[j]),
                        bandwidth,
                        width,
                        height,
                        fps,
                        codecs,
                        audio_group,
                    });
                    i = j;
                    break;
                }
                j += 1;
            }
        }
        i += 1;
    }

    // Highest height, then highest bandwidth
    variants.sort_by(|a, b| b.height.cmp(&a.height).then_with(|| b.bandwidth.cmp(&a.bandwidth)));
    HlsMasterPlaylist {
        variants,
        audio_renditions,
    }
}

pub fn parse_media_playlist(base_url: &str, content: &str) -> HlsMediaPlaylist {
    let mut init_segment_url = None;
    let mut segments = Vec::new();
    let mut total_duration = 0.0;
    let mut is_fmp4 = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXT-X-MAP:") {
            let attrs = parse_attrs(rest);
            if let Some((_, uri)) = attrs.iter().find(|(k, _)| k == "URI") {
                init_segment_url = Some(resolve_url(base_url, uri));
                is_fmp4 = true;
            }
        } else if let Some(rest) = line.strip_prefix("#EXTINF:") {
            if let Some(dur_str) = rest.split(',').next() {
                if let Ok(d) = dur_str.trim().parse::<f64>() {
                    total_duration += d;
                }
            }
        } else if !line.starts_with('#') {
            segments.push(resolve_url(base_url, line));
        }
    }

    HlsMediaPlaylist {
        init_segment_url,
        segments,
        total_duration,
        is_fmp4,
    }
}

pub async fn fetch_text(url: &str, user_agent: &str) -> Result<String, RustDropError> {
    let resp = stream_client()
        .get(url)
        .header("User-Agent", user_agent)
        .send()
        .await?;
    let status = resp.status().as_u16();
    if status == 401 || status == 403 || status == 404 || status == 410 {
        return Err(RustDropError::StreamExpired(status));
    }
    if !resp.status().is_success() {
        return Err(RustDropError::HttpStatus(status, "فشل جلب قائمة HLS".into()));
    }
    Ok(resp.text().await?)
}

/// Download all segments of an HLS media playlist concurrently into a single output file.
pub async fn download_hls_media(
    playlist_url: &str,
    user_agent: &str,
    output_path: &str,
    concurrency: usize,
    downloaded_counter: Arc<AtomicU64>,
    total_estimate: Arc<AtomicU64>,
    cancel_flag: Arc<AtomicBool>,
    pause_flag: Arc<AtomicBool>,
) -> Result<(u64, bool), RustDropError> {
    let text = fetch_text(playlist_url, user_agent).await?;
    let media = parse_media_playlist(playlist_url, &text);
    if media.segments.is_empty() {
        return Err(RustDropError::NoFormatsFound);
    }

    let tmp_dir = format!("{output_path}.hls_tmp");
    let _ = fs::create_dir_all(&tmp_dir).await;

    let mut urls: Vec<(usize, String)> = Vec::new();
    let offset = if let Some(init_url) = media.init_segment_url.clone() {
        urls.push((0, init_url));
        1
    } else {
        0
    };
    for (idx, seg) in media.segments.iter().enumerate() {
        urls.push((idx + offset, seg.clone()));
    }

    let seg_count = urls.len() as u64;
    if total_estimate.load(Ordering::Relaxed) == 0 {
        // Rough placeholder estimate until real segments arrive
        total_estimate.store(seg_count * 256 * 1024, Ordering::Relaxed);
    }

    let sem = Arc::new(Semaphore::new(concurrency.clamp(1, 6)));
    let mut handles = Vec::with_capacity(urls.len());
    let ua = user_agent.to_string();

    for (index, seg_url) in urls {
        let seg_path = format!("{tmp_dir}/seg_{index:06}.bin");
        // Skip already downloaded segment on resume
        if let Ok(meta) = fs::metadata(&seg_path).await {
            if meta.len() > 0 {
                downloaded_counter.fetch_add(meta.len(), Ordering::Relaxed);
                continue;
            }
        }

        let sem = sem.clone();
        let cancel = cancel_flag.clone();
        let pause = pause_flag.clone();
        let counter = downloaded_counter.clone();
        let ua = ua.clone();

        handles.push(tokio::spawn(async move {
            let _permit = sem
                .acquire_owned()
                .await
                .map_err(|_| RustDropError::Cancelled)?;

            if cancel.load(Ordering::Relaxed) {
                return Err(RustDropError::Cancelled);
            }
            if pause.load(Ordering::Relaxed) {
                return Err(RustDropError::Paused);
            }

            let mut last_err = None;
            for attempt in 0..3 {
                if cancel.load(Ordering::Relaxed) {
                    return Err(RustDropError::Cancelled);
                }
                if pause.load(Ordering::Relaxed) {
                    return Err(RustDropError::Paused);
                }

                match stream_client()
                    .get(&seg_url)
                    .header("User-Agent", &ua)
                    .send()
                    .await
                {
                    Ok(resp) => {
                        let status = resp.status().as_u16();
                        if status == 401 || status == 403 || status == 410 {
                            return Err(RustDropError::StreamExpired(status));
                        }
                        if resp.status().is_success() {
                            match resp.bytes().await {
                                Ok(bytes) => {
                                    let len = bytes.len() as u64;
                                    fs::write(&seg_path, &bytes).await?;
                                    counter.fetch_add(len, Ordering::Relaxed);
                                    return Ok::<u64, RustDropError>(len);
                                }
                                Err(e) => last_err = Some(RustDropError::Network(e.to_string())),
                            }
                        } else {
                            last_err = Some(RustDropError::HttpStatus(
                                status,
                                "خطأ أثناء تحميل جزء HLS".into(),
                            ));
                        }
                    }
                    Err(e) => last_err = Some(RustDropError::Network(e.to_string())),
                }

                tokio::time::sleep(std::time::Duration::from_millis(350 * (attempt + 1))).await;
            }

            Err(last_err.unwrap_or_else(|| RustDropError::Network("فشل تحميل جزء HLS".into())))
        }));
    }

    for h in handles {
        h.await
            .map_err(|e| RustDropError::Internal(e.to_string()))??;
    }

    if cancel_flag.load(Ordering::Relaxed) {
        let _ = fs::remove_dir_all(&tmp_dir).await;
        return Err(RustDropError::Cancelled);
    }
    if pause_flag.load(Ordering::Relaxed) {
        return Err(RustDropError::Paused);
    }

    // Sequentially concatenate downloaded segments into the target file
    let mut out = File::create(output_path).await?;
    let mut total_written = 0u64;
    for idx in 0..(seg_count as usize) {
        let seg_path = format!("{tmp_dir}/seg_{idx:06}.bin");
        let bytes = fs::read(&seg_path).await?;
        total_written += bytes.len() as u64;
        out.write_all(&bytes).await?;
    }
    out.flush().await?;
    let _ = fs::remove_dir_all(&tmp_dir).await;

    Ok((total_written, media.is_fmp4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_master_and_media_playlists() {
        let master = r#"#EXTM3U
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="audio",NAME="Original",LANGUAGE="en",DEFAULT=YES,URI="audio/index.m3u8"
#EXT-X-STREAM-INF:BANDWIDTH=4500000,RESOLUTION=1920x1080,FRAME-RATE=60.000,CODECS="avc1.64002a,mp4a.40.2",AUDIO="audio"
1080/index.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=2000000,RESOLUTION=1280x720,FRAME-RATE=30.000,CODECS="avc1.4d401f,mp4a.40.2",AUDIO="audio"
720/index.m3u8
"#;
        let parsed = parse_master_playlist("https://example.com/hls/master.m3u8", master);
        assert_eq!(parsed.variants.len(), 2);
        assert_eq!(parsed.variants[0].height, 1080);
        assert_eq!(parsed.variants[0].fps, 60);
        assert_eq!(parsed.variants[0].url, "https://example.com/hls/1080/index.m3u8");
        assert_eq!(parsed.audio_renditions.len(), 1);
        assert!(parsed.audio_renditions[0].is_default);

        let media = r#"#EXTM3U
#EXT-X-MAP:URI="init.mp4"
#EXTINF:5.0,
seg1.m4s
#EXTINF:5.0,
seg2.m4s
"#;
        let mp = parse_media_playlist("https://example.com/hls/1080/index.m3u8", media);
        assert!(mp.is_fmp4);
        assert_eq!(mp.init_segment_url.as_deref(), Some("https://example.com/hls/1080/init.mp4"));
        assert_eq!(mp.segments.len(), 2);
        assert!((mp.total_duration - 10.0).abs() < 0.01);
    }
}
