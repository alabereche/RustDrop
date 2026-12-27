use once_cell::sync::Lazy;
use regex::Regex;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedTarget {
    YouTubeVideo(String),
    YouTubePlaylist(String),
    DirectMedia(String),
    WebPage(String),
}

static VIDEO_ID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[A-Za-z0-9_-]{11}$").expect("valid video id regex"));

static PLAYLIST_ID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[A-Za-z0-9_-]{10,64}$").expect("valid playlist id regex"));

static URL_IN_TEXT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"https?://[^\s<>"']+"#).expect("valid url regex"));

pub fn extract_first_url(input: &str) -> String {
    let trimmed = input.trim();
    if let Some(m) = URL_IN_TEXT_RE.find(trimmed) {
        return m
            .as_str()
            .trim_end_matches(&['.', ',', ')', ']', '!', '?', '؟', '؛', ';', '\''][..])
            .to_string();
    }
    trimmed.to_string()
}

pub fn parse_target(raw: &str) -> Option<ParsedTarget> {
    let input = extract_first_url(raw);
    if input.is_empty() {
        return None;
    }

    // Bare 11-character YouTube video ID
    if VIDEO_ID_RE.is_match(&input) {
        return Some(ParsedTarget::YouTubeVideo(input));
    }

    let url_str = if input.starts_with("http://") || input.starts_with("https://") {
        input.clone()
    } else if input.contains('.') && !input.contains(' ') {
        format!("https://{input}")
    } else {
        return None;
    };

    let parsed = Url::parse(&url_str).ok()?;
    let host = parsed.host_str()?.to_lowercase();
    let path = parsed.path();

    // Check YouTube domains
    let is_youtube = host == "youtu.be"
        || host == "youtube.com"
        || host == "www.youtube.com"
        || host == "m.youtube.com"
        || host == "music.youtube.com"
        || host == "www.youtube-nocookie.com"
        || host == "youtube-nocookie.com";

    if is_youtube {
        // Explicit playlist page (not a watch URL with a video ID)
        if path.starts_with("/playlist") {
            if let Some((_, list_id)) = parsed.query_pairs().find(|(k, _)| k == "list") {
                if PLAYLIST_ID_RE.is_match(&list_id) {
                    return Some(ParsedTarget::YouTubePlaylist(list_id.into_owned()));
                }
            }
        }

        if let Some(id) = extract_youtube_video_id(&parsed, &host, path) {
            return Some(ParsedTarget::YouTubeVideo(id));
        }

        // Watch URL carrying only list=
        if let Some((_, list_id)) = parsed.query_pairs().find(|(k, _)| k == "list") {
            if PLAYLIST_ID_RE.is_match(&list_id) {
                return Some(ParsedTarget::YouTubePlaylist(list_id.into_owned()));
            }
        }
        return None;
    }

    // Direct media links (including HLS .m3u8)
    let lower_path = path.to_lowercase();
    let media_exts = [
        ".mp4", ".m4a", ".webm", ".mov", ".mkv", ".avi", ".mp3", ".aac", ".ogg", ".opus", ".wav",
        ".flac", ".m3u8", ".ts",
    ];
    if media_exts.iter().any(|ext| lower_path.ends_with(ext)) {
        return Some(ParsedTarget::DirectMedia(url_str));
    }

    if parsed.scheme() == "http" || parsed.scheme() == "https" {
        return Some(ParsedTarget::WebPage(url_str));
    }

    None
}

fn extract_youtube_video_id(parsed: &Url, host: &str, path: &str) -> Option<String> {
    if host == "youtu.be" {
        let candidate = path.trim_start_matches('/').split('/').next()?;
        if VIDEO_ID_RE.is_match(candidate) {
            return Some(candidate.to_string());
        }
    }

    if let Some((_, v)) = parsed.query_pairs().find(|(k, _)| k == "v") {
        let candidate = v.trim();
        if VIDEO_ID_RE.is_match(candidate) {
            return Some(candidate.to_string());
        }
    }

    for prefix in ["/shorts/", "/embed/", "/live/", "/v/", "/e/"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            let candidate = rest.split('/').next()?;
            if VIDEO_ID_RE.is_match(candidate) {
                return Some(candidate.to_string());
            }
        }
    }

    None
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r' | '\t' => ' ',
            c if c.is_control() => ' ',
            other => other,
        })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches('.').trim();
    if trimmed.is_empty() {
        return "RustDrop_Video".to_string();
    }
    trimmed.chars().take(100).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_youtube_formats() {
        assert_eq!(
            parse_target("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            Some(ParsedTarget::YouTubeVideo("dQw4w9WgXcQ".into()))
        );
        assert_eq!(
            parse_target("https://youtu.be/dQw4w9WgXcQ?t=42"),
            Some(ParsedTarget::YouTubeVideo("dQw4w9WgXcQ".into()))
        );
        assert_eq!(
            parse_target("https://youtube.com/shorts/abcdefghijk?feature=share"),
            Some(ParsedTarget::YouTubeVideo("abcdefghijk".into()))
        );
        assert_eq!(
            parse_target("https://m.youtube.com/live/1234567890_"),
            Some(ParsedTarget::YouTubeVideo("1234567890_".into()))
        );
        assert_eq!(
            parse_target("https://music.youtube.com/watch?v=dQw4w9WgXcQ&list=RDAMVM"),
            Some(ParsedTarget::YouTubeVideo("dQw4w9WgXcQ".into()))
        );
        assert_eq!(
            parse_target("Check this video https://youtu.be/dQw4w9WgXcQ!"),
            Some(ParsedTarget::YouTubeVideo("dQw4w9WgXcQ".into()))
        );
        assert_eq!(
            parse_target("https://www.youtube.com/playlist?list=PLrAXtmErZgOeiKm4sgNOknGvNjby9efdf"),
            Some(ParsedTarget::YouTubePlaylist(
                "PLrAXtmErZgOeiKm4sgNOknGvNjby9efdf".into()
            ))
        );
        assert_eq!(
            parse_target("https://cdn.example.com/videos/demo.mp4?token=123"),
            Some(ParsedTarget::DirectMedia(
                "https://cdn.example.com/videos/demo.mp4?token=123".into()
            ))
        );
        assert_eq!(
            parse_target("https://cdn.example.com/live/master.m3u8"),
            Some(ParsedTarget::DirectMedia(
                "https://cdn.example.com/live/master.m3u8".into()
            ))
        );
    }

    #[test]
    fn sanitizes_arabic_and_special_chars() {
        assert_eq!(
            sanitize_filename("شرح لغة رست: 2026 / كامل؟"),
            "شرح لغة رست 2026 كامل؟".replace('؟', "؟")
        );
    }
}
