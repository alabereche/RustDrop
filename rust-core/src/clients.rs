use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub struct ClientProfile {
    pub key: &'static str,
    pub client_name: &'static str,
    pub client_version: &'static str,
    pub client_id: &'static str,
    pub user_agent: &'static str,
    pub device_make: Option<&'static str>,
    pub device_model: Option<&'static str>,
    pub os_name: Option<&'static str>,
    pub os_version: Option<&'static str>,
    pub android_sdk: Option<u32>,
    pub embed_url: Option<&'static str>,
    pub host: &'static str,
}

impl ClientProfile {
    /// Build InnerTube `context` JSON matching yt-dlp's verified 2026 profiles.
    pub fn build_context(
        &self,
        hl: &str,
        gl: &str,
        visitor_data: Option<&str>,
    ) -> Value {
        let mut client = serde_json::Map::new();
        client.insert("clientName".into(), json!(self.client_name));
        client.insert("clientVersion".into(), json!(self.client_version));
        client.insert("hl".into(), json!(hl));
        client.insert("gl".into(), json!(gl));
        client.insert("userAgent".into(), json!(self.user_agent));
        client.insert("utcOffsetMinutes".into(), json!(60));

        if let Some(v) = self.device_make {
            client.insert("deviceMake".into(), json!(v));
        }
        if let Some(v) = self.device_model {
            client.insert("deviceModel".into(), json!(v));
        }
        if let Some(v) = self.os_name {
            client.insert("osName".into(), json!(v));
        }
        if let Some(v) = self.os_version {
            client.insert("osVersion".into(), json!(v));
        }
        if let Some(sdk) = self.android_sdk {
            client.insert("androidSdkVersion".into(), json!(sdk));
        }
        if let Some(vd) = visitor_data {
            if !vd.is_empty() {
                client.insert("visitorData".into(), json!(vd));
            }
        }

        let mut context = serde_json::Map::new();
        context.insert("client".into(), Value::Object(client));

        if let Some(embed) = self.embed_url {
            context.insert(
                "thirdParty".into(),
                json!({
                    "embedUrl": embed
                }),
            );
        }

        Value::Object(context)
    }

    pub fn player_endpoint(&self) -> String {
        format!("https://{}/youtubei/v1/player?prettyPrint=false", self.host)
    }
}

/// Verified December 2026 InnerTube client chain (no JS runtime / no PO token primary path):
/// 1. VISIONOS (101): yt-dlp's `_DEFAULT_JSLESS_CLIENTS = ('visionos',)`. Plain direct URLs,
///    no cipher, no PO token, immune to 31-60s cutoffs, includes HLS manifest fallback.
/// 2. IOS_PRODUCER (92): Plain direct URLs (H.264/AAC), works on "Made for Kids" videos that VISIONOS refuses.
/// 3. IOS (5): High-fps 60fps formats + HLS manifest.
/// 4. ANDROID (3): Broad device fallback + HLS manifest.
/// 5. WEB_EMBEDDED_PLAYER (56): Embeddable videos fallback.
/// 6. ANDROID_VR (28, 1.60.19): Legacy fallback kept last (1.65.10 started returning 403 on Aug 2026).
pub fn default_client_chain() -> Vec<ClientProfile> {
    vec![
        ClientProfile {
            key: "visionos",
            client_name: "VISIONOS",
            client_version: "1.02",
            client_id: "101",
            user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
            device_make: Some("Apple"),
            device_model: Some("RealityDevice17,1"),
            os_name: Some("visionOS"),
            os_version: Some("26.5.23O471"),
            android_sdk: None,
            embed_url: None,
            host: "www.youtube.com",
        },
        ClientProfile {
            key: "ios_producer",
            client_name: "IOS_PRODUCER",
            client_version: "0.147.945",
            client_id: "92",
            user_agent: "com.google.ios.youtubeproducer/0.147.945 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
            device_make: Some("Apple"),
            device_model: Some("iPhone16,2"),
            os_name: Some("iPhone"),
            os_version: Some("18.3.2.22D82"),
            android_sdk: None,
            embed_url: None,
            host: "www.youtube.com",
        },
        ClientProfile {
            key: "ios",
            client_name: "IOS",
            client_version: "21.26.4",
            client_id: "5",
            user_agent: "com.google.ios.youtube/21.26.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
            device_make: Some("Apple"),
            device_model: Some("iPhone16,2"),
            os_name: Some("iPhone"),
            os_version: Some("18.3.2.22D82"),
            android_sdk: None,
            embed_url: None,
            host: "www.youtube.com",
        },
        ClientProfile {
            key: "android",
            client_name: "ANDROID",
            client_version: "21.26.364",
            client_id: "3",
            user_agent: "com.google.android.youtube/21.26.364 (Linux; U; Android 11) gzip",
            device_make: None,
            device_model: None,
            os_name: Some("Android"),
            os_version: Some("11"),
            android_sdk: Some(30),
            embed_url: None,
            host: "www.youtube.com",
        },
        ClientProfile {
            key: "web_embedded",
            client_name: "WEB_EMBEDDED_PLAYER",
            client_version: "2.20260708.00.00",
            client_id: "56",
            user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/15.5 Safari/605.1.15,gzip(gfe)",
            device_make: None,
            device_model: None,
            os_name: None,
            os_version: None,
            android_sdk: None,
            embed_url: Some("https://www.reddit.com/"),
            host: "www.youtube.com",
        },
        ClientProfile {
            key: "android_vr",
            client_name: "ANDROID_VR",
            client_version: "1.60.19",
            client_id: "28",
            user_agent: "com.google.android.apps.youtube.vr.oculus/1.60.19 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
            device_make: Some("Oculus"),
            device_model: Some("Quest 3"),
            os_name: Some("Android"),
            os_version: Some("12L"),
            android_sdk: Some(32),
            embed_url: None,
            host: "www.youtube.com",
        },
    ]
}

pub fn ordered_clients(preferred: Option<&str>, exclude_keys: &[String]) -> Vec<ClientProfile> {
    // Store owned overrides cleanly via leaked/static cache isn't needed if ClientProfile stays simple:
    // we apply overrides directly in extractor.rs via resolve_effective_client().
    let mut clients = default_client_chain();
    clients.retain(|c| {
        crate::remote_config::get_override(c.key)
            .map(|(_, o)| o.enabled)
            .unwrap_or(true)
    });
    clients.sort_by_key(|c| {
        crate::remote_config::get_override(c.key)
            .map(|(ord, _)| ord)
            .unwrap_or(100)
    });

    if let Some(pref) = preferred {
        let p = pref.trim().to_lowercase();
        if !p.is_empty() && p != "auto" {
            if let Some(pos) = clients.iter().position(|c| c.key == p) {
                let chosen = clients.remove(pos);
                clients.insert(0, chosen);
            }
        }
    }
    clients
        .into_iter()
        .filter(|c| !exclude_keys.iter().any(|x| x.eq_ignore_ascii_case(c.key)))
        .collect()
}

pub fn effective_version_and_ua(profile: &ClientProfile) -> (String, String) {
    if let Some((_, ov)) = crate::remote_config::get_override(profile.key) {
        let ver = ov.client_version.unwrap_or_else(|| profile.client_version.to_string());
        let ua = ov.user_agent.unwrap_or_else(|| profile.user_agent.to_string());
        (ver, ua)
    } else {
        (profile.client_version.to_string(), profile.user_agent.to_string())
    }
}

pub fn find_client(name_or_key: &str) -> Option<ClientProfile> {
    let needle = name_or_key.trim().to_lowercase();
    default_client_chain()
        .into_iter()
        .find(|c| c.key == needle || c.client_name.to_lowercase() == needle)
}

pub fn web_client_profile() -> ClientProfile {
    ClientProfile {
        key: "web",
        client_name: "WEB",
        client_version: "2.20260708.00.00",
        client_id: "1",
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/136.0.0.0 Safari/537.36",
        device_make: None,
        device_model: None,
        os_name: None,
        os_version: None,
        android_sdk: None,
        embed_url: None,
        host: "www.youtube.com",
    }
}
