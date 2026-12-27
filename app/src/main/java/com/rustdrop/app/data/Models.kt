package com.rustdrop.app.data

import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonClassDiscriminator

@Serializable
data class ApiResponse<T>(
    val ok: Boolean = false,
    val data: T? = null,
    val error: String? = null,
    @SerialName("error_code") val errorCode: String? = null
)

@Serializable
data class ResolveOptions(
    val cookies: String? = null,
    val hl: String = "ar",
    val gl: String = "DZ",
    @SerialName("preferred_client") val preferredClient: String? = null
)

@Serializable
data class CaptionTrack(
    @SerialName("language_code") val languageCode: String = "",
    val name: String = "",
    val url: String = "",
    @SerialName("is_auto") val isAuto: Boolean = false
)

@OptIn(ExperimentalSerializationApi::class)
@JsonClassDiscriminator("kind")
@Serializable
sealed class ResolveResult {
    @Serializable
    @SerialName("video")
    data class Video(
        @SerialName("video_id") val videoId: String,
        @SerialName("source_url") val sourceUrl: String,
        val title: String,
        val author: String,
        @SerialName("duration_seconds") val durationSeconds: Long = 0L,
        @SerialName("thumbnail_url") val thumbnailUrl: String = "",
        @SerialName("best_thumbnail_url") val bestThumbnailUrl: String = "",
        @SerialName("view_count") val viewCount: Long = 0L,
        @SerialName("client_used") val clientUsed: String = "",
        @SerialName("user_agent") val userAgent: String = "",
        @SerialName("video_formats") val videoFormats: List<FormatOption> = emptyList(),
        @SerialName("audio_formats") val audioFormats: List<FormatOption> = emptyList(),
        val captions: List<CaptionTrack> = emptyList(),
        val platform: String = "YouTube",
        @SerialName("is_live") val isLive: Boolean = false
    ) : ResolveResult()

    @Serializable
    @SerialName("playlist")
    data class Playlist(
        val id: String,
        val title: String,
        val author: String,
        @SerialName("item_count") val itemCount: Int = 0,
        @SerialName("thumbnail_url") val thumbnailUrl: String = "",
        val items: List<PlaylistItem> = emptyList()
    ) : ResolveResult()
}

@Serializable
data class PlaylistItem(
    @SerialName("video_id") val videoId: String,
    val title: String,
    val author: String = "",
    @SerialName("duration_seconds") val durationSeconds: Long = 0L,
    @SerialName("thumbnail_url") val thumbnailUrl: String = "",
    val url: String
)

@Serializable
data class FormatOption(
    val id: String,
    val label: String,
    @SerialName("sub_label") val subLabel: String = "",
    val ext: String = "mp4",
    val protocol: String = "https",
    @SerialName("is_audio_only") val isAudioOnly: Boolean = false,
    @SerialName("is_muxed") val isMuxed: Boolean = false,
    val itag: Int = 0,
    val height: Int = 0,
    val fps: Int = 30,
    val bitrate: Long = 0L,
    @SerialName("audio_bitrate") val audioBitrate: Long = 0L,
    @SerialName("mime_type") val mimeType: String = "",
    @SerialName("video_url") val videoUrl: String = "",
    @SerialName("audio_url") val audioUrl: String? = null,
    @SerialName("audio_itag") val audioItag: Int? = null,
    @SerialName("audio_ext") val audioExt: String? = null,
    @SerialName("audio_mime_type") val audioMimeType: String? = null,
    @SerialName("content_length") val contentLength: Long = 0L,
    @SerialName("audio_content_length") val audioContentLength: Long = 0L,
    @SerialName("total_size") val totalSize: Long = 0L,
    @SerialName("user_agent") val userAgent: String = "",
    @SerialName("client_name") val clientName: String = "",
    @SerialName("hls_manifest_url") val hlsManifestUrl: String? = null,
    @SerialName("needs_muxing") val needsMuxing: Boolean = false,
    val headers: List<List<String>> = emptyList(),
    @SerialName("transcode_to") val transcodeTo: String? = null,
    @SerialName("target_bitrate") val targetBitrate: Int? = null
)

@Serializable
data class DownloadRequest(
    @SerialName("task_id") val taskId: String,
    @SerialName("source_url") val sourceUrl: String,
    @SerialName("video_id") val videoId: String,
    @SerialName("output_dir") val outputDir: String,
    @SerialName("file_name") val fileName: String,
    val format: FormatOption,
    val concurrency: Int = 4,
    val cookies: String? = null,
    val hl: String = "ar",
    val gl: String = "DZ"
)

@Serializable
data class DownloadSnapshot(
    @SerialName("task_id") val taskId: String,
    val status: String,
    @SerialName("downloaded_bytes") val downloadedBytes: Long = 0L,
    @SerialName("total_bytes") val totalBytes: Long = 0L,
    val progress: Float = 0f,
    @SerialName("speed_bps") val speedBps: Long = 0L,
    @SerialName("eta_seconds") val etaSeconds: Long = 0L,
    @SerialName("video_path") val videoPath: String? = null,
    @SerialName("audio_path") val audioPath: String? = null,
    @SerialName("final_ext") val finalExt: String = "mp4",
    @SerialName("needs_muxing") val needsMuxing: Boolean = false,
    val phase: String = "video",
    val error: String? = null
)

@Serializable
enum class DownloadStatus {
    DOWNLOADING,
    PAUSED,
    MUXING,
    COMPLETED,
    FAILED,
    CANCELLED
}

@Serializable
data class DownloadItem(
    val id: String,
    val videoId: String,
    val sourceUrl: String,
    val title: String,
    val author: String,
    val thumbnailUrl: String,
    val formatLabel: String,
    val qualityBadge: String,
    val ext: String,
    val isAudioOnly: Boolean,
    val status: DownloadStatus,
    val downloadedBytes: Long = 0L,
    val totalBytes: Long = 0L,
    val progress: Float = 0f,
    val speedBps: Long = 0L,
    val etaSeconds: Long = 0L,
    val outputPath: String? = null,
    val mediaUri: String? = null,
    val error: String? = null,
    val createdAt: Long = System.currentTimeMillis(),
    val format: FormatOption? = null,
    val clipStartSec: Long? = null,
    val clipEndSec: Long? = null,
    val inVault: Boolean = false,
    val waitingForWifi: Boolean = false,
    val platform: String = "YouTube"
)

enum class ThemeMode(val labelAr: String) {
    DARK("داكن"),
    LIGHT("فاتح"),
    SYSTEM("تلقائي")
}

data class AppSettings(
    val saveFolderName: String = "Downloads/RustDrop",
    val defaultQuality: String = "1080p HD",
    val concurrentConnections: Int = 4,
    val autoPasteClipboard: Boolean = true,
    val wifiOnly: Boolean = false,
    val themeMode: ThemeMode = ThemeMode.DARK,
    val cookies: String = "",
    val preferredClient: String = "auto"
)

@Serializable
data class TorrentSettings(
    @SerialName("upload_limit_kbps") val uploadLimitKbps: Int = 20,
    @SerialName("download_limit_kbps") val downloadLimitKbps: Int = 0,
    @SerialName("stop_seeding_on_complete") val stopSeedingOnComplete: Boolean = true,
    @SerialName("max_active_torrents") val maxActiveTorrents: Int = 2,
    @SerialName("boost_trackers") val boostTrackers: Boolean = true,
    @SerialName("output_dir") val outputDir: String = "",
    @SerialName("state_dir") val stateDir: String = ""
)

@Serializable
data class TorrentFileEntry(
    val index: Int = 0,
    val name: String = "",
    val path: String = "",
    @SerialName("size_bytes") val sizeBytes: Long = 0L,
    @SerialName("downloaded_bytes") val downloadedBytes: Long = 0L,
    val selected: Boolean = true
)

@Serializable
data class TorrentPreview(
    @SerialName("info_hash") val infoHash: String = "",
    val name: String = "",
    @SerialName("total_bytes") val totalBytes: Long = 0L,
    val files: List<TorrentFileEntry> = emptyList(),
    @SerialName("source_type") val sourceType: String = "magnet",
    val source: String = ""
)

@Serializable
data class TorrentItemSnapshot(
    val id: Int = 0,
    @SerialName("info_hash") val infoHash: String = "",
    val name: String = "",
    val state: String = "initializing",
    @SerialName("state_label") val stateLabel: String = "",
    val progress: Float = 0f,
    @SerialName("downloaded_bytes") val downloadedBytes: Long = 0L,
    @SerialName("total_bytes") val totalBytes: Long = 0L,
    @SerialName("uploaded_bytes") val uploadedBytes: Long = 0L,
    @SerialName("down_speed_bps") val downSpeedBps: Long = 0L,
    @SerialName("up_speed_bps") val upSpeedBps: Long = 0L,
    @SerialName("peers_live") val peersLive: Long = 0L,
    @SerialName("peers_seen") val peersSeen: Long = 0L,
    @SerialName("eta_seconds") val etaSeconds: Long = 0L,
    @SerialName("force_started") val forceStarted: Boolean = false,
    val finished: Boolean = false,
    @SerialName("output_folder") val outputFolder: String = "",
    @SerialName("primary_file_path") val primaryFilePath: String? = null,
    @SerialName("speed_history") val speedHistory: List<Long> = emptyList(),
    val error: String? = null,
    val files: List<TorrentFileEntry> = emptyList()
)

@Serializable
data class AddTorrentRequest(
    val source: String,
    @SerialName("output_dir") val outputDir: String? = null,
    @SerialName("only_files") val onlyFiles: List<Int>? = null,
    @SerialName("force_start") val forceStart: Boolean = false
)

@Serializable
data class DiagEntry(
    @SerialName("timestamp_ms") val timestampMs: Long = 0L,
    val module: String = "",
    val message: String = ""
)

@Serializable
data class UpdateCheckResult(
    @SerialName("current_version") val currentVersion: String = "",
    @SerialName("latest_version") val latestVersion: String = "",
    @SerialName("update_available") val updateAvailable: Boolean = false,
    @SerialName("notes_ar") val notesAr: String = "",
    @SerialName("download_url") val downloadUrl: String = "",
    @SerialName("secondary_url") val secondaryUrl: String = "",
    @SerialName("repo_url") val repoUrl: String = ""
)

@Serializable
data class CompressPreset(
    val id: String = "",
    val label: String = "",
    @SerialName("max_edge") val maxEdge: Int = 1920,
    @SerialName("jpeg_quality") val jpegQuality: Int = 78,
    val desc: String = ""
)

@Serializable
data class BatchItemResult(
    @SerialName("input_path") val inputPath: String = "",
    @SerialName("output_path") val outputPath: String? = null,
    val ok: Boolean = false,
    val error: String? = null,
    @SerialName("original_bytes") val originalBytes: Long = 0L,
    @SerialName("output_bytes") val outputBytes: Long = 0L
)

@Serializable
data class BatchConvertSummary(
    val total: Int = 0,
    val succeeded: Int = 0,
    val failed: Int = 0,
    @SerialName("total_original_bytes") val totalOriginalBytes: Long = 0L,
    @SerialName("total_output_bytes") val totalOutputBytes: Long = 0L,
    val items: List<BatchItemResult> = emptyList()
)

object Formatters {
    fun formatBytes(bytes: Long): String {
        if (bytes <= 0L) return "—"
        val kb = 1024.0
        val mb = kb * 1024.0
        val gb = mb * 1024.0
        return when {
            bytes >= gb -> String.format("%.2f GB", bytes / gb)
            bytes >= mb -> if (bytes >= 100 * mb) {
                String.format("%.0f MB", bytes / mb)
            } else {
                String.format("%.1f MB", bytes / mb)
            }
            bytes >= kb -> String.format("%.0f KB", bytes / kb)
            else -> "$bytes B"
        }
    }

    fun formatSpeed(bps: Long): String {
        if (bps <= 0L) return ""
        val mb = 1024.0 * 1024.0
        val kb = 1024.0
        return when {
            bps >= mb -> String.format("%.1f MB/s", bps / mb)
            bps >= kb -> String.format("%.0f KB/s", bps / kb)
            else -> "$bps B/s"
        }
    }

    fun formatDuration(seconds: Long): String {
        if (seconds <= 0L) return ""
        val h = seconds / 3600
        val m = (seconds % 3600) / 60
        val s = seconds % 60
        return if (h > 0) String.format("%d:%02d:%02d", h, m, s)
        else String.format("%d:%02d", m, s)
    }

    fun parseTimestampToSeconds(input: String): Long? {
        val parts = input.trim().split(":").map { it.trim() }
        if (parts.isEmpty() || parts.any { it.isEmpty() }) return null
        val nums = parts.map { it.toLongOrNull() ?: return null }
        return when (nums.size) {
            1 -> nums[0]
            2 -> nums[0] * 60 + nums[1]
            3 -> nums[0] * 3600 + nums[1] * 60 + nums[2]
            else -> null
        }
    }

    fun sanitizeFileName(raw: String): String {
        return raw.replace(Regex("[\\\\/:*?\"<>|\\n\\r\\t]"), " ")
            .replace(Regex("\\s+"), " ")
            .trim()
            .trim('.')
            .take(80)
            .ifBlank { "RustDrop_${System.currentTimeMillis()}" }
    }
}
