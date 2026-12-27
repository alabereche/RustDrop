package com.rustdrop.app.ui

import android.app.Application
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.Uri
import android.widget.Toast
import androidx.core.content.FileProvider
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.rustdrop.app.RustBridge
import com.rustdrop.app.data.ApiResponse
import com.rustdrop.app.data.AppSettings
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
import com.rustdrop.app.engine.DownloadService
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

    private val _selectedTab = MutableStateFlow(NavTab.HOME)
    val selectedTab: StateFlow<NavTab> = _selectedTab.asStateFlow()

    private val _urlInput = MutableStateFlow("")
    val urlInput: StateFlow<String> = _urlInput.asStateFlow()

    private val _isAnalyzing = MutableStateFlow(false)
    val isAnalyzing: StateFlow<Boolean> = _isAnalyzing.asStateFlow()

    private val _errorMessage = MutableStateFlow<String?>(null)
    val errorMessage: StateFlow<String?> = _errorMessage.asStateFlow()

    private val _resolvedVideo = MutableStateFlow<ResolveResult.Video?>(null)
    val resolvedVideo: StateFlow<ResolveResult.Video?> = _resolvedVideo.asStateFlow()

    private val _resolvedPlaylist = MutableStateFlow<ResolveResult.Playlist?>(null)
    val resolvedPlaylist: StateFlow<ResolveResult.Playlist?> = _resolvedPlaylist.asStateFlow()

    private var lastAutoPasted: String = ""

    init {
        DownloadHistoryStore.init(application)
    }

    val engineVersion: String by lazy {
        runCatching { RustBridge.nativeEngineVersion() }.getOrDefault("Rust Core • v1.0.0")
    }

    fun selectTab(tab: NavTab) {
        _selectedTab.value = tab
    }

    fun updateUrl(value: String) {
        _urlInput.value = value
        _errorMessage.value = null
    }

    fun clearError() {
        _errorMessage.value = null
    }

    fun dismissSheet() {
        _resolvedVideo.value = null
        _resolvedPlaylist.value = null
    }

    fun checkAutoPaste() {
        if (!settings.value.autoPasteClipboard) return
        if (_urlInput.value.isNotBlank()) return
        val clip = readClipboardUrl() ?: return
        if (clip != lastAutoPasted) {
            lastAutoPasted = clip
            _urlInput.value = clip
        }
    }

    fun pasteFromClipboard() {
        val ctx = getApplication<Application>()
        val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
        val text = cm?.primaryClip?.getItemAt(0)?.coerceToText(ctx)?.toString()?.trim().orEmpty()
        if (text.isNotEmpty()) {
            _urlInput.value = text
            _errorMessage.value = null
            if (looksLikeUrl(text)) {
                analyzeUrl(text)
            }
        } else {
            Toast.makeText(ctx, "الحافظة فارغة", Toast.LENGTH_SHORT).show()
        }
    }

    fun handleIncomingShareText(shared: String) {
        val cleaned = shared.trim()
        if (cleaned.isEmpty()) return
        _urlInput.value = cleaned
        _selectedTab.value = NavTab.HOME
        analyzeUrl(cleaned)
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

    fun analyzePlaylistItem(item: PlaylistItem) {
        _resolvedPlaylist.value = null
        _urlInput.value = item.url
        analyzeUrl(item.url)
    }

    fun startDownload(video: ResolveResult.Video, format: FormatOption) {
        val ctx = getApplication<Application>()
        if (settings.value.wifiOnly && !isOnWifi(ctx)) {
            Toast.makeText(
                ctx,
                "تم تفعيل خيار التحميل عبر Wi-Fi فقط من الإعدادات",
                Toast.LENGTH_LONG
            ).show()
            return
        }

        val taskId = UUID.randomUUID().toString().take(12)
        val cacheDir = File(ctx.getExternalFilesDir(null) ?: ctx.filesDir, "rustdrop_work")
        cacheDir.mkdirs()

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
            status = DownloadStatus.DOWNLOADING,
            totalBytes = format.totalSize,
            format = format
        )

        DownloadService.startDownload(ctx, req, item)
        _resolvedVideo.value = null
        _selectedTab.value = NavTab.DOWNLOADS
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
            Toast.makeText(ctx, "متوقف — بانتظار شبكة Wi-Fi", Toast.LENGTH_SHORT).show()
            return
        }
        val cacheDir = File(ctx.getExternalFilesDir(null) ?: ctx.filesDir, "rustdrop_work")
        cacheDir.mkdirs()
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
        DownloadService.startDownload(ctx, req, item.copy(status = DownloadStatus.DOWNLOADING))
    }

    fun cancelDownload(item: DownloadItem) {
        DownloadService.cancelDownload(getApplication(), item.id)
        DownloadHistoryStore.remove(item.id)
    }

    fun clearCompleted() {
        DownloadHistoryStore.clearCompleted()
    }

    fun openMedia(item: DownloadItem) {
        val ctx = getApplication<Application>()
        val uri = resolveShareUri(ctx, item) ?: run {
            Toast.makeText(ctx, "تعذّر العثور على الملف", Toast.LENGTH_SHORT).show()
            return
        }
        val mime = if (item.isAudioOnly) "audio/*" else "video/*"
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, mime)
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

    fun updateDefaultQuality(q: String) = settingsStore.update { it.copy(defaultQuality = q) }
    fun updateConcurrency(n: Int) = settingsStore.update { it.copy(concurrentConnections = n.coerceIn(1, 8)) }
    fun updateAutoPaste(v: Boolean) = settingsStore.update { it.copy(autoPasteClipboard = v) }
    fun updateWifiOnly(v: Boolean) = settingsStore.update { it.copy(wifiOnly = v) }
    fun updateTheme(m: ThemeMode) = settingsStore.update { it.copy(themeMode = m) }
    fun updateCookies(c: String) = settingsStore.update { it.copy(cookies = c.trim()) }
    fun updatePreferredClient(client: String) = settingsStore.update { it.copy(preferredClient = client) }

    private fun resolveShareUri(ctx: Context, item: DownloadItem): Uri? {
        item.mediaUri?.let { return Uri.parse(it) }
        val path = item.outputPath ?: return null
        val file = File(path)
        if (!file.exists()) return null
        return runCatching {
            FileProvider.getUriForFile(ctx, "${ctx.packageName}.fileprovider", file)
        }.getOrNull()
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
