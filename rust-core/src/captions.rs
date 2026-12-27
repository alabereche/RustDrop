use crate::error::RustDropError;
use crate::models::CaptionTrack;
use crate::session::api_client;
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::Value;

static XML_TEXT_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?s)<text\s+start="([^"]+)"(?:\s+dur="([^"]+)")?[^>]*>(.*?)</text>"#)
        .expect("valid xml caption regex")
});

#[derive(Debug, Clone)]
pub struct CaptionCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

pub fn extract_caption_tracks(player_json: &Value) -> Vec<CaptionTrack> {
    let mut tracks = Vec::new();
    let arr = match player_json
        .pointer("/captions/playerCaptionsTracklistRenderer/captionTracks")
        .and_then(|v| v.as_array())
    {
        Some(a) => a,
        None => return tracks,
    };

    for item in arr {
        let base_url = match item.get("baseUrl").and_then(|v| v.as_str()) {
            Some(u) if !u.is_empty() => u.to_string(),
            _ => continue,
        };
        let lang = item
            .get("languageCode")
            .and_then(|v| v.as_str())
            .unwrap_or("und")
            .to_string();
        let name = item
            .pointer("/name/simpleText")
            .or_else(|| item.pointer("/name/runs/0/text"))
            .and_then(|v| v.as_str())
            .unwrap_or(&lang)
            .to_string();
        let is_auto = item
            .get("kind")
            .and_then(|v| v.as_str())
            .map(|k| k == "asr")
            .unwrap_or(false);

        tracks.push(CaptionTrack {
            language_code: lang,
            name,
            url: base_url,
            is_auto,
        });
    }

    // Prioritize official (non-auto) tracks, then Arabic/English/French
    tracks.sort_by_key(|t| {
        let auto_rank = if t.is_auto { 1 } else { 0 };
        let lang_rank = match t.language_code.as_str() {
            "ar" => 0,
            "en" | "en-US" | "en-GB" => 1,
            "fr" => 2,
            _ => 3,
        };
        (auto_rank, lang_rank)
    });

    tracks
}

pub async fn download_and_format_caption(
    base_url: &str,
    format: &str, // "srt" | "vtt" | "txt"
    output_path: &str,
) -> Result<String, RustDropError> {
    // Request JSON3 first for clean timing + UTF-8; fall back to XML timedtext
    let json3_url = if base_url.contains("fmt=") {
        base_url.to_string()
    } else if base_url.contains('?') {
        format!("{base_url}&fmt=json3")
    } else {
        format!("{base_url}?fmt=json3")
    };

    let cues = match fetch_cues_json3(&json3_url).await {
        Ok(c) if !c.is_empty() => c,
        _ => fetch_cues_xml(base_url).await?,
    };

    if cues.is_empty() {
        return Err(RustDropError::NoFormatsFound);
    }

    let rendered = match format.to_lowercase().as_str() {
        "vtt" => render_vtt(&cues),
        "txt" => render_txt(&cues),
        _ => render_srt(&cues),
    };

    tokio::fs::write(output_path, rendered.as_bytes()).await?;
    Ok(output_path.to_string())
}

async fn fetch_cues_json3(url: &str) -> Result<Vec<CaptionCue>, RustDropError> {
    let resp = api_client()
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36",
        )
        .send()
        .await?;
    if !resp.status().is_success() {
        return Err(RustDropError::HttpStatus(resp.status().as_u16(), "فشل جلب الترجمة".into()));
    }
    let val: Value = resp.json().await?;
    let mut cues = Vec::new();
    if let Some(events) = val.get("events").and_then(|v| v.as_array()) {
        for ev in events {
            let start_ms = ev.get("tStartMs").and_then(|v| v.as_u64()).unwrap_or(0);
            let dur_ms = ev.get("dDurationMs").and_then(|v| v.as_u64()).unwrap_or(2000);
            let segs = match ev.get("segs").and_then(|v| v.as_array()) {
                Some(s) => s,
                None => continue,
            };
            let mut text = String::new();
            for seg in segs {
                if let Some(u) = seg.get("utf8").and_then(|v| v.as_str()) {
                    text.push_str(u);
                }
            }
            let cleaned = text.replace('\n', " ").trim().to_string();
            if !cleaned.is_empty() {
                cues.push(CaptionCue {
                    start_ms,
                    end_ms: start_ms + dur_ms.max(400),
                    text: cleaned,
                });
            }
        }
    }
    Ok(cues)
}

async fn fetch_cues_xml(url: &str) -> Result<Vec<CaptionCue>, RustDropError> {
    let resp = api_client()
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36",
        )
        .send()
        .await?;
    if !resp.status().is_success() {
        return Err(RustDropError::HttpStatus(resp.status().as_u16(), "فشل جلب الترجمة".into()));
    }
    let xml = resp.text().await?;
    let mut cues = Vec::new();
    for cap in XML_TEXT_RE.captures_iter(&xml) {
        let start_s: f64 = cap.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0.0);
        let dur_s: f64 = cap.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(2.0);
        let raw_text = cap.get(3).map(|m| m.as_str()).unwrap_or("");
        let decoded = unescape_html(raw_text).replace('\n', " ").trim().to_string();
        if !decoded.is_empty() {
            let start_ms = (start_s * 1000.0) as u64;
            let end_ms = ((start_s + dur_s.max(0.4)) * 1000.0) as u64;
            cues.push(CaptionCue {
                start_ms,
                end_ms,
                text: decoded,
            });
        }
    }
    Ok(cues)
}

fn unescape_html(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

fn format_ts(ms: u64, comma: bool) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1_000;
    let rem = ms % 1_000;
    let sep = if comma { ',' } else { '.' };
    format!("{h:02}:{m:02}:{s:02}{sep}{rem:03}")
}

pub fn render_srt(cues: &[CaptionCue]) -> String {
    let mut out = String::new();
    for (idx, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            idx + 1,
            format_ts(cue.start_ms, true),
            format_ts(cue.end_ms, true),
            cue.text
        ));
    }
    out
}

pub fn render_vtt(cues: &[CaptionCue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_ts(cue.start_ms, false),
            format_ts(cue.end_ms, false),
            cue.text
        ));
    }
    out
}

pub fn render_txt(cues: &[CaptionCue]) -> String {
    cues.iter()
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_srt_vtt_txt_cleanly() {
        let cues = vec![
            CaptionCue {
                start_ms: 1250,
                end_ms: 4500,
                text: "مرحباً بكم في RustDrop".into(),
            },
            CaptionCue {
                start_ms: 5000,
                end_ms: 7200,
                text: "أسرع محرك تحميل".into(),
            },
        ];
        let srt = render_srt(&cues);
        assert!(srt.contains("00:00:01,250 --> 00:00:04,500"));
        assert!(srt.contains("مرحباً بكم في RustDrop"));

        let vtt = render_vtt(&cues);
        assert!(vtt.starts_with("WEBVTT"));
        assert!(vtt.contains("00:00:05.000 --> 00:00:07.200"));

        let txt = render_txt(&cues);
        assert_eq!(txt, "مرحباً بكم في RustDrop\nأسرع محرك تحميل");
    }
}
