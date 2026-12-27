package com.rustdrop.app.engine

import android.app.Notification
import android.app.NotificationChannel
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
import com.rustdrop.app.R
import com.rustdrop.app.RustBridge
import com.rustdrop.app.data.Formatters

class TorrentForegroundService : Service() {

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        ensureChannel()
        when (intent?.action) {
            ACTION_PAUSE_ALL -> {
                Thread {
                    runCatching { RustBridge.nativeTorrentPauseAll() }
                }.start()
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_STOP -> {
                stopSelf()
                return START_NOT_STICKY
            }
            else -> {
                val activeCount = intent?.getIntExtra(EXTRA_ACTIVE_COUNT, 1) ?: 1
                val totalDownBps = intent?.getLongExtra(EXTRA_DOWN_BPS, 0L) ?: 0L
                val totalUpBps = intent?.getLongExtra(EXTRA_UP_BPS, 0L) ?: 0L
                val notif = buildNotification(activeCount, totalDownBps, totalUpBps)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    startForeground(
                        NOTIF_ID,
                        notif,
                        ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
                    )
                } else {
                    startForeground(NOTIF_ID, notif)
                }
            }
        }
        return START_NOT_STICKY
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            if (nm.getNotificationChannel(CHANNEL_ID) == null) {
                val ch = NotificationChannel(
                    CHANNEL_ID,
                    "تحميلات التورنت",
                    NotificationManager.IMPORTANCE_LOW
                ).apply {
                    description = "إبقاء تحميل التورنت نشطاً في الخلفية"
                    setShowBadge(false)
                }
                nm.createNotificationChannel(ch)
            }
        }
    }

    private fun buildNotification(activeCount: Int, downBps: Long, upBps: Long): Notification {
        val openIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val pauseIntent = PendingIntent.getService(
            this,
            1,
            Intent(this, TorrentForegroundService::class.java).apply {
                action = ACTION_PAUSE_ALL
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val speedLine = buildList {
            add("نشط: $activeCount")
            if (downBps > 0) add("↓ ${Formatters.formatSpeed(downBps)}")
            if (upBps > 0) add("↑ ${Formatters.formatSpeed(upBps)}")
        }.joinToString(" • ")

        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_rustdrop_logo)
            .setContentTitle("RustDrop — التورنت الذكي")
            .setContentText(speedLine)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setContentIntent(openIntent)
            .addAction(0, "إيقاف الكل", pauseIntent)
            .build()
    }

    companion object {
        private const val CHANNEL_ID = "rustdrop_torrent_fg"
        private const val NOTIF_ID = 4207
        private const val ACTION_UPDATE = "com.rustdrop.app.torrent.UPDATE"
        private const val ACTION_PAUSE_ALL = "com.rustdrop.app.torrent.PAUSE_ALL"
        private const val ACTION_STOP = "com.rustdrop.app.torrent.STOP"
        private const val EXTRA_ACTIVE_COUNT = "active_count"
        private const val EXTRA_DOWN_BPS = "down_bps"
        private const val EXTRA_UP_BPS = "up_bps"

        fun update(ctx: Context, activeCount: Int, downBps: Long, upBps: Long) {
            if (activeCount <= 0) {
                stop(ctx)
                return
            }
            val i = Intent(ctx, TorrentForegroundService::class.java).apply {
                action = ACTION_UPDATE
                putExtra(EXTRA_ACTIVE_COUNT, activeCount)
                putExtra(EXTRA_DOWN_BPS, downBps)
                putExtra(EXTRA_UP_BPS, upBps)
            }
            runCatching {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    ctx.startForegroundService(i)
                } else {
                    ctx.startService(i)
                }
            }
        }

        fun stop(ctx: Context) {
            runCatching {
                ctx.stopService(Intent(ctx, TorrentForegroundService::class.java))
            }
        }
    }
}
