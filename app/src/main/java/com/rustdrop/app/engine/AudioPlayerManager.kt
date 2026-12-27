package com.rustdrop.app.engine

import android.content.Context
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.net.Uri
import com.rustdrop.app.data.DownloadItem
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.io.File

data class MiniPlayerState(
    val item: DownloadItem? = null,
    val isPlaying: Boolean = false,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L
) {
    val progress: Float
        get() = if (durationMs > 0L) (positionMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 1f) else 0f
}

object AudioPlayerManager {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private var player: MediaPlayer? = null
    private var tickerJob: Job? = null

    private val _state = MutableStateFlow(MiniPlayerState())
    val state: StateFlow<MiniPlayerState> = _state.asStateFlow()

    fun play(context: Context, item: DownloadItem) {
        stopInternal()

        val uri: Uri = (when {
            !item.mediaUri.isNullOrBlank() -> Uri.parse(item.mediaUri)
            !item.outputPath.isNullOrBlank() -> {
                val f = File(item.outputPath)
                if (f.exists()) Uri.fromFile(f) else null
            }
            else -> null
        }) ?: return

        try {
            val mp = MediaPlayer().apply {
                setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build()
                )
                setDataSource(context.applicationContext, uri)
                setOnPreparedListener { ready ->
                    ready.start()
                    _state.value = MiniPlayerState(
                        item = item,
                        isPlaying = true,
                        positionMs = 0L,
                        durationMs = ready.duration.toLong().coerceAtLeast(0L)
                    )
                    startTicker()
                }
                setOnCompletionListener {
                    _state.value = _state.value.copy(isPlaying = false, positionMs = _state.value.durationMs)
                    tickerJob?.cancel()
                }
                setOnErrorListener { _, _, _ ->
                    stop()
                    true
                }
                prepareAsync()
            }
            player = mp
        } catch (_: Throwable) {
            stop()
        }
    }

    fun togglePlayPause() {
        val mp = player ?: return
        runCatching {
            if (mp.isPlaying) {
                mp.pause()
                _state.value = _state.value.copy(isPlaying = false)
                tickerJob?.cancel()
            } else {
                mp.start()
                _state.value = _state.value.copy(isPlaying = true)
                startTicker()
            }
        }
    }

    fun seekBy(deltaMs: Long) {
        val mp = player ?: return
        runCatching {
            val next = (mp.currentPosition + deltaMs).coerceIn(0L, mp.duration.toLong().coerceAtLeast(0L))
            mp.seekTo(next.toInt())
            _state.value = _state.value.copy(positionMs = next)
        }
    }

    fun seekTo(fraction: Float) {
        val mp = player ?: return
        runCatching {
            val target = (fraction.coerceIn(0f, 1f) * mp.duration).toInt()
            mp.seekTo(target)
            _state.value = _state.value.copy(positionMs = target.toLong())
        }
    }

    fun stop() {
        stopInternal()
        _state.value = MiniPlayerState()
    }

    private fun stopInternal() {
        tickerJob?.cancel()
        tickerJob = null
        runCatching {
            player?.stop()
            player?.release()
        }
        player = null
    }

    private fun startTicker() {
        tickerJob?.cancel()
        tickerJob = scope.launch {
            while (true) {
                delay(300)
                val mp = player ?: break
                runCatching {
                    _state.value = _state.value.copy(
                        isPlaying = mp.isPlaying,
                        positionMs = mp.currentPosition.toLong(),
                        durationMs = mp.duration.toLong().coerceAtLeast(0L)
                    )
                }
            }
        }
    }
}
