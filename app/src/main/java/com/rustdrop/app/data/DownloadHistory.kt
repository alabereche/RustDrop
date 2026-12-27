package com.rustdrop.app.data

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.File

object DownloadHistoryStore {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
    }

    private var storeFile: File? = null
    private val _items = MutableStateFlow<List<DownloadItem>>(emptyList())
    val items: StateFlow<List<DownloadItem>> = _items.asStateFlow()

    fun init(context: Context) {
        if (storeFile != null) return
        val file = File(context.filesDir, "downloads_history.json")
        storeFile = file
        if (file.exists()) {
            runCatching {
                val loaded = json.decodeFromString<List<DownloadItem>>(file.readText())
                // Mark any interrupted active downloads as PAUSED cleanly
                _items.value = loaded.map { item ->
                    if (item.status == DownloadStatus.DOWNLOADING || item.status == DownloadStatus.MUXING) {
                        item.copy(status = DownloadStatus.PAUSED, speedBps = 0L, etaSeconds = 0L)
                    } else item
                }
            }
        }
    }

    @Synchronized
    fun upsert(item: DownloadItem) {
        val current = _items.value.toMutableList()
        val idx = current.indexOfFirst { it.id == item.id }
        if (idx >= 0) {
            current[idx] = item
        } else {
            current.add(0, item)
        }
        _items.value = current
        persist()
    }

    @Synchronized
    fun updateById(id: String, transform: (DownloadItem) -> DownloadItem) {
        val current = _items.value.toMutableList()
        val idx = current.indexOfFirst { it.id == id }
        if (idx >= 0) {
            current[idx] = transform(current[idx])
            _items.value = current
            persist()
        }
    }

    @Synchronized
    fun remove(id: String) {
        _items.value = _items.value.filterNot { it.id == id }
        persist()
    }

    @Synchronized
    fun clearCompleted() {
        _items.value = _items.value.filterNot {
            it.status == DownloadStatus.COMPLETED || it.status == DownloadStatus.CANCELLED
        }
        persist()
    }

    private fun persist() {
        val file = storeFile ?: return
        runCatching {
            file.writeText(json.encodeToString(_items.value))
        }
    }
}
