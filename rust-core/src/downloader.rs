use crate::error::RustDropError;
use crate::extractor;
use crate::hls;
use crate::models::{DownloadRequest, DownloadSnapshot, FormatOption, ResolveOptions};
use crate::session::stream_client;
use crate::url_parser::sanitize_filename;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::fs::{self, OpenOptions};
use tokio::io::{AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::Semaphore;

const CHUNK_SIZE: u64 = 2 * 1024 * 1024; // 2 MB per chunk bypasses YouTube bandwidth throttling

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedChunks {
    total_size: u64,
    chunk_size: u64,
    completed: Vec<bool>,
}

pub struct TaskHandle {
    pub cancel_flag: Arc<AtomicBool>,
    pub pause_flag: Arc<AtomicBool>,
    pub snapshot: Arc<Mutex<DownloadSnapshot>>,
}

static ACTIVE_TASKS: Lazy<Mutex<HashMap<String, Arc<TaskHandle>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub fn start_task(req: DownloadRequest, rt: &tokio::runtime::Runtime) {
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let pause_flag = Arc::new(AtomicBool::new(false));
    let initial = DownloadSnapshot {
        task_id: req.task_id.clone(),
        status: "downloading".into(),
        downloaded_bytes: 0,
        total_bytes: req.format.total_size,
        progress: 0.0,
        speed_bps: 0,
        eta_seconds: 0,
        video_path: None,
        audio_path: None,
        final_ext: req.format.ext.clone(),
        needs_muxing: req.format.needs_muxing,
        phase: if req.format.protocol == "hls" {
            "hls".into()
        } else if req.format.is_audio_only {
            "audio".into()
        } else {
            "video".into()
        },
        error: None,
    };

    let handle = Arc::new(TaskHandle {
        cancel_flag: cancel_flag.clone(),
        pause_flag: pause_flag.clone(),
        snapshot: Arc::new(Mutex::new(initial)),
    });

    {
        let mut guard = ACTIVE_TASKS.lock().unwrap();
        guard.insert(req.task_id.clone(), handle.clone());
    }

    rt.spawn(async move {
        let result = run_download(&req, handle.clone()).await;
        let mut snap = handle.snapshot.lock().unwrap();
        match result {
            Ok((video_path, audio_path)) => {
                snap.progress = 1.0;
                snap.speed_bps = 0;
                snap.eta_seconds = 0;
                snap.downloaded_bytes = snap.downloaded_bytes.max(snap.total_bytes);
                snap.total_bytes = snap.total_bytes.max(snap.downloaded_bytes);
                snap.video_path = Some(video_path);
                snap.audio_path = audio_path;
                snap.phase = "done".into();
                snap.status = if req.format.needs_muxing && snap.audio_path.is_some() {
                    "ready_to_mux".into()
                } else {
                    "completed".into()
                };
            }
            Err(RustDropError::Paused) => {
                snap.speed_bps = 0;
                snap.eta_seconds = 0;
                snap.status = "paused".into();
            }
            Err(RustDropError::Cancelled) => {
                snap.speed_bps = 0;
                snap.eta_seconds = 0;
                snap.status = "cancelled".into();
            }
            Err(e) => {
                snap.speed_bps = 0;
                snap.eta_seconds = 0;
                snap.status = "failed".into();
                snap.error = Some(e.to_string());
            }
        }
    });
}

pub fn pause_task(task_id: &str) {
    if let Some(h) = ACTIVE_TASKS.lock().unwrap().get(task_id) {
        h.pause_flag.store(true, Ordering::Relaxed);
    }
}

pub fn cancel_task(task_id: &str) {
    if let Some(h) = ACTIVE_TASKS.lock().unwrap().get(task_id) {
        h.cancel_flag.store(true, Ordering::Relaxed);
    }
}

pub fn get_snapshot(task_id: &str) -> Option<DownloadSnapshot> {
    ACTIVE_TASKS
        .lock()
        .unwrap()
        .get(task_id)
        .map(|h| h.snapshot.lock().unwrap().clone())
}

pub fn remove_task(task_id: &str) {
    ACTIVE_TASKS.lock().unwrap().remove(task_id);
}

async fn run_download(
    req: &DownloadRequest,
    handle: Arc<TaskHandle>,
) -> Result<(String, Option<String>), RustDropError> {
    fs::create_dir_all(&req.output_dir).await?;
    let safe_name = sanitize_filename(&req.file_name);
    let concurrency = req.concurrency.clamp(1, 8);

    let mut current_format = req.format.clone();
    let mut excluded_clients: Vec<String> = Vec::new();
    let resolve_opts = ResolveOptions {
        cookies: req.cookies.clone(),
        hl: req.hl.clone().unwrap_or_else(|| "ar".into()),
        gl: req.gl.clone().unwrap_or_else(|| "DZ".into()),
        preferred_client: None,
    };

    let download_ext = match current_format.transcode_to.as_deref() {
        Some("mp3") | Some("wav") => "m4a",
        Some("ogg") => "webm",
        _ => current_format.ext.as_str(),
    };

    let video_target = if current_format.needs_muxing || current_format.transcode_to.is_some() {
        format!("{}/{}_{}.src.{}", req.output_dir, safe_name, req.task_id, download_ext)
    } else {
        format!("{}/{}.{}", req.output_dir, safe_name, current_format.ext)
    };
    let audio_target = current_format.audio_url.as_ref().map(|_| {
        let aext = current_format.audio_ext.as_deref().unwrap_or("m4a");
        format!("{}/{}_{}.audio.{}", req.output_dir, safe_name, req.task_id, aext)
    });

    let total_counter = Arc::new(AtomicU64::new(current_format.total_size));
    let downloaded_counter = Arc::new(AtomicU64::new(0));
    let stop_ticker = Arc::new(AtomicBool::new(false));

    // Spawn smooth EMA speed + progress ticker (200ms)
    let ticker_handle = {
        let snap_ref = handle.snapshot.clone();
        let dl_ref = downloaded_counter.clone();
        let tot_ref = total_counter.clone();
        let stop_ref = stop_ticker.clone();
        tokio::spawn(async move {
            let mut last_bytes = 0u64;
            let mut last_time = Instant::now();
            let mut ema_speed = 0.0f64;

            while !stop_ref.load(Ordering::Relaxed) {
                tokio::time::sleep(Duration::from_millis(200)).await;
                let now = Instant::now();
                let dt = now.duration_since(last_time).as_secs_f64();
                let cur = dl_ref.load(Ordering::Relaxed);
                let tot = tot_ref.load(Ordering::Relaxed);

                if dt > 0.05 {
                    let instant = cur.saturating_sub(last_bytes) as f64 / dt;
                    ema_speed = if ema_speed == 0.0 {
                        instant
                    } else {
                        ema_speed * 0.65 + instant * 0.35
                    };
                    last_bytes = cur;
                    last_time = now;
                }

                let progress = if tot > 0 {
                    (cur as f64 / tot as f64).clamp(0.0, 0.999) as f32
                } else {
                    0.0
                };
                let eta = if ema_speed > 100.0 && tot > cur {
                    ((tot - cur) as f64 / ema_speed) as u64
                } else {
                    0
                };

                let mut snap = snap_ref.lock().unwrap();
                snap.downloaded_bytes = cur;
                snap.total_bytes = tot;
                snap.progress = progress;
                snap.speed_bps = ema_speed.max(0.0) as u64;
                snap.eta_seconds = eta;
            }
        })
    };

    let outcome = download_with_expiry_retry(
        req,
        &mut current_format,
        &mut excluded_clients,
        &resolve_opts,
        &video_target,
        audio_target.as_deref(),
        concurrency,
        downloaded_counter,
        total_counter,
        handle.clone(),
    )
    .await;

    stop_ticker.store(true, Ordering::Relaxed);
    let _ = ticker_handle.await;

    if matches!(outcome, Err(RustDropError::Cancelled)) {
        cleanup_temp_files(&video_target, audio_target.as_deref()).await;
    }

    outcome
}

#[allow(clippy::too_many_arguments)]
async fn download_with_expiry_retry(
    req: &DownloadRequest,
    current_format: &mut FormatOption,
    excluded_clients: &mut Vec<String>,
    resolve_opts: &ResolveOptions,
    video_target: &str,
    audio_target: Option<&str>,
    concurrency: usize,
    downloaded_counter: Arc<AtomicU64>,
    total_counter: Arc<AtomicU64>,
    handle: Arc<TaskHandle>,
) -> Result<(String, Option<String>), RustDropError> {
    let max_rotations = 3;

    for rotation in 0..=max_rotations {
        if handle.cancel_flag.load(Ordering::Relaxed) {
            return Err(RustDropError::Cancelled);
        }
        if handle.pause_flag.load(Ordering::Relaxed) {
            return Err(RustDropError::Paused);
        }

        let res = if current_format.protocol == "hls" {
            download_hls_pair(
                current_format,
                video_target,
                audio_target,
                concurrency,
                downloaded_counter.clone(),
                total_counter.clone(),
                handle.clone(),
            )
            .await
        } else {
            download_https_pair(
                current_format,
                video_target,
                audio_target,
                concurrency,
                downloaded_counter.clone(),
                total_counter.clone(),
                handle.clone(),
            )
            .await
        };

        match res {
            Ok(paths) => return Ok(paths),
            Err(RustDropError::StreamExpired(_))
                if rotation < max_rotations && req.video_id.len() == 11 =>
            {
                // Rotate past the rejected InnerTube client and re-resolve fresh URLs seamlessly!
                if !current_format.client_name.is_empty()
                    && !excluded_clients.contains(&current_format.client_name)
                {
                    excluded_clients.push(current_format.client_name.clone());
                }
                match extractor::refresh_format_urls(
                    &req.video_id,
                    current_format.itag,
                    current_format.audio_itag,
                    current_format.height,
                    current_format.is_audio_only,
                    excluded_clients,
                    resolve_opts,
                )
                .await
                {
                    Ok((fresh, _)) => {
                        *current_format = fresh;
                        continue;
                    }
                    Err(e) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        }
    }

    Err(RustDropError::StreamExpired(403))
}

async fn download_hls_pair(
    fmt: &FormatOption,
    video_target: &str,
    audio_target: Option<&str>,
    concurrency: usize,
    downloaded_counter: Arc<AtomicU64>,
    total_counter: Arc<AtomicU64>,
    handle: Arc<TaskHandle>,
) -> Result<(String, Option<String>), RustDropError> {
    {
        let mut s = handle.snapshot.lock().unwrap();
        s.phase = "hls".into();
    }
    hls::download_hls_media(
        &fmt.video_url,
        &fmt.user_agent,
        video_target,
        concurrency,
        downloaded_counter.clone(),
        total_counter.clone(),
        handle.cancel_flag.clone(),
        handle.pause_flag.clone(),
    )
    .await?;

    if let (Some(a_url), Some(a_path)) = (&fmt.audio_url, audio_target) {
        {
            let mut s = handle.snapshot.lock().unwrap();
            s.phase = "audio".into();
        }
        hls::download_hls_media(
            a_url,
            &fmt.user_agent,
            a_path,
            concurrency,
            downloaded_counter,
            total_counter,
            handle.cancel_flag.clone(),
            handle.pause_flag.clone(),
        )
        .await?;
        Ok((video_target.to_string(), Some(a_path.to_string())))
    } else {
        Ok((video_target.to_string(), None))
    }
}

async fn download_https_pair(
    fmt: &FormatOption,
    video_target: &str,
    audio_target: Option<&str>,
    concurrency: usize,
    downloaded_counter: Arc<AtomicU64>,
    total_counter: Arc<AtomicU64>,
    handle: Arc<TaskHandle>,
) -> Result<(String, Option<String>), RustDropError> {
    // Reset counter so resume state accurately sums saved bytes from disk
    downloaded_counter.store(0, Ordering::Relaxed);

    {
        let mut s = handle.snapshot.lock().unwrap();
        s.phase = if fmt.is_audio_only {
            "audio".into()
        } else {
            "video".into()
        };
    }

    let video_size = download_chunked_file(
        &fmt.video_url,
        &fmt.user_agent,
        video_target,
        fmt.content_length,
        concurrency,
        downloaded_counter.clone(),
        total_counter.clone(),
        handle.cancel_flag.clone(),
        handle.pause_flag.clone(),
    )
    .await?;

    if let (Some(a_url), Some(a_path)) = (&fmt.audio_url, audio_target) {
        {
            let mut s = handle.snapshot.lock().unwrap();
            s.phase = "audio".into();
        }
        let prev_total = total_counter.load(Ordering::Relaxed);
        if prev_total < video_size + fmt.audio_content_length {
            total_counter.store(video_size + fmt.audio_content_length, Ordering::Relaxed);
        }
        download_chunked_file(
            a_url,
            &fmt.user_agent,
            a_path,
            fmt.audio_content_length,
            concurrency.min(4),
            downloaded_counter,
            total_counter,
            handle.cancel_flag.clone(),
            handle.pause_flag.clone(),
        )
        .await?;
        Ok((video_target.to_string(), Some(a_path.to_string())))
    } else {
        Ok((video_target.to_string(), None))
    }
}

#[allow(clippy::too_many_arguments)]
async fn download_chunked_file(
    url: &str,
    user_agent: &str,
    target_path: &str,
    known_size: u64,
    concurrency: usize,
    downloaded_counter: Arc<AtomicU64>,
    total_counter: Arc<AtomicU64>,
    cancel_flag: Arc<AtomicBool>,
    pause_flag: Arc<AtomicBool>,
) -> Result<u64, RustDropError> {
    // Check if target already completed cleanly from a previous video phase pause
    let part_path = format!("{target_path}.part");
    let state_path = format!("{target_path}.state.json");

    if known_size > 0 {
        if let Ok(meta) = fs::metadata(target_path).await {
            if meta.len() == known_size {
                downloaded_counter.fetch_add(known_size, Ordering::Relaxed);
                return Ok(known_size);
            }
        }
    }

    // Probe total size & range support
    let (total_size, supports_range) = probe_file_size(url, user_agent, known_size).await?;

    if total_size > 0 && total_size > total_counter.load(Ordering::Relaxed) {
        total_counter.store(total_size, Ordering::Relaxed);
    }

    // Fallback to single stream if server does not advertise size or Range
    if total_size == 0 || !supports_range || total_size <= CHUNK_SIZE {
        return download_single_stream(
            url,
            user_agent,
            &part_path,
            target_path,
            downloaded_counter,
            total_counter,
            cancel_flag,
            pause_flag,
        )
        .await;
    }

    let chunk_count = total_size.div_ceil(CHUNK_SIZE) as usize;
    let state: Arc<Mutex<PersistedChunks>> = {
        let loaded = fs::read_to_string(&state_path)
            .await
            .ok()
            .and_then(|s| serde_json::from_str::<PersistedChunks>(&s).ok())
            .filter(|st| st.total_size == total_size && st.completed.len() == chunk_count);

        Arc::new(Mutex::new(loaded.unwrap_or(PersistedChunks {
            total_size,
            chunk_size: CHUNK_SIZE,
            completed: vec![false; chunk_count],
        })))
    };

    // Pre-allocate `.part` file
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .read(true)
        .open(&part_path)
        .await?;
    file.set_len(total_size).await?;
    let file_arc = Arc::new(tokio::sync::Mutex::new(file));

    // Count already-completed chunks for accurate resume progress
    let already_done_bytes: u64 = {
        let st = state.lock().unwrap();
        st.completed
            .iter()
            .enumerate()
            .filter(|(_, &done)| done)
            .map(|(i, _)| {
                let start = (i as u64) * CHUNK_SIZE;
                let end = ((start + CHUNK_SIZE).min(total_size)).saturating_sub(1);
                end - start + 1
            })
            .sum()
    };
    if already_done_bytes > 0 {
        downloaded_counter.fetch_add(already_done_bytes, Ordering::Relaxed);
    }

    let sem = Arc::new(Semaphore::new(concurrency.clamp(1, 8)));
    let mut handles = Vec::new();

    for idx in 0..chunk_count {
        let is_done = state.lock().unwrap().completed[idx];
        if is_done {
            continue;
        }

        let start = (idx as u64) * CHUNK_SIZE;
        let end = (start + CHUNK_SIZE).min(total_size) - 1;
        let sem = sem.clone();
        let url = url.to_string();
        let ua = user_agent.to_string();
        let file_ref = file_arc.clone();
        let state_ref = state.clone();
        let state_path_owned = state_path.clone();
        let dl_ref = downloaded_counter.clone();
        let cancel = cancel_flag.clone();
        let pause = pause_flag.clone();

        handles.push(tokio::spawn(async move {
            let _permit = sem
                .acquire_owned()
                .await
                .map_err(|_| RustDropError::Cancelled)?;

            if cancel.load(Ordering::Relaxed) {
                return Err(RustDropError::Cancelled);
            }
            if pause.load(Ordering::Relaxed) {
                return Err(RustDropError::Paused);
            }

            let expected_len = end - start + 1;
            let mut last_err = None;

            for attempt in 0..4u64 {
                if cancel.load(Ordering::Relaxed) {
                    return Err(RustDropError::Cancelled);
                }
                if pause.load(Ordering::Relaxed) {
                    return Err(RustDropError::Paused);
                }

                let res = stream_client()
                    .get(&url)
                    .header("User-Agent", &ua)
                    .header("Range", format!("bytes={start}-{end}"))
                    .send()
                    .await;

                match res {
                    Ok(mut resp) => {
                        let code = resp.status().as_u16();
                        if code == 401 || code == 403 || code == 404 || code == 410 {
                            return Err(RustDropError::StreamExpired(code));
                        }
                        if code == 206 || (code == 200 && start == 0) {
                            // Verify Content-Range start byte matches (lib_YTPYP safety rule)
                            if code == 206 {
                                if let Some(cr) = resp
                                    .headers()
                                    .get("content-range")
                                    .and_then(|v| v.to_str().ok())
                                {
                                    if let Some(range_start) = parse_content_range_start(cr) {
                                        if range_start != start {
                                            last_err = Some(RustDropError::Internal(
                                                "موضع البايت غير مطابق".into(),
                                            ));
                                            continue;
                                        }
                                    }
                                }
                            }

                            let mut buf = Vec::with_capacity(expected_len as usize);
                            let mut stream_err = false;
                            let mut added_this_attempt = 0u64;

                            loop {
                                if cancel.load(Ordering::Relaxed) {
                                    dl_ref.fetch_sub(added_this_attempt, Ordering::Relaxed);
                                    return Err(RustDropError::Cancelled);
                                }
                                if pause.load(Ordering::Relaxed) {
                                    dl_ref.fetch_sub(added_this_attempt, Ordering::Relaxed);
                                    return Err(RustDropError::Paused);
                                }

                                match resp.chunk().await {
                                    Ok(Some(chunk)) => {
                                        let len = chunk.len() as u64;
                                        added_this_attempt += len;
                                        dl_ref.fetch_add(len, Ordering::Relaxed);
                                        buf.extend_from_slice(&chunk);
                                    }
                                    Ok(None) => break,
                                    Err(e) => {
                                        dl_ref.fetch_sub(added_this_attempt, Ordering::Relaxed);
                                        last_err = Some(RustDropError::Network(e.to_string()));
                                        stream_err = true;
                                        break;
                                    }
                                }
                            }

                            if !stream_err && buf.len() as u64 >= expected_len {
                                {
                                    let mut f = file_ref.lock().await;
                                    f.seek(SeekFrom::Start(start)).await?;
                                    f.write_all(&buf[..expected_len as usize]).await?;
                                }
                                let serialized = {
                                    let mut st = state_ref.lock().unwrap();
                                    st.completed[idx] = true;
                                    serde_json::to_string(&*st).ok()
                                };
                                if let Some(json) = serialized {
                                    let _ = fs::write(&state_path_owned, json).await;
                                }
                                return Ok(());
                            } else if !stream_err {
                                dl_ref.fetch_sub(added_this_attempt, Ordering::Relaxed);
                                last_err = Some(RustDropError::Network("تحميل جزء غير مكتمل".into()));
                            }
                        } else if code == 429 || code >= 500 {
                            last_err = Some(RustDropError::HttpStatus(code, "ضغط على الخادم".into()));
                        } else {
                            return Err(RustDropError::HttpStatus(code, "فشل تحميل الجزء".into()));
                        }
                    }
                    Err(e) => last_err = Some(RustDropError::Network(e.to_string())),
                }

                tokio::time::sleep(Duration::from_millis(300 * (attempt + 1))).await;
            }

            Err(last_err.unwrap_or_else(|| RustDropError::Network("فشل تحميل الجزء".into())))
        }));
    }

    let mut first_err: Option<RustDropError> = None;
    for h in handles {
        match h.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(RustDropError::Internal(e.to_string()));
                }
            }
        }
    }

    if let Some(err) = first_err {
        return Err(err);
    }

    // Flush and atomically rename `.part` -> final file
    {
        let mut f = file_arc.lock().await;
        f.flush().await?;
    }
    drop(file_arc);

    if fs::metadata(target_path).await.is_ok() {
        let _ = fs::remove_file(target_path).await;
    }
    fs::rename(&part_path, target_path).await?;
    let _ = fs::remove_file(&state_path).await;

    Ok(total_size)
}

#[allow(clippy::too_many_arguments)]
async fn download_single_stream(
    url: &str,
    user_agent: &str,
    part_path: &str,
    target_path: &str,
    downloaded_counter: Arc<AtomicU64>,
    total_counter: Arc<AtomicU64>,
    cancel_flag: Arc<AtomicBool>,
    pause_flag: Arc<AtomicBool>,
) -> Result<u64, RustDropError> {
    let mut existing = fs::metadata(part_path).await.map(|m| m.len()).unwrap_or(0);
    let mut req = stream_client().get(url).header("User-Agent", user_agent);
    if existing > 0 {
        req = req.header("Range", format!("bytes={existing}-"));
    }

    let mut resp = req.send().await?;
    let status = resp.status().as_u16();
    if status == 401 || status == 403 || status == 404 || status == 410 {
        return Err(RustDropError::StreamExpired(status));
    }
    if !resp.status().is_success() {
        return Err(RustDropError::HttpStatus(status, "فشل التحميل".into()));
    }

    let append = status == 206 && existing > 0;
    if !append {
        existing = 0;
    }
    let content_len = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    if content_len > 0 {
        total_counter.store(existing + content_len, Ordering::Relaxed);
    }

    downloaded_counter.fetch_add(existing, Ordering::Relaxed);

    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(!append)
        .append(append)
        .open(part_path)
        .await?;

    let mut written = existing;
    while let Some(chunk) = resp.chunk().await? {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(RustDropError::Cancelled);
        }
        if pause_flag.load(Ordering::Relaxed) {
            file.flush().await?;
            return Err(RustDropError::Paused);
        }
        file.write_all(&chunk).await?;
        let n = chunk.len() as u64;
        written += n;
        downloaded_counter.fetch_add(n, Ordering::Relaxed);
    }
    file.flush().await?;
    drop(file);

    if fs::metadata(target_path).await.is_ok() {
        let _ = fs::remove_file(target_path).await;
    }
    fs::rename(part_path, target_path).await?;
    Ok(written)
}

async fn probe_file_size(
    url: &str,
    user_agent: &str,
    fallback_size: u64,
) -> Result<(u64, bool), RustDropError> {
    let resp = stream_client()
        .get(url)
        .header("User-Agent", user_agent)
        .header("Range", "bytes=0-0")
        .send()
        .await?;
    let status = resp.status().as_u16();
    if status == 401 || status == 403 || status == 404 || status == 410 {
        return Err(RustDropError::StreamExpired(status));
    }
    if status == 206 {
        let total = resp
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.rsplit('/').next())
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(fallback_size);
        return Ok((total, true));
    }
    if status == 200 {
        let total = resp
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(fallback_size);
        return Ok((total, false));
    }
    Ok((fallback_size, fallback_size > 0))
}

fn parse_content_range_start(header: &str) -> Option<u64> {
    let bytes_part = header.strip_prefix("bytes ")?;
    let range_part = bytes_part.split('/').next()?;
    range_part.split('-').next()?.trim().parse::<u64>().ok()
}

async fn cleanup_temp_files(video_target: &str, audio_target: Option<&str>) {
    let _ = fs::remove_file(video_target).await;
    let _ = fs::remove_file(format!("{video_target}.part")).await;
    let _ = fs::remove_file(format!("{video_target}.state.json")).await;
    let _ = fs::remove_dir_all(format!("{video_target}.hls_tmp")).await;
    if let Some(a) = audio_target {
        let _ = fs::remove_file(a).await;
        let _ = fs::remove_file(format!("{a}.part")).await;
        let _ = fs::remove_file(format!("{a}.state.json")).await;
        let _ = fs::remove_dir_all(format!("{a}.hls_tmp")).await;
    }
}
