package com.rustdrop.app

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.animation.Crossfade
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.core.content.ContextCompat
import com.rustdrop.app.data.DownloadStatus
import com.rustdrop.app.ui.MainViewModel
import com.rustdrop.app.ui.NavTab
import com.rustdrop.app.ui.components.PlaylistPickerSheet
import com.rustdrop.app.ui.components.QualityPickerSheet
import com.rustdrop.app.ui.components.RustDropBottomBar
import com.rustdrop.app.ui.screens.DownloadsScreen
import com.rustdrop.app.ui.screens.HomeScreen
import com.rustdrop.app.ui.screens.SettingsScreen
import com.rustdrop.app.ui.theme.LocalRustDropPalette
import com.rustdrop.app.ui.theme.RustDropTheme

class MainActivity : ComponentActivity() {
    private val viewModel: MainViewModel by viewModels()

    private val notificationPermission = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { }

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
            val isAnalyzing by viewModel.isAnalyzing.collectAsState()
            val errorMessage by viewModel.errorMessage.collectAsState()
            val downloads by viewModel.downloads.collectAsState()
            val resolvedVideo by viewModel.resolvedVideo.collectAsState()
            val resolvedPlaylist by viewModel.resolvedPlaylist.collectAsState()

            LaunchedEffect(Unit) {
                viewModel.checkAutoPaste()
            }

            val activeCount = downloads.count {
                it.status == DownloadStatus.DOWNLOADING || it.status == DownloadStatus.MUXING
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
                Scaffold(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(palette.bg),
                    containerColor = palette.bg,
                    bottomBar = {
                        RustDropBottomBar(
                            selectedTab = selectedTab,
                            activeCount = activeCount,
                            onSelect = viewModel::selectTab
                        )
                    }
                ) { innerPadding ->
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(bottom = innerPadding.calculateBottomPadding())
                    ) {
                        Crossfade(targetState = selectedTab, label = "tab_switch") { tab ->
                            when (tab) {
                                NavTab.HOME -> HomeScreen(
                                    urlInput = urlInput,
                                    isAnalyzing = isAnalyzing,
                                    errorMessage = errorMessage,
                                    recentDownloads = downloads,
                                    onUrlChange = viewModel::updateUrl,
                                    onPasteClick = viewModel::pasteFromClipboard,
                                    onAnalyzeClick = { viewModel.analyzeUrl() },
                                    onOpenSettings = { viewModel.selectTab(NavTab.SETTINGS) },
                                    onOpenDownload = viewModel::openMedia
                                )
                                NavTab.DOWNLOADS -> DownloadsScreen(
                                    downloads = downloads,
                                    onPause = viewModel::pauseDownload,
                                    onResume = viewModel::resumeDownload,
                                    onCancel = viewModel::cancelDownload,
                                    onOpen = viewModel::openMedia,
                                    onShare = viewModel::shareMedia,
                                    onClearCompleted = viewModel::clearCompleted
                                )
                                NavTab.SETTINGS -> SettingsScreen(
                                    settings = settings,
                                    engineVersion = viewModel.engineVersion,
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
                    }

                    resolvedVideo?.let { video ->
                        QualityPickerSheet(
                            video = video,
                            defaultQuality = settings.defaultQuality,
                            onDismiss = viewModel::dismissSheet,
                            onDownload = { fmt -> viewModel.startDownload(video, fmt) }
                        )
                    }

                    resolvedPlaylist?.let { playlist ->
                        PlaylistPickerSheet(
                            playlist = playlist,
                            onDismiss = viewModel::dismissSheet,
                            onPickVideo = viewModel::analyzePlaylistItem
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
        if (intent?.action == Intent.ACTION_SEND && intent.type == "text/plain") {
            val text = intent.getStringExtra(Intent.EXTRA_TEXT)
            if (!text.isNullOrBlank()) {
                viewModel.handleIncomingShareText(text)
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
