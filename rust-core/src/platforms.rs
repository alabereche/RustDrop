use crate::error::RustDropError;
use crate::models::{FormatOption, VideoInfo};
use crate::session::api_client;
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::Value;

static FB_HD_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?:"browser_native_hd_url"|"playable_url_quality_hd"|"hd_src")\s*:\s*"([^"]+)""#)
        .expect("fb hd regex")
});
static FB_SD_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?:"browser_native_sd_url"|"playable_url"|"sd_src")\s*:\s*"([^"]+)""#)
        .expect("fb sd regex")
});
static OG_TITLE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<meta[^>]+property=["']og:title["'][^>]+content=["']([^"']+)["']"#)
        .expect("og title regex")
});
static OG_IMAGE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<meta[^>]+property=["']og:image["'][^>]+content=["']([^"']+)["']"#)
        .expect("og image regex")
});
static OG_VIDEO_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<meta[^>]+property=["']og:video(?::secure_url|:url)?["'][^>]+content=["']([^"']+)["']"#)
        .expect("og video regex")
});
static IG_VIDEO_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?:"video_url"|"contentUrl")\s*:\s*"(https?:\\?/\\?/[^"]+\.mp4[^"]*)""#)
        .expect("ig video regex")
});
static TT_PLAY_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#""playAddr"\s*:\s*"([^"]+)""#).expect("tt play regex")
});
static TT_DESC_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#""desc"\s*:\s*"([^"]+)""#).expect("tt desc regex")
});
static TT_COVER_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#""cover"\s*:\s*"([^"]+)""#).expect("tt cover regex")
});
static X_STATUS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?:twitter\.com|x\.com)/([^/]+)/status/(\d+)"#).expect("x status regex")
});

const DESKTOP_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36";

fn unescape_json_url(raw: &str) -> String {
    raw.replace("\\/", "/")
        .replace("\\u0025", "%")
        .replace("\\u0026", "&")
        .replace("\\u003C", "<")
        .replace("\\u003E", ">")
        .replace("\\u003D", "=")
        .replace("&amp;", "&")
}

fn unescape_html(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn make_direct_format(
    id: &str,
    label: &str,
    sub_label: &str,
    ext: &str,
    url: String,
    height: u32,
    is_audio_only: bool,
    ua: &str,
    client_name: &str,
) -> FormatOption {
    FormatOption {
        id: id.to_string(),
        label: label.to_string(),
        sub_label: sub_label.to_string(),
        ext: ext.to_string(),
        protocol: "direct".to_string(),
        is_audio_only,
        is_muxed: true,
        itag: height as i32,
        height,
        fps: 30,
        bitrate: 0,
        audio_bitrate: 0,
        mime_type: if is_audio_only {
            "audio/mpeg".into()
        } else {
            "video/mp4".into()
        },
        video_url: url,
        audio_url: None,
        audio_itag: None,
        audio_ext: None,
        audio_mime_type: None,
        content_length: 0,
        audio_content_length: 0,
        total_size: 0,
        user_agent: ua.to_string(),
        client_name: client_name.to_string(),
        hls_manifest_url: None,
        needs_muxing: false,
        headers: vec![("User-Agent".into(), ua.into())],
        transcode_to: None,
        target_bitrate: None,
    }
}

/// Extract public Facebook Videos / Watch / Reels without authentication.
pub async fn resolve_facebook(url: &str) -> Result<VideoInfo, RustDropError> {
    let resp = api_client()
        .get(url)
        .header("User-Agent", DESKTOP_UA)
        .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
        .header("Accept-Language", "en-US,en;q=0.9,ar;q=0.8")
        .header("Sec-Fetch-Mode", "navigate")
        .send()
        .await?;

    let html = resp.text().await?;
    let mut video_formats = Vec::new();

    if let Some(m) = FB_HD_RE.captures(&html).and_then(|c| c.get(1)) {
        let hd_url = unescape_json_url(m.as_str());
        if hd_url.starts_with("http") {
            video_formats.push(make_direct_format(
                "fb_hd",
                "1080p • HD",
                "MP4 • Facebook HD",
                "mp4",
                hd_url,
                1080,
                false,
                DESKTOP_UA,
                "facebook",
            ));
        }
    }

    if let Some(m) = FB_SD_RE.captures(&html).and_then(|c| c.get(1)) {
        let sd_url = unescape_json_url(m.as_str());
        if sd_url.starts_with("http") {
            video_formats.push(make_direct_format(
                "fb_sd",
                "480p • SD",
                "MP4 • Facebook SD",
                "mp4",
                sd_url,
                480,
                false,
                DESKTOP_UA,
                "facebook",
            ));
        }
    }

    if video_formats.is_empty() {
        if let Some(m) = OG_VIDEO_RE.captures(&html).and_then(|c| c.get(1)) {
            let vurl = unescape_html(m.as_str());
            if vurl.starts_with("http") {
                video_formats.push(make_direct_format(
                    "fb_og",
                    "MP4 • فيديو فيسبوك",
                    "MP4",
                    "mp4",
                    vurl,
                    720,
                    false,
                    DESKTOP_UA,
                    "facebook",
                ));
            }
        }
    }

    if video_formats.is_empty() {
        return Err(RustDropError::PlayabilityError(
            "تعذّر استخراج فيديو فيسبوك (قد يكون الفيديو خاصاً أو يتطلب تسجيل الدخول)".into(),
        ));
    }

    let title = OG_TITLE_RE
        .captures(&html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_html(m.as_str()))
        .unwrap_or_else(|| "فيديو فيسبوك".into());

    let thumb = OG_IMAGE_RE
        .captures(&html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_html(m.as_str()))
        .unwrap_or_default();

    Ok(VideoInfo {
        video_id: "facebook".into(),
        source_url: url.to_string(),
        title,
        author: "Facebook".into(),
        duration_seconds: 0,
        thumbnail_url: thumb.clone(),
        best_thumbnail_url: thumb,
        view_count: 0,
        client_used: "facebook".into(),
        user_agent: DESKTOP_UA.into(),
        video_formats,
        audio_formats: vec![],
        captions: vec![],
        platform: "Facebook".into(),
        is_live: false,
    })
}

/// Extract X / Twitter videos via FxTwitter public JSON API (verified live HTTP 200).
pub async fn resolve_x_twitter(url: &str) -> Result<VideoInfo, RustDropError> {
    let caps = X_STATUS_RE
        .captures(url)
        .ok_or(RustDropError::InvalidUrl)?;
    let user = &caps[1];
    let status_id = &caps[2];
    let api_url = format!("https://api.fxtwitter.com/{user}/status/{status_id}");

    let resp = api_client()
        .get(&api_url)
        .header("User-Agent", "RustDrop/1.2.0")
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(RustDropError::PlayabilityError("تعذّر جلب فيديو X / Twitter".into()));
    }

    let json: Value = resp.json().await?;
    let tweet = json.get("tweet").unwrap_or(&json);
    let title = tweet
        .get("text")
        .and_then(|v| v.as_str())
        .map(|s| s.chars().take(90).collect::<String>())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("منشور @{user}"));
    let author = tweet
        .pointer("/author/name")
        .and_then(|v| v.as_str())
        .unwrap_or(user)
        .to_string();

    let mut video_formats = Vec::new();
    let mut thumb = String::new();
    let mut duration_s = 0u64;

    if let Some(videos) = tweet.pointer("/media/videos").and_then(|v| v.as_array()) {
        for (idx, vid) in videos.iter().enumerate() {
            if thumb.is_empty() {
                thumb = vid
                    .get("thumbnail_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
            }
            if duration_s == 0 {
                duration_s = vid
                    .get("duration")
                    .and_then(|v| v.as_f64())
                    .map(|f| f.round() as u64)
                    .unwrap_or(0);
            }

            if let Some(variants) = vid.get("variants").and_then(|v| v.as_array()) {
                let mut mp4s: Vec<(&str, u64)> = variants
                    .iter()
                    .filter(|vr| {
                        vr.get("content_type")
                            .and_then(|c| c.as_str())
                            .map(|s| s.contains("mp4"))
                            .unwrap_or(false)
                    })
                    .filter_map(|vr| {
                        let u = vr.get("url").and_then(|s| s.as_str())?;
                        let br = vr.get("bitrate").and_then(|b| b.as_u64()).unwrap_or(0);
                        Some((u, br))
                    })
                    .collect();
                mp4s.sort_by(|a, b| b.1.cmp(&a.1));

                for (vidx, (vurl, br)) in mp4s.into_iter().take(3).enumerate() {
                    let label = if vidx == 0 {
                        "1080p • أعلى جودة"
                    } else if vidx == 1 {
                        "720p • HD"
                    } else {
                        "480p • SD"
                    };
                    let height = if vidx == 0 {
                        1080
                    } else if vidx == 1 {
                        720
                    } else {
                        480
                    };
                    let kbps = br / 1000;
                    video_formats.push(make_direct_format(
                        &format!("x_{idx}_{vidx}"),
                        label,
                        &format!("MP4 • {kbps} kbps"),
                        "mp4",
                        vurl.to_string(),
                        height,
                        false,
                        DESKTOP_UA,
                        "x_twitter",
                    ));
                }
            } else if let Some(u) = vid.get("url").and_then(|s| s.as_str()) {
                video_formats.push(make_direct_format(
                    &format!("x_{idx}"),
                    "MP4 • فيديو X",
                    "MP4",
                    "mp4",
                    u.to_string(),
                    720,
                    false,
                    DESKTOP_UA,
                    "x_twitter",
                ));
            }
        }
    }

    if video_formats.is_empty() {
        return Err(RustDropError::NoFormatsFound);
    }

    Ok(VideoInfo {
        video_id: status_id.to_string(),
        source_url: url.to_string(),
        title,
        author,
        duration_seconds: duration_s,
        thumbnail_url: thumb.clone(),
        best_thumbnail_url: thumb,
        view_count: 0,
        client_used: "fxtwitter".into(),
        user_agent: DESKTOP_UA.into(),
        video_formats,
        audio_formats: vec![],
        captions: vec![],
        platform: "X".into(),
        is_live: false,
    })
}

/// Extract watermark-free TikTok videos via public API + HTML rehydration fallback.
pub async fn resolve_tiktok(url: &str) -> Result<VideoInfo, RustDropError> {
    // 1) Try TikWM public API first (returns watermark-free HD/SD MP4 + MP3 audio)
    let api_res = api_client()
        .get("https://www.tikwm.com/api/")
        .query(&[("url", url), ("hd", "1")])
        .header("User-Agent", DESKTOP_UA)
        .header("Accept", "application/json")
        .send()
        .await;

    if let Ok(resp) = api_res {
        if resp.status().is_success() {
            if let Ok(json) = resp.json::<Value>().await {
                if json.get("code").and_then(|c| c.as_i64()) == Some(0) {
                    if let Some(d) = json.get("data") {
                        let title = d
                            .get("title")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .unwrap_or("فيديو تيك توك")
                            .to_string();
                        let author = d
                            .pointer("/author/nickname")
                            .or_else(|| d.pointer("/author/unique_id"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("TikTok")
                            .to_string();
                        let thumb = d
                            .get("cover")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let dur = d.get("duration").and_then(|v| v.as_u64()).unwrap_or(0);

                        let mut video_formats = Vec::new();
                        if let Some(hd) = d.get("hdplay").and_then(|v| v.as_str()).filter(|s| s.starts_with("http")) {
                            video_formats.push(make_direct_format(
                                "tt_hd",
                                "1080p • بدون علامة مائية",
                                "MP4 • HD",
                                "mp4",
                                hd.to_string(),
                                1080,
                                false,
                                DESKTOP_UA,
                                "tiktok",
                            ));
                        }
                        if let Some(play) = d.get("play").and_then(|v| v.as_str()).filter(|s| s.starts_with("http")) {
                            video_formats.push(make_direct_format(
                                "tt_sd",
                                "720p • بدون علامة مائية",
                                "MP4",
                                "mp4",
                                play.to_string(),
                                720,
                                false,
                                DESKTOP_UA,
                                "tiktok",
                            ));
                        }
                        let mut audio_formats = Vec::new();
                        if let Some(music) = d.get("music").and_then(|v| v.as_str()).filter(|s| s.starts_with("http")) {
                            audio_formats.push(make_direct_format(
                                "tt_mp3",
                                "MP3 • صوت أصلي",
                                "MP3",
                                "mp3",
                                music.to_string(),
                                0,
                                true,
                                DESKTOP_UA,
                                "tiktok",
                            ));
                        }

                        if !video_formats.is_empty() {
                            return Ok(VideoInfo {
                                video_id: d.get("id").and_then(|v| v.as_str()).unwrap_or("tiktok").into(),
                                source_url: url.to_string(),
                                title,
                                author,
                                duration_seconds: dur,
                                thumbnail_url: thumb.clone(),
                                best_thumbnail_url: thumb,
                                view_count: 0,
                                client_used: "tikwm".into(),
                                user_agent: DESKTOP_UA.into(),
                                video_formats,
                                audio_formats,
                                captions: vec![],
                                platform: "TikTok".into(),
                                is_live: false,
                            });
                        }
                    }
                }
            }
        }
    }

    // 2) Fallback: direct page HTML scrape
    let resp = api_client()
        .get(url)
        .header("User-Agent", DESKTOP_UA)
        .send()
        .await?;
    let html = resp.text().await?;
    let play_url = TT_PLAY_RE
        .captures(&html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_json_url(m.as_str()))
        .ok_or_else(|| RustDropError::PlayabilityError("تعذّر استخراج فيديو تيك توك".into()))?;
    let title = TT_DESC_RE
        .captures(&html)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "فيديو تيك توك".into());
    let thumb = TT_COVER_RE
        .captures(&html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_json_url(m.as_str()))
        .unwrap_or_default();

    Ok(VideoInfo {
        video_id: "tiktok".into(),
        source_url: url.to_string(),
        title,
        author: "TikTok".into(),
        duration_seconds: 0,
        thumbnail_url: thumb.clone(),
        best_thumbnail_url: thumb,
        view_count: 0,
        client_used: "tiktok_web".into(),
        user_agent: DESKTOP_UA.into(),
        video_formats: vec![make_direct_format(
            "tt_web",
            "MP4 • فيديو تيك توك",
            "MP4",
            "mp4",
            play_url,
            720,
            false,
            DESKTOP_UA,
            "tiktok_web",
        )],
        audio_formats: vec![],
        captions: vec![],
        platform: "TikTok".into(),
        is_live: false,
    })
}

/// Extract public Instagram Reels / Posts via embed page & OpenGraph fallback.
pub async fn resolve_instagram(url: &str) -> Result<VideoInfo, RustDropError> {
    let base = url.split('?').next().unwrap_or(url).trim_end_matches('/');
    let candidates = [format!("{base}/embed/captioned/"), url.to_string()];

    for target in candidates {
        if let Ok(resp) = api_client()
            .get(&target)
            .header("User-Agent", DESKTOP_UA)
            .header("Accept-Language", "en-US,en;q=0.9")
            .send()
            .await
        {
            if !resp.status().is_success() {
                continue;
            }
            if let Ok(html) = resp.text().await {
                let video_url = OG_VIDEO_RE
                    .captures(&html)
                    .and_then(|c| c.get(1))
                    .map(|m| unescape_html(m.as_str()))
                    .or_else(|| {
                        IG_VIDEO_RE
                            .captures(&html)
                            .and_then(|c| c.get(1))
                            .map(|m| unescape_json_url(m.as_str()))
                    });

                if let Some(vurl) = video_url {
                    if vurl.starts_with("http") {
                        let title = OG_TITLE_RE
                            .captures(&html)
                            .and_then(|c| c.get(1))
                            .map(|m| unescape_html(m.as_str()))
                            .unwrap_or_else(|| "فيديو إنستغرام".into());
                        let thumb = OG_IMAGE_RE
                            .captures(&html)
                            .and_then(|c| c.get(1))
                            .map(|m| unescape_html(m.as_str()))
                            .unwrap_or_default();

                        return Ok(VideoInfo {
                            video_id: "instagram".into(),
                            source_url: url.to_string(),
                            title,
                            author: "Instagram".into(),
                            duration_seconds: 0,
                            thumbnail_url: thumb.clone(),
                            best_thumbnail_url: thumb,
                            view_count: 0,
                            client_used: "instagram".into(),
                            user_agent: DESKTOP_UA.into(),
                            video_formats: vec![make_direct_format(
                                "ig_hd",
                                "1080p • فيديو إنستغرام",
                                "MP4",
                                "mp4",
                                vurl,
                                1080,
                                false,
                                DESKTOP_UA,
                                "instagram",
                            )],
                            audio_formats: vec![],
                            captions: vec![],
                            platform: "Instagram".into(),
                            is_live: false,
                        });
                    }
                }
            }
        }
    }

    Err(RustDropError::PlayabilityError(
        "تعذّر استخراج فيديو إنستغرام (قد يكون الحساب خاصاً)".into(),
    ))
}
