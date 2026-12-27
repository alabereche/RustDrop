use once_cell::sync::Lazy;
use regex::Regex;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedTarget {
    YouTubeVideo(String),
    YouTubePlaylist(String),
    Facebook(String),
    TikTok(String),
    Instagram(String),
    XTwitter(String),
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

    let is_youtube = host == "youtu.be"
        || host == "youtube.com"
        || host == "www.youtube.com"
        || host == "m.youtube.com"
        || host == "music.youtube.com"
        || host == "www.youtube-nocookie.com"
        || host == "youtube-nocookie.com";

    if is_youtube {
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
        if let Some((_, list_id)) = parsed.query_pairs().find(|(k, _)| k == "list") {
            if PLAYLIST_ID_RE.is_match(&list_id) {
                return Some(ParsedTarget::YouTubePlaylist(list_id.into_owned()));
            }
        }
        return None;
    }

    if host == "fb.watch"
        || host.ends_with("facebook.com")
        || host == "fb.com"
        || host == "www.fb.com"
    {
        return Some(ParsedTarget::Facebook(url_str));
    }

    if host.ends_with("tiktok.com") {
        return Some(ParsedTarget::TikTok(url_str));
    }

    if host.ends_with("instagram.com") || host == "instagr.am" {
        return Some(ParsedTarget::Instagram(url_str));
    }

    if host == "x.com"
        || host == "www.x.com"
        || host.ends_with("twitter.com")
        || host == "vxtwitter.com"
        || host == "fxtwitter.com"
    {
        return Some(ParsedTarget::XTwitter(url_str));
    }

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
    fn parses_all_platforms() {
        assert_eq!(
            parse_target("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            Some(ParsedTarget::YouTubeVideo("dQw4w9WgXcQ".into()))
        );
        assert_eq!(
            parse_target("Check this video https://youtu.be/dQw4w9WgXcQ!"),
            Some(ParsedTarget::YouTubeVideo("dQw4w9WgXcQ".into()))
        );
        assert_eq!(
            parse_target("https://www.facebook.com/reel/1234567890"),
            Some(ParsedTarget::Facebook("https://www.facebook.com/reel/1234567890".into()))
        );
        assert_eq!(
            parse_target("https://vm.tiktok.com/ZM1234567/"),
            Some(ParsedTarget::TikTok("https://vm.tiktok.com/ZM1234567/".into()))
        );
        assert_eq!(
            parse_target("https://www.instagram.com/reel/C12345/"),
            Some(ParsedTarget::Instagram("https://www.instagram.com/reel/C12345/".into()))
        );
        assert_eq!(
            parse_target("https://x.com/user/status/123456789012345"),
            Some(ParsedTarget::XTwitter("https://x.com/user/status/123456789012345".into()))
        );
    }
}
