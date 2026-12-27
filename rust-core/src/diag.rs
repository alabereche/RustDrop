use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_ENTRIES: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiagEntry {
    pub timestamp_ms: u64,
    pub module: String,
    pub message: String,
}

static DIAG_RING: Lazy<Mutex<VecDeque<DiagEntry>>> =
    Lazy::new(|| Mutex::new(VecDeque::with_capacity(MAX_LOG_ENTRIES)));

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Redact sensitive secrets, cookies, bearer tokens, and long auth query strings before storing logs.
pub fn redact_secrets(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for part in raw.split('\n') {
        if !out.is_empty() {
            out.push('\n');
        }
        let lower = part.to_lowercase();
        if lower.contains("sapisid=")
            || lower.contains("__secure-3papisid=")
            || lower.contains("cookie:")
            || lower.contains("authorization:")
            || lower.contains("bearer ")
        {
            let mut scrubbed = part.to_string();
            for key in [
                "SAPISID=",
                "__Secure-3PAPISID=",
                "__Secure-1PAPISID=",
                "SID=",
                "HSID=",
                "SSID=",
            ] {
                scrubbed = scrub_kv(&scrubbed, key);
            }
            if scrubbed.to_lowercase().contains("bearer ") {
                scrubbed = scrub_after_prefix_ci(&scrubbed, "bearer ", "[REDACTED]");
            }
            if scrubbed.to_lowercase().contains("cookie:") {
                scrubbed = scrub_after_prefix_ci(&scrubbed, "cookie:", " [REDACTED]");
            }
            if scrubbed.to_lowercase().contains("authorization:") {
                scrubbed = scrub_after_prefix_ci(&scrubbed, "authorization:", " [REDACTED]");
            }
            out.push_str(&scrubbed);
        } else {
            out.push_str(part);
        }
    }
    // Hard cap length per log line to prevent memory bloat
    if out.chars().count() > 600 {
        let truncated: String = out.chars().take(600).collect();
        format!("{truncated}...")
    } else {
        out
    }
}

fn scrub_kv(input: &str, key: &str) -> String {
    let lower_in = input.to_lowercase();
    let lower_key = key.to_lowercase();
    if let Some(pos) = lower_in.find(&lower_key) {
        let val_start = pos + key.len();
        let rest = &input[val_start..];
        let val_end = rest
            .find([';', '&', ' ', '\t', '"', '\''])
            .unwrap_or(rest.len());
        let mut s = String::with_capacity(input.len());
        s.push_str(&input[..val_start]);
        s.push_str("[REDACTED]");
        s.push_str(&rest[val_end..]);
        s
    } else {
        input.to_string()
    }
}

fn scrub_after_prefix_ci(input: &str, prefix: &str, replacement: &str) -> String {
    let lower = input.to_lowercase();
    if let Some(pos) = lower.find(prefix) {
        let start = pos + prefix.len();
        let mut s = String::with_capacity(start + replacement.len());
        s.push_str(&input[..start]);
        s.push_str(replacement);
        s
    } else {
        input.to_string()
    }
}

pub fn log_error(module: &str, message: impl AsRef<str>) {
    let clean = redact_secrets(message.as_ref().trim());
    if clean.is_empty() {
        return;
    }
    if let Ok(mut ring) = DIAG_RING.lock() {
        if ring.len() >= MAX_LOG_ENTRIES {
            ring.pop_front();
        }
        ring.push_back(DiagEntry {
            timestamp_ms: now_ms(),
            module: module.chars().take(32).collect(),
            message: clean,
        });
    }
}

pub fn get_logs() -> Vec<DiagEntry> {
    DIAG_RING
        .lock()
        .map(|ring| ring.iter().rev().cloned().collect())
        .unwrap_or_default()
}

pub fn last_error() -> Option<DiagEntry> {
    DIAG_RING.lock().ok().and_then(|ring| ring.back().cloned())
}

pub fn clear_logs() {
    if let Ok(mut ring) = DIAG_RING.lock() {
        ring.clear();
    }
}

pub fn logs_as_text() -> String {
    let entries = get_logs();
    if entries.is_empty() {
        return String::new();
    }
    entries
        .iter()
        .map(|e| format!("[{}] [{}] {}", e.timestamp_ms, e.module, e.message))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_cookies_and_bearer_tokens() {
        let raw = "auth failed Cookie: SAPISID=secret123; SID=abc Authorization: Bearer tok_xyz";
        let clean = redact_secrets(raw);
        assert!(!clean.contains("secret123"));
        assert!(!clean.contains("tok_xyz"));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn ring_buffer_caps_and_orders_newest_first() {
        clear_logs();
        for i in 0..60 {
            log_error("test", format!("err #{i}"));
        }
        let logs = get_logs();
        assert_eq!(logs.len(), MAX_LOG_ENTRIES);
        assert_eq!(logs[0].message, "err #59");
        assert_eq!(last_error().unwrap().message, "err #59");
        clear_logs();
        assert!(get_logs().is_empty());
    }
}
