package com.rustdrop.app

object RustBridge {
    init {
        System.loadLibrary("rustdrop_core")
    }

    external fun nativeInit()
    external fun nativeEngineVersion(): String
    external fun nativeResolveUrl(url: String, optionsJson: String): String
    external fun nativeStartDownload(requestJson: String): String
    external fun nativePauseDownload(taskId: String)
    external fun nativeCancelDownload(taskId: String)
    external fun nativeGetSnapshot(taskId: String): String
    external fun nativeRemoveTask(taskId: String)
}
