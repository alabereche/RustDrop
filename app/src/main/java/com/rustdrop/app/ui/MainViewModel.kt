package com.rustdrop.app.ui

import android.app.Application
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.Uri
import android.webkit.MimeTypeMap
import android.widget.Toast
import androidx.core.content.FileProvider
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.rustdrop.app.BuildConfig
import com.rustdrop.app.RustBridge
import com.rustdrop.app.data.AddTorrentRequest
import com.rustdrop.app.data.ApiResponse
import com.rustdrop.app.data.AppSettings
import com.rustdrop.app.data.BatchConvertSummary
import com.rustdrop.app.data.CaptionTrack
import com.rustdrop.app.data.DiagEntry
import com.rustdrop.app.data.DownloadHistoryStore
import com.rustdrop.app.data.DownloadItem
import com.rustdrop.app.data.DownloadRequest
import com.rustdrop.app.data.DownloadStatus
import com.rustdrop.app.data.FormatOption
import com.rustdrop.app.data.Formatters
import com.rustdrop.app.data.PlaylistItem
import com.rustdrop.app.data.ResolveOptions
import com.rustdrop.app.data.ResolveResult
import com.rustdrop.app.data.SettingsStore
import com.rustdrop.app.data.ThemeMode
import com.rustdrop.app.data.TorrentItemSnapshot
import com.rustdrop.app.data.TorrentPreview
import com.rustdrop.app.data.TorrentSettings
import com.rustdrop.app.data.UpdateCheckResult
import com.rustdrop.app.engine.AudioPlayerManager
import com.rustdrop.app.engine.DownloadService
import com.rustdrop.app.engine.MediaMuxerHelper
import com.rustdrop.app.engine.MiniPlayerState
import com.rustdrop.app.engine.TorrentForegroundService
import com.rustdrop.app.engine.VaultAuthHelper
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.File
import java.util.UUID

enum class NavTab { HOME, DOWNLOADS, TORRENT, SETTINGS }

class MainViewModel(application: Application) : AndroidViewModel(application) {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        classDiscriminator = "kind"
    }
    private val settingsStore = SettingsStore(application)

    val settings: StateFlow<AppSettings> = settingsStore.settings
    val downloads: StateFlow<List<DownloadItem>> = DownloadHistoryStore.items
    val miniPlayer: StateFlow<MiniPlayerState> = AudioPlayerManager.state

    private val _selectedTab = MutableStateFlow(NavTab.HOME)
    val selectedTab: StateFlow<NavTab> = _selectedTab.asStateFlow()

    private val _urlInput = MutableStateFlow("")
    val urlInput: StateFlow<String> = _urlInput.asStateFlow()

    private val _clipboardSuggestion = MutableStateFlow<String?>(null)
    val clipboardSuggestion: StateFlow<String?> = _clipboardSuggestion.asStateFlow()

    private val _isAnalyzing = MutableStateFlow(false)
    val isAnalyzing: StateFlow<Boolean> = _isAnalyzing.asStateFlow()

    private val _errorMessage = MutableStateFlow<String?>(null)
    val errorMessage: StateFlow<String?> = _errorMessage.asStateFlow()

    private val _resolvedVideo = MutableStateFlow<ResolveResult.Video?>(null)
    val resolvedVideo: StateFlow<ResolveResult.Video?> = _resolvedVideo.asStateFlow()

    private val _resolvedPlaylist = MutableStateFlow<ResolveResult.Playlist?>(null)
    val resolvedPlaylist: StateFlow<ResolveResult.Playlist?> = _resolvedPlaylist.asStateFlow()

    private val _vaultUnlocked = MutableStateFlow(false)
    val vaultUnlocked: StateFlow<Boolean> = _vaultUnlocked.asStateFlow()

    private val _configStatus = MutableStateFlow("built-in")
    val configStatus: StateFlow<String> = _configStatus.asStateFlow()

    private val _isRefreshingConfig = MutableStateFlow(false)
    val isRefreshingConfig: StateFlow<Boolean> = _isRefreshingConfig.asStateFlow()

    // Pure-Rust BitTorrent state
    private val _magnetInput = MutableStateFlow("")
    val magnetInput: StateFlow<String> = _magnetInput.asStateFlow()

    private val _isInspectingTorrent = MutableStateFlow(false)
    val isInspectingTorrent: StateFlow<Boolean> = _isInspectingTorrent.asStateFlow()

    private val _torrentError = MutableStateFlow<String?>(null)
    val torrentError: StateFlow<String?> = _torrentError.asStateFlow()

    private val _torrents = MutableStateFlow<List<TorrentItemSnapshot>>(emptyList())
    val torrents: StateFlow<List<TorrentItemSnapshot>> = _torrents.asStateFlow()

    private val _torrentSettings = MutableStateFlow(TorrentSettings())
    val torrentSettings: StateFlow<TorrentSettings> = _torrentSettings.asStateFlow()

    private val _torrentPreview = MutableStateFlow<TorrentPreview?>(null)
    val torrentPreview: StateFlow<TorrentPreview?> = _torrentPreview.asStateFlow()

    private val _editingTorrent = MutableStateFlow<TorrentItemSnapshot?>(null)
    val editingTorrent: StateFlow<TorrentItemSnapshot?> = _editingTorrent.asStateFlow()

    @Volatile
    private var torrentReady = false
    private var torrentPollJob: Job? = null

    // v1.5.0 Diagnostics, Updater & Image Converter/Batch state
    private val _diagLogs = MutableStateFlow<List<DiagEntry>>(emptyList())
    val diagLogs: StateFlow<List<DiagEntry>> = _diagLogs.asStateFlow()

    private val _updateResult = MutableStateFlow<UpdateCheckResult?>(null)
    val updateResult: StateFlow<UpdateCheckResult?> = _updateResult.asStateFlow()

    private val _isCheckingUpdate = MutableStateFlow(false)
    val isCheckingUpdate: StateFlow<Boolean> = _isCheckingUpdate.asStateFlow()

    private val _showConverterSheet = MutableStateFlow(false)
    val showConverterSheet: StateFlow<Boolean> = _showConverterSheet.asStateFlow()

    private val _isConvertingBatch = MutableStateFlow(false)
    val isConvertingBatch: StateFlow<Boolean> = _isConvertingBatch.asStateFlow()

    private val _converterStatus = MutableStateFlow<String?>(null)
    val converterStatus: StateFlow<String?> = _converterStatus.asStateFlow()

    private var lastAutoPasted: String = ""
    private var networkCallback: ConnectivityManager.NetworkCallback? = null

    init {
        DownloadHistoryStore.init(application)
        cleanupStalePickedTorrents(application, maxAgeMs = 5 * 60_000L)
        registerWifiAutoResume(application)
        refreshRemoteConfigSilently()
    }

    val engineVersion: String by lazy {
        runCatching { RustBridge.nativeEngineVersion() }.getOrDefault("Rust Core • v1.5.0")
    }

    fun selectTab(tab: NavTab) {
        _selectedTab.value = tab
        if (tab == NavTab.TORRENT) {
            ensureTorrentReady()
        }
    }

    fun updateUrl(value: String) {
        _urlInput.value = value
        _errorMessage.value = null
    }

    fun dismissClipboardSuggestion() {
        _clipboardSuggestion.value = null
    }

    fun acceptClipboardSuggestion() {
        val url = _clipboardSuggestion.value ?: return
        _clipboardSuggestion.value = null
        _urlInput.value = url
        analyzeUrl(url)
    }

    fun dismissSheet() {
        _resolvedVideo.value = null
        _resolvedPlaylist.value = null
    }

    fun checkAutoPaste() {
        val clip = readClipboardUrl() ?: return
        if (clip == lastAutoPasted) return
        lastAutoPasted = clip
        if (settings.value.autoPasteClipboard) {
            if (_urlInput.value.isBlank()) {
                _urlInput.value = clip
            }
            _clipboardSuggestion.value = clip
        }
    }

    fun pasteFromClipboard() {
        runCatching {
            val ctx = getApplication<Application>()
            val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
            val text = cm?.primaryClip?.getItemAt(0)?.coerceToText(ctx)?.toString()?.trim().orEmpty()
            if (text.isNotEmpty()) {
                _urlInput.value = text
                _clipboardSuggestion.value = null
                _errorMessage.value = null
                if (looksLikeUrl(text)) analyzeUrl(text)
            } else {
                Toast.makeText(ctx, "الحافظة فارغة", Toast.LENGTH_SHORT).show()
            }
        }
    }

    fun handleIncomingShareText(shared: String) {
        val cleaned = shared.trim()
        if (cleaned.isEmpty()) return
        if (cleaned.lowercase().startsWith("magnet:?")) {
            _magnetInput.value = cleaned
            _selectedTab.value = NavTab.TORRENT
            inspectTorrentSource(cleaned)
            return
        }
        _urlInput.value = cleaned
        _selectedTab.value = NavTab.HOME
        analyzeUrl(cleaned)
    }

    fun refreshRemoteConfig(showToast: Boolean = true) {
        if (!RustBridge.isLoaded || _isRefreshingConfig.value) return
        _isRefreshingConfig.value = true
        viewModelScope.launch {
            val cacheFile = File(getApplication<Application>().filesDir, "remote_clients.json")
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeRefreshRemoteConfig(cacheFile.absolutePath) }
                    .getOrElse { """{"ok":false,"error":"${it.message}"}""" }
            }
            val parsed = runCatching {
                json.decodeFromString<ApiResponse<String>>(raw)
            }.getOrNull()
            _isRefreshingConfig.value = false
            val label = runCatching { RustBridge.nativeGetConfigLabel() }.getOrDefault("built-in")
            _configStatus.value = label
            if (showToast) {
                val msg = if (parsed?.ok == true) parsed.data ?: "تم التحديث" else "تعذّر التحديث: ${parsed?.error ?: ""}"
                Toast.makeText(getApplication(), msg, Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun refreshRemoteConfigSilently() {
        if (!RustBridge.isLoaded) return
        viewModelScope.launch(Dispatchers.IO) {
            val cacheFile = File(getApplication<Application>().filesDir, "remote_clients.json")
            runCatching { RustBridge.nativeRefreshRemoteConfig(cacheFile.absolutePath) }
            val label = runCatching { RustBridge.nativeGetConfigLabel() }.getOrDefault("built-in")
            _configStatus.value = label
        }
    }

    fun analyzeUrl(rawInput: String = _urlInput.value) {
        val input = rawInput.trim()
        if (input.isEmpty()) {
            _errorMessage.value = "الرجاء لصق رابط فيديو أو magnet أولاً"
            return
        }
        if (input.lowercase().startsWith("magnet:?")) {
            _magnetInput.value = input
            _selectedTab.value = NavTab.TORRENT
            inspectTorrentSource(input)
            return
        }
        if (_isAnalyzing.value) return

        _isAnalyzing.value = true
        _errorMessage.value = null
        _clipboardSuggestion.value = null

        if (!RustBridge.isLoaded) {
            _isAnalyzing.value = false
            _errorMessage.value = "تعذّر تحميل محرك Rust: ${RustBridge.loadError ?: "خطأ غير معروف"}"
            return
        }

        viewModelScope.launch {
            val s = settings.value
            val opts = ResolveOptions(
                cookies = s.cookies.takeIf { it.isNotBlank() },
                hl = "ar",
                gl = "DZ",
                preferredClient = s.preferredClient.takeIf { it != "auto" }
            )
            val optsJson = json.encodeToString(opts)

            val rawResp = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeResolveUrl(input, optsJson) }
                    .getOrElse { """{"ok":false,"error":"${it.message ?: "خطأ في المحرك"}"}""" }
            }

            var decodeError: String? = null
            val parsed = try {
                json.decodeFromString<ApiResponse<ResolveResult>>(rawResp)
            } catch (t: Throwable) {
                decodeError = t.message?.take(140) ?: t.javaClass.simpleName
                null
            }

            _isAnalyzing.value = false

            when {
                parsed == null -> _errorMessage.value =
                    "تعذّر تحليل استجابة المحرك: ${decodeError ?: "استجابة غير صالحة"}"
                !parsed.ok || parsed.data == null -> {
                    _errorMessage.value = parsed.error ?: "تعذّر استخراج الفيديو"
                }
                parsed.data is ResolveResult.Video -> {
                    _resolvedPlaylist.value = null
                    _resolvedVideo.value = parsed.data
                }
                parsed.data is ResolveResult.Playlist -> {
                    _resolvedVideo.value = null
                    _resolvedPlaylist.value = parsed.data
                }
            }
        }
    }

    fun startDownload(
        video: ResolveResult.Video,
        format: FormatOption,
        clipStartSec: Long? = null,
        clipEndSec: Long? = null,
        saveToVault: Boolean = false
    ) {
        val ctx = getApplication<Application>()
        val waitingWifi = settings.value.wifiOnly && !isOnWifi(ctx)
        val taskId = UUID.randomUUID().toString().take(12)
        val cacheDir = File(ctx.getExternalFilesDir(null) ?: ctx.filesDir, "rustdrop_work").apply { mkdirs() }
        val safeName = Formatters.sanitizeFileName(video.title)

        val qualityBadge = when {
            format.isAudioOnly -> format.ext.uppercase()
            format.height >= 2160 -> "4K"
            format.height >= 1440 -> "2K"
            format.height >= 1080 -> "1080p"
            format.height >= 720 -> "720p"
            format.height > 0 -> "${format.height}p"
            else -> format.ext.uppercase()
        }

        val item = DownloadItem(
            id = taskId,
            videoId = video.videoId,
            sourceUrl = video.sourceUrl,
            title = video.title,
            author = video.author,
            thumbnailUrl = video.thumbnailUrl,
            formatLabel = format.label,
            qualityBadge = qualityBadge,
            ext = format.ext,
            isAudioOnly = format.isAudioOnly,
            status = if (waitingWifi) DownloadStatus.PAUSED else DownloadStatus.DOWNLOADING,
            totalBytes = format.totalSize,
            format = format,
            clipStartSec = clipStartSec,
            clipEndSec = clipEndSec,
            inVault = saveToVault,
            waitingForWifi = waitingWifi,
            platform = video.platform
        )

        if (waitingWifi) {
            DownloadHistoryStore.upsert(item)
            Toast.makeText(ctx, "تمت الجدولة — سيبدأ تلقائياً عند توفر Wi-Fi", Toast.LENGTH_LONG).show()
            _resolvedVideo.value = null
            _selectedTab.value = NavTab.DOWNLOADS
            return
        }

        val req = DownloadRequest(
            taskId = taskId,
            sourceUrl = video.sourceUrl,
            videoId = video.videoId,
            outputDir = cacheDir.absolutePath,
            fileName = safeName,
            format = format,
            concurrency = settings.value.concurrentConnections,
            cookies = settings.value.cookies.takeIf { it.isNotBlank() },
            hl = "ar",
            gl = "DZ"
        )

        DownloadService.startDownload(ctx, req, item)
        _resolvedVideo.value = null
        _selectedTab.value = NavTab.DOWNLOADS
    }

    fun startBatchPlaylistDownload(items: List<PlaylistItem>, asAudio: Boolean) {
        if (items.isEmpty()) return
        val ctx = getApplication<Application>()
        _resolvedPlaylist.value = null
        _selectedTab.value = NavTab.DOWNLOADS
        Toast.makeText(ctx, "جاري تجهيز ${items.size} عناصر للتحميل...", Toast.LENGTH_SHORT).show()

        viewModelScope.launch(Dispatchers.IO) {
            val s = settings.value
            val opts = ResolveOptions(
                cookies = s.cookies.takeIf { it.isNotBlank() },
                hl = "ar",
                gl = "DZ",
                preferredClient = s.preferredClient.takeIf { it != "auto" }
            )
            val optsJson = json.encodeToString(opts)

            for (pItem in items) {
                val raw = runCatching { RustBridge.nativeResolveUrl(pItem.url, optsJson) }.getOrNull() ?: continue
                val res = runCatching {
                    json.decodeFromString<ApiResponse<ResolveResult>>(raw).data
                }.getOrNull() as? ResolveResult.Video ?: continue

                val chosen = if (asAudio) {
                    res.audioFormats.firstOrNull { it.ext == "m4a" } ?: res.audioFormats.firstOrNull()
                } else {
                    res.videoFormats.firstOrNull { it.height <= 720 } ?: res.videoFormats.firstOrNull()
                } ?: continue

                withContext(Dispatchers.Main) {
                    startDownload(res, chosen)
                }
            }
        }
    }

    fun downloadCaption(video: ResolveResult.Video, track: CaptionTrack, format: String) {
        val ctx = getApplication<Application>()
        viewModelScope.launch(Dispatchers.IO) {
            val workDir = File(ctx.cacheDir, "captions").apply { mkdirs() }
            val safeName = "${Formatters.sanitizeFileName(video.title)}_${track.languageCode}"
            val tmpFile = File(workDir, "$safeName.$format")

            val raw = runCatching {
                RustBridge.nativeDownloadCaption(track.url, format, tmpFile.absolutePath)
            }.getOrElse { """{"ok":false,"error":"${it.message}"}""" }

            val ok = runCatching {
                json.decodeFromString<ApiResponse<String>>(raw).ok
            }.getOrDefault(false)

            if (ok && tmpFile.exists()) {
                MediaMuxerHelper.publishToDownloads(ctx, tmpFile, safeName, format, isAudio = false)
                withContext(Dispatchers.Main) {
                    Toast.makeText(
                        ctx,
                        "تم حفظ الترجمة (${format.uppercase()}) في Downloads/RustDrop",
                        Toast.LENGTH_LONG
                    ).show()
                }
            } else {
                withContext(Dispatchers.Main) {
                    Toast.makeText(ctx, "تعذّر تحميل الترجمة", Toast.LENGTH_SHORT).show()
                }
            }
        }
    }

    fun downloadThumbnail(video: ResolveResult.Video) {
        val ctx = getApplication<Application>()
        val targetUrl = video.bestThumbnailUrl.ifBlank { video.thumbnailUrl }
        if (targetUrl.isBlank()) {
            Toast.makeText(ctx, "لا توجد صورة غلاف متاحة", Toast.LENGTH_SHORT).show()
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            val workDir = File(ctx.cacheDir, "thumbs").apply { mkdirs() }
            val safeName = "${Formatters.sanitizeFileName(video.title)}_cover"
            val tmpFile = File(workDir, "$safeName.jpg")

            var ok = false
            for (u in listOf(targetUrl, video.thumbnailUrl).distinct()) {
                if (u.isBlank()) continue
                val raw = runCatching { RustBridge.nativeDownloadThumbnail(u, tmpFile.absolutePath) }.getOrNull()
                if (raw != null && runCatching { json.decodeFromString<ApiResponse<String>>(raw).ok }.getOrDefault(false) && tmpFile.exists() && tmpFile.length() > 1000) {
                    ok = true
                    break
                }
            }

            if (ok) {
                MediaMuxerHelper.publishThumbnailToGallery(ctx, tmpFile, safeName)
                withContext(Dispatchers.Main) {
                    Toast.makeText(ctx, "تم حفظ الغلاف في المعرض (Pictures/RustDrop)", Toast.LENGTH_LONG).show()
                }
            } else {
                withContext(Dispatchers.Main) {
                    Toast.makeText(ctx, "تعذّر تحميل صورة الغلاف", Toast.LENGTH_SHORT).show()
                }
            }
        }
    }

    fun unlockVault(activity: FragmentActivity, onUnlocked: () -> Unit = {}) {
        VaultAuthHelper.authenticate(
            activity = activity,
            onSuccess = {
                _vaultUnlocked.value = true
                onUnlocked()
            },
            onError = { msg ->
                Toast.makeText(activity, msg, Toast.LENGTH_SHORT).show()
            }
        )
    }

    fun lockVault() {
        _vaultUnlocked.value = false
    }

    fun pauseDownload(item: DownloadItem) {
        DownloadService.pauseDownload(getApplication(), item.id)
    }

    fun resumeDownload(item: DownloadItem) {
        val ctx = getApplication<Application>()
        val fmt = item.format ?: run {
            _urlInput.value = item.sourceUrl
            _selectedTab.value = NavTab.HOME
            analyzeUrl(item.sourceUrl)
            return
        }
        if (settings.value.wifiOnly && !isOnWifi(ctx)) {
            DownloadHistoryStore.updateById(item.id) { it.copy(waitingForWifi = true) }
            Toast.makeText(ctx, "متوقف — سيستأنف تلقائياً عند توفر Wi-Fi", Toast.LENGTH_SHORT).show()
            return
        }
        val cacheDir = File(ctx.getExternalFilesDir(null) ?: ctx.filesDir, "rustdrop_work").apply { mkdirs() }
        val req = DownloadRequest(
            taskId = item.id,
            sourceUrl = item.sourceUrl,
            videoId = item.videoId,
            outputDir = cacheDir.absolutePath,
            fileName = Formatters.sanitizeFileName(item.title),
            format = fmt,
            concurrency = settings.value.concurrentConnections,
            cookies = settings.value.cookies.takeIf { it.isNotBlank() },
            hl = "ar",
            gl = "DZ"
        )
        DownloadService.startDownload(ctx, req, item.copy(status = DownloadStatus.DOWNLOADING, waitingForWifi = false))
    }

    fun cancelDownload(item: DownloadItem) {
        DownloadService.cancelDownload(getApplication(), item.id)
        if (miniPlayer.value.item?.id == item.id) AudioPlayerManager.stop()
        if (item.inVault && !item.outputPath.isNullOrBlank()) {
            runCatching { File(item.outputPath).delete() }
        }
        DownloadHistoryStore.remove(item.id)
    }

    fun clearCompleted() {
        DownloadHistoryStore.clearCompleted()
    }

    fun openMedia(item: DownloadItem) {
        val ctx = getApplication<Application>()
        // Play audio right inside the sleek floating Liquid Glass Mini Player!
        if (item.isAudioOnly) {
            AudioPlayerManager.play(ctx, item)
            return
        }
        val uri = resolveShareUri(ctx, item) ?: run {
            Toast.makeText(ctx, "تعذّر العثور على الملف", Toast.LENGTH_SHORT).show()
            return
        }
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "video/*")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { ctx.startActivity(intent) }.onFailure {
            Toast.makeText(ctx, "لا يوجد مشغّل مناسب لهذا الملف", Toast.LENGTH_SHORT).show()
        }
    }

    fun shareMedia(item: DownloadItem) {
        val ctx = getApplication<Application>()
        val uri = resolveShareUri(ctx, item) ?: run {
            Toast.makeText(ctx, "تعذّر مشاركة الملف", Toast.LENGTH_SHORT).show()
            return
        }
        val mime = if (item.isAudioOnly) "audio/*" else "video/*"
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = mime
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        val chooser = Intent.createChooser(intent, "مشاركة ${item.title}").apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { ctx.startActivity(chooser) }
    }

    fun toggleMiniPlayer() = AudioPlayerManager.togglePlayPause()
    fun seekMiniPlayerBy(deltaMs: Long) = AudioPlayerManager.seekBy(deltaMs)
    fun seekMiniPlayerTo(fraction: Float) = AudioPlayerManager.seekTo(fraction)
    fun closeMiniPlayer() = AudioPlayerManager.stop()

    fun updateDefaultQuality(q: String) = settingsStore.update { it.copy(defaultQuality = q) }
    fun updateConcurrency(n: Int) = settingsStore.update { it.copy(concurrentConnections = n.coerceIn(1, 8)) }
    fun updateAutoPaste(v: Boolean) = settingsStore.update { it.copy(autoPasteClipboard = v) }
    fun updateWifiOnly(v: Boolean) = settingsStore.update { it.copy(wifiOnly = v) }
    fun updateTheme(m: ThemeMode) = settingsStore.update { it.copy(themeMode = m) }
    fun updateCookies(c: String) = settingsStore.update { it.copy(cookies = c.trim()) }
    fun updatePreferredClient(client: String) = settingsStore.update { it.copy(preferredClient = client) }

    private fun registerWifiAutoResume(ctx: Context) {
        runCatching {
            val cm = ctx.getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager ?: return
            val req = NetworkRequest.Builder()
                .addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
                .build()
            val cb = object : ConnectivityManager.NetworkCallback() {
                override fun onAvailable(network: Network) {
                    val waiting = DownloadHistoryStore.items.value.filter {
                        it.status == DownloadStatus.PAUSED && it.waitingForWifi
                    }
                    waiting.forEach { resumeDownload(it) }
                    if (torrentReady && settings.value.wifiOnly && isOnWifi(ctx)) {
                        viewModelScope.launch(Dispatchers.IO) {
                            runCatching { RustBridge.nativeTorrentResumeWifi() }
                            refreshTorrentsOnce()
                        }
                    }
                }

                override fun onLost(network: Network) {
                    if (torrentReady && settings.value.wifiOnly && !isOnWifi(ctx)) {
                        viewModelScope.launch(Dispatchers.IO) {
                            runCatching { RustBridge.nativeTorrentPauseAll() }
                            refreshTorrentsOnce()
                        }
                    }
                }
            }
            cm.registerNetworkCallback(req, cb)
            networkCallback = cb
        }
    }

    // ===== Pure-Rust BitTorrent Actions =====
    private fun defaultTorrentDirs(): Pair<String, String> {
        val ctx = getApplication<Application>()
        val baseOut = android.os.Environment.getExternalStoragePublicDirectory(
            android.os.Environment.DIRECTORY_DOWNLOADS
        )
        val outDir = File(File(baseOut, "RustDrop"), "Torrents")
        if (!outDir.exists()) outDir.mkdirs()
        // Fallback to app-specific external downloads if public dir isn't writable on scoped storage
        val usableOut = if (outDir.exists() && outDir.canWrite()) {
            outDir
        } else {
            File(ctx.getExternalFilesDir(android.os.Environment.DIRECTORY_DOWNLOADS) ?: ctx.filesDir, "Torrents").also {
                it.mkdirs()
            }
        }
        val stateDir = File(ctx.filesDir, "torrent_state").also { it.mkdirs() }
        return usableOut.absolutePath to stateDir.absolutePath
    }

    fun updateMagnetInput(value: String) {
        _magnetInput.value = value
        _torrentError.value = null
    }

    fun dismissTorrentSheet() {
        val prev = _torrentPreview.value
        _torrentPreview.value = null
        _editingTorrent.value = null
        if (prev != null) {
            deletePickedTorrentIfTemp(prev.source)
        }
    }

    fun openTorrentEditSheet(item: TorrentItemSnapshot) {
        _editingTorrent.value = item
    }

    fun ensureTorrentReady() {
        if (!RustBridge.isLoaded) return
        if (torrentReady) {
            startTorrentPolling()
            return
        }
        viewModelScope.launch {
            val (outDir, stateDir) = defaultTorrentDirs()
            val initCfg = _torrentSettings.value.copy(outputDir = outDir, stateDir = stateDir)
            val cfgJson = json.encodeToString(initCfg)
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeTorrentInit(cfgJson) }
                    .getOrElse { """{"ok":false,"error":"${it.message}"}""" }
            }
            val parsed = runCatching { json.decodeFromString<ApiResponse<TorrentSettings>>(raw) }.getOrNull()
            if (parsed?.ok == true && parsed.data != null) {
                _torrentSettings.value = parsed.data
                torrentReady = true
                refreshTorrentsOnce()
                startTorrentPolling()
            } else {
                _torrentError.value = parsed?.error ?: "تعذّر تهيئة محرك التورنت"
            }
        }
    }

    private fun startTorrentPolling() {
        if (torrentPollJob?.isActive == true) return
        torrentPollJob = viewModelScope.launch {
            while (isActive) {
                if (torrentReady) {
                    refreshTorrentsOnce()
                }
                delay(1000L)
            }
        }
    }

    private suspend fun refreshTorrentsOnce() {
        val raw = withContext(Dispatchers.IO) {
            runCatching { RustBridge.nativeTorrentList() }.getOrDefault("")
        }
        val parsed = runCatching {
            json.decodeFromString<ApiResponse<List<TorrentItemSnapshot>>>(raw)
        }.getOrNull()
        if (parsed?.ok == true && parsed.data != null) {
            val list = parsed.data
            _torrents.value = list
            val active = list.filter { it.state == "downloading" || it.state == "initializing" }
            val ctx = getApplication<Application>()
            if (active.isNotEmpty()) {
                val totalDown = active.sumOf { it.downSpeedBps }
                val totalUp = active.sumOf { it.upSpeedBps }
                TorrentForegroundService.update(ctx, active.size, totalDown, totalUp)
            } else {
                TorrentForegroundService.stop(ctx)
            }
        }
    }

    fun pasteMagnetFromClipboard() {
        runCatching {
            val ctx = getApplication<Application>()
            val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
            val text = cm?.primaryClip?.getItemAt(0)?.coerceToText(ctx)?.toString()?.trim().orEmpty()
            if (text.isNotEmpty()) {
                _magnetInput.value = text
                _torrentError.value = null
                if (text.lowercase().startsWith("magnet:?")) {
                    inspectTorrentSource(text)
                }
            } else {
                Toast.makeText(ctx, "الحافظة فارغة", Toast.LENGTH_SHORT).show()
            }
        }
    }

    fun handleTorrentFileUri(uri: Uri) {
        val ctx = getApplication<Application>()
        viewModelScope.launch {
            _isInspectingTorrent.value = true
            _torrentError.value = null
            val maxBytes = 16L * 1024L * 1024L
            val copiedPath = withContext(Dispatchers.IO) {
                runCatching {
                    val tempFile = File(ctx.cacheDir, "picked_${System.currentTimeMillis()}.torrent")
                    ctx.contentResolver.openInputStream(uri)?.use { input ->
                        tempFile.outputStream().use { output ->
                            val buf = ByteArray(16 * 1024)
                            var total = 0L
                            while (true) {
                                val read = input.read(buf)
                                if (read <= 0) break
                                total += read
                                if (total > maxBytes) {
                                    tempFile.delete()
                                    throw IllegalArgumentException("ملف .torrent كبير جداً (الحد الأقصى 16 MB)")
                                }
                                output.write(buf, 0, read)
                            }
                            if (total == 0L) {
                                tempFile.delete()
                                throw IllegalArgumentException("ملف .torrent فارغ")
                            }
                        }
                    } ?: throw IllegalArgumentException("تعذّر قراءة الملف المحدد")
                    tempFile.absolutePath
                }
            }
            copiedPath.onSuccess { path ->
                _selectedTab.value = NavTab.TORRENT
                _isInspectingTorrent.value = false
                inspectTorrentSource(path)
            }.onFailure { err ->
                _isInspectingTorrent.value = false
                _torrentError.value = err.message ?: "تعذّر فتح ملف .torrent"
            }
        }
    }

    fun inspectTorrentSource(sourceRaw: String = _magnetInput.value) {
        val source = sourceRaw.trim()
        if (source.isEmpty()) {
            _torrentError.value = "أدخل رابط magnet أو اختر ملف .torrent"
            return
        }
        if (!RustBridge.isLoaded) {
            _torrentError.value = "محرك Rust غير محمّل"
            return
        }
        _isInspectingTorrent.value = true
        _torrentError.value = null
        viewModelScope.launch {
            if (!torrentReady) {
                val (outDir, stateDir) = defaultTorrentDirs()
                val cfgJson = json.encodeToString(_torrentSettings.value.copy(outputDir = outDir, stateDir = stateDir))
                val initRaw = withContext(Dispatchers.IO) {
                    runCatching { RustBridge.nativeTorrentInit(cfgJson) }.getOrDefault("")
                }
                val initRes = runCatching { json.decodeFromString<ApiResponse<TorrentSettings>>(initRaw) }.getOrNull()
                if (initRes?.ok == true && initRes.data != null) {
                    _torrentSettings.value = initRes.data
                    torrentReady = true
                }
            }
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeTorrentInspect(source) }
                    .getOrElse { """{"ok":false,"error":"${it.message}"}""" }
            }
            _isInspectingTorrent.value = false
            val parsed = runCatching { json.decodeFromString<ApiResponse<TorrentPreview>>(raw) }.getOrNull()
            if (parsed?.ok == true && parsed.data != null) {
                _torrentPreview.value = parsed.data
                startTorrentPolling()
            } else {
                _torrentError.value = parsed?.error ?: "تعذّر جلب بيانات التورنت"
            }
        }
    }

    fun startTorrentDownload(preview: TorrentPreview, selectedIndices: List<Int>, forceStart: Boolean) {
        val ctx = getApplication<Application>()
        _torrentPreview.value = null
        viewModelScope.launch {
            val (outDir, _) = defaultTorrentDirs()
            val req = AddTorrentRequest(
                source = preview.source,
                outputDir = outDir,
                onlyFiles = selectedIndices.ifEmpty { null },
                forceStart = forceStart
            )
            val reqJson = json.encodeToString(req)
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeTorrentAdd(reqJson) }
                    .getOrElse { """{"ok":false,"error":"${it.message}"}""" }
            }
            deletePickedTorrentIfTemp(preview.source)
            val parsed = runCatching { json.decodeFromString<ApiResponse<TorrentItemSnapshot>>(raw) }.getOrNull()
            if (parsed?.ok == true) {
                Toast.makeText(
                    ctx,
                    if (forceStart) "بدأ التورنت فوراً (Force Start)!" else "تمت إضافة التورنت بنجاح!",
                    Toast.LENGTH_SHORT
                ).show()
                refreshTorrentsOnce()
                startTorrentPolling()
            } else {
                Toast.makeText(ctx, parsed?.error ?: "فشل بدء التورنت", Toast.LENGTH_LONG).show()
            }
        }
    }

    fun updateTorrentSelectedFiles(id: Int, selectedIndices: List<Int>) {
        val ctx = getApplication<Application>()
        _editingTorrent.value = null
        viewModelScope.launch {
            val filesJson = json.encodeToString(selectedIndices)
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeTorrentUpdateFiles(id, filesJson) }.getOrDefault("")
            }
            val parsed = runCatching { json.decodeFromString<ApiResponse<Boolean>>(raw) }.getOrNull()
            if (parsed?.ok == true) {
                Toast.makeText(ctx, "تم تحديث الملفات المحددة", Toast.LENGTH_SHORT).show()
                refreshTorrentsOnce()
            } else {
                Toast.makeText(ctx, parsed?.error ?: "فشل تحديث الملفات", Toast.LENGTH_SHORT).show()
            }
        }
    }

    fun pauseTorrent(id: Int) {
        viewModelScope.launch {
            withContext(Dispatchers.IO) { runCatching { RustBridge.nativeTorrentPause(id) } }
            refreshTorrentsOnce()
        }
    }

    fun pauseAllTorrents() {
        val ctx = getApplication<Application>()
        viewModelScope.launch {
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeTorrentPauseAll() }.getOrDefault("")
            }
            val parsed = runCatching { json.decodeFromString<ApiResponse<Int>>(raw) }.getOrNull()
            val count = parsed?.data ?: 0
            Toast.makeText(
                ctx,
                if (count > 0) "تم إيقاف $count تورنت" else "لا توجد تورنتات نشطة حالياً",
                Toast.LENGTH_SHORT
            ).show()
            refreshTorrentsOnce()
        }
    }

    fun resumeTorrent(id: Int, forceStart: Boolean) {
        val ctx = getApplication<Application>()
        viewModelScope.launch {
            withContext(Dispatchers.IO) { runCatching { RustBridge.nativeTorrentResume(id, forceStart) } }
            if (forceStart) {
                Toast.makeText(ctx, "تم تفعيل البدء الإجباري ⚡", Toast.LENGTH_SHORT).show()
            }
            refreshTorrentsOnce()
        }
    }

    fun deleteTorrent(id: Int, deleteFiles: Boolean) {
        val ctx = getApplication<Application>()
        viewModelScope.launch {
            withContext(Dispatchers.IO) { runCatching { RustBridge.nativeTorrentDelete(id, deleteFiles) } }
            Toast.makeText(
                ctx,
                if (deleteFiles) "تم حذف التورنت وملفاته" else "تم حذف التورنت من القائمة",
                Toast.LENGTH_SHORT
            ).show()
            refreshTorrentsOnce()
        }
    }

    fun openTorrentPrimaryFile(item: TorrentItemSnapshot) {
        val ctx = getApplication<Application>()
        val path = item.primaryFilePath
        if (path.isNullOrBlank()) {
            openTorrentFolder(item)
            return
        }
        val file = File(path)
        if (!file.exists()) {
            Toast.makeText(ctx, "تعذّر العثور على الملف، سيتم فتح المجلد", Toast.LENGTH_SHORT).show()
            openTorrentFolder(item)
            return
        }
        val uri = runCatching {
            FileProvider.getUriForFile(ctx, "${ctx.packageName}.fileprovider", file)
        }.getOrNull() ?: run {
            openTorrentFolder(item)
            return
        }
        val ext = file.extension.lowercase()
        val mime = MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "*/*"
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, mime)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { ctx.startActivity(intent) }.onFailure {
            Toast.makeText(ctx, "لا يوجد تطبيق مناسب لفتح .$ext", Toast.LENGTH_SHORT).show()
        }
    }

    fun openTorrentFolder(item: TorrentItemSnapshot) {
        val ctx = getApplication<Application>()
        Toast.makeText(ctx, "المجلد: ${item.outputFolder}", Toast.LENGTH_LONG).show()
        runCatching {
            val intent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(Uri.parse("content://com.android.externalstorage.documents/document/primary%3ADownload%2FRustDrop%2FTorrents"), "vnd.android.document/directory")
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            ctx.startActivity(intent)
        }
    }

    fun saveTorrentSettings(next: TorrentSettings) {
        val ctx = getApplication<Application>()
        viewModelScope.launch {
            val (outDir, stateDir) = defaultTorrentDirs()
            val clean = next.copy(
                outputDir = next.outputDir.ifBlank { outDir },
                stateDir = next.stateDir.ifBlank { stateDir },
                maxActiveTorrents = next.maxActiveTorrents.coerceIn(1, 10)
            )
            val cfgJson = json.encodeToString(clean)
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeTorrentUpdateSettings(cfgJson) }.getOrDefault("")
            }
            val parsed = runCatching { json.decodeFromString<ApiResponse<TorrentSettings>>(raw) }.getOrNull()
            if (parsed?.ok == true && parsed.data != null) {
                _torrentSettings.value = parsed.data
                Toast.makeText(ctx, "تم حفظ إعدادات التورنت الذكي", Toast.LENGTH_SHORT).show()
            } else {
                _torrentSettings.value = clean
            }
        }
    }

    // ===== v1.5.0 Diagnostics, Updater & Pure-Rust Image Converter/Batch =====
    fun refreshDiagLogs() {
        if (!RustBridge.isLoaded) return
        viewModelScope.launch {
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeGetDiagLogs() }.getOrDefault("")
            }
            val parsed = runCatching {
                json.decodeFromString<ApiResponse<List<DiagEntry>>>(raw)
            }.getOrNull()
            if (parsed?.ok == true && parsed.data != null) {
                _diagLogs.value = parsed.data
            }
        }
    }

    fun copyLastDiagError() {
        val ctx = getApplication<Application>()
        val latest = _diagLogs.value.firstOrNull() ?: return
        val formatted = "[${latest.module}] ${latest.message}"
        runCatching {
            val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
            cm?.setPrimaryClip(ClipData.newPlainText("RustDrop Error", formatted))
            Toast.makeText(ctx, "تم نسخ آخر خطأ منقّى", Toast.LENGTH_SHORT).show()
        }
    }

    fun clearDiagLogs() {
        if (!RustBridge.isLoaded) return
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeClearDiagLogs() }
            }
            _diagLogs.value = emptyList()
            Toast.makeText(getApplication(), "تم مسح سجل التشخيص", Toast.LENGTH_SHORT).show()
        }
    }

    fun checkForUpdate() {
        val ctx = getApplication<Application>()
        if (!RustBridge.isLoaded || _isCheckingUpdate.value) return
        _isCheckingUpdate.value = true
        viewModelScope.launch {
            val raw = withContext(Dispatchers.IO) {
                runCatching { RustBridge.nativeCheckUpdate(BuildConfig.VERSION_NAME, "android") }
                    .getOrElse { """{"ok":false,"error":"${it.message}"}""" }
            }
            _isCheckingUpdate.value = false
            val parsed = runCatching {
                json.decodeFromString<ApiResponse<UpdateCheckResult>>(raw)
            }.getOrNull()
            if (parsed?.ok == true && parsed.data != null) {
                _updateResult.value = parsed.data
                val msg = if (parsed.data.updateAvailable) {
                    "يتوفر إصدار جديد: v${parsed.data.latestVersion}"
                } else {
                    "أنت تستخدم أحدث إصدار (v${parsed.data.currentVersion})"
                }
                Toast.makeText(ctx, msg, Toast.LENGTH_SHORT).show()
            } else {
                Toast.makeText(ctx, parsed?.error ?: "تعذّر فحص التحديثات", Toast.LENGTH_SHORT).show()
            }
        }
    }

    fun openUpdateUrl(url: String) {
        if (!url.startsWith("https://")) return
        val ctx = getApplication<Application>()
        runCatching {
            val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url)).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            ctx.startActivity(intent)
        }.onFailure {
            Toast.makeText(ctx, "تعذّر فتح رابط التحديث", Toast.LENGTH_SHORT).show()
        }
    }

    fun openConverterSheet() {
        _converterStatus.value = null
        _showConverterSheet.value = true
    }

    fun dismissConverterSheet() {
        if (_isConvertingBatch.value) return
        _showConverterSheet.value = false
    }

    fun processBatchImages(uris: List<Uri>, targetFormat: String) {
        if (uris.isEmpty() || _isConvertingBatch.value) return
        if (!RustBridge.isLoaded) {
            _converterStatus.value = "محرك Rust غير محمّل"
            return
        }
        val ctx = getApplication<Application>()
        _isConvertingBatch.value = true
        _converterStatus.value = "جاري تجهيز ${uris.size} صورة..."

        viewModelScope.launch {
            val tempDir = File(ctx.cacheDir, "batch_in_${System.currentTimeMillis()}").apply { mkdirs() }
            val outDir = run {
                val baseOut = android.os.Environment.getExternalStoragePublicDirectory(
                    android.os.Environment.DIRECTORY_DOWNLOADS
                )
                val pub = File(File(baseOut, "RustDrop"), "Converted").also { it.mkdirs() }
                if (pub.exists() && pub.canWrite()) {
                    pub
                } else {
                    File(ctx.getExternalFilesDir(android.os.Environment.DIRECTORY_DOWNLOADS) ?: ctx.filesDir, "Converted").also {
                        it.mkdirs()
                    }
                }
            }

            val resultMsg = withContext(Dispatchers.IO) {
                try {
                    val tempInputs = mutableListOf<String>()
                    uris.forEachIndexed { idx, uri ->
                        val mime = ctx.contentResolver.getType(uri)
                        val ext = MimeTypeMap.getSingleton().getExtensionFromMimeType(mime)
                            ?.lowercase()
                            ?.takeIf { it.matches(Regex("^[a-z0-9]{2,5}$")) }
                            ?: "jpg"
                        val dst = File(tempDir, "img_${idx + 1}.$ext")
                        ctx.contentResolver.openInputStream(uri)?.use { input ->
                            dst.outputStream().use { output -> input.copyTo(output) }
                        }
                        if (dst.exists() && dst.length() > 0L) {
                            tempInputs.add(dst.absolutePath)
                        }
                    }

                    if (tempInputs.isEmpty()) {
                        return@withContext "تعذّر قراءة الصور المحددة"
                    }

                    val inputsJson = json.encodeToString(tempInputs)
                    val raw = runCatching {
                        RustBridge.nativeBatchProcessImages(inputsJson, targetFormat, outDir.absolutePath)
                    }.getOrDefault("")
                    val parsed = runCatching {
                        json.decodeFromString<ApiResponse<BatchConvertSummary>>(raw)
                    }.getOrNull()

                    if (parsed?.ok == true && parsed.data != null) {
                        val s = parsed.data
                        val savedPct = if (s.totalOriginalBytes > 0L && s.totalOutputBytes > 0L) {
                            val diff = ((s.totalOriginalBytes - s.totalOutputBytes).toDouble() / s.totalOriginalBytes.toDouble()) * 100.0
                            if (diff > 1.0) " • توفير ${String.format("%.0f", diff)}%" else ""
                        } else ""
                        "تم بنجاح: ${s.succeeded}/${s.total}$savedPct (${Formatters.formatBytes(s.totalOriginalBytes)} ← ${Formatters.formatBytes(s.totalOutputBytes)})"
                    } else {
                        parsed?.error ?: "فشل تحويل الدفعة"
                    }
                } finally {
                    runCatching { tempDir.deleteRecursively() }
                }
            }

            _isConvertingBatch.value = false
            _converterStatus.value = resultMsg
            Toast.makeText(ctx, resultMsg, Toast.LENGTH_LONG).show()
        }
    }

    private fun cleanupStalePickedTorrents(ctx: Context, maxAgeMs: Long) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val now = System.currentTimeMillis()
                ctx.cacheDir.listFiles()?.forEach { f ->
                    if (f.isFile && f.name.startsWith("picked_") && f.name.endsWith(".torrent")) {
                        if (now - f.lastModified() >= maxAgeMs) {
                            f.delete()
                        }
                    }
                }
            }
        }
    }

    private fun deletePickedTorrentIfTemp(source: String) {
        if (source.isBlank() || source.lowercase().startsWith("magnet:")) return
        val ctx = getApplication<Application>()
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val f = File(source).canonicalFile
                val cacheRoot = ctx.cacheDir.canonicalFile
                if (f.parentFile == cacheRoot && f.name.startsWith("picked_") && f.name.endsWith(".torrent")) {
                    f.delete()
                }
            }
        }
    }

    override fun onCleared() {
        torrentPollJob?.cancel()
        networkCallback?.let { cb ->
            runCatching {
                val cm = getApplication<Application>().getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager
                cm?.unregisterNetworkCallback(cb)
            }
        }
        if (torrentReady && RustBridge.isLoaded) {
            Thread {
                runCatching { RustBridge.nativeTorrentShutdown() }
            }.start()
        }
        TorrentForegroundService.stop(getApplication())
        super.onCleared()
    }

    private fun resolveShareUri(ctx: Context, item: DownloadItem): Uri? {
        val path = item.outputPath
        if (!path.isNullOrBlank()) {
            val file = File(path)
            if (file.exists()) {
                return runCatching {
                    FileProvider.getUriForFile(ctx, "${ctx.packageName}.fileprovider", file)
                }.getOrNull()
            }
        }
        item.mediaUri?.let { return Uri.parse(it) }
        return null
    }

    private fun readClipboardUrl(): String? {
        return runCatching {
            val ctx = getApplication<Application>()
            val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return null
            val clip = cm.primaryClip ?: return null
            if (clip.itemCount == 0) return null
            val text = clip.getItemAt(0)?.coerceToText(ctx)?.toString()?.trim() ?: return null
            if (looksLikeUrl(text)) text else null
        }.getOrNull()
    }

    private fun looksLikeUrl(text: String): Boolean {
        val lower = text.lowercase()
        return lower.contains("youtube.com") ||
            lower.contains("youtu.be") ||
            lower.contains("facebook.com") ||
            lower.contains("fb.watch") ||
            lower.contains("tiktok.com") ||
            lower.contains("instagram.com") ||
            lower.contains("x.com") ||
            lower.contains("twitter.com") ||
            lower.startsWith("http://") ||
            lower.startsWith("https://")
    }

    private fun isOnWifi(ctx: Context): Boolean {
        val cm = ctx.getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager ?: return true
        val net = cm.activeNetwork ?: return false
        val caps = cm.getNetworkCapabilities(net) ?: return false
        return caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) ||
            caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)
    }
}
