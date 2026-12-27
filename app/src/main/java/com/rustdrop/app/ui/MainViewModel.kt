package com.rustdrop.app.ui

import android.app.Application
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.Uri
import android.widget.Toast
import androidx.core.content.FileProvider
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.rustdrop.app.RustBridge
import com.rustdrop.app.data.ApiResponse
import com.rustdrop.app.data.AppSettings
import com.rustdrop.app.data.CaptionTrack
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
import com.rustdrop.app.engine.AudioPlayerManager
import com.rustdrop.app.engine.DownloadService
import com.rustdrop.app.engine.MediaMuxerHelper
import com.rustdrop.app.engine.MiniPlayerState
import com.rustdrop.app.engine.VaultAuthHelper
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.File
import java.util.UUID

enum class NavTab { HOME, DOWNLOADS, SETTINGS }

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

    private var lastAutoPasted: String = ""
    private var networkCallback: ConnectivityManager.NetworkCallback? = null

    init {
        DownloadHistoryStore.init(application)
        registerWifiAutoResume(application)
        refreshRemoteConfigSilently()
    }

    val engineVersion: String by lazy {
        runCatching { RustBridge.nativeEngineVersion() }.getOrDefault("Rust Core • v1.2.0")
    }

    fun selectTab(tab: NavTab) {
        _selectedTab.value = tab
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
            _errorMessage.value = "الرجاء لصق رابط فيديو أولاً"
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
                }
            }
            cm.registerNetworkCallback(req, cb)
            networkCallback = cb
        }
    }

    override fun onCleared() {
        networkCallback?.let { cb ->
            runCatching {
                val cm = getApplication<Application>().getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager
                cm?.unregisterNetworkCallback(cb)
            }
        }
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
