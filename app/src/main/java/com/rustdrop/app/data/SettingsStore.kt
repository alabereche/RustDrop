package com.rustdrop.app.data

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class SettingsStore(context: Context) {
    private val prefs = context.getSharedPreferences("rustdrop_settings", Context.MODE_PRIVATE)

    private val _settings = MutableStateFlow(load())
    val settings: StateFlow<AppSettings> = _settings.asStateFlow()

    private fun load(): AppSettings {
        val themeName = prefs.getString("theme_mode", ThemeMode.DARK.name) ?: ThemeMode.DARK.name
        val theme = ThemeMode.entries.firstOrNull { it.name == themeName } ?: ThemeMode.DARK
        return AppSettings(
            saveFolderName = prefs.getString("save_folder", "Downloads/RustDrop") ?: "Downloads/RustDrop",
            defaultQuality = prefs.getString("default_quality", "1080p HD") ?: "1080p HD",
            concurrentConnections = prefs.getInt("concurrency", 4).coerceIn(1, 8),
            autoPasteClipboard = prefs.getBoolean("auto_paste", true),
            wifiOnly = prefs.getBoolean("wifi_only", false),
            themeMode = theme,
            cookies = prefs.getString("cookies", "") ?: "",
            preferredClient = prefs.getString("preferred_client", "auto") ?: "auto"
        )
    }

    fun update(transform: (AppSettings) -> AppSettings) {
        val updated = transform(_settings.value)
        _settings.value = updated
        prefs.edit()
            .putString("save_folder", updated.saveFolderName)
            .putString("default_quality", updated.defaultQuality)
            .putInt("concurrency", updated.concurrentConnections)
            .putBoolean("auto_paste", updated.autoPasteClipboard)
            .putBoolean("wifi_only", updated.wifiOnly)
            .putString("theme_mode", updated.themeMode.name)
            .putString("cookies", updated.cookies)
            .putString("preferred_client", updated.preferredClient)
            .apply()
    }
}
