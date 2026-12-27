package com.rustdrop.app

object RustBridge {
    @Volatile
    var isLoaded: Boolean = false
        private set

    @Volatile
    var loadError: String? = null
        private set

    init {
        try {
            System.loadLibrary("rustdrop_core")
            isLoaded = true
        } catch (t: Throwable) {
            isLoaded = false
            loadError = t.message ?: t.javaClass.simpleName
        }
    }

    fun safeInit(): Boolean {
        if (!isLoaded) return false
        return try {
            nativeInit()
            true
        } catch (t: Throwable) {
            loadError = t.message ?: t.javaClass.simpleName
            false
        }
    }

    external fun nativeInit()
    external fun nativeEngineVersion(): String
    external fun nativeGetConfigLabel(): String
    external fun nativeResolveUrl(url: String, optionsJson: String): String
    external fun nativeStartDownload(requestJson: String): String
    external fun nativePauseDownload(taskId: String)
    external fun nativeCancelDownload(taskId: String)
    external fun nativeGetSnapshot(taskId: String): String
    external fun nativeRemoveTask(taskId: String)
    external fun nativeDownloadCaption(url: String, format: String, outputPath: String): String
    external fun nativeConvertAudio(
        inputPath: String,
        outputPath: String,
        targetFormat: String,
        bitrateKbps: Int,
        title: String,
        artist: String,
        thumbUrl: String
    ): String
    external fun nativeDownloadThumbnail(url: String, outputPath: String): String
    external fun nativeRefreshRemoteConfig(cachePath: String): String
    external fun nativeTorrentInit(settingsJson: String): String
    external fun nativeTorrentInspect(source: String): String
    external fun nativeTorrentAdd(reqJson: String): String
    external fun nativeTorrentList(): String
    external fun nativeTorrentPause(id: Int): String
    external fun nativeTorrentResume(id: Int, forceStart: Boolean): String
    external fun nativeTorrentUpdateFiles(id: Int, filesJson: String): String
    external fun nativeTorrentDelete(id: Int, deleteFiles: Boolean): String
    external fun nativeTorrentUpdateSettings(settingsJson: String): String
    external fun nativeTorrentPauseAll(): String
    external fun nativeTorrentResumeWifi(): String
    external fun nativeTorrentShutdown(): String
    external fun nativeGetDiagLogs(): String
    external fun nativeClearDiagLogs(): String
    external fun nativeCheckUpdate(currentVersion: String, platform: String): String
    external fun nativeGetCompressPresets(): String
    external fun nativeCompressImage(inputPath: String, presetId: String, outputDir: String): String
    external fun nativeBatchProcessImages(inputsJson: String, targetFormat: String, outputDir: String): String
}
