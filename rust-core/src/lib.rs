pub mod clients;
pub mod downloader;
pub mod error;
pub mod extractor;
pub mod hls;
pub mod models;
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
    "Rust Core • v1.0.0"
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

#[cfg(target_os = "android")]
mod android_jni {
    use super::*;
    use jni::objects::{JClass, JString};
    use jni::sys::jstring;
    use jni::JNIEnv;

    fn get_str(env: &mut JNIEnv, input: &JString) -> String {
        env.get_string(input)
            .map(|s| s.into())
            .unwrap_or_default()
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
}
