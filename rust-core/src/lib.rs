pub mod audio_convert;
pub mod captions;
pub mod clients;
pub mod downloader;
pub mod error;
pub mod extractor;
pub mod hls;
pub mod models;
pub mod platforms;
pub mod remote_config;
pub mod session;
pub mod url_parser;

use models::{ApiResponse, DownloadRequest, ResolveOptions};
use std::sync::OnceLock;
use tokio::runtime::Runtime;

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

pub fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("tokio runtime initialized")
    })
}

pub fn engine_version() -> &'static str {
    "Rust Core • v1.2.1"
}

pub fn resolve_url_json(url: &str, options_json: &str) -> String {
    let opts: ResolveOptions = if options_json.trim().is_empty() {
        ResolveOptions::default()
    } else {
        serde_json::from_str(options_json).unwrap_or_default()
    };

    let result = runtime().block_on(extractor::resolve_any(url, &opts));
    match result {
        Ok(data) => serde_json::to_string(&ApiResponse::success(data))
            .unwrap_or_else(|e| format!(r#"{{"ok":false,"error":"{e}"}}"#)),
        Err(e) => serde_json::to_string(&ApiResponse::<()>::err(e.code(), e.to_string()))
            .unwrap_or_else(|_| r#"{"ok":false,"error":"Internal error"}"#.into()),
    }
}

pub fn start_download_json(request_json: &str) -> String {
    let req: DownloadRequest = match serde_json::from_str(request_json) {
        Ok(r) => r,
        Err(e) => {
            return serde_json::to_string(&ApiResponse::<()>::err("INVALID_REQ", e.to_string()))
                .unwrap_or_default();
        }
    };
    let task_id = req.task_id.clone();
    downloader::start_task(req, runtime());
    serde_json::to_string(&ApiResponse::success(task_id)).unwrap_or_default()
}

pub fn get_snapshot_json(task_id: &str) -> String {
    match downloader::get_snapshot(task_id) {
        Some(snap) => serde_json::to_string(&ApiResponse::success(snap)).unwrap_or_default(),
        None => serde_json::to_string(&ApiResponse::<()>::err("NOT_FOUND", "Task not found"))
            .unwrap_or_default(),
    }
}

pub fn download_caption_json(url: &str, format: &str, output_path: &str) -> String {
    let res = runtime().block_on(captions::download_and_format_caption(url, format, output_path));
    match res {
        Ok(path) => serde_json::to_string(&ApiResponse::success(path)).unwrap_or_default(),
        Err(e) => serde_json::to_string(&ApiResponse::<()>::err(e.code(), e.to_string()))
            .unwrap_or_default(),
    }
}

pub fn convert_audio_json(
    input_path: &str,
    output_path: &str,
    target_format: &str,
    bitrate_kbps: u32,
    title: &str,
    artist: &str,
    thumb_url: &str,
) -> String {
    let cover_bytes = if !thumb_url.is_empty() && thumb_url.starts_with("http") {
        runtime().block_on(async {
            session::stream_client()
                .get(thumb_url)
                .header("User-Agent", "Mozilla/5.0")
                .timeout(std::time::Duration::from_secs(10))
                .send()
                .await
                .ok()?
                .bytes()
                .await
                .ok()
                .map(|b| b.to_vec())
        })
    } else {
        None
    };

    let res = match target_format.to_lowercase().as_str() {
        "mp3" => audio_convert::convert_to_mp3(
            input_path,
            output_path,
            bitrate_kbps,
            title,
            artist,
            cover_bytes.as_deref(),
        ),
        "wav" => audio_convert::convert_to_wav(input_path, output_path),
        "ogg" => audio_convert::remux_webm_opus_to_ogg(input_path, output_path, title, artist),
        _ => Err(error::RustDropError::Internal("صيغة تحويل غير مدعومة".into())),
    };

    match res {
        Ok(path) => serde_json::to_string(&ApiResponse::success(path)).unwrap_or_default(),
        Err(e) => serde_json::to_string(&ApiResponse::<()>::err(e.code(), e.to_string()))
            .unwrap_or_default(),
    }
}

pub fn download_thumbnail_json(url: &str, output_path: &str) -> String {
    let res = runtime().block_on(async {
        let resp = session::stream_client()
            .get(url)
            .header("User-Agent", "Mozilla/5.0")
            .timeout(std::time::Duration::from_secs(15))
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(error::RustDropError::HttpStatus(
                resp.status().as_u16(),
                "تعذّر تحميل صورة الغلاف".into(),
            ));
        }
        let bytes = resp.bytes().await?;
        tokio::fs::write(output_path, &bytes).await?;
        Ok::<String, error::RustDropError>(output_path.to_string())
    });
    match res {
        Ok(path) => serde_json::to_string(&ApiResponse::success(path)).unwrap_or_default(),
        Err(e) => serde_json::to_string(&ApiResponse::<()>::err(e.code(), e.to_string()))
            .unwrap_or_default(),
    }
}

pub fn refresh_remote_config_json(cache_path: &str) -> String {
    if !cache_path.is_empty() {
        remote_config::load_cached(cache_path);
    }
    let res = runtime().block_on(remote_config::refresh_remote_config(
        if cache_path.is_empty() {
            None
        } else {
            Some(cache_path)
        },
    ));
    match res {
        Ok(msg) => serde_json::to_string(&ApiResponse::success(msg)).unwrap_or_default(),
        Err(e) => serde_json::to_string(&ApiResponse::<()>::err("CONFIG_ERR", e)).unwrap_or_default(),
    }
}

#[cfg(target_os = "android")]
mod android_jni {
    use super::*;
    use jni::objects::{JClass, JString};
    use jni::sys::{jint, jstring};
    use jni::JNIEnv;

    fn get_str(env: &mut JNIEnv, input: &JString) -> String {
        env.get_string(input).map(|s| s.into()).unwrap_or_default()
    }

    fn ret_str(env: &JNIEnv, value: &str) -> jstring {
        env.new_string(value)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeInit(
        _env: JNIEnv,
        _class: JClass,
    ) {
        let _ = android_logger::init_once(
            android_logger::Config::default().with_max_level(log::LevelFilter::Info),
        );
        let _ = runtime();
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeEngineVersion(
        env: JNIEnv,
        _class: JClass,
    ) -> jstring {
        ret_str(&env, engine_version())
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeGetConfigLabel(
        env: JNIEnv,
        _class: JClass,
    ) -> jstring {
        ret_str(&env, &remote_config::current_config_label())
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeResolveUrl(
        mut env: JNIEnv,
        _class: JClass,
        url: JString,
        options_json: JString,
    ) -> jstring {
        let url_s = get_str(&mut env, &url);
        let opts_s = get_str(&mut env, &options_json);
        let out = std::panic::catch_unwind(|| resolve_url_json(&url_s, &opts_s))
            .unwrap_or_else(|_| {
                r#"{"ok":false,"error":"حدث خطأ داخلي في المحرك","error_code":"PANIC"}"#.into()
            });
        ret_str(&env, &out)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeStartDownload(
        mut env: JNIEnv,
        _class: JClass,
        request_json: JString,
    ) -> jstring {
        let req_s = get_str(&mut env, &request_json);
        let out = std::panic::catch_unwind(|| start_download_json(&req_s))
            .unwrap_or_else(|_| r#"{"ok":false,"error":"Panic starting download"}"#.into());
        ret_str(&env, &out)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativePauseDownload(
        mut env: JNIEnv,
        _class: JClass,
        task_id: JString,
    ) {
        let id = get_str(&mut env, &task_id);
        downloader::pause_task(&id);
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeCancelDownload(
        mut env: JNIEnv,
        _class: JClass,
        task_id: JString,
    ) {
        let id = get_str(&mut env, &task_id);
        downloader::cancel_task(&id);
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeGetSnapshot(
        mut env: JNIEnv,
        _class: JClass,
        task_id: JString,
    ) -> jstring {
        let id = get_str(&mut env, &task_id);
        let out = get_snapshot_json(&id);
        ret_str(&env, &out)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeRemoveTask(
        mut env: JNIEnv,
        _class: JClass,
        task_id: JString,
    ) {
        let id = get_str(&mut env, &task_id);
        downloader::remove_task(&id);
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeDownloadCaption(
        mut env: JNIEnv,
        _class: JClass,
        url: JString,
        format: JString,
        output_path: JString,
    ) -> jstring {
        let u = get_str(&mut env, &url);
        let f = get_str(&mut env, &format);
        let o = get_str(&mut env, &output_path);
        let out = std::panic::catch_unwind(|| download_caption_json(&u, &f, &o))
            .unwrap_or_else(|_| r#"{"ok":false,"error":"فشل تحميل الترجمة"}"#.into());
        ret_str(&env, &out)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeConvertAudio(
        mut env: JNIEnv,
        _class: JClass,
        input_path: JString,
        output_path: JString,
        target_format: JString,
        bitrate_kbps: jint,
        title: JString,
        artist: JString,
        thumb_url: JString,
    ) -> jstring {
        let inp = get_str(&mut env, &input_path);
        let outp = get_str(&mut env, &output_path);
        let fmt = get_str(&mut env, &target_format);
        let t = get_str(&mut env, &title);
        let a = get_str(&mut env, &artist);
        let th = get_str(&mut env, &thumb_url);
        let out = std::panic::catch_unwind(|| {
            convert_audio_json(&inp, &outp, &fmt, bitrate_kbps.max(64) as u32, &t, &a, &th)
        })
        .unwrap_or_else(|_| r#"{"ok":false,"error":"فشل تحويل الصوت"}"#.into());
        ret_str(&env, &out)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeDownloadThumbnail(
        mut env: JNIEnv,
        _class: JClass,
        url: JString,
        output_path: JString,
    ) -> jstring {
        let u = get_str(&mut env, &url);
        let o = get_str(&mut env, &output_path);
        let out = std::panic::catch_unwind(|| download_thumbnail_json(&u, &o))
            .unwrap_or_else(|_| r#"{"ok":false,"error":"فشل تحميل الغلاف"}"#.into());
        ret_str(&env, &out)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rustdrop_app_RustBridge_nativeRefreshRemoteConfig(
        mut env: JNIEnv,
        _class: JClass,
        cache_path: JString,
    ) -> jstring {
        let p = get_str(&mut env, &cache_path);
        let out = std::panic::catch_unwind(|| refresh_remote_config_json(&p))
            .unwrap_or_else(|_| r#"{"ok":false,"error":"تعذّر تحديث العملاء"}"#.into());
        ret_str(&env, &out)
    }
}
