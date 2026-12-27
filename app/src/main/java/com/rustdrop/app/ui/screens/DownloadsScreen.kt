package com.rustdrop.app.ui.screens

import androidx.compose.foundation.background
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
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentCut
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.LockOpen
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Share
import androidx.compose.material.icons.rounded.Wifi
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
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.DownloadItem
import com.rustdrop.app.data.DownloadStatus
import com.rustdrop.app.data.Formatters
import com.rustdrop.app.ui.components.GradientActionButton
import com.rustdrop.app.ui.components.VideoThumbBox
import com.rustdrop.app.ui.components.glassCard
import com.rustdrop.app.ui.components.neumorphicWell
import com.rustdrop.app.ui.components.springClickable
import com.rustdrop.app.ui.theme.LocalRustDropPalette

private enum class DownloadsFilter(val label: String) {
    ALL("الكل"),
    ACTIVE("نشط"),
    COMPLETED("مكتمل"),
    VAULT("الخزنة")
}

@Composable
fun DownloadsScreen(
    downloads: List<DownloadItem>,
    vaultUnlocked: Boolean,
    onUnlockVault: () -> Unit,
    onLockVault: () -> Unit,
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

    val publicDownloads = downloads.filter { !it.inVault }
    val vaultDownloads = downloads.filter { it.inVault }

    val activeItems = publicDownloads.filter {
        it.status == DownloadStatus.DOWNLOADING ||
            it.status == DownloadStatus.PAUSED ||
            it.status == DownloadStatus.MUXING ||
            it.status == DownloadStatus.FAILED
    }
    val completedItems = publicDownloads.filter { it.status == DownloadStatus.COMPLETED }

    Column(
        modifier = modifier
            .fillMaxSize()
            .statusBarsPadding()
    ) {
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
                    fontSize = 28.sp,
                    letterSpacing = (-0.3).sp
                )
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (filter == DownloadsFilter.VAULT && vaultUnlocked) {
                    Box(
                        modifier = Modifier
                            .size(42.dp)
                            .glassCard(cornerRadius = 21.dp, elevation = 10.dp)
                            .springClickable(pressedScale = 0.90f, onClick = onLockVault),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(Icons.Rounded.LockOpen, "قفل الخزنة", tint = palette.accentStart, modifier = Modifier.size(19.dp))
                    }
                }
                Box(
                    modifier = Modifier
                        .size(42.dp)
                        .glassCard(cornerRadius = 21.dp, elevation = 10.dp)
                        .springClickable(enabled = completedItems.isNotEmpty(), pressedScale = 0.90f, onClick = onClearCompleted),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Rounded.DeleteOutline,
                        contentDescription = "مسح المكتملة",
                        tint = if (completedItems.isNotEmpty()) palette.textPrimary else palette.textMuted.copy(alpha = 0.4f),
                        modifier = Modifier.size(20.dp)
                    )
                }
            }
        }

        // Neumorphic filter segmented bar with Private Vault tab
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp, vertical = 6.dp)
                .neumorphicWell(cornerRadius = 20.dp)
                .padding(5.dp),
            horizontalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            DownloadsFilter.entries.forEach { f ->
                val selected = filter == f
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(38.dp)
                        .then(
                            if (selected) Modifier.glassCard(cornerRadius = 15.dp, elevation = 8.dp, highlighted = true)
                            else Modifier.clip(RoundedCornerShape(15.dp))
                        )
                        .clickable {
                            filter = f
                            if (f == DownloadsFilter.VAULT && !vaultUnlocked) {
                                onUnlockVault()
                            }
                        },
                    contentAlignment = Alignment.Center
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        if (f == DownloadsFilter.VAULT) {
                            Icon(
                                imageVector = if (vaultUnlocked) Icons.Rounded.LockOpen else Icons.Rounded.Lock,
                                contentDescription = null,
                                tint = if (selected) palette.accentStart else palette.textMuted,
                                modifier = Modifier.size(13.dp)
                            )
                            Spacer(Modifier.width(3.dp))
                        }
                        Text(
                            text = f.label,
                            style = MaterialTheme.typography.labelMedium.copy(
                                color = if (selected) palette.textPrimary else palette.textMuted,
                                fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                                fontSize = 12.sp
                            )
                        )
                    }
                }
            }
        }

        if (filter == DownloadsFilter.VAULT) {
            if (!vaultUnlocked) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(28.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .glassCard(cornerRadius = 28.dp, elevation = 16.dp)
                            .padding(24.dp),
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Lock,
                            contentDescription = null,
                            tint = palette.accentStart,
                            modifier = Modifier.size(44.dp)
                        )
                        Spacer(Modifier.height(12.dp))
                        Text(
                            text = "الخزنة الخاصة مقفلة",
                            style = MaterialTheme.typography.titleLarge.copy(color = palette.textPrimary)
                        )
                        Spacer(Modifier.height(6.dp))
                        Text(
                            text = "الملفات هنا مخفية عن المعرض ومحمية ببصمة الهاتف",
                            style = MaterialTheme.typography.bodyMedium.copy(color = palette.textMuted)
                        )
                        Spacer(Modifier.height(18.dp))
                        GradientActionButton(
                            text = "فتح بالبصمة / الرمز",
                            icon = Icons.Rounded.LockOpen,
                            onClick = onUnlockVault
                        )
                    }
                }
            } else if (vaultDownloads.isEmpty()) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(32.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .glassCard(cornerRadius = 24.dp, elevation = 10.dp)
                            .padding(30.dp),
                        contentAlignment = Alignment.Center
                    ) {
                        Text("الخزنة فارغة — فعّل خيار «خزنة» قبل التحميل", color = palette.textMuted)
                    }
                }
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(start = 20.dp, end = 20.dp, top = 14.dp, bottom = 156.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    items(vaultDownloads, key = { it.id }) { item ->
                        if (item.status == DownloadStatus.COMPLETED) {
                            FullCompletedDownloadCard(item, { onOpen(item) }, { onShare(item) })
                        } else {
                            ActiveDownloadCard(item, { onPause(item) }, { onResume(item) }, { onCancel(item) })
                        }
                    }
                }
            }
            return@Column
        }

        val showActive = filter != DownloadsFilter.COMPLETED && activeItems.isNotEmpty()
        val showCompleted = filter != DownloadsFilter.ACTIVE && completedItems.isNotEmpty()

        if (!showActive && !showCompleted) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = 32.dp, vertical = 64.dp),
                contentAlignment = Alignment.Center
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .glassCard(cornerRadius = 26.dp, elevation = 12.dp)
                        .padding(vertical = 36.dp, horizontal = 24.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        text = "لا توجد عناصر في هذه القائمة حالياً",
                        style = MaterialTheme.typography.bodyLarge.copy(color = palette.textMuted)
                    )
                }
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(start = 20.dp, end = 20.dp, top = 14.dp, bottom = 156.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                if (showActive) {
                    item(key = "header_active") {
                        Text(
                            text = "قيد التحميل",
                            style = MaterialTheme.typography.titleMedium.copy(
                                color = palette.textMuted,
                                fontSize = 13.sp
                            ),
                            modifier = Modifier.padding(horizontal = 4.dp, vertical = 2.dp)
                        )
                    }
                    items(activeItems, key = { it.id }) { item ->
                        ActiveDownloadCard(item, { onPause(item) }, { onResume(item) }, { onCancel(item) })
                    }
                }

                if (showCompleted) {
                    item(key = "header_done") {
                        Text(
                            text = "المكتملة",
                            style = MaterialTheme.typography.titleMedium.copy(
                                color = palette.textMuted,
                                fontSize = 13.sp
                            ),
                            modifier = Modifier.padding(
                                start = 4.dp,
                                top = if (showActive) 12.dp else 2.dp,
                                bottom = 2.dp
                            )
                        )
                    }
                    items(completedItems, key = { it.id }) { item ->
                        FullCompletedDownloadCard(item, { onOpen(item) }, { onShare(item) })
                    }
                }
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
            .glassCard(cornerRadius = 22.dp, elevation = 14.dp, highlighted = isFailed)
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        VideoThumbBox(url = item.thumbnailUrl, width = 86.dp, height = 54.dp)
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

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(6.dp)
                    .neumorphicWell(cornerRadius = 4.dp)
            ) {
                val fillModifier = Modifier
                    .fillMaxWidth(item.progress.coerceIn(0.02f, 1f))
                    .height(6.dp)
                    .clip(RoundedCornerShape(4.dp))
                if (isDownloading || isMuxing) {
                    Box(modifier = fillModifier.background(Brush.horizontalGradient(listOf(palette.accentStart, palette.accentEnd))))
                } else {
                    Box(modifier = fillModifier.background(palette.textMuted.copy(alpha = 0.6f)))
                }
            }

            Spacer(Modifier.height(6.dp))

            val meta = when {
                isMuxing -> "جاري المعالجة والدمج..."
                isFailed -> item.error ?: "فشل التحميل — اضغط إعادة المحاولة"
                item.waitingForWifi -> "بانتظار شبكة Wi-Fi للاستئناف التلقائي"
                isDownloading -> {
                    val speed = Formatters.formatSpeed(item.speedBps)
                    val sizes = if (item.totalBytes > 0) {
                        "${Formatters.formatBytes(item.downloadedBytes)} / ${Formatters.formatBytes(item.totalBytes)}"
                    } else Formatters.formatBytes(item.downloadedBytes)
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
                    Icon(Icons.Rounded.ErrorOutline, null, tint = palette.accentStart, modifier = Modifier.size(13.dp))
                    Spacer(Modifier.width(4.dp))
                } else if (item.waitingForWifi) {
                    Icon(Icons.Rounded.Wifi, null, tint = palette.accentStart, modifier = Modifier.size(13.dp))
                    Spacer(Modifier.width(4.dp))
                }
                Text(
                    text = meta,
                    style = MaterialTheme.typography.labelSmall.copy(
                        color = if (isFailed || item.waitingForWifi) palette.accentStart else palette.textMuted,
                        fontSize = 11.sp
                    ),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }

        Spacer(Modifier.width(10.dp))

        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            GlassIconButton(Icons.Rounded.Close, "إلغاء", onCancel)
            if (!isMuxing) {
                GlassIconButton(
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
            .glassCard(cornerRadius = 22.dp, elevation = 12.dp)
            .springClickable(pressedScale = 0.98f, onClick = onOpen)
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        VideoThumbBox(url = item.thumbnailUrl, width = 86.dp, height = 50.dp)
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
                if (item.clipStartSec != null || item.clipEndSec != null) {
                    Spacer(Modifier.width(5.dp))
                    Icon(Icons.Rounded.ContentCut, "مقتطع", tint = palette.accentStart, modifier = Modifier.size(12.dp))
                }
                Spacer(Modifier.width(5.dp))
                Icon(Icons.Rounded.CheckCircle, "مكتمل", tint = palette.success, modifier = Modifier.size(14.dp))
            }
        }

        Spacer(Modifier.width(8.dp))

        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            GlassIconButton(Icons.Rounded.Share, "مشاركة", onShare)
            GlassIconButton(Icons.Rounded.PlayArrow, "تشغيل", onOpen)
        }
    }
}

@Composable
private fun GlassIconButton(
    icon: ImageVector,
    contentDesc: String,
    onClick: () -> Unit
) {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = Modifier
            .size(36.dp)
            .glassCard(cornerRadius = 12.dp, elevation = 6.dp)
            .springClickable(pressedScale = 0.88f, onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        Icon(icon, contentDesc, tint = palette.textPrimary, modifier = Modifier.size(17.dp))
    }
}
