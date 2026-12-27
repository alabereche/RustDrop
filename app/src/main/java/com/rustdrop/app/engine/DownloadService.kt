package com.rustdrop.app.engine

import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import com.rustdrop.app.MainActivity
import com.rustdrop.app.RustBridge
import com.rustdrop.app.RustDropApp
import com.rustdrop.app.data.ApiResponse
import com.rustdrop.app.data.DownloadHistoryStore
import com.rustdrop.app.data.DownloadItem
import com.rustdrop.app.data.DownloadRequest
import com.rustdrop.app.data.DownloadSnapshot
import com.rustdrop.app.data.DownloadStatus
import com.rustdrop.app.data.Formatters
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.File
import java.util.concurrent.ConcurrentHashMap

class DownloadService : Service() {
    private val serviceScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true; classDiscriminator = "kind" }
    private val activeJobs = ConcurrentHashMap<String, Job>()
    private lateinit var notificationManager: NotificationManager

    override fun onCreate() {
        super.onCreate()
        DownloadHistoryStore.init(applicationContext)
        notificationManager = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_START -> {
                val requestJson = intent.getStringExtra(EXTRA_REQUEST_JSON) ?: return START_NOT_STICKY
                val itemJson = intent.getStringExtra(EXTRA_ITEM_JSON) ?: return START_NOT_STICKY
                runCatching {
                    val req = json.decodeFromString<DownloadRequest>(requestJson)
                    val item = json.decodeFromString<DownloadItem>(itemJson)
                    startDownloadTask(req, item)
                }
            }
            ACTION_PAUSE -> {
                val id = intent.getStringExtra(EXTRA_TASK_ID) ?: return START_NOT_STICKY
                RustBridge.nativePauseDownload(id)
            }
            ACTION_CANCEL -> {
                val id = intent.getStringExtra(EXTRA_TASK_ID) ?: return START_NOT_STICKY
                RustBridge.nativeCancelDownload(id)
            }
        }
        return START_NOT_STICKY
    }

    private fun startDownloadTask(req: DownloadRequest, initialItem: DownloadItem) {
        DownloadHistoryStore.upsert(
            initialItem.copy(status = DownloadStatus.DOWNLOADING, error = null, waitingForWifi = false)
        )

        val initialNotification = buildNotification(initialItem, "جاري بدء التحميل...", 0, true)
        val notifId = NOTIFICATION_BASE_ID + (req.taskId.hashCode() and 0x7FFF)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(notifId, initialNotification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
        } else {
            startForeground(notifId, initialNotification)
        }

        activeJobs[req.taskId]?.cancel()
        activeJobs[req.taskId] = serviceScope.launch {
            val startRaw = RustBridge.nativeStartDownload(json.encodeToString(req))
            val startResp = runCatching {
                json.decodeFromString<ApiResponse<String>>(startRaw)
            }.getOrNull()

            if (startResp?.ok != true) {
                DownloadHistoryStore.updateById(req.taskId) {
                    it.copy(
                        status = DownloadStatus.FAILED,
                        error = startResp?.error ?: "فشل بدء المحرك"
                    )
                }
                finishTask(req.taskId)
                return@launch
            }

            var lastNotifTime = 0L

            while (true) {
                delay(250)
                val raw = RustBridge.nativeGetSnapshot(req.taskId)
                val snap = runCatching {
                    json.decodeFromString<ApiResponse<DownloadSnapshot>>(raw).data
                }.getOrNull() ?: continue

                when (snap.status) {
                    "downloading" -> {
                        val updatedItem = DownloadHistoryStore.items.value.firstOrNull { it.id == req.taskId }
                            ?.copy(
                                status = DownloadStatus.DOWNLOADING,
                                downloadedBytes = snap.downloadedBytes,
                                totalBytes = snap.totalBytes,
                                progress = snap.progress,
                                speedBps = snap.speedBps,
                                etaSeconds = snap.etaSeconds
                            )
                        if (updatedItem != null) {
                            DownloadHistoryStore.upsert(updatedItem)
                            val now = System.currentTimeMillis()
                            if (now - lastNotifTime > 900) {
                                lastNotifTime = now
                                val pct = (snap.progress * 100).toInt().coerceIn(0, 100)
                                val speed = Formatters.formatSpeed(snap.speedBps)
                                val phaseTxt = if (snap.phase == "audio") "الصوت" else "الفيديو"
                                val sub = buildString {
                                    append("$pct%")
                                    if (speed.isNotEmpty()) append(" • $speed")
                                    append(" • $phaseTxt")
                                }
                                notificationManager.notify(
                                    notifId,
                                    buildNotification(updatedItem, sub, pct, snap.totalBytes == 0L)
                                )
                            }
                        }
                    }

                    "paused" -> {
                        DownloadHistoryStore.updateById(req.taskId) {
                            it.copy(
                                status = DownloadStatus.PAUSED,
                                downloadedBytes = snap.downloadedBytes,
                                totalBytes = snap.totalBytes,
                                progress = snap.progress,
                                speedBps = 0L,
                                etaSeconds = 0L
                            )
                        }
                        notificationManager.cancel(notifId)
                        break
                    }

                    "cancelled" -> {
                        DownloadHistoryStore.updateById(req.taskId) {
                            it.copy(status = DownloadStatus.CANCELLED, speedBps = 0L, etaSeconds = 0L)
                        }
                        notificationManager.cancel(notifId)
                        break
                    }

                    "failed" -> {
                        DownloadHistoryStore.updateById(req.taskId) {
                            it.copy(
                                status = DownloadStatus.FAILED,
                                speedBps = 0L,
                                etaSeconds = 0L,
                                error = snap.error ?: "فشل التحميل"
                            )
                        }
                        notificationManager.cancel(notifId)
                        break
                    }

                    "ready_to_mux", "completed" -> {
                        handleCompletion(req, snap, initialItem, notifId)
                        break
                    }
                }
            }

            RustBridge.nativeRemoveTask(req.taskId)
            finishTask(req.taskId)
        }
    }

    private fun handleCompletion(
        req: DownloadRequest,
        snap: DownloadSnapshot,
        initialItem: DownloadItem,
        notifId: Int
    ) {
        val videoFile = snap.videoPath?.let { File(it) }
        val audioFile = snap.audioPath?.let { File(it) }

        if (videoFile == null || !videoFile.exists()) {
            DownloadHistoryStore.updateById(req.taskId) {
                it.copy(status = DownloadStatus.FAILED, error = "الملف غير موجود بعد التحميل")
            }
            notificationManager.cancel(notifId)
            return
        }

        val safeBase = Formatters.sanitizeFileName(req.fileName)
        var finalLocalFile: File = videoFile
        var finalExt = snap.finalExt

        // 1) Adaptive Video + Audio lossless merge
        if (snap.needsMuxing && audioFile != null && audioFile.exists()) {
            DownloadHistoryStore.updateById(req.taskId) {
                it.copy(status = DownloadStatus.MUXING, progress = 0.99f, speedBps = 0L)
            }
            notificationManager.notify(
                notifId,
                buildNotification(initialItem, "جاري دمج الصوت والفيديو...", 99, true)
            )
            val muxedTarget = File(req.outputDir, "$safeBase.$finalExt")
            val muxOk = MediaMuxerHelper.muxVideoAndAudio(
                videoPath = videoFile.absolutePath,
                audioPath = audioFile.absolutePath,
                outputPath = muxedTarget.absolutePath,
                ext = finalExt
            )
            if (muxOk) {
                videoFile.delete()
                audioFile.delete()
                finalLocalFile = muxedTarget
            } else {
                audioFile.delete()
                finalLocalFile = videoFile
            }
        }

        // 2) Smart Clip / Trim (lossless MediaExtractor + MediaMuxer before optional MP3 transcode)
        val hasClip = (initialItem.clipStartSec != null && initialItem.clipStartSec > 0L) ||
            (initialItem.clipEndSec != null && initialItem.clipEndSec > 0L)
        if (hasClip && req.format.transcodeTo != "ogg") {
            DownloadHistoryStore.updateById(req.taskId) {
                it.copy(status = DownloadStatus.MUXING, progress = 0.99f, speedBps = 0L)
            }
            notificationManager.notify(
                notifId,
                buildNotification(initialItem, "جاري قص المقطع...", 99, true)
            )
            val srcExt = finalLocalFile.extension.ifBlank { finalExt }
            val trimmedTarget = File(req.outputDir, "${safeBase}_clip.$srcExt")
            val trimOk = MediaMuxerHelper.trimMedia(
                inputPath = finalLocalFile.absolutePath,
                outputPath = trimmedTarget.absolutePath,
                startSec = initialItem.clipStartSec,
                endSec = initialItem.clipEndSec,
                ext = srcExt
            )
            if (trimOk) {
                finalLocalFile.delete()
                finalLocalFile = trimmedTarget
            }
        }

        // 3) Real MP3 (with ID3v2.3 Arabic metadata + cover art) / OGG (Opus lossless) / WAV conversion in Rust!
        val transcodeTarget = req.format.transcodeTo
        if (!transcodeTarget.isNullOrBlank()) {
            DownloadHistoryStore.updateById(req.taskId) {
                it.copy(status = DownloadStatus.MUXING, progress = 0.99f, speedBps = 0L)
            }
            val label = when (transcodeTarget) {
                "mp3" -> "جاري ترميز MP3 ودمج الغلاف..."
                "ogg" -> "جاري تغليف OGG (Opus)..."
                "wav" -> "جاري تحويل إلى WAV..."
                else -> "جاري المعالجة..."
            }
            notificationManager.notify(notifId, buildNotification(initialItem, label, 99, true))

            val convertedFile = File(req.outputDir, "$safeBase.$transcodeTarget")
            val rawConv = RustBridge.nativeConvertAudio(
                inputPath = finalLocalFile.absolutePath,
                outputPath = convertedFile.absolutePath,
                targetFormat = transcodeTarget,
                bitrateKbps = req.format.targetBitrate ?: 192,
                title = initialItem.title,
                artist = initialItem.author,
                thumbUrl = initialItem.thumbnailUrl
            )
            val convOk = runCatching {
                json.decodeFromString<ApiResponse<String>>(rawConv).ok
            }.getOrDefault(false)

            if (convOk && convertedFile.exists() && convertedFile.length() > 0L) {
                finalLocalFile.delete()
                finalLocalFile = convertedFile
                finalExt = transcodeTarget
            } else {
                // Keep original downloaded M4A/WebM rather than losing user's file
                finalExt = finalLocalFile.extension.ifBlank { "m4a" }
            }
        }

        val finalSize = finalLocalFile.length()
        val (publishedPath, mediaUri) = if (initialItem.inVault) {
            MediaMuxerHelper.saveToPrivateVault(
                context = applicationContext,
                sourceFile = finalLocalFile,
                displayName = safeBase,
                ext = finalExt
            )
        } else {
            MediaMuxerHelper.publishToDownloads(
                context = applicationContext,
                sourceFile = finalLocalFile,
                displayName = safeBase,
                ext = finalExt,
                isAudio = initialItem.isAudioOnly
            )
        }

        DownloadHistoryStore.updateById(req.taskId) {
            it.copy(
                status = DownloadStatus.COMPLETED,
                progress = 1f,
                downloadedBytes = finalSize,
                totalBytes = finalSize,
                speedBps = 0L,
                etaSeconds = 0L,
                ext = finalExt,
                outputPath = publishedPath,
                mediaUri = mediaUri?.toString(),
                error = null
            )
        }

        val doneNotif = NotificationCompat.Builder(this, RustDropApp.CHANNEL_DOWNLOADS)
            .setSmallIcon(android.R.drawable.stat_sys_download_done)
            .setContentTitle(if (initialItem.inVault) "تم الحفظ في الخزنة الخاصة" else initialItem.title)
            .setContentText("اكتمل التحميل • ${Formatters.formatBytes(finalSize)}")
            .setAutoCancel(true)
            .setContentIntent(openAppPendingIntent())
            .build()
        notificationManager.notify(notifId, doneNotif)
    }

    private fun finishTask(taskId: String) {
        activeJobs.remove(taskId)
        if (activeJobs.isEmpty()) {
            stopForeground(STOP_FOREGROUND_DETACH)
            stopSelf()
        }
    }

    private fun openAppPendingIntent(): PendingIntent {
        val intent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        return PendingIntent.getActivity(
            this,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun buildNotification(
        item: DownloadItem,
        text: String,
        progress: Int,
        indeterminate: Boolean
    ) = NotificationCompat.Builder(this, RustDropApp.CHANNEL_DOWNLOADS)
        .setSmallIcon(android.R.drawable.stat_sys_download)
        .setContentTitle(if (item.inVault) "تحميل خاص (الخزنة)" else item.title)
        .setContentText(text)
        .setProgress(100, progress, indeterminate)
        .setOngoing(true)
        .setOnlyAlertOnce(true)
        .setContentIntent(openAppPendingIntent())
        .addAction(
            android.R.drawable.ic_media_pause,
            "إيقاف مؤقت",
            serviceActionIntent(ACTION_PAUSE, item.id, 1)
        )
        .addAction(
            android.R.drawable.ic_menu_close_clear_cancel,
            "إلغاء",
            serviceActionIntent(ACTION_CANCEL, item.id, 2)
        )
        .build()

    private fun serviceActionIntent(action: String, taskId: String, code: Int): PendingIntent {
        val intent = Intent(this, DownloadService::class.java).apply {
            this.action = action
            putExtra(EXTRA_TASK_ID, taskId)
        }
        return PendingIntent.getService(
            this,
            taskId.hashCode() + code,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    override fun onDestroy() {
        serviceScope.cancel()
        super.onDestroy()
    }

    companion object {
        const val ACTION_START = "com.rustdrop.app.START"
        const val ACTION_PAUSE = "com.rustdrop.app.PAUSE"
        const val ACTION_CANCEL = "com.rustdrop.app.CANCEL"
        const val EXTRA_REQUEST_JSON = "request_json"
        const val EXTRA_ITEM_JSON = "item_json"
        const val EXTRA_TASK_ID = "task_id"
        private const val NOTIFICATION_BASE_ID = 1000

        private val helperJson = Json { encodeDefaults = true; ignoreUnknownKeys = true; classDiscriminator = "kind" }

        fun startDownload(context: Context, req: DownloadRequest, item: DownloadItem) {
            val intent = Intent(context, DownloadService::class.java).apply {
                action = ACTION_START
                putExtra(EXTRA_REQUEST_JSON, helperJson.encodeToString(req))
                putExtra(EXTRA_ITEM_JSON, helperJson.encodeToString(item))
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                context.startForegroundService(intent)
            } else {
                context.startService(intent)
            }
        }

        fun pauseDownload(context: Context, taskId: String) {
            val intent = Intent(context, DownloadService::class.java).apply {
                action = ACTION_PAUSE
                putExtra(EXTRA_TASK_ID, taskId)
            }
            context.startService(intent)
        }

        fun cancelDownload(context: Context, taskId: String) {
            val intent = Intent(context, DownloadService::class.java).apply {
                action = ACTION_CANCEL
                putExtra(EXTRA_TASK_ID, taskId)
            }
            context.startService(intent)
        }
    }
}
