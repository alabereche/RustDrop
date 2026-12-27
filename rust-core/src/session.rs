use once_cell::sync::Lazy;
use rand::Rng;
use reqwest::Client;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

const CPN_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const VISITOR_TTL: Duration = Duration::from_secs(6 * 60 * 60);

static HTTP_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .pool_max_idle_per_host(12)
        .tcp_keepalive(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .expect("reqwest client builds cleanly")
});

static STREAM_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(45))
        .pool_max_idle_per_host(16)
        .tcp_keepalive(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .expect("stream client builds cleanly")
});

struct CachedVisitor {
    data: String,
    fetched_at: Instant,
}

static VISITOR_CACHE: Lazy<Mutex<Option<CachedVisitor>>> = Lazy::new(|| Mutex::new(None));

pub fn api_client() -> &'static Client {
    &HTTP_CLIENT
}

pub fn stream_client() -> &'static Client {
    &STREAM_CLIENT
}

/// Generate a 16-character Client Playback Nonce (cpn) just like first-party YouTube apps.
pub fn generate_cpn() -> String {
    let mut rng = rand::thread_rng();
    (0..16)
        .map(|_| {
            let idx = rng.gen_range(0..CPN_ALPHABET.len());
            CPN_ALPHABET[idx] as char
        })
        .collect()
}

/// Build standard Cookie header ensuring YouTube consent cookie (`SOCS`) is present.
pub fn build_cookie_header(user_cookies: Option<&str>) -> String {
    match user_cookies.map(str::trim).filter(|s| !s.is_empty()) {
        Some(c) if c.contains("SOCS=") => c.to_string(),
        Some(c) => format!("SOCS=CAISAiAD; {c}"),
        None => "SOCS=CAISAiAD".to_string(),
    }
}

/// Fetch and cache fresh `visitorData` from YouTube's `/youtubei/v1/visitor_id` endpoint.
/// Falls back cleanly to `None` if unreachable.
pub async fn get_visitor_data(cookies: Option<&str>) -> Option<String> {
    {
        let guard = VISITOR_CACHE.lock().await;
        if let Some(entry) = guard.as_ref() {
            if entry.fetched_at.elapsed() < VISITOR_TTL {
                return Some(entry.data.clone());
            }
        }
    }

    let body = json!({
        "context": {
            "client": {
                "clientName": "WEB",
                "clientVersion": "2.20260708.00.00",
                "hl": "en",
                "gl": "US"
            }
        }
    });

    let resp = api_client()
        .post("https://www.youtube.com/youtubei/v1/visitor_id?prettyPrint=false")
        .header("Content-Type", "application/json")
        .header("Cookie", build_cookie_header(cookies))
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36",
        )
        .json(&body)
        .send()
        .await
        .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let json: Value = resp.json().await.ok()?;
    let visitor = json
        .pointer("/responseContext/visitorData")
        .and_then(|v| v.as_str())
        .map(str::to_string)?;

    if !visitor.is_empty() {
        let mut guard = VISITOR_CACHE.lock().await;
        *guard = Some(CachedVisitor {
            data: visitor.clone(),
            fetched_at: Instant::now(),
        });
        return Some(visitor);
    }

    None
}
