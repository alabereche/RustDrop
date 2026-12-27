package com.rustdrop.app

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.animation.Crossfade
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import com.rustdrop.app.data.DownloadStatus
import com.rustdrop.app.ui.MainViewModel
import com.rustdrop.app.ui.NavTab
import com.rustdrop.app.ui.components.ConverterSheet
import com.rustdrop.app.ui.components.GlassAmbientBackdrop
import com.rustdrop.app.ui.components.MiniPlayerBar
import com.rustdrop.app.ui.components.PlaylistPickerSheet
import com.rustdrop.app.ui.components.QualityPickerSheet
import com.rustdrop.app.ui.components.RustDropBottomBar
import com.rustdrop.app.ui.components.TorrentPreviewSheet
import com.rustdrop.app.ui.screens.DownloadsScreen
import com.rustdrop.app.ui.screens.HomeScreen
import com.rustdrop.app.ui.screens.SettingsScreen
import com.rustdrop.app.ui.screens.TorrentScreen
import com.rustdrop.app.ui.theme.LocalRustDropPalette
import com.rustdrop.app.ui.theme.RustDropTheme

class MainActivity : FragmentActivity() {
    private val viewModel: MainViewModel by viewModels()
    private var pendingBatchTargetFormat: String = "compress:whatsapp"

    private val notificationPermission = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { }

    private val torrentFilePicker = registerForActivityResult(
        ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri != null) {
            viewModel.handleTorrentFileUri(uri)
        }
    }

    private val batchImagePicker = registerForActivityResult(
        ActivityResultContracts.OpenMultipleDocuments()
    ) { uris ->
        if (!uris.isNullOrEmpty()) {
            viewModel.processBatchImages(uris, pendingBatchTargetFormat)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(Color.Transparent.toArgb()),
            navigationBarStyle = SystemBarStyle.dark(Color.Transparent.toArgb())
        )
        requestNotificationPermissionIfNeeded()
        handleIntent(intent)

        setContent {
            val settings by viewModel.settings.collectAsState()
            val selectedTab by viewModel.selectedTab.collectAsState()
            val urlInput by viewModel.urlInput.collectAsState()
            val clipboardSuggestion by viewModel.clipboardSuggestion.collectAsState()
            val isAnalyzing by viewModel.isAnalyzing.collectAsState()
            val errorMessage by viewModel.errorMessage.collectAsState()
            val downloads by viewModel.downloads.collectAsState()
            val resolvedVideo by viewModel.resolvedVideo.collectAsState()
            val resolvedPlaylist by viewModel.resolvedPlaylist.collectAsState()
            val miniPlayer by viewModel.miniPlayer.collectAsState()
            val vaultUnlocked by viewModel.vaultUnlocked.collectAsState()
            val configStatus by viewModel.configStatus.collectAsState()
            val isRefreshingConfig by viewModel.isRefreshingConfig.collectAsState()

            val magnetInput by viewModel.magnetInput.collectAsState()
            val isInspectingTorrent by viewModel.isInspectingTorrent.collectAsState()
            val torrentError by viewModel.torrentError.collectAsState()
            val torrents by viewModel.torrents.collectAsState()
            val torrentSettings by viewModel.torrentSettings.collectAsState()
            val torrentPreview by viewModel.torrentPreview.collectAsState()
            val editingTorrent by viewModel.editingTorrent.collectAsState()

            val diagLogs by viewModel.diagLogs.collectAsState()
            val updateResult by viewModel.updateResult.collectAsState()
            val isCheckingUpdate by viewModel.isCheckingUpdate.collectAsState()
            val showConverterSheet by viewModel.showConverterSheet.collectAsState()
            val isConvertingBatch by viewModel.isConvertingBatch.collectAsState()
            val converterStatus by viewModel.converterStatus.collectAsState()

            LaunchedEffect(Unit) {
                viewModel.checkAutoPaste()
            }

            val activeCount = downloads.count {
                it.status == DownloadStatus.DOWNLOADING || it.status == DownloadStatus.MUXING
            }
            val activeTorrentCount = torrents.count {
                it.state == "downloading" || it.state == "initializing"
            }

            RustDropTheme(themeMode = settings.themeMode) {
                val palette = LocalRustDropPalette.current
                LaunchedEffect(palette.isDark) {
                    enableEdgeToEdge(
                        statusBarStyle = if (palette.isDark) {
                            SystemBarStyle.dark(Color.Transparent.toArgb())
                        } else {
                            SystemBarStyle.light(Color.Transparent.toArgb(), Color.Transparent.toArgb())
                        },
                        navigationBarStyle = if (palette.isDark) {
                            SystemBarStyle.dark(Color.Transparent.toArgb())
                        } else {
                            SystemBarStyle.light(Color.Transparent.toArgb(), Color.Transparent.toArgb())
                        }
                    )
                }

                Box(modifier = Modifier.fillMaxSize()) {
                    GlassAmbientBackdrop()

                    Crossfade(
                        targetState = selectedTab,
                        label = "tab_switch",
                        modifier = Modifier.fillMaxSize()
                    ) { tab ->
                        when (tab) {
                            NavTab.HOME -> HomeScreen(
                                urlInput = urlInput,
                                clipboardSuggestion = clipboardSuggestion,
                                isAnalyzing = isAnalyzing,
                                errorMessage = errorMessage,
                                recentDownloads = downloads,
                                onUrlChange = viewModel::updateUrl,
                                onPasteClick = viewModel::pasteFromClipboard,
                                onAcceptClipboard = viewModel::acceptClipboardSuggestion,
                                onDismissClipboard = viewModel::dismissClipboardSuggestion,
                                onAnalyzeClick = { viewModel.analyzeUrl() },
                                onOpenSettings = { viewModel.selectTab(NavTab.SETTINGS) },
                                onOpenConverter = viewModel::openConverterSheet,
                                onOpenDownload = viewModel::openMedia
                            )
                            NavTab.DOWNLOADS -> DownloadsScreen(
                                downloads = downloads,
                                vaultUnlocked = vaultUnlocked,
                                onUnlockVault = { viewModel.unlockVault(this@MainActivity) },
                                onLockVault = viewModel::lockVault,
                                onPause = viewModel::pauseDownload,
                                onResume = viewModel::resumeDownload,
                                onCancel = viewModel::cancelDownload,
                                onOpen = viewModel::openMedia,
                                onShare = viewModel::shareMedia,
                                onClearCompleted = viewModel::clearCompleted
                            )
                            NavTab.TORRENT -> TorrentScreen(
                                magnetInput = magnetInput,
                                isInspecting = isInspectingTorrent,
                                errorMessage = torrentError,
                                torrents = torrents,
                                torrentSettings = torrentSettings,
                                onMagnetChange = viewModel::updateMagnetInput,
                                onPasteClick = viewModel::pasteMagnetFromClipboard,
                                onPickTorrentFile = {
                                    torrentFilePicker.launch(
                                        arrayOf("application/x-bittorrent", "application/octet-stream", "*/*")
                                    )
                                },
                                onInspectClick = { viewModel.inspectTorrentSource() },
                                onPause = viewModel::pauseTorrent,
                                onPauseAll = viewModel::pauseAllTorrents,
                                onResume = viewModel::resumeTorrent,
                                onEditFiles = viewModel::openTorrentEditSheet,
                                onOpenFile = viewModel::openTorrentPrimaryFile,
                                onOpenFolder = viewModel::openTorrentFolder,
                                onDelete = viewModel::deleteTorrent,
                                onSaveSettings = viewModel::saveTorrentSettings
                            )
                            NavTab.SETTINGS -> SettingsScreen(
                                settings = settings,
                                engineVersion = viewModel.engineVersion,
                                configStatus = configStatus,
                                isRefreshingConfig = isRefreshingConfig,
                                diagLogs = diagLogs,
                                updateResult = updateResult,
                                isCheckingUpdate = isCheckingUpdate,
                                onRefreshConfig = { viewModel.refreshRemoteConfig(showToast = true) },
                                onCheckUpdate = viewModel::checkForUpdate,
                                onOpenUpdateUrl = viewModel::openUpdateUrl,
                                onRefreshDiagLogs = viewModel::refreshDiagLogs,
                                onCopyLastDiagError = viewModel::copyLastDiagError,
                                onClearDiagLogs = viewModel::clearDiagLogs,
                                onQualityChange = viewModel::updateDefaultQuality,
                                onConcurrencyChange = viewModel::updateConcurrency,
                                onAutoPasteChange = viewModel::updateAutoPaste,
                                onWifiOnlyChange = viewModel::updateWifiOnly,
                                onThemeChange = viewModel::updateTheme,
                                onCookiesChange = viewModel::updateCookies,
                                onClientChange = viewModel::updatePreferredClient
                            )
                        }
                    }

                    // Stacked floating controls: Liquid Glass Mini Player + Floating Capsule Tab Bar
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .align(Alignment.BottomCenter)
                    ) {
                        MiniPlayerBar(
                            state = miniPlayer,
                            onTogglePlay = viewModel::toggleMiniPlayer,
                            onSeekBack = { viewModel.seekMiniPlayerBy(-10_000L) },
                            onSeekForward = { viewModel.seekMiniPlayerBy(10_000L) },
                            onClose = viewModel::closeMiniPlayer
                        )
                        if (miniPlayer.item != null) {
                            Spacer(Modifier.height(4.dp))
                        }
                        RustDropBottomBar(
                            selectedTab = selectedTab,
                            activeCount = activeCount,
                            activeTorrentCount = activeTorrentCount,
                            onSelect = viewModel::selectTab
                        )
                    }

                    resolvedVideo?.let { video ->
                        QualityPickerSheet(
                            video = video,
                            defaultQuality = settings.defaultQuality,
                            onDismiss = viewModel::dismissSheet,
                            onDownload = { fmt, start, end, vault ->
                                viewModel.startDownload(video, fmt, start, end, vault)
                            },
                            onDownloadThumbnail = { viewModel.downloadThumbnail(video) },
                            onDownloadCaption = { track, fmt -> viewModel.downloadCaption(video, track, fmt) }
                        )
                    }

                    resolvedPlaylist?.let { playlist ->
                        PlaylistPickerSheet(
                            playlist = playlist,
                            onDismiss = viewModel::dismissSheet,
                            onBatchDownload = { items, asAudio ->
                                viewModel.startBatchPlaylistDownload(items, asAudio)
                            }
                        )
                    }

                    torrentPreview?.let { preview ->
                        TorrentPreviewSheet(
                            title = preview.name.ifBlank { "اختيار ملفات التورنت" },
                            infoHash = preview.infoHash,
                            totalBytes = preview.totalBytes,
                            files = preview.files,
                            isEditMode = false,
                            onDismiss = viewModel::dismissTorrentSheet,
                            onConfirm = { selected, forceStart ->
                                viewModel.startTorrentDownload(preview, selected, forceStart)
                            }
                        )
                    }

                    editingTorrent?.let { tr ->
                        TorrentPreviewSheet(
                            title = "تعديل ملفات: ${tr.name}",
                            infoHash = tr.infoHash,
                            totalBytes = tr.totalBytes,
                            files = tr.files,
                            isEditMode = true,
                            onDismiss = viewModel::dismissTorrentSheet,
                            onConfirm = { selected, _ ->
                                viewModel.updateTorrentSelectedFiles(tr.id, selected)
                            }
                        )
                    }

                    if (showConverterSheet) {
                        ConverterSheet(
                            isBusy = isConvertingBatch,
                            statusText = converterStatus,
                            onDismiss = viewModel::dismissConverterSheet,
                            onPickAndProcess = { targetFormat ->
                                pendingBatchTargetFormat = targetFormat
                                batchImagePicker.launch(arrayOf("image/*"))
                            }
                        )
                    }
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleIntent(intent)
    }

    override fun onResume() {
        super.onResume()
        viewModel.checkAutoPaste()
    }

    private fun handleIntent(intent: Intent?) {
        if (intent == null) return
        when (intent.action) {
            Intent.ACTION_SEND -> {
                if (intent.type == "text/plain") {
                    val text = intent.getStringExtra(Intent.EXTRA_TEXT)
                    if (!text.isNullOrBlank()) {
                        viewModel.handleIncomingShareText(text)
                    }
                }
            }
            Intent.ACTION_VIEW -> {
                val data = intent.data ?: return
                val scheme = data.scheme?.lowercase()
                if (scheme == "magnet") {
                    viewModel.handleIncomingShareText(data.toString())
                } else if (scheme == "content" || scheme == "file") {
                    viewModel.handleTorrentFileUri(data)
                }
            }
        }
    }

    private fun requestNotificationPermissionIfNeeded() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            if (ContextCompat.checkSelfPermission(
                    this,
                    Manifest.permission.POST_NOTIFICATIONS
                ) != PackageManager.PERMISSION_GRANTED
            ) {
                notificationPermission.launch(Manifest.permission.POST_NOTIFICATIONS)
            }
        }
    }
}
