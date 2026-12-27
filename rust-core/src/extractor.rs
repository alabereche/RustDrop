use crate::captions;
use crate::clients::{self, ClientProfile};
use crate::error::RustDropError;
use crate::hls;
use crate::models::{FormatOption, PlaylistInfo, PlaylistItem, ResolveOptions, ResolveResult, VideoInfo};
use crate::platforms;
use crate::session::{api_client, build_cookie_header, generate_cpn, get_visitor_data, stream_client};
use crate::url_parser::{parse_target, ParsedTarget};
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeMap;

static OG_VIDEO_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<meta[^>]+property=["']og:video(?::secure_url|:url)?["'][^>]+content=["']([^"']+)["']"#)
        .expect("valid og:video regex")
});
static OG_TITLE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<meta[^>]+property=["']og:title["'][^>]+content=["']([^"']+)["']"#)
        .expect("valid og:title regex")
});
static OG_IMAGE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<meta[^>]+property=["']og:image["'][^>]+content=["']([^"']+)["']"#)
        .expect("valid og:image regex")
});
static VIDEO_SRC_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<(?:video|source)[^>]+src=["'](https?://[^"']+)["']"#)
        .expect("valid video src regex")
});
static TITLE_TAG_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?is)<title[^>]*>(.*?)</title>"#).expect("valid title regex"));

#[allow(dead_code)]
#[derive(Debug, Clone)]
struct RawFormat {
    itag: i32,
    url: String,
    mime_type: String,
    base_mime: String,
    codecs: String,
    width: u32,
    height: u32,
    fps: u32,
    bitrate: u64,
    content_length: u64,
    quality_label: String,
    is_audio: bool,
    is_video: bool,
    is_drc: bool,
    is_original_audio: bool,
    audio_quality: String,
}

impl RawFormat {
    fn is_mp4(&self) -> bool {
        self.base_mime.starts_with("video/mp4") || self.base_mime.starts_with("audio/mp4")
    }

    fn is_h264(&self) -> bool {
        self.codecs.contains("avc1") || self.codecs.contains("avc3")
    }

    fn is_aac(&self) -> bool {
        self.codecs.contains("mp4a")
    }

    fn is_webm(&self) -> bool {
        self.base_mime.starts_with("video/webm") || self.base_mime.starts_with("audio/webm")
    }

    fn ext(&self) -> &'static str {
        if self.is_audio && !self.is_video {
            if self.is_mp4() {
                "m4a"
            } else if self.is_webm() {
                "webm"
            } else {
                "m4a"
            }
        } else if self.is_webm() {
            "webm"
        } else {
            "mp4"
        }
    }
}

pub async fn resolve_any(
    raw_url: &str,
    options: &ResolveOptions,
) -> Result<ResolveResult, RustDropError> {
    let target = parse_target(raw_url).ok_or(RustDropError::InvalidUrl)?;
    match target {
        ParsedTarget::YouTubeVideo(video_id) => {
            let info = resolve_youtube_video(&video_id, options, &[]).await?;
            Ok(ResolveResult::Video(info))
        }
        ParsedTarget::YouTubePlaylist(playlist_id) => {
            let info = resolve_youtube_playlist(&playlist_id, options).await?;
            Ok(ResolveResult::Playlist(info))
        }
        ParsedTarget::Facebook(url) => Ok(ResolveResult::Video(platforms::resolve_facebook(&url).await?)),
        ParsedTarget::TikTok(url) => Ok(ResolveResult::Video(platforms::resolve_tiktok(&url).await?)),
        ParsedTarget::Instagram(url) => Ok(ResolveResult::Video(
            platforms::resolve_instagram(&url, options.cookies.as_deref()).await?,
        )),
        ParsedTarget::XTwitter(url) => Ok(ResolveResult::Video(platforms::resolve_x_twitter(&url).await?)),
        ParsedTarget::DirectMedia(url) => Ok(ResolveResult::Video(resolve_direct_media(&url).await?)),
        ParsedTarget::WebPage(url) => Ok(ResolveResult::Video(resolve_webpage_media(&url).await?)),
    }
}

pub async fn resolve_youtube_video(
    video_id: &str,
    options: &ResolveOptions,
    exclude_clients: &[String],
) -> Result<VideoInfo, RustDropError> {
    let clients = clients::ordered_clients(options.preferred_client.as_deref(), exclude_clients);
    let visitor_data = get_visitor_data(options.cookies.as_deref()).await;
    let mut errors: Vec<String> = Vec::new();
    let mut saw_login_required = false;
    let mut cached_meta: Option<(String, String, u64, String, u64)> = None;

    for profile in &clients {
        let (eff_version, eff_ua) = clients::effective_version_and_ua(profile);
        match fetch_player_json(video_id, profile, &eff_version, &eff_ua, options, visitor_data.as_deref()).await {
            Ok(json) => {
                let status = json
                    .pointer("/playabilityStatus/status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("UNKNOWN");
                let reason = json
                    .pointer("/playabilityStatus/reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if let Some(meta) = extract_metadata(&json, video_id) {
                    cached_meta = Some(meta);
                }

                if status != "OK" {
                    if status == "LOGIN_REQUIRED" || reason.to_lowercase().contains("sign in") {
                        saw_login_required = true;
                    }
                    errors.push(format!("{}: {} ({})", profile.key, status, reason));
                    continue;
                }

                if let Some(returned_id) = json.pointer("/videoDetails/videoId").and_then(|v| v.as_str()) {
                    if returned_id != video_id {
                        errors.push(format!("{}: mismatched videoId", profile.key));
                        continue;
                    }
                }

                let is_live = json
                    .pointer("/videoDetails/isLive")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);

                let (title, author, duration_seconds, thumbnail_url, view_count) =
                    extract_metadata(&json, video_id)
                        .or_else(|| cached_meta.clone())
                        .unwrap_or_else(|| {
                            (
                                format!("YouTube Video {video_id}"),
                                "YouTube".into(),
                                0,
                                format!("https://i.ytimg.com/vi/{video_id}/hqdefault.jpg"),
                                0,
                            )
                        });

                let captions_list = captions::extract_caption_tracks(&json);

                let streaming = match json.get("streamingData") {
                    Some(s) => s,
                    None => {
                        errors.push(format!("{}: missing streamingData", profile.key));
                        continue;
                    }
                };

                let hls_manifest_url = streaming
                    .get("hlsManifestUrl")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);

                let (mut video_formats, mut audio_formats) = parse_and_pair_formats(
                    streaming,
                    profile,
                    &eff_ua,
                    duration_seconds,
                    hls_manifest_url.as_deref(),
                );

                // Anti-403 live probe (direct -> same-client HLS -> next client)
                let mut direct_ok = false;
                if let Some(probe_fmt) = video_formats
                    .first()
                    .or_else(|| audio_formats.first())
                {
                    match probe_stream_url(&probe_fmt.video_url, &eff_ua).await {
                        ProbeOutcome::Ok | ProbeOutcome::NetworkUncertain => {
                            direct_ok = true;
                        }
                        ProbeOutcome::Rejected(code) => {
                            errors.push(format!("{}: direct probe HTTP {}", profile.key, code));
                            video_formats.clear();
                            audio_formats.clear();
                        }
                    }
                }

                if (!direct_ok || (video_formats.is_empty() && audio_formats.is_empty()))
                    && hls_manifest_url.is_some()
                {
                    let hls_url = hls_manifest_url.as_ref().unwrap();
                    if let Ok((hv, ha)) =
                        build_hls_formats(hls_url, profile, &eff_ua, duration_seconds).await
                    {
                        if !hv.is_empty() || !ha.is_empty() {
                            video_formats = hv;
                            audio_formats = ha;
                            direct_ok = true;
                        }
                    }
                }

                if direct_ok && (!video_formats.is_empty() || !audio_formats.is_empty()) {
                    let best_thumb = format!("https://i.ytimg.com/vi/{video_id}/maxresdefault.jpg");
                    return Ok(VideoInfo {
                        video_id: video_id.to_string(),
                        source_url: format!("https://www.youtube.com/watch?v={video_id}"),
                        title,
                        author,
                        duration_seconds,
                        thumbnail_url,
                        best_thumbnail_url: best_thumb,
                        view_count,
                        client_used: profile.key.to_string(),
                        user_agent: eff_ua,
                        video_formats,
                        audio_formats,
                        captions: captions_list,
                        platform: "YouTube".into(),
                        is_live,
                    });
                }

                errors.push(format!("{}: no playable direct/HLS formats", profile.key));
            }
            Err(e) => {
                errors.push(format!("{}: {}", profile.key, e));
            }
        }
    }

    let detail = errors.join(" | ");
    if saw_login_required {
        return Err(RustDropError::LoginRequired(detail));
    }
    Err(RustDropError::PlayabilityError(if detail.is_empty() {
        "تعذّر استخراج الفيديو من يوتيوب".into()
    } else {
        detail
    }))
}

pub async fn refresh_format_urls(
    video_id: &str,
    target_video_itag: i32,
    target_audio_itag: Option<i32>,
    target_height: u32,
    is_audio_only: bool,
    exclude_clients: &[String],
    options: &ResolveOptions,
) -> Result<(FormatOption, String), RustDropError> {
    let info = resolve_youtube_video(video_id, options, exclude_clients).await?;
    let pool = if is_audio_only {
        &info.audio_formats
    } else {
        &info.video_formats
    };

    let chosen = pool
        .iter()
        .find(|f| f.itag == target_video_itag && f.audio_itag == target_audio_itag)
        .or_else(|| pool.iter().find(|f| f.itag == target_video_itag))
        .or_else(|| {
            if is_audio_only {
                pool.first()
            } else {
                pool.iter()
                    .find(|f| f.height == target_height)
                    .or_else(|| pool.first())
            }
        })
        .cloned()
        .ok_or(RustDropError::NoFormatsFound)?;

    Ok((chosen, info.client_used))
}

enum ProbeOutcome {
    Ok,
    Rejected(u16),
    NetworkUncertain,
}

async fn probe_stream_url(url: &str, user_agent: &str) -> ProbeOutcome {
    let resp = stream_client()
        .get(url)
        .header("User-Agent", user_agent)
        .header("Range", "bytes=0-1")
        .timeout(std::time::Duration::from_secs(7))
        .send()
        .await;
    match resp {
        Ok(r) => {
            let code = r.status().as_u16();
            if code == 200 || code == 206 {
                ProbeOutcome::Ok
            } else if code == 401 || code == 403 || code == 404 || code == 410 {
                ProbeOutcome::Rejected(code)
            } else {
                ProbeOutcome::NetworkUncertain
            }
        }
        Err(_) => ProbeOutcome::NetworkUncertain,
    }
}

async fn fetch_player_json(
    video_id: &str,
    profile: &ClientProfile,
    eff_version: &str,
    eff_ua: &str,
    options: &ResolveOptions,
    visitor_data: Option<&str>,
) -> Result<Value, RustDropError> {
    let cpn = generate_cpn();
    let mut ctx = profile.build_context(&options.hl, &options.gl, visitor_data);
    if let Some(client_obj) = ctx.get_mut("client").and_then(|c| c.as_object_mut()) {
        client_obj.insert("clientVersion".into(), json!(eff_version));
        client_obj.insert("userAgent".into(), json!(eff_ua));
    }

    let payload = json!({
        "videoId": video_id,
        "cpn": cpn,
        "contentCheckOk": true,
        "racyCheckOk": true,
        "context": ctx,
    });

    let mut req = api_client()
        .post(profile.player_endpoint())
        .header("Content-Type", "application/json")
        .header("User-Agent", eff_ua)
        .header("X-YouTube-Client-Name", profile.client_id)
        .header("X-YouTube-Client-Version", eff_version)
        .header("Origin", format!("https://{}", profile.host))
        .header("Referer", format!("https://{}/watch?v={video_id}", profile.host))
        .header("Cookie", build_cookie_header(options.cookies.as_deref()));

    if let Some(vd) = visitor_data {
        if !vd.is_empty() {
            req = req.header("X-Goog-Visitor-Id", vd);
        }
    }

    let resp = req.json(&payload).send().await?;
    let status = resp.status().as_u16();
    if !resp.status().is_success() {
        return Err(RustDropError::HttpStatus(
            status,
            format!("InnerTube {} failed", profile.key),
        ));
    }
    Ok(resp.json().await?)
}

fn extract_metadata(json: &Value, video_id: &str) -> Option<(String, String, u64, String, u64)> {
    let details = json.get("videoDetails")?;
    let title = details
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("YouTube Video")
        .to_string();
    let author = details
        .get("author")
        .and_then(|v| v.as_str())
        .unwrap_or("YouTube")
        .to_string();
    let duration_seconds = details
        .get("lengthSeconds")
        .and_then(|v| {
            v.as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .or_else(|| v.as_u64())
        })
        .unwrap_or(0);
    let view_count = details
        .get("viewCount")
        .and_then(|v| {
            v.as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .or_else(|| v.as_u64())
        })
        .unwrap_or(0);

    let thumbnail_url = details
        .pointer("/thumbnail/thumbnails")
        .and_then(|v| v.as_array())
        .and_then(|arr| {
            arr.iter()
                .max_by_key(|t| t.get("width").and_then(|w| w.as_u64()).unwrap_or(0))
                .and_then(|t| t.get("url").and_then(|u| u.as_str()))
        })
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://i.ytimg.com/vi/{video_id}/hqdefault.jpg"));

    Some((title, author, duration_seconds, thumbnail_url, view_count))
}

fn parse_raw_format(obj: &Value, duration_seconds: u64) -> Option<RawFormat> {
    let url = obj.get("url").and_then(|v| v.as_str())?.to_string();
    if url.is_empty() {
        return None;
    }

    let itag = obj.get("itag").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let mime_type = obj
        .get("mimeType")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (base_mime, codecs) = split_mime_type(&mime_type);
    let is_video = base_mime.starts_with("video/");
    let is_audio = base_mime.starts_with("audio/");
    let width = obj.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let height = obj.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let fps = obj.get("fps").and_then(|v| v.as_u64()).unwrap_or(30) as u32;
    let bitrate = obj
        .get("averageBitrate")
        .or_else(|| obj.get("bitrate"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let raw_len = obj
        .get("contentLength")
        .and_then(|v| {
            v.as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .or_else(|| v.as_u64())
        })
        .unwrap_or(0);
    let content_length = if raw_len > 0 {
        raw_len
    } else if duration_seconds > 0 && bitrate > 0 {
        (bitrate * duration_seconds) / 8
    } else {
        0
    };

    let quality_label = obj
        .get("qualityLabel")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| {
            if height > 0 {
                format!("{height}p")
            } else {
                String::new()
            }
        });

    let audio_quality = obj
        .get("audioQuality")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let is_drc = audio_quality.contains("DRC")
        || obj.get("isDrc").and_then(|v| v.as_bool()).unwrap_or(false);

    let is_original_audio = match obj.get("audioTrack") {
        Some(track) => {
            let is_default = track
                .get("audioIsDefault")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let display = track
                .get("displayName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            is_default || display.contains("original") || display.contains("الأصلي")
        }
        None => true,
    };

    Some(RawFormat {
        itag,
        url,
        mime_type,
        base_mime,
        codecs,
        width,
        height,
        fps,
        bitrate,
        content_length,
        quality_label,
        is_audio,
        is_video,
        is_drc,
        is_original_audio,
        audio_quality,
    })
}

fn split_mime_type(mime: &str) -> (String, String) {
    let base = mime.split(';').next().unwrap_or("").trim().to_lowercase();
    let codecs = mime
        .split("codecs=")
        .nth(1)
        .map(|s| s.trim_matches(&['"', ' ', '\''][..]).to_lowercase())
        .unwrap_or_default();
    (base, codecs)
}

fn parse_and_pair_formats(
    streaming: &Value,
    profile: &ClientProfile,
    eff_ua: &str,
    duration_seconds: u64,
    hls_manifest_url: Option<&str>,
) -> (Vec<FormatOption>, Vec<FormatOption>) {
    let muxed_raw: Vec<RawFormat> = streaming
        .get("formats")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|o| parse_raw_format(o, duration_seconds))
                .collect()
        })
        .unwrap_or_default();

    let adaptive_raw: Vec<RawFormat> = streaming
        .get("adaptiveFormats")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|o| parse_raw_format(o, duration_seconds))
                .collect()
        })
        .unwrap_or_default();

    let mut audio_candidates: Vec<RawFormat> = adaptive_raw
        .iter()
        .filter(|f| f.is_audio && !f.is_video)
        .cloned()
        .collect();
    audio_candidates.sort_by(|a, b| {
        b.is_original_audio
            .cmp(&a.is_original_audio)
            .then_with(|| (!b.is_drc).cmp(&(!a.is_drc)))
            .then_with(|| b.is_aac().cmp(&a.is_aac()))
            .then_with(|| b.bitrate.cmp(&a.bitrate))
    });

    let best_aac_audio = audio_candidates
        .iter()
        .find(|f| f.is_mp4() && f.is_aac())
        .cloned();
    let best_webm_audio = audio_candidates.iter().find(|f| f.is_webm()).cloned();
    let best_any_audio = audio_candidates.first().cloned();

    let mut by_height: BTreeMap<u32, FormatOption> = BTreeMap::new();

    for vf in adaptive_raw.iter().filter(|f| f.is_video && f.height > 0) {
        let paired_audio = if vf.is_mp4() {
            best_aac_audio.as_ref().or(best_any_audio.as_ref())
        } else {
            best_webm_audio.as_ref().or(best_any_audio.as_ref())
        };

        let score = |is_mp4: bool, is_h264: bool, fps: u32, bitrate: u64, is_muxed: bool| {
            let mp4_bonus = if is_mp4 { 40_000_000_000u64 } else { 0 };
            let h264_bonus = if is_h264 { 20_000_000_000u64 } else { 0 };
            let mux_bonus = if is_muxed { 1_000_000_000u64 } else { 0 };
            let fps_bonus = (fps.min(60) as u64) * 10_000_000u64;
            mp4_bonus + h264_bonus + mux_bonus + fps_bonus + bitrate
        };

        let candidate_score = score(vf.is_mp4(), vf.is_h264(), vf.fps, vf.bitrate, false);
        let replace = match by_height.get(&vf.height) {
            None => true,
            Some(existing) => {
                let ex_mp4 = existing.ext == "mp4";
                let ex_h264 = existing.mime_type.contains("avc1");
                let ex_score = score(ex_mp4, ex_h264, existing.fps, existing.bitrate, existing.is_muxed);
                candidate_score > ex_score
            }
        };

        if replace {
            let audio_len = paired_audio.map(|a| a.content_length).unwrap_or(0);
            let final_ext = if vf.is_mp4() { "mp4" } else { "webm" };
            let (label, sub_label) = resolution_labels(vf.height, vf.fps, final_ext);
            let needs_mux = paired_audio.is_some();

            by_height.insert(
                vf.height,
                FormatOption {
                    id: format!("{}_{}_{}", profile.key, vf.itag, paired_audio.map(|a| a.itag).unwrap_or(0)),
                    label,
                    sub_label,
                    ext: final_ext.to_string(),
                    protocol: "https".to_string(),
                    is_audio_only: false,
                    is_muxed: false,
                    itag: vf.itag,
                    height: vf.height,
                    fps: vf.fps,
                    bitrate: vf.bitrate,
                    audio_bitrate: paired_audio.map(|a| a.bitrate).unwrap_or(0),
                    mime_type: vf.mime_type.clone(),
                    video_url: vf.url.clone(),
                    audio_url: paired_audio.map(|a| a.url.clone()),
                    audio_itag: paired_audio.map(|a| a.itag),
                    audio_ext: paired_audio.map(|a| a.ext().to_string()),
                    audio_mime_type: paired_audio.map(|a| a.mime_type.clone()),
                    content_length: vf.content_length,
                    audio_content_length: audio_len,
                    total_size: vf.content_length + audio_len,
                    user_agent: eff_ua.to_string(),
                    client_name: profile.key.to_string(),
                    hls_manifest_url: hls_manifest_url.map(str::to_string),
                    needs_muxing: needs_mux,
                    headers: vec![("User-Agent".into(), eff_ua.to_string())],
                    transcode_to: None,
                    target_bitrate: None,
                },
            );
        }
    }

    for mf in muxed_raw.iter().filter(|f| f.is_video && f.height > 0) {
        let replace = !by_height.contains_key(&mf.height) || mf.height <= 360;
        if replace {
            let (label, sub_label) = resolution_labels(mf.height, mf.fps, "mp4");
            by_height.insert(
                mf.height,
                FormatOption {
                    id: format!("{}_mux_{}", profile.key, mf.itag),
                    label,
                    sub_label,
                    ext: "mp4".to_string(),
                    protocol: "https".to_string(),
                    is_audio_only: false,
                    is_muxed: true,
                    itag: mf.itag,
                    height: mf.height,
                    fps: mf.fps,
                    bitrate: mf.bitrate,
                    audio_bitrate: 0,
                    mime_type: mf.mime_type.clone(),
                    video_url: mf.url.clone(),
                    audio_url: None,
                    audio_itag: None,
                    audio_ext: None,
                    audio_mime_type: None,
                    content_length: mf.content_length,
                    audio_content_length: 0,
                    total_size: mf.content_length,
                    user_agent: eff_ua.to_string(),
                    client_name: profile.key.to_string(),
                    hls_manifest_url: hls_manifest_url.map(str::to_string),
                    needs_muxing: false,
                    headers: vec![("User-Agent".into(), eff_ua.to_string())],
                    transcode_to: None,
                    target_bitrate: None,
                },
            );
        }
    }

    let mut video_formats: Vec<FormatOption> = by_height.into_values().collect();
    video_formats.sort_by(|a, b| b.height.cmp(&a.height));

    // Build rich Audio options: Real MP3 (with ID3 + cover art), OGG Opus, M4A native, WAV!
    let mut audio_formats = Vec::new();

    if let Some(aac) = best_aac_audio.as_ref() {
        // Real MP3 320 / 192 / 128 kbps (decoded via symphonia, encoded via LAME + ID3v2.3 cover art)
        for kbps in [320u32, 192, 128] {
            let est = if duration_seconds > 0 {
                (kbps as u64 * 1000 * duration_seconds) / 8
            } else {
                aac.content_length
            };
            audio_formats.push(FormatOption {
                id: format!("{}_mp3_{}_{}", profile.key, kbps, aac.itag),
                label: format!("MP3 • {kbps} kbps"),
                sub_label: "مع صورة الغلاف ID3".to_string(),
                ext: "mp3".to_string(),
                protocol: "https".to_string(),
                is_audio_only: true,
                is_muxed: true,
                itag: aac.itag,
                height: 0,
                fps: 0,
                bitrate: (kbps as u64) * 1000,
                audio_bitrate: (kbps as u64) * 1000,
                mime_type: "audio/mpeg".to_string(),
                video_url: aac.url.clone(),
                audio_url: None,
                audio_itag: None,
                audio_ext: None,
                audio_mime_type: None,
                content_length: aac.content_length,
                audio_content_length: 0,
                total_size: est,
                user_agent: eff_ua.to_string(),
                client_name: profile.key.to_string(),
                hls_manifest_url: hls_manifest_url.map(str::to_string),
                needs_muxing: false,
                headers: vec![("User-Agent".into(), eff_ua.to_string())],
                transcode_to: Some("mp3".to_string()),
                target_bitrate: Some(kbps),
            });
        }

        // Lossless native M4A (AAC)
        let aac_kbps = (aac.bitrate / 1000).max(128);
        audio_formats.push(FormatOption {
            id: format!("{}_m4a_{}", profile.key, aac.itag),
            label: format!("M4A • {aac_kbps} kbps"),
            sub_label: "AAC أصلي سريع".to_string(),
            ext: "m4a".to_string(),
            protocol: "https".to_string(),
            is_audio_only: true,
            is_muxed: true,
            itag: aac.itag,
            height: 0,
            fps: 0,
            bitrate: aac.bitrate,
            audio_bitrate: aac.bitrate,
            mime_type: aac.mime_type.clone(),
            video_url: aac.url.clone(),
            audio_url: None,
            audio_itag: None,
            audio_ext: None,
            audio_mime_type: None,
            content_length: aac.content_length,
            audio_content_length: 0,
            total_size: aac.content_length,
            user_agent: eff_ua.to_string(),
            client_name: profile.key.to_string(),
            hls_manifest_url: hls_manifest_url.map(str::to_string),
            needs_muxing: false,
            headers: vec![("User-Agent".into(), eff_ua.to_string())],
            transcode_to: None,
            target_bitrate: None,
        });
    }

    // Lossless OGG (Opus) when YouTube provides WebM/Opus (`itag 251/250/249`)
    if let Some(opus_src) = best_webm_audio.as_ref() {
        let kbps = (opus_src.bitrate / 1000).max(96);
        audio_formats.push(FormatOption {
            id: format!("{}_ogg_{}", profile.key, opus_src.itag),
            label: format!("OGG • Opus {kbps} kbps"),
            sub_label: "بدون إعادة ترميز".to_string(),
            ext: "ogg".to_string(),
            protocol: "https".to_string(),
            is_audio_only: true,
            is_muxed: true,
            itag: opus_src.itag,
            height: 0,
            fps: 0,
            bitrate: opus_src.bitrate,
            audio_bitrate: opus_src.bitrate,
            mime_type: "audio/ogg".to_string(),
            video_url: opus_src.url.clone(),
            audio_url: None,
            audio_itag: None,
            audio_ext: None,
            audio_mime_type: None,
            content_length: opus_src.content_length,
            audio_content_length: 0,
            total_size: opus_src.content_length,
            user_agent: eff_ua.to_string(),
            client_name: profile.key.to_string(),
            hls_manifest_url: hls_manifest_url.map(str::to_string),
            needs_muxing: false,
            headers: vec![("User-Agent".into(), eff_ua.to_string())],
            transcode_to: Some("ogg".to_string()),
            target_bitrate: None,
        });
    }

    // Uncompressed WAV option (for editing/DAW)
    if let Some(aac) = best_aac_audio.as_ref() {
        let est_wav = if duration_seconds > 0 {
            duration_seconds * 44_100 * 4
        } else {
            aac.content_length * 8
        };
        audio_formats.push(FormatOption {
            id: format!("{}_wav_{}", profile.key, aac.itag),
            label: "WAV • PCM".to_string(),
            sub_label: "جودة استوديو غير مضغوطة".to_string(),
            ext: "wav".to_string(),
            protocol: "https".to_string(),
            is_audio_only: true,
            is_muxed: true,
            itag: aac.itag,
            height: 0,
            fps: 0,
            bitrate: 1_411_200,
            audio_bitrate: 1_411_200,
            mime_type: "audio/wav".to_string(),
            video_url: aac.url.clone(),
            audio_url: None,
            audio_itag: None,
            audio_ext: None,
            audio_mime_type: None,
            content_length: aac.content_length,
            audio_content_length: 0,
            total_size: est_wav,
            user_agent: eff_ua.to_string(),
            client_name: profile.key.to_string(),
            hls_manifest_url: hls_manifest_url.map(str::to_string),
            needs_muxing: false,
            headers: vec![("User-Agent".into(), eff_ua.to_string())],
            transcode_to: Some("wav".to_string()),
            target_bitrate: None,
        });
    }

    (video_formats, audio_formats)
}

async fn build_hls_formats(
    master_url: &str,
    profile: &ClientProfile,
    eff_ua: &str,
    duration_seconds: u64,
) -> Result<(Vec<FormatOption>, Vec<FormatOption>), RustDropError> {
    let text = hls::fetch_text(master_url, eff_ua).await?;
    let master = hls::parse_master_playlist(master_url, &text);
    let mut video_formats = Vec::new();
    let mut seen_heights = Vec::new();

    for v in &master.variants {
        if v.height == 0 || seen_heights.contains(&v.height) {
            continue;
        }
        seen_heights.push(v.height);
        let audio_match = v.audio_group.as_deref().and_then(|gid| {
            master
                .audio_renditions
                .iter()
                .find(|a| a.group_id == gid && a.is_default)
                .or_else(|| master.audio_renditions.iter().find(|a| a.group_id == gid))
        });

        let est_size = if duration_seconds > 0 && v.bandwidth > 0 {
            (v.bandwidth * duration_seconds) / 8
        } else {
            0
        };
        let (label, sub_label) = resolution_labels(v.height, v.fps, "mp4");
        video_formats.push(FormatOption {
            id: format!("{}_hls_{}", profile.key, v.height),
            label,
            sub_label: format!("{sub_label} • HLS"),
            ext: "mp4".to_string(),
            protocol: "hls".to_string(),
            is_audio_only: false,
            is_muxed: audio_match.is_none(),
            itag: v.height as i32,
            height: v.height,
            fps: v.fps,
            bitrate: v.bandwidth,
            audio_bitrate: 128_000,
            mime_type: "video/mp4".to_string(),
            video_url: v.url.clone(),
            audio_url: audio_match.map(|a| a.url.clone()),
            audio_itag: None,
            audio_ext: audio_match.map(|_| "m4a".to_string()),
            audio_mime_type: audio_match.map(|_| "audio/mp4".to_string()),
            content_length: est_size,
            audio_content_length: 0,
            total_size: est_size,
            user_agent: eff_ua.to_string(),
            client_name: profile.key.to_string(),
            hls_manifest_url: Some(master_url.to_string()),
            needs_muxing: audio_match.is_some(),
            headers: vec![("User-Agent".into(), eff_ua.to_string())],
            transcode_to: None,
            target_bitrate: None,
        });
    }

    let mut audio_formats = Vec::new();
    if let Some(a) = master
        .audio_renditions
        .iter()
        .find(|x| x.is_default)
        .or_else(|| master.audio_renditions.first())
    {
        let est = (128_000u64 * duration_seconds) / 8;
        audio_formats.push(FormatOption {
            id: format!("{}_hls_aud", profile.key),
            label: "M4A • 128 kbps".to_string(),
            sub_label: "AAC • HLS".to_string(),
            ext: "m4a".to_string(),
            protocol: "hls".to_string(),
            is_audio_only: true,
            is_muxed: true,
            itag: 140,
            height: 0,
            fps: 0,
            bitrate: 128_000,
            audio_bitrate: 128_000,
            mime_type: "audio/mp4".to_string(),
            video_url: a.url.clone(),
            audio_url: None,
            audio_itag: None,
            audio_ext: None,
            audio_mime_type: None,
            content_length: est,
            audio_content_length: 0,
            total_size: est,
            user_agent: eff_ua.to_string(),
            client_name: profile.key.to_string(),
            hls_manifest_url: Some(master_url.to_string()),
            needs_muxing: false,
            headers: vec![("User-Agent".into(), eff_ua.to_string())],
            transcode_to: None,
            target_bitrate: None,
        });
    }

    Ok((video_formats, audio_formats))
}

fn resolution_labels(height: u32, fps: u32, ext: &str) -> (String, String) {
    let tag = match height {
        2160.. => format!("{height}p • 4K"),
        1440.. => format!("{height}p • 2K"),
        1080.. => format!("{height}p • Full HD"),
        720.. => format!("{height}p • HD"),
        _ => format!("{height}p"),
    };
    let fps_str = if fps >= 50 { format!(" {fps}fps") } else { String::new() };
    (tag, format!("{}{fps_str}", ext.to_uppercase()))
}

async fn resolve_youtube_playlist(
    playlist_id: &str,
    options: &ResolveOptions,
) -> Result<PlaylistInfo, RustDropError> {
    let profile = clients::web_client_profile();
    let visitor_data = get_visitor_data(options.cookies.as_deref()).await;
    let payload = json!({
        "browseId": format!("VL{playlist_id}"),
        "context": profile.build_context(&options.hl, &options.gl, visitor_data.as_deref()),
    });

    let resp = api_client()
        .post("https://www.youtube.com/youtubei/v1/browse?prettyPrint=false")
        .header("Content-Type", "application/json")
        .header("User-Agent", profile.user_agent)
        .header("X-YouTube-Client-Name", profile.client_id)
        .header("X-YouTube-Client-Version", profile.client_version)
        .header("Cookie", build_cookie_header(options.cookies.as_deref()))
        .json(&payload)
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(RustDropError::HttpStatus(
            resp.status().as_u16(),
            "تعذّر جلب قائمة التشغيل".into(),
        ));
    }

    let json: Value = resp.json().await?;
    let title = json
        .pointer("/metadata/playlistMetadataRenderer/title")
        .and_then(|v| v.as_str())
        .unwrap_or("قائمة تشغيل يوتيوب")
        .to_string();
    let author = json
        .pointer("/header/playlistHeaderRenderer/ownerText/runs/0/text")
        .or_else(|| json.pointer("/header/pageHeaderRenderer/content/pageHeaderViewModel/metadata/contentMetadataViewModel/metadataRows/0/metadataParts/0/text/content"))
        .and_then(|v| v.as_str())
        .unwrap_or("YouTube")
        .to_string();

    let mut items = Vec::new();
    collect_playlist_items(&json, &mut items);

    if items.is_empty() {
        return Err(RustDropError::NoFormatsFound);
    }

    let thumbnail_url = items
        .first()
        .map(|i| i.thumbnail_url.clone())
        .unwrap_or_default();

    Ok(PlaylistInfo {
        id: playlist_id.to_string(),
        title,
        author,
        item_count: items.len(),
        thumbnail_url,
        items,
    })
}

fn collect_playlist_items(val: &Value, out: &mut Vec<PlaylistItem>) {
    if out.len() >= 100 {
        return;
    }
    match val {
        Value::Object(map) => {
            if let Some(renderer) = map.get("playlistVideoRenderer") {
                if let Some(vid) = renderer.get("videoId").and_then(|v| v.as_str()) {
                    if !out.iter().any(|i| i.video_id == vid) {
                        let title = renderer
                            .pointer("/title/runs/0/text")
                            .or_else(|| renderer.pointer("/title/simpleText"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("Video")
                            .to_string();
                        let author = renderer
                            .pointer("/shortBylineText/runs/0/text")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let dur = renderer
                            .get("lengthSeconds")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse::<u64>().ok())
                            .unwrap_or(0);
                        let thumb = format!("https://i.ytimg.com/vi/{vid}/hqdefault.jpg");
                        out.push(PlaylistItem {
                            video_id: vid.to_string(),
                            title,
                            author,
                            duration_seconds: dur,
                            thumbnail_url: thumb,
                            url: format!("https://www.youtube.com/watch?v={vid}"),
                        });
                    }
                }
            }
            for child in map.values() {
                collect_playlist_items(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_playlist_items(child, out);
            }
        }
        _ => {}
    }
}

async fn resolve_direct_media(url: &str) -> Result<VideoInfo, RustDropError> {
    let ua = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Mobile Safari/537.36";
    let lower = url.to_lowercase();
    let is_hls = lower.contains(".m3u8");

    let head = stream_client()
        .head(url)
        .header("User-Agent", ua)
        .send()
        .await
        .ok();
    let size = head
        .as_ref()
        .and_then(|r| r.headers().get("content-length"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    let file_name = url
        .split('?')
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .unwrap_or("video.mp4");
    let ext = file_name
        .rsplit('.')
        .next()
        .map(|s| s.to_lowercase())
        .filter(|s| s.len() <= 5)
        .unwrap_or_else(|| "mp4".into());
    let is_audio = matches!(ext.as_str(), "mp3" | "m4a" | "aac" | "ogg" | "opus" | "wav" | "flac");

    if is_hls {
        let profile = ClientProfile {
            key: "direct",
            client_name: "DIRECT",
            client_version: "1.0",
            client_id: "0",
            user_agent: ua,
            device_make: None,
            device_model: None,
            os_name: None,
            os_version: None,
            android_sdk: None,
            embed_url: None,
            host: "",
        };
        if let Ok(text) = hls::fetch_text(url, ua).await {
            if hls::is_master_playlist(&text) {
                if let Ok((vf, af)) = build_hls_formats(url, &profile, ua, 0).await {
                    if !vf.is_empty() || !af.is_empty() {
                        return Ok(VideoInfo {
                            video_id: "direct_hls".into(),
                            source_url: url.to_string(),
                            title: file_name.to_string(),
                            author: "بث مباشر HLS".into(),
                            duration_seconds: 0,
                            thumbnail_url: String::new(),
                            best_thumbnail_url: String::new(),
                            view_count: 0,
                            client_used: "direct_hls".into(),
                            user_agent: ua.into(),
                            video_formats: vf,
                            audio_formats: af,
                            captions: vec![],
                            platform: "HLS".into(),
                            is_live: false,
                        });
                    }
                }
            }
        }
    }

    let fmt = FormatOption {
        id: "direct_0".into(),
        label: if is_audio {
            format!("{} • صوت مباشر", ext.to_uppercase())
        } else {
            format!("{} • رابط مباشر", ext.to_uppercase())
        },
        sub_label: if is_hls { "HLS" } else { "HTTP مباشر" }.into(),
        ext: if is_hls { "mp4".into() } else { ext },
        protocol: if is_hls { "hls".into() } else { "direct".into() },
        is_audio_only: is_audio,
        is_muxed: true,
        itag: 0,
        height: 0,
        fps: 0,
        bitrate: 0,
        audio_bitrate: 0,
        mime_type: String::new(),
        video_url: url.to_string(),
        audio_url: None,
        audio_itag: None,
        audio_ext: None,
        audio_mime_type: None,
        content_length: size,
        audio_content_length: 0,
        total_size: size,
        user_agent: ua.into(),
        client_name: "direct".into(),
        hls_manifest_url: if is_hls { Some(url.to_string()) } else { None },
        needs_muxing: false,
        headers: vec![("User-Agent".into(), ua.into())],
        transcode_to: None,
        target_bitrate: None,
    };

    Ok(VideoInfo {
        video_id: "direct".into(),
        source_url: url.to_string(),
        title: file_name.to_string(),
        author: "رابط مباشر".into(),
        duration_seconds: 0,
        thumbnail_url: String::new(),
        best_thumbnail_url: String::new(),
        view_count: 0,
        client_used: "direct".into(),
        user_agent: ua.into(),
        video_formats: if is_audio { vec![] } else { vec![fmt.clone()] },
        audio_formats: if is_audio { vec![fmt] } else { vec![] },
        captions: vec![],
        platform: "Direct".into(),
        is_live: false,
    })
}

async fn resolve_webpage_media(url: &str) -> Result<VideoInfo, RustDropError> {
    let ua = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Mobile Safari/537.36";
    let resp = api_client().get(url).header("User-Agent", ua).send().await?;
    if !resp.status().is_success() {
        return Err(RustDropError::HttpStatus(
            resp.status().as_u16(),
            "تعذّر فتح الصفحة".into(),
        ));
    }
    let html = resp.text().await?;
    let media_url = OG_VIDEO_RE
        .captures(&html)
        .and_then(|c| c.get(1))
        .or_else(|| VIDEO_SRC_RE.captures(&html).and_then(|c| c.get(1)))
        .map(|m| m.as_str().replace("&amp;", "&"))
        .ok_or(RustDropError::NoFormatsFound)?;

    let mut info = resolve_direct_media(&media_url).await?;
    if let Some(t) = OG_TITLE_RE
        .captures(&html)
        .and_then(|c| c.get(1))
        .or_else(|| TITLE_TAG_RE.captures(&html).and_then(|c| c.get(1)))
    {
        info.title = t.as_str().trim().to_string();
    }
    if let Some(img) = OG_IMAGE_RE.captures(&html).and_then(|c| c.get(1)) {
        let thumb = img.as_str().replace("&amp;", "&");
        info.thumbnail_url = thumb.clone();
        info.best_thumbnail_url = thumb;
    }
    info.source_url = url.to_string();
    Ok(info)
}
