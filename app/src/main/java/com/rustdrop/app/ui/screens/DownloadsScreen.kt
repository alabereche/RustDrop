package com.rustdrop.app.ui.screens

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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Share
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.DownloadItem
import com.rustdrop.app.data.DownloadStatus
import com.rustdrop.app.data.Formatters
import com.rustdrop.app.ui.components.VideoThumbBox
import com.rustdrop.app.ui.theme.LocalRustDropPalette

private enum class DownloadsFilter(val label: String) {
    ALL("الكل"),
    ACTIVE("نشط"),
    COMPLETED("مكتمل")
}

@Composable
fun DownloadsScreen(
    downloads: List<DownloadItem>,
    onPause: (DownloadItem) -> Unit,
    onResume: (DownloadItem) -> Unit,
    onCancel: (DownloadItem) -> Unit,
    onOpen: (DownloadItem) -> Unit,
    onShare: (DownloadItem) -> Unit,
    onClearCompleted: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    var filter by remember { mutableStateOf(DownloadsFilter.ALL) }

    val activeItems = downloads.filter {
        it.status == DownloadStatus.DOWNLOADING ||
            it.status == DownloadStatus.PAUSED ||
            it.status == DownloadStatus.MUXING ||
            it.status == DownloadStatus.FAILED
    }
    val completedItems = downloads.filter { it.status == DownloadStatus.COMPLETED }

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(palette.bg)
            .statusBarsPadding()
    ) {
        // 1) Minimal header matching downloads_screen_ui verbatim
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp, vertical = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(
                text = "التحميلات",
                style = MaterialTheme.typography.headlineMedium.copy(
                    color = palette.textPrimary,
                    fontWeight = FontWeight.Bold,
                    fontSize = 26.sp
                )
            )
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .clip(CircleShape)
                    .background(palette.surface)
                    .border(1.dp, palette.border, CircleShape)
                    .clickable(enabled = completedItems.isNotEmpty(), onClick = onClearCompleted),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    imageVector = Icons.Rounded.DeleteOutline,
                    contentDescription = "مسح المكتملة",
                    tint = if (completedItems.isNotEmpty()) palette.textMuted else palette.textMuted.copy(alpha = 0.4f),
                    modifier = Modifier.size(20.dp)
                )
            }
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .height(1.dp)
                .background(palette.divider)
        )

        // 2) Filter pill tabs aligned RTL start (right)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp, vertical = 14.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            DownloadsFilter.entries.forEach { f ->
                val selected = filter == f
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(18.dp))
                        .background(if (selected) palette.accentTint else palette.surface)
                        .border(
                            width = 1.dp,
                            color = if (selected) palette.accentStart else palette.border,
                            shape = RoundedCornerShape(18.dp)
                        )
                        .clickable { filter = f }
                        .padding(horizontal = 18.dp, vertical = 8.dp)
                ) {
                    Text(
                        text = f.label,
                        style = MaterialTheme.typography.labelMedium.copy(
                            color = if (selected) palette.textPrimary else palette.textMuted,
                            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                            fontSize = 13.sp
                        )
                    )
                }
            }
        }

        val showActive = filter != DownloadsFilter.COMPLETED && activeItems.isNotEmpty()
        val showCompleted = filter != DownloadsFilter.ACTIVE && completedItems.isNotEmpty()

        if (!showActive && !showCompleted) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(32.dp),
                contentAlignment = Alignment.Center
            ) {
                Text(
                    text = "لا توجد عناصر في هذه القائمة حالياً",
                    style = MaterialTheme.typography.bodyLarge.copy(color = palette.textMuted)
                )
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(horizontal = 20.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                if (showActive) {
                    item(key = "header_active") {
                        Text(
                            text = "قيد التحميل",
                            style = MaterialTheme.typography.titleMedium.copy(
                                color = palette.textMuted,
                                fontSize = 14.sp
                            ),
                            modifier = Modifier.padding(vertical = 2.dp)
                        )
                    }
                    items(activeItems, key = { it.id }) { item ->
                        ActiveDownloadCard(
                            item = item,
                            onPause = { onPause(item) },
                            onResume = { onResume(item) },
                            onCancel = { onCancel(item) }
                        )
                    }
                }

                if (showCompleted) {
                    item(key = "header_done") {
                        Text(
                            text = "المكتملة",
                            style = MaterialTheme.typography.titleMedium.copy(
                                color = palette.textMuted,
                                fontSize = 14.sp
                            ),
                            modifier = Modifier.padding(top = if (showActive) 10.dp else 0.dp, bottom = 2.dp)
                        )
                    }
                    items(completedItems, key = { it.id }) { item ->
                        FullCompletedDownloadCard(
                            item = item,
                            onOpen = { onOpen(item) },
                            onShare = { onShare(item) }
                        )
                    }
                }

                item { Spacer(Modifier.height(12.dp)) }
            }
        }
    }
}

@Composable
private fun ActiveDownloadCard(
    item: DownloadItem,
    onPause: () -> Unit,
    onResume: () -> Unit,
    onCancel: () -> Unit
) {
    val palette = LocalRustDropPalette.current
    val pct = (item.progress * 100).toInt().coerceIn(0, 100)
    val isDownloading = item.status == DownloadStatus.DOWNLOADING
    val isMuxing = item.status == DownloadStatus.MUXING
    val isFailed = item.status == DownloadStatus.FAILED

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(palette.surface)
            .border(
                1.dp,
                if (isFailed) palette.accentStart.copy(alpha = 0.6f) else palette.border,
                RoundedCornerShape(18.dp)
            )
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        VideoThumbBox(
            url = item.thumbnailUrl,
            width = 86.dp,
            height = 52.dp
        )

        Spacer(Modifier.width(12.dp))

        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = item.title,
                style = MaterialTheme.typography.bodyLarge.copy(
                    color = palette.textPrimary,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 14.sp
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )

            Spacer(Modifier.height(8.dp))

            // Thin crisp progress bar with crimson-coral gradient
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(5.dp)
                    .clip(RoundedCornerShape(4.dp))
                    .background(palette.surfaceElevated)
            ) {
                val fillModifier = Modifier
                    .fillMaxWidth(item.progress.coerceIn(0.02f, 1f))
                    .height(5.dp)
                    .clip(RoundedCornerShape(4.dp))

                if (isDownloading || isMuxing) {
                    Box(
                        modifier = fillModifier.background(
                            Brush.horizontalGradient(
                                listOf(palette.accentStart, palette.accentEnd)
                            )
                        )
                    )
                } else {
                    Box(modifier = fillModifier.background(palette.textMuted.copy(alpha = 0.6f)))
                }
            }

            Spacer(Modifier.height(6.dp))

            val meta = when {
                isMuxing -> "جاري دمج الصوت والفيديو..."
                isFailed -> item.error ?: "فشل التحميل — اضغط إعادة المحاولة"
                isDownloading -> {
                    val speed = Formatters.formatSpeed(item.speedBps)
                    val sizes = if (item.totalBytes > 0) {
                        "${Formatters.formatBytes(item.downloadedBytes)} / ${Formatters.formatBytes(item.totalBytes)}"
                    } else {
                        Formatters.formatBytes(item.downloadedBytes)
                    }
                    buildString {
                        append("$pct%")
                        if (speed.isNotEmpty()) append(" • $speed")
                        if (sizes != "—") append(" • $sizes")
                    }
                }
                else -> "متوقف مؤقتاً • $pct% • ${Formatters.formatBytes(item.downloadedBytes)}"
            }

            Row(verticalAlignment = Alignment.CenterVertically) {
                if (isFailed) {
                    Icon(
                        imageVector = Icons.Rounded.ErrorOutline,
                        contentDescription = null,
                        tint = palette.accentStart,
                        modifier = Modifier.size(13.dp)
                    )
                    Spacer(Modifier.width(4.dp))
                }
                Text(
                    text = meta,
                    style = MaterialTheme.typography.labelSmall.copy(
                        color = if (isFailed) palette.accentStart else palette.textMuted,
                        fontSize = 11.sp
                    ),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }

        Spacer(Modifier.width(10.dp))

        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            SmallActionIcon(
                icon = Icons.Rounded.Close,
                contentDesc = "إلغاء",
                onClick = onCancel
            )
            if (!isMuxing) {
                SmallActionIcon(
                    icon = if (isDownloading) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                    contentDesc = if (isDownloading) "إيقاف مؤقت" else "استكمال",
                    onClick = if (isDownloading) onPause else onResume
                )
            }
        }
    }
}

@Composable
private fun FullCompletedDownloadCard(
    item: DownloadItem,
    onOpen: () -> Unit,
    onShare: () -> Unit
) {
    val palette = LocalRustDropPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(palette.surface)
            .border(1.dp, palette.border, RoundedCornerShape(18.dp))
            .clickable(onClick = onOpen)
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        VideoThumbBox(
            url = item.thumbnailUrl,
            width = 86.dp,
            height = 50.dp
        )

        Spacer(Modifier.width(12.dp))

        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = item.title,
                style = MaterialTheme.typography.bodyLarge.copy(
                    color = palette.textPrimary,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 14.sp
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Spacer(Modifier.height(4.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    text = "${item.qualityBadge} • ${Formatters.formatBytes(item.totalBytes)}",
                    style = MaterialTheme.typography.bodyMedium.copy(
                        color = palette.textMuted,
                        fontSize = 12.sp
                    ),
                    maxLines = 1
                )
                Spacer(Modifier.width(6.dp))
                Icon(
                    imageVector = Icons.Rounded.CheckCircle,
                    contentDescription = "مكتمل",
                    tint = palette.success,
                    modifier = Modifier.size(14.dp)
                )
            }
        }

        Spacer(Modifier.width(8.dp))

        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            SmallActionIcon(
                icon = Icons.Rounded.Share,
                contentDesc = "مشاركة",
                onClick = onShare
            )
            SmallActionIcon(
                icon = Icons.Rounded.PlayArrow,
                contentDesc = "تشغيل",
                onClick = onOpen
            )
        }
    }
}

@Composable
private fun SmallActionIcon(
    icon: ImageVector,
    contentDesc: String,
    onClick: () -> Unit
) {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = Modifier
            .size(34.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(palette.surfaceElevated)
            .border(1.dp, palette.border, RoundedCornerShape(10.dp))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        Icon(
            imageVector = icon,
            contentDescription = contentDesc,
            tint = palette.textPrimary,
            modifier = Modifier.size(17.dp)
        )
    }
}
