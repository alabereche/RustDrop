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
static OG_VIDEO_REV_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<meta[^>]+content=["']([^"']+)["'][^>]+property=["']og:video(?::secure_url|:url)?["']"#)
        .expect("og video rev regex")
});
static IG_SHORTCODE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"/(?:p|reel|reels|tv)/([A-Za-z0-9_-]{5,32})"#).expect("ig shortcode regex")
});
static IG_VIDEO_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?:"video_url"|"contentUrl"|"playable_url_quality_hd"|"playable_url")\s*:\s*"(https?:[^"]+)""#)
        .expect("ig video regex")
});
static IG_VIDEO_TAG_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<(?:video|source)[^>]+src=["'](https?://[^"']+)["']"#)
        .expect("ig video tag regex")
});
static IG_VERSIONS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#""video_versions"\s*:\s*(\[\{.*?\}\])"#).expect("ig video_versions regex")
});
static IG_LSD_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#""LSD"[^\{]*\{"token"\s*:\s*"([^"]+)""#).expect("ig lsd regex")
});
static IG_CSRF_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#""csrf_token"\s*:\s*"([^"]+)""#).expect("ig csrf regex")
});
static IG_CAPTION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"class=["']CaptionUsername["'][^>]*>([^<]+)<"#).expect("ig author regex")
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

const IG_APP_ID: &str = "936619743392459";
const IG_GRAPHQL_DOC_IDS: &[&str] = &[
    "8845758582119845",
    "10015901848480474",
    "27130156389949648",
];

fn unescape_json_url(raw: &str) -> String {
    let mut s = raw.to_string();
    for _ in 0..3 {
        let next = s
            .replace("\\\\/", "/")
            .replace("\\/", "/")
            .replace("\\u0025", "%")
            .replace("\\u0026", "&")
            .replace("\\u003C", "<")
            .replace("\\u003E", ">")
            .replace("\\u003D", "=")
            .replace("\\u002F", "/")
            .replace("\\u002f", "/")
            .replace("\\u003a", ":")
            .replace("\\u003A", ":")
            .replace("\\u003f", "?")
            .replace("\\u003F", "?")
            .replace("\\u003d", "=")
            .replace("&amp;", "&");
        if next == s {
            break;
        }
        s = next;
    }
    s.trim_end_matches('\\').to_string()
}

fn normalize_escaped_json_html(html: &str) -> String {
    html.replace("\\\\\\\"", "\"")
        .replace("\\\"", "\"")
        .replace("\\\\/", "/")
        .replace("\\/", "/")
        .replace("\\u0026", "&")
        .replace("\\u0025", "%")
        .replace("\\u002F", "/")
        .replace("\\u002f", "/")
        .replace("\\u003d", "=")
        .replace("\\u003D", "=")
}

fn unescape_html(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#x2F;", "/")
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

fn extract_instagram_shortcode(url: &str) -> Option<String> {
    IG_SHORTCODE_RE
        .captures(url)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

/// Convert an Instagram base64-like shortcode into its numeric media PK (`media_id`).
fn instagram_shortcode_to_media_id(shortcode: &str) -> Option<u128> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    if shortcode.is_empty() || shortcode.len() > 20 {
        return None;
    }
    let mut id: u128 = 0;
    for b in shortcode.bytes() {
        let idx = ALPHABET.iter().position(|&c| c == b)? as u128;
        id = id.checked_mul(64)?.checked_add(idx)?;
    }
    Some(id)
}

fn extract_cookie_value(cookie_header: &str, name: &str) -> Option<String> {
    for part in cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim().eq_ignore_ascii_case(name) {
                let val = v.trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn make_ig_format(id: &str, label: &str, sub_label: &str, url: String, height: u32) -> FormatOption {
    let mut fmt = make_direct_format(
        id,
        label,
        sub_label,
        "mp4",
        url,
        height,
        false,
        DESKTOP_UA,
        "instagram",
    );
    fmt.headers
        .push(("Referer".into(), "https://www.instagram.com/".into()));
    fmt
}

fn make_ig_audio_mp3(source_video_url: String) -> FormatOption {
    let mut fmt = make_direct_format(
        "ig_mp3_192",
        "MP3 • 192 kbps",
        "استخراج الصوت + غلاف",
        "mp3",
        source_video_url,
        0,
        true,
        DESKTOP_UA,
        "instagram",
    );
    fmt.headers
        .push(("Referer".into(), "https://www.instagram.com/".into()));
    fmt.transcode_to = Some("mp3".into());
    fmt.target_bitrate = Some(192);
    fmt
}

fn pick_best_from_video_versions(arr: &[Value]) -> Option<(String, u32)> {
    let mut best: Option<(String, u32, u64)> = None;
    for item in arr {
        let Some(url) = item.get("url").and_then(|v| v.as_str()) else {
            continue;
        };
        if !url.starts_with("http") {
            continue;
        }
        let w = item.get("width").and_then(|v| v.as_u64()).unwrap_or(0);
        let h = item.get("height").and_then(|v| v.as_u64()).unwrap_or(0);
        let score = w.saturating_mul(h).max(h);
        if best.as_ref().map(|b| score > b.2).unwrap_or(true) {
            best = Some((url.to_string(), h.min(4320) as u32, score));
        }
    }
    best.map(|(u, h, _)| (u, if h > 0 { h } else { 1080 }))
}

fn build_ig_video_info(
    source_url: &str,
    video_id: String,
    video_url: String,
    height: u32,
    title: String,
    author: String,
    thumb: String,
    duration_seconds: u64,
    view_count: u64,
    client_used: &str,
) -> VideoInfo {
    let quality_label = if height >= 1000 {
        format!("{height}p • فيديو إنستغرام")
    } else if height >= 600 {
        format!("{height}p • HD")
    } else {
        "MP4 • فيديو إنستغرام".to_string()
    };
    let clean_title = if title.trim().is_empty() {
        "فيديو إنستغرام".to_string()
    } else {
        title.chars().take(120).collect()
    };
    let clean_author = if author.trim().is_empty() {
        "Instagram".to_string()
    } else {
        author
    };

    VideoInfo {
        video_id,
        source_url: source_url.to_string(),
        title: clean_title,
        author: clean_author,
        duration_seconds,
        thumbnail_url: thumb.clone(),
        best_thumbnail_url: thumb,
        view_count,
        client_used: client_used.to_string(),
        user_agent: DESKTOP_UA.into(),
        video_formats: vec![make_ig_format(
            "ig_hd",
            &quality_label,
            "MP4 • Instagram",
            video_url.clone(),
            if height > 0 { height } else { 1080 },
        )],
        audio_formats: vec![make_ig_audio_mp3(video_url)],
        captions: vec![],
        platform: "Instagram".into(),
        is_live: false,
    }
}

fn parse_ig_media_json(source_url: &str, fallback_id: &str, media: &Value, client_used: &str) -> Option<VideoInfo> {
    let mut video_url_and_h: Option<(String, u32)> = None;

    if let Some(versions) = media.get("video_versions").and_then(|v| v.as_array()) {
        video_url_and_h = pick_best_from_video_versions(versions);
    }
    if video_url_and_h.is_none() {
        if let Some(u) = media
            .get("video_url")
            .or_else(|| media.get("playable_url_quality_hd"))
            .or_else(|| media.get("playable_url"))
            .and_then(|v| v.as_str())
            .filter(|s| s.starts_with("http"))
        {
            let h = media
                .pointer("/dimensions/height")
                .or_else(|| media.get("original_height"))
                .and_then(|v| v.as_u64())
                .unwrap_or(1080) as u32;
            video_url_and_h = Some((unescape_json_url(u), h));
        }
    }

    // Check carousel / sidecar children for the first video item
    if video_url_and_h.is_none() {
        if let Some(edges) = media
            .pointer("/edge_sidecar_to_children/edges")
            .and_then(|v| v.as_array())
        {
            for edge in edges {
                if let Some(node) = edge.get("node") {
                    if let Some(info) = parse_ig_media_json(source_url, fallback_id, node, client_used) {
                        return Some(info);
                    }
                }
            }
        }
        if let Some(items) = media.get("carousel_media").and_then(|v| v.as_array()) {
            for item in items {
                if let Some(info) = parse_ig_media_json(source_url, fallback_id, item, client_used) {
                    return Some(info);
                }
            }
        }
    }

    let (vurl, height) = video_url_and_h?;

    let caption = media
        .pointer("/edge_media_to_caption/edges/0/node/text")
        .or_else(|| media.pointer("/caption/text"))
        .and_then(|v| v.as_str())
        .unwrap_or("فيديو إنستغرام")
        .to_string();

    let author = media
        .pointer("/owner/username")
        .or_else(|| media.pointer("/user/username"))
        .and_then(|v| v.as_str())
        .unwrap_or("Instagram")
        .to_string();

    let thumb = media
        .get("display_url")
        .or_else(|| media.get("thumbnail_src"))
        .or_else(|| media.pointer("/image_versions2/candidates/0/url"))
        .and_then(|v| v.as_str())
        .map(unescape_json_url)
        .unwrap_or_default();

    let duration = media
        .get("video_duration")
        .and_then(|v| v.as_f64())
        .map(|f| f.round() as u64)
        .unwrap_or(0);

    let views = media
        .get("video_view_count")
        .or_else(|| media.get("video_play_count"))
        .or_else(|| media.get("play_count"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let shortcode = media
        .get("shortcode")
        .or_else(|| media.get("code"))
        .and_then(|v| v.as_str())
        .unwrap_or(fallback_id)
        .to_string();

    Some(build_ig_video_info(
        source_url,
        shortcode,
        vurl,
        height,
        caption,
        author,
        thumb,
        duration,
        views,
        client_used,
    ))
}

fn extract_ig_from_html(html: &str, source_url: &str, fallback_id: &str, client_used: &str) -> Option<VideoInfo> {
    let normalized = normalize_escaped_json_html(html);

    let mut video_candidate: Option<(String, u32)> = None;

    // 1) Try `video_versions` JSON array (highest resolution MP4)
    if let Some(m) = IG_VERSIONS_RE.captures(&normalized).and_then(|c| c.get(1)) {
        if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(m.as_str()) {
            video_candidate = pick_best_from_video_versions(&arr);
        }
    }

    // 2) Try JSON keys (`video_url`, `contentUrl`, `playable_url_quality_hd`, `playable_url`)
    if video_candidate.is_none() {
        for hay in [&normalized, html] {
            if let Some(m) = IG_VIDEO_RE.captures(hay).and_then(|c| c.get(1)) {
                let u = unescape_json_url(m.as_str());
                if u.starts_with("http") && !u.contains("blank.mp4") {
                    video_candidate = Some((u, 1080));
                    break;
                }
            }
        }
    }

    // 3) Try OpenGraph meta tags (both attribute orders)
    if video_candidate.is_none() {
        if let Some(m) = OG_VIDEO_RE
            .captures(html)
            .or_else(|| OG_VIDEO_REV_RE.captures(html))
            .and_then(|c| c.get(1))
        {
            let u = unescape_html(m.as_str());
            if u.starts_with("http") {
                video_candidate = Some((u, 1080));
            }
        }
    }

    // 4) Try direct <video src="..."> / <source src="...">
    if video_candidate.is_none() {
        if let Some(m) = IG_VIDEO_TAG_RE.captures(html).and_then(|c| c.get(1)) {
            let u = unescape_html(m.as_str());
            if u.starts_with("http") && !u.starts_with("blob:") {
                video_candidate = Some((u, 720));
            }
        }
    }

    let (vurl, height) = video_candidate?;

    let title = OG_TITLE_RE
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_html(m.as_str()))
        .unwrap_or_else(|| "فيديو إنستغرام".into());

    let author = IG_CAPTION_RE
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_html(m.as_str().trim()))
        .unwrap_or_else(|| "Instagram".into());

    let thumb = OG_IMAGE_RE
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_html(m.as_str()))
        .unwrap_or_default();

    Some(build_ig_video_info(
        source_url,
        fallback_id.to_string(),
        vurl,
        height,
        title,
        author,
        thumb,
        0,
        0,
        client_used,
    ))
}

async fn resolve_instagram_share_redirect(url: &str, cookie: Option<&str>) -> String {
    let mut req = api_client()
        .get(url)
        .header("User-Agent", DESKTOP_UA)
        .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
        .header("Accept-Language", "en-US,en;q=0.9");
    if let Some(c) = cookie {
        req = req.header("Cookie", c);
    }
    if let Ok(resp) = req.send().await {
        let final_url = resp.url().as_str().to_string();
        if extract_instagram_shortcode(&final_url).is_some() {
            return final_url;
        }
    }
    url.to_string()
}

/// Extract public (or cookie-authenticated) Instagram Reels / Posts / TV / Share URLs
/// using multi-strategy fallbacks: `/share/` redirect resolution, `/embed/captioned/` &
/// `/embed/` Comet SSR double-escaped JSON parser, GraphQL `doc_id` rotation, and
/// `/api/v1/media/{id}/info/` via shortcode->media_id decoding.
pub async fn resolve_instagram(
    url: &str,
    user_cookies: Option<&str>,
) -> Result<VideoInfo, RustDropError> {
    let cookie = user_cookies
        .map(str::trim)
        .filter(|s| !s.is_empty());

    // 1) Resolve `/share/reel/...` or `/share/...` redirects to canonical `/reel/SHORTCODE/`
    let effective_url = if url.contains("/share/") || url.contains("instagr.am/") {
        resolve_instagram_share_redirect(url, cookie).await
    } else {
        url.to_string()
    };

    let shortcode = extract_instagram_shortcode(&effective_url);
    let fallback_id = shortcode.clone().unwrap_or_else(|| "instagram".into());
    let mut scraped_lsd: Option<String> = None;
    let mut scraped_csrf: Option<String> = cookie.and_then(|c| extract_cookie_value(c, "csrftoken"));

    // 2) Try embed & main web pages with modern Sec-Fetch headers + double-escaped JSON parsing
    let mut candidates: Vec<(String, &'static str)> = Vec::new();
    if let Some(ref code) = shortcode {
        candidates.push((format!("https://www.instagram.com/reel/{code}/embed/captioned/"), "ig_embed_reel"));
        candidates.push((format!("https://www.instagram.com/p/{code}/embed/captioned/"), "ig_embed_cap"));
        candidates.push((format!("https://www.instagram.com/p/{code}/embed/"), "ig_embed"));
        candidates.push((format!("https://www.instagram.com/reel/{code}/"), "ig_web"));
    } else {
        let base = effective_url.split('?').next().unwrap_or(&effective_url).trim_end_matches('/');
        candidates.push((format!("{base}/embed/captioned/"), "ig_embed_cap"));
        candidates.push((format!("{base}/embed/"), "ig_embed"));
        candidates.push((effective_url.clone(), "ig_web"));
    }

    for (target, tag) in candidates {
        let mut req = api_client()
            .get(&target)
            .header("User-Agent", DESKTOP_UA)
            .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8")
            .header("Accept-Language", "en-US,en;q=0.9")
            .header("Sec-Fetch-Dest", if target.contains("/embed") { "iframe" } else { "document" })
            .header("Sec-Fetch-Mode", "navigate")
            .header("Sec-Fetch-Site", "none")
            .header("Upgrade-Insecure-Requests", "1");
        if let Some(c) = cookie {
            req = req.header("Cookie", c);
        }
        if let Ok(resp) = req.send().await {
            if !resp.status().is_success() {
                continue;
            }
            if let Ok(html) = resp.text().await {
                if scraped_lsd.is_none() {
                    scraped_lsd = IG_LSD_RE.captures(&html).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
                }
                if scraped_csrf.is_none() {
                    scraped_csrf = IG_CSRF_RE.captures(&html).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
                }
                if let Some(info) = extract_ig_from_html(&html, url, &fallback_id, tag) {
                    return Ok(info);
                }
            }
        }
    }

    // 3) Try Instagram GraphQL Relay query with multiple doc_ids
    if let Some(ref code) = shortcode {
        let lsd = scraped_lsd.unwrap_or_else(|| "AVqbxe3J_YA".to_string());
        let variables = format!(r#"{{"shortcode":"{code}","fetch_tagged_user_count":null,"hoisted_comment_id":null,"hoisted_reply_id":null}}"#);

        for doc_id in IG_GRAPHQL_DOC_IDS {
            let mut req = api_client()
                .post("https://www.instagram.com/api/graphql")
                .header("User-Agent", DESKTOP_UA)
                .header("Accept", "*/*")
                .header("Accept-Language", "en-US,en;q=0.9")
                .header("Content-Type", "application/x-www-form-urlencoded")
                .header("Origin", "https://www.instagram.com")
                .header("Referer", format!("https://www.instagram.com/reel/{code}/"))
                .header("Sec-Fetch-Dest", "empty")
                .header("Sec-Fetch-Mode", "cors")
                .header("Sec-Fetch-Site", "same-origin")
                .header("X-IG-App-ID", IG_APP_ID)
                .header("X-ASBD-ID", "198387")
                .header("X-FB-LSD", &lsd)
                .header("X-Requested-With", "XMLHttpRequest")
                .form(&[
                    ("lsd", lsd.as_str()),
                    ("doc_id", *doc_id),
                    ("variables", variables.as_str()),
                ]);
            if let Some(ref csrf) = scraped_csrf {
                req = req.header("X-CSRFToken", csrf);
            }
            if let Some(c) = cookie {
                req = req.header("Cookie", c);
            }

            if let Ok(resp) = req.send().await {
                if !resp.status().is_success() {
                    continue;
                }
                if let Ok(json) = resp.json::<Value>().await {
                    let media = json
                        .pointer("/data/xdt_shortcode_media")
                        .or_else(|| json.pointer("/data/shortcode_media"));
                    if let Some(m) = media {
                        if let Some(info) = parse_ig_media_json(url, code, m, "ig_graphql") {
                            return Ok(info);
                        }
                    }
                }
            }
        }

        // 4) Try `/api/v1/media/{media_id}/info/` (especially strong when user provides Cookies)
        if let Some(media_id) = instagram_shortcode_to_media_id(code) {
            let api_url = format!("https://www.instagram.com/api/v1/media/{media_id}/info/");
            let mut req = api_client()
                .get(&api_url)
                .header("User-Agent", DESKTOP_UA)
                .header("Accept", "*/*")
                .header("X-IG-App-ID", IG_APP_ID)
                .header("X-ASBD-ID", "198387")
                .header("X-Requested-With", "XMLHttpRequest")
                .header("Referer", format!("https://www.instagram.com/reel/{code}/"));
            if let Some(ref csrf) = scraped_csrf {
                req = req.header("X-CSRFToken", csrf);
            }
            if let Some(c) = cookie {
                req = req.header("Cookie", c);
            }
            if let Ok(resp) = req.send().await {
                if resp.status().is_success() {
                    if let Ok(json) = resp.json::<Value>().await {
                        if let Some(item) = json.pointer("/items/0") {
                            if let Some(info) = parse_ig_media_json(url, code, item, "ig_api_v1") {
                                return Ok(info);
                            }
                        }
                    }
                }
            }
        }
    }

    let hint = if cookie.is_some() {
        "تعذّر استخراج فيديو إنستغرام (قد يكون الحساب خاصاً أو Cookies منتهية الصلاحية)"
    } else {
        "تعذّر استخراج فيديو إنستغرام تلقائياً (إنستغرام يطلب تسجيل الدخول لبعض الـ Reels؛ يمكنك إضافة Cookies في الإعدادات المتقدمة)"
    };
    Err(RustDropError::PlayabilityError(hint.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_instagram_shortcode_and_media_id() {
        assert_eq!(
            extract_instagram_shortcode("https://www.instagram.com/reel/C5Abc_12-xy/?igsh=123"),
            Some("C5Abc_12-xy".into())
        );
        assert_eq!(
            extract_instagram_shortcode("https://www.instagram.com/reels/D9xyz12345/"),
            Some("D9xyz12345".into())
        );
        assert_eq!(
            extract_instagram_shortcode("https://www.instagram.com/someuser/p/B_k5q123456/"),
            Some("B_k5q123456".into())
        );
        assert_eq!(instagram_shortcode_to_media_id("B"), Some(1));
        assert_eq!(instagram_shortcode_to_media_id("BA"), Some(64));
    }

    #[test]
    fn parses_double_escaped_comet_ssr_video_url() {
        let html = r#"<script>var data = "{\"video_url\":\"https:\\\/\\\/scontent.cdninstagram.com\\\/v\\\/t50.mp4?a=1\u0026b=2\"}";</script>"#;
        let info = extract_ig_from_html(html, "https://www.instagram.com/reel/ABC123/", "ABC123", "ig_embed")
            .expect("should extract double-escaped video_url");
        assert_eq!(
            info.video_formats[0].video_url,
            "https://scontent.cdninstagram.com/v/t50.mp4?a=1&b=2"
        );
        assert_eq!(info.audio_formats.len(), 1);
        assert_eq!(info.audio_formats[0].transcode_to.as_deref(), Some("mp3"));
    }

    #[test]
    fn parses_reversed_og_video_meta_tag() {
        let html = r#"<meta content="https://cdn.example.com/reel.mp4?x=1&amp;y=2" property="og:video:secure_url" />"#;
        let info = extract_ig_from_html(html, "https://www.instagram.com/p/XYZ999/", "XYZ999", "ig_web")
            .expect("should extract reversed og:video tag");
        assert_eq!(info.video_formats[0].video_url, "https://cdn.example.com/reel.mp4?x=1&y=2");
    }

    #[test]
    fn parses_graphql_media_with_video_versions() {
        let json: Value = serde_json::from_str(r#"{
            "shortcode": "REEL1",
            "video_duration": 14.6,
            "video_view_count": 5400,
            "owner": {"username": "rust_dev"},
            "caption": {"text": "تجربة إنستغرام"},
            "display_url": "https://cdn.example.com/cover.jpg",
            "video_versions": [
                {"width": 360, "height": 640, "url": "https://cdn.example.com/low.mp4"},
                {"width": 1080, "height": 1920, "url": "https://cdn.example.com/hd.mp4"}
            ]
        }"#).unwrap();
        let info = parse_ig_media_json("https://www.instagram.com/reel/REEL1/", "REEL1", &json, "ig_graphql")
            .expect("should parse video_versions");
        assert_eq!(info.video_formats[0].video_url, "https://cdn.example.com/hd.mp4");
        assert_eq!(info.video_formats[0].height, 1920);
        assert_eq!(info.author, "rust_dev");
        assert_eq!(info.duration_seconds, 15);
    }
}

