package com.rustdrop.app.ui.screens

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.FileOpen
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Hub
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.Formatters
import com.rustdrop.app.data.TorrentItemSnapshot
import com.rustdrop.app.data.TorrentSettings
import com.rustdrop.app.ui.components.GradientActionButton
import com.rustdrop.app.ui.components.glassCard
import com.rustdrop.app.ui.components.neumorphicWell
import com.rustdrop.app.ui.components.springClickable
import com.rustdrop.app.ui.theme.LocalRustDropPalette

@Composable
fun TorrentScreen(
    magnetInput: String,
    isInspecting: Boolean,
    errorMessage: String?,
    torrents: List<TorrentItemSnapshot>,
    torrentSettings: TorrentSettings,
    onMagnetChange: (String) -> Unit,
    onPasteClick: () -> Unit,
    onPickTorrentFile: () -> Unit,
    onInspectClick: () -> Unit,
    onPause: (Int) -> Unit,
    onPauseAll: () -> Unit,
    onResume: (Int, Boolean) -> Unit,
    onEditFiles: (TorrentItemSnapshot) -> Unit,
    onOpenFile: (TorrentItemSnapshot) -> Unit,
    onOpenFolder: (TorrentItemSnapshot) -> Unit,
    onDelete: (Int, Boolean) -> Unit,
    onSaveSettings: (TorrentSettings) -> Unit
) {
    val palette = LocalRustDropPalette.current
    var showSettings by remember { mutableStateOf(false) }
    var deleteTarget by remember { mutableStateOf<TorrentItemSnapshot?>(null) }
    var deleteFilesToo by remember { mutableStateOf(false) }

    var upLimitText by remember(torrentSettings.uploadLimitKbps) {
        mutableStateOf(torrentSettings.uploadLimitKbps.toString())
    }
    var downLimitText by remember(torrentSettings.downloadLimitKbps) {
        mutableStateOf(torrentSettings.downloadLimitKbps.toString())
    }
    var maxActiveText by remember(torrentSettings.maxActiveTorrents) {
        mutableStateOf(torrentSettings.maxActiveTorrents.toString())
    }
    var stopSeeding by remember(torrentSettings.stopSeedingOnComplete) {
        mutableStateOf(torrentSettings.stopSeedingOnComplete)
    }
    var boostTrackers by remember(torrentSettings.boostTrackers) {
        mutableStateOf(torrentSettings.boostTrackers)
    }

    val activeCount = torrents.count { it.state == "downloading" || it.state == "initializing" }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding(),
        contentPadding = PaddingValues(start = 18.dp, end = 18.dp, top = 14.dp, bottom = 128.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        // Header
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "التورنت الذكي",
                        style = MaterialTheme.typography.headlineMedium.copy(
                            color = palette.textPrimary,
                            fontWeight = FontWeight.Bold,
                            fontSize = 24.sp
                        )
                    )
                    Text(
                        text = if (torrentSettings.uploadLimitKbps > 0) {
                            "رفع خفيف: ${torrentSettings.uploadLimitKbps} KB/s${if (torrentSettings.stopSeedingOnComplete) " • إيقاف عند 100%" else ""}"
                        } else {
                            "الرفع: غير محدود${if (torrentSettings.stopSeedingOnComplete) " • إيقاف عند 100%" else ""}"
                        },
                        style = MaterialTheme.typography.bodySmall.copy(color = palette.textMuted)
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (activeCount > 0) {
                        Box(
                            modifier = Modifier
                                .height(44.dp)
                                .glassCard(cornerRadius = 15.dp, elevation = 10.dp)
                                .springClickable(onClick = onPauseAll)
                                .padding(horizontal = 12.dp),
                            contentAlignment = Alignment.Center
                        ) {
                            Text(
                                text = "إيقاف الكل",
                                color = palette.accentStart,
                                fontSize = 12.sp,
                                fontWeight = FontWeight.Bold
                            )
                        }
                    }
                    Box(
                        modifier = Modifier
                            .size(44.dp)
                            .glassCard(cornerRadius = 15.dp, elevation = 10.dp, highlighted = showSettings)
                            .springClickable { showSettings = !showSettings },
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Tune,
                            contentDescription = "إعدادات التورنت",
                            tint = if (showSettings) palette.accentStart else palette.textPrimary,
                            modifier = Modifier.size(21.dp)
                        )
                    }
                }
            }
        }

        // Expandable Smart Low-Upload Settings Card
        item {
            AnimatedVisibility(visible = showSettings) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .glassCard(cornerRadius = 24.dp, elevation = 12.dp)
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    Text(
                        text = "إعدادات الرفع الذكي والتحكم (تُطبّق فوراً)",
                        style = MaterialTheme.typography.titleSmall.copy(
                            color = palette.textPrimary,
                            fontWeight = FontWeight.Bold
                        )
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        CompactNumberField(
                            label = "الرفع KB/s",
                            value = upLimitText,
                            onValueChange = { upLimitText = it.filter(Char::isDigit).take(6) },
                            modifier = Modifier.weight(1f)
                        )
                        CompactNumberField(
                            label = "التنزيل KB/s",
                            value = downLimitText,
                            onValueChange = { downLimitText = it.filter(Char::isDigit).take(6) },
                            modifier = Modifier.weight(1f)
                        )
                        CompactNumberField(
                            label = "أقصى نشط",
                            value = maxActiveText,
                            onValueChange = { maxActiveText = it.filter(Char::isDigit).take(2) },
                            modifier = Modifier.weight(0.85f)
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = "إيقاف الرفع تلقائياً عند 100%",
                                style = MaterialTheme.typography.bodyMedium.copy(
                                    color = palette.textPrimary,
                                    fontWeight = FontWeight.Medium
                                )
                            )
                            Text(
                                text = "يمنع استهلاك الإنترنت بعد اكتمال الملف",
                                style = MaterialTheme.typography.labelSmall.copy(color = palette.textMuted)
                            )
                        }
                        Switch(
                            checked = stopSeeding,
                            onCheckedChange = { stopSeeding = it },
                            colors = SwitchDefaults.colors(
                                checkedThumbColor = Color.White,
                                checkedTrackColor = palette.accentStart
                            )
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = "تسريع روابط Magnet بالـ Trackers الذكية",
                                style = MaterialTheme.typography.bodyMedium.copy(
                                    color = palette.textPrimary,
                                    fontWeight = FontWeight.Medium
                                )
                            )
                            Text(
                                text = "يُضيف Trackers عامة موثوقة لتسريع البدء",
                                style = MaterialTheme.typography.labelSmall.copy(color = palette.textMuted)
                            )
                        }
                        Switch(
                            checked = boostTrackers,
                            onCheckedChange = { boostTrackers = it },
                            colors = SwitchDefaults.colors(
                                checkedThumbColor = Color.White,
                                checkedTrackColor = palette.accentStart
                            )
                        )
                    }
                    GradientActionButton(
                        text = "حفظ وتطبيق فوراً",
                        onClick = {
                            onSaveSettings(
                                torrentSettings.copy(
                                    uploadLimitKbps = (upLimitText.toIntOrNull() ?: 20).coerceIn(0, 100000),
                                    downloadLimitKbps = (downLimitText.toIntOrNull() ?: 0).coerceIn(0, 500000),
                                    maxActiveTorrents = (maxActiveText.toIntOrNull() ?: 2).coerceIn(1, 10),
                                    stopSeedingOnComplete = stopSeeding,
                                    boostTrackers = boostTrackers
                                )
                            )
                            showSettings = false
                        }
                    )
                }
            }
        }

        // Input Card
        item {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .glassCard(cornerRadius = 26.dp, elevation = 16.dp)
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(54.dp)
                        .neumorphicWell(cornerRadius = 18.dp)
                        .padding(horizontal = 14.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Hub,
                        contentDescription = null,
                        tint = palette.accentStart,
                        modifier = Modifier.size(19.dp)
                    )
                    Spacer(Modifier.width(10.dp))
                    Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                        CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                            Box(modifier = Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterStart) {
                                if (magnetInput.isEmpty()) {
                                    Text(
                                        text = "magnet:?xt=urn:btih:...",
                                        color = palette.textMuted,
                                        fontSize = 13.sp,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                }
                                BasicTextField(
                                    value = magnetInput,
                                    onValueChange = onMagnetChange,
                                    singleLine = true,
                                    textStyle = TextStyle(color = palette.textPrimary, fontSize = 13.sp),
                                    cursorBrush = SolidColor(palette.accentStart),
                                    modifier = Modifier.fillMaxWidth()
                                )
                            }
                        }
                    }
                    if (magnetInput.isNotEmpty()) {
                        Spacer(Modifier.width(8.dp))
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "مسح",
                            tint = palette.textMuted,
                            modifier = Modifier
                                .size(20.dp)
                                .clickable { onMagnetChange("") }
                        )
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    GlassChipButton(
                        icon = Icons.Rounded.ContentPaste,
                        label = "لصق Magnet",
                        onClick = onPasteClick,
                        modifier = Modifier.weight(1f)
                    )
                    GlassChipButton(
                        icon = Icons.Rounded.FileOpen,
                        label = "ملف \u200E.torrent",
                        onClick = onPickTorrentFile,
                        modifier = Modifier.weight(1f)
                    )
                }

                GradientActionButton(
                    text = if (isInspecting) "جاري جلب قائمة الملفات..." else "فحص التورنت واختيار الملفات",
                    icon = Icons.Rounded.Search,
                    isLoading = isInspecting,
                    enabled = magnetInput.isNotBlank() && !isInspecting,
                    onClick = onInspectClick
                )

                if (!errorMessage.isNullOrBlank()) {
                    Text(
                        text = errorMessage,
                        color = palette.accentStart,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium
                    )
                }
            }
        }

        if (torrents.isEmpty()) {
            item {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .glassCard(cornerRadius = 26.dp, elevation = 10.dp)
                        .padding(vertical = 38.dp, horizontal = 24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Hub,
                        contentDescription = null,
                        tint = palette.accentStart.copy(alpha = 0.7f),
                        modifier = Modifier.size(40.dp)
                    )
                    Text(
                        text = "لا توجد مهام تورنت حالياً",
                        style = MaterialTheme.typography.titleMedium.copy(
                            color = palette.textPrimary,
                            fontWeight = FontWeight.Bold
                        )
                    )
                    Text(
                        text = "الصق رابط magnet أو اختر ملف \u200E.torrent لاختيار الملفات التي تريد تحميلها فقط.",
                        style = MaterialTheme.typography.bodySmall.copy(color = palette.textMuted)
                    )
                }
            }
        } else {
            items(torrents, key = { it.id }) { item ->
                TorrentTaskCard(
                    item = item,
                    onPause = { onPause(item.id) },
                    onResume = { onResume(item.id, false) },
                    onToggleForce = {
                        val isActive = item.state == "downloading" || item.state == "seeding" || item.state == "initializing"
                        if (item.forceStarted && isActive) {
                            onPause(item.id)
                        } else {
                            onResume(item.id, true)
                        }
                    },
                    onEditFiles = { onEditFiles(item) },
                    onOpenFile = { onOpenFile(item) },
                    onOpenFolder = { onOpenFolder(item) },
                    onDeleteClick = {
                        deleteFilesToo = false
                        deleteTarget = item
                    }
                )
            }
        }
    }

    deleteTarget?.let { target ->
        AlertDialog(
            onDismissRequest = { deleteTarget = null },
            containerColor = palette.sheet,
            title = {
                Text(
                    text = "حذف التورنت",
                    color = palette.textPrimary,
                    fontWeight = FontWeight.Bold
                )
            },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(
                        text = target.name,
                        color = palette.textMuted,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis
                    )
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { deleteFilesToo = !deleteFilesToo },
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Checkbox(
                            checked = deleteFilesToo,
                            onCheckedChange = { deleteFilesToo = it },
                            colors = CheckboxDefaults.colors(checkedColor = palette.accentStart)
                        )
                        Text(
                            text = "حذف الملفات المحمّلة أيضاً",
                            color = palette.textPrimary,
                            fontSize = 13.sp
                        )
                    }
                }
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        onDelete(target.id, deleteFilesToo)
                        deleteTarget = null
                    }
                ) {
                    Text("حذف", color = palette.accentStart, fontWeight = FontWeight.Bold)
                }
            },
            dismissButton = {
                TextButton(onClick = { deleteTarget = null }) {
                    Text("إلغاء", color = palette.textMuted)
                }
            }
        )
    }
}

@Composable
private fun TorrentTaskCard(
    item: TorrentItemSnapshot,
    onPause: () -> Unit,
    onResume: () -> Unit,
    onToggleForce: () -> Unit,
    onEditFiles: () -> Unit,
    onOpenFile: () -> Unit,
    onOpenFolder: () -> Unit,
    onDeleteClick: () -> Unit
) {
    val palette = LocalRustDropPalette.current
    val isActive = item.state == "downloading" || item.state == "seeding" || item.state == "initializing"
    val pct = (item.progress * 100).toInt().coerceIn(0, 100)
    val badgeColor = when (item.state) {
        "completed" -> palette.success
        "error" -> palette.accentStart
        "queued" -> Color(0xFF9E6DFF)
        "seeding" -> Color(0xFFFFA92E)
        else -> Color(0xFF40B3FF)
    }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .glassCard(cornerRadius = 22.dp, elevation = 12.dp, highlighted = item.forceStarted)
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(
                text = item.name,
                style = MaterialTheme.typography.bodyLarge.copy(
                    color = palette.textPrimary,
                    fontWeight = FontWeight.Bold,
                    fontSize = 14.sp
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f)
            )
            Spacer(Modifier.width(8.dp))
            Box(
                modifier = Modifier
                    .clip(RoundedCornerShape(999.dp))
                    .background(badgeColor.copy(alpha = 0.18f))
                    .padding(horizontal = 9.dp, vertical = 3.dp)
            ) {
                Text(
                    text = "${item.stateLabel}${if (item.forceStarted) " ⚡" else ""}",
                    color = badgeColor,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold
                )
            }
        }

        if (item.state == "initializing") {
            LinearProgressIndicator(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(6.dp)
                    .clip(RoundedCornerShape(100)),
                color = palette.accentStart,
                trackColor = palette.well
            )
        } else {
            LinearProgressIndicator(
                progress = { item.progress.coerceIn(0f, 1f) },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(6.dp)
                    .clip(RoundedCornerShape(100)),
                color = if (item.finished) palette.success else palette.accentStart,
                trackColor = palette.well
            )
        }

        if (item.speedHistory.size >= 2 && item.speedHistory.any { it > 0L }) {
            SpeedSparkline(
                samples = item.speedHistory,
                lineColor = palette.accentStart,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(22.dp)
            )
        }

        val statsLine = buildList {
            if (item.totalBytes > 0) {
                add("${Formatters.formatBytes(item.downloadedBytes)} / ${Formatters.formatBytes(item.totalBytes)}")
            }
            add("$pct%")
            if (item.downSpeedBps > 0) add("↓ ${Formatters.formatSpeed(item.downSpeedBps)}")
            if (item.upSpeedBps > 0) add("↑ ${Formatters.formatSpeed(item.upSpeedBps)}")
            if (item.peersLive > 0 || item.peersSeen > 0) add("${item.peersLive}/${item.peersSeen} peers")
        }.joinToString(" • ")

        Text(
            text = statsLine,
            style = MaterialTheme.typography.labelSmall.copy(color = palette.textMuted, fontSize = 11.sp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )

        if (!item.error.isNullOrBlank()) {
            Text(
                text = item.error,
                color = palette.accentStart,
                fontSize = 11.sp,
                maxLines = 2
            )
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            if (item.finished && !item.primaryFilePath.isNullOrBlank()) {
                SmallIconAction(
                    icon = Icons.Rounded.PlayArrow,
                    contentDescription = "فتح الملف المكتمل",
                    highlighted = true,
                    onClick = onOpenFile
                )
            } else {
                SmallIconAction(
                    icon = if (isActive) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                    contentDescription = if (isActive) "إيقاف مؤقت" else "استئناف",
                    onClick = if (isActive) onPause else onResume
                )
            }
            SmallIconAction(
                icon = Icons.Rounded.Bolt,
                contentDescription = "بدء إجباري",
                highlighted = item.forceStarted,
                onClick = onToggleForce
            )
            if (item.files.isNotEmpty()) {
                SmallIconAction(
                    icon = Icons.Rounded.Checklist,
                    contentDescription = "تعديل الملفات",
                    onClick = onEditFiles
                )
            }
            SmallIconAction(
                icon = Icons.Rounded.FolderOpen,
                contentDescription = "فتح المجلد",
                onClick = onOpenFolder
            )
            Spacer(Modifier.weight(1f))
            SmallIconAction(
                icon = Icons.Rounded.DeleteOutline,
                contentDescription = "حذف",
                tintOverride = palette.accentStart,
                onClick = onDeleteClick
            )
        }
    }
}

@Composable
private fun SpeedSparkline(
    samples: List<Long>,
    lineColor: Color,
    modifier: Modifier = Modifier
) {
    Canvas(modifier = modifier) {
        val maxVal = samples.maxOrNull()?.coerceAtLeast(1L) ?: return@Canvas
        val step = size.width / (samples.size - 1).coerceAtLeast(1)
        val strokePath = Path()
        val fillPath = Path()
        samples.forEachIndexed { idx, value ->
            val x = idx * step
            val y = size.height - 2f - (value.toFloat() / maxVal.toFloat()) * (size.height - 4f)
            if (idx == 0) {
                strokePath.moveTo(x, y)
                fillPath.moveTo(x, size.height)
                fillPath.lineTo(x, y)
            } else {
                strokePath.lineTo(x, y)
                fillPath.lineTo(x, y)
            }
        }
        fillPath.lineTo(size.width, size.height)
        fillPath.close()
        drawPath(fillPath, color = lineColor.copy(alpha = 0.16f))
        drawPath(
            strokePath,
            color = lineColor,
            style = Stroke(width = 2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
        )
    }
}

@Composable
private fun SmallIconAction(
    icon: ImageVector,
    contentDescription: String,
    highlighted: Boolean = false,
    tintOverride: Color? = null,
    onClick: () -> Unit
) {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = Modifier
            .size(36.dp)
            .clip(RoundedCornerShape(12.dp))
            .background(if (highlighted) palette.accentStart.copy(alpha = 0.22f) else palette.well)
            .border(
                width = 0.8.dp,
                color = if (highlighted) palette.accentStart.copy(alpha = 0.55f) else palette.rimSoft,
                shape = RoundedCornerShape(12.dp)
            )
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        Icon(
            imageVector = icon,
            contentDescription = contentDescription,
            tint = tintOverride ?: if (highlighted) palette.accentStart else palette.textPrimary,
            modifier = Modifier.size(18.dp)
        )
    }
}

@Composable
private fun GlassChipButton(
    icon: ImageVector,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    Row(
        modifier = modifier
            .height(42.dp)
            .neumorphicWell(cornerRadius = 14.dp)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.Center
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = palette.accentStart,
            modifier = Modifier.size(16.dp)
        )
        Spacer(Modifier.width(6.dp))
        Text(
            text = label,
            color = palette.textPrimary,
            fontSize = 12.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1
        )
    }
}

@Composable
private fun CompactNumberField(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(
            text = label,
            fontSize = 11.sp,
            color = palette.textMuted,
            maxLines = 1
        )
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(42.dp)
                .neumorphicWell(cornerRadius = 12.dp)
                .padding(horizontal = 10.dp),
            contentAlignment = Alignment.CenterStart
        ) {
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                textStyle = TextStyle(color = palette.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.SemiBold),
                cursorBrush = SolidColor(palette.accentStart),
                modifier = Modifier.fillMaxWidth()
            )
        }
    }
}
