use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub ok: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub error_code: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error: None,
            error_code: None,
        }
    }

    pub fn err(code: &str, msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(msg.into()),
            error_code: Some(code.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveOptions {
    #[serde(default)]
    pub cookies: Option<String>,
    #[serde(default = "default_hl")]
    pub hl: String,
    #[serde(default = "default_gl")]
    pub gl: String,
    #[serde(default)]
    pub preferred_client: Option<String>,
}

fn default_hl() -> String {
    "ar".to_string()
}

fn default_gl() -> String {
    "DZ".to_string()
}

impl Default for ResolveOptions {
    fn default() -> Self {
        Self {
            cookies: None,
            hl: default_hl(),
            gl: default_gl(),
            preferred_client: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum ResolveResult {
    #[serde(rename = "video")]
    Video(VideoInfo),
    #[serde(rename = "playlist")]
    Playlist(PlaylistInfo),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptionTrack {
    pub language_code: String,
    pub name: String,
    pub url: String,
    pub is_auto: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistInfo {
    pub id: String,
    pub title: String,
    pub author: String,
    pub item_count: usize,
    pub thumbnail_url: String,
    pub items: Vec<PlaylistItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistItem {
    pub video_id: String,
    pub title: String,
    pub author: String,
    pub duration_seconds: u64,
    pub thumbnail_url: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoInfo {
    pub video_id: String,
    pub source_url: String,
    pub title: String,
    pub author: String,
    pub duration_seconds: u64,
    pub thumbnail_url: String,
    #[serde(default)]
    pub best_thumbnail_url: String,
    pub view_count: u64,
    pub client_used: String,
    pub user_agent: String,
    pub video_formats: Vec<FormatOption>,
    pub audio_formats: Vec<FormatOption>,
    #[serde(default)]
    pub captions: Vec<CaptionTrack>,
    #[serde(default = "default_platform")]
    pub platform: String,
    pub is_live: bool,
}

fn default_platform() -> String {
    "YouTube".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatOption {
    pub id: String,
    pub label: String,
    pub sub_label: String,
    pub ext: String,
    pub protocol: String, // "https" | "hls" | "direct"
    pub is_audio_only: bool,
    pub is_muxed: bool,
    pub itag: i32,
    pub height: u32,
    pub fps: u32,
    pub bitrate: u64,
    pub audio_bitrate: u64,
    pub mime_type: String,
    pub video_url: String,
    pub audio_url: Option<String>,
    pub audio_itag: Option<i32>,
    pub audio_ext: Option<String>,
    pub audio_mime_type: Option<String>,
    pub content_length: u64,
    pub audio_content_length: u64,
    pub total_size: u64,
    pub user_agent: String,
    pub client_name: String,
    pub hls_manifest_url: Option<String>,
    pub needs_muxing: bool,
    pub headers: Vec<(String, String)>,
    #[serde(default)]
    pub transcode_to: Option<String>, // "mp3" | "ogg" | "wav"
    #[serde(default)]
    pub target_bitrate: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub task_id: String,
    pub source_url: String,
    pub video_id: String,
    pub output_dir: String,
    pub file_name: String,
    pub format: FormatOption,
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
    #[serde(default)]
    pub cookies: Option<String>,
    #[serde(default)]
    pub hl: Option<String>,
    #[serde(default)]
    pub gl: Option<String>,
}

fn default_concurrency() -> usize {
    4
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadSnapshot {
    pub task_id: String,
    pub status: String, // "downloading" | "paused" | "cancelled" | "ready_to_mux" | "completed" | "failed"
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub progress: f32,
    pub speed_bps: u64,
    pub eta_seconds: u64,
    pub video_path: Option<String>,
    pub audio_path: Option<String>,
    pub final_ext: String,
    pub needs_muxing: bool,
    pub phase: String, // "video" | "audio" | "hls" | "done"
    pub error: Option<String>,
}
