package com.rustdrop.app.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ContentCut
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Image
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Subtitles
import androidx.compose.material.icons.rounded.Videocam
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.CaptionTrack
import com.rustdrop.app.data.FormatOption
import com.rustdrop.app.data.Formatters
import com.rustdrop.app.data.PlaylistItem
import com.rustdrop.app.data.ResolveResult
import com.rustdrop.app.ui.theme.LocalRustDropPalette

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun QualityPickerSheet(
    video: ResolveResult.Video,
    defaultQuality: String,
    onDismiss: () -> Unit,
    onDownload: (FormatOption, Long?, Long?, Boolean) -> Unit,
    onDownloadThumbnail: () -> Unit,
    onDownloadCaption: (CaptionTrack, String) -> Unit
) {
    val palette = LocalRustDropPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    var showAudio by remember(video.videoId) {
        mutableStateOf(video.videoFormats.isEmpty() && video.audioFormats.isNotEmpty())
    }
    var showClip by remember { mutableStateOf(false) }
    var showCaptions by remember { mutableStateOf(false) }
    var saveToVault by remember { mutableStateOf(false) }
    var clipStartText by remember { mutableStateOf("") }
    var clipEndText by remember { mutableStateOf("") }

    val currentFormats = if (showAudio) video.audioFormats else video.videoFormats

    var selectedId by remember(video.videoId, showAudio) {
        val preferred = if (!showAudio) {
            val targetH = when {
                defaultQuality.contains("2160") || defaultQuality.contains("4K") -> 2160
                defaultQuality.contains("1440") || defaultQuality.contains("2K") -> 1440
                defaultQuality.contains("1080") -> 1080
                defaultQuality.contains("720") -> 720
                defaultQuality.contains("480") -> 480
                else -> 1080
            }
            currentFormats.firstOrNull { it.height == targetH }
                ?: currentFormats.firstOrNull { it.height <= targetH }
                ?: currentFormats.firstOrNull()
        } else {
            currentFormats.firstOrNull { it.ext == "mp3" } ?: currentFormats.firstOrNull()
        }
        mutableStateOf(preferred?.id)
    }
    val selectedFormat = currentFormats.firstOrNull { it.id == selectedId } ?: currentFormats.firstOrNull()

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.sheet,
        scrimColor = Color.Black.copy(alpha = if (palette.isDark) 0.62f else 0.34f),
        shape = RoundedCornerShape(topStart = 32.dp, topEnd = 32.dp),
        dragHandle = {
            Box(
                modifier = Modifier
                    .padding(top = 12.dp, bottom = 8.dp)
                    .width(44.dp)
                    .height(5.dp)
                    .clip(RoundedCornerShape(3.dp))
                    .background(palette.textMuted.copy(alpha = 0.32f))
            )
        }
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp)
                .padding(bottom = 20.dp)
        ) {
            // Preview Card with platform pill
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .glassCard(cornerRadius = 22.dp, elevation = 10.dp)
                    .padding(12.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                VideoThumbBox(
                    url = video.thumbnailUrl,
                    width = 110.dp,
                    height = 64.dp,
                    durationBadge = Formatters.formatDuration(video.durationSeconds)
                )
                Spacer(Modifier.width(12.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(6.dp))
                                .background(palette.accentTint)
                                .padding(horizontal = 6.dp, vertical = 2.dp)
                        ) {
                            Text(
                                text = video.platform,
                                color = palette.accentStart,
                                fontSize = 10.sp,
                                fontWeight = FontWeight.Bold
                            )
                        }
                    }
                    Spacer(Modifier.height(4.dp))
                    Text(
                        text = video.title,
                        style = MaterialTheme.typography.titleMedium.copy(
                            color = palette.textPrimary,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Bold
                        ),
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis
                    )
                    Text(
                        text = video.author,
                        style = MaterialTheme.typography.bodyMedium.copy(
                            color = palette.textMuted,
                            fontSize = 11.sp
                        ),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }

            Spacer(Modifier.height(12.dp))

            // Quick Smart Tool Pills: الغلاف | الترجمة | قص | الخزنة
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                ToolChip(
                    icon = Icons.Rounded.Image,
                    label = "الغلاف",
                    active = false,
                    onClick = onDownloadThumbnail,
                    modifier = Modifier.weight(1f)
                )
                if (video.captions.isNotEmpty()) {
                    ToolChip(
                        icon = Icons.Rounded.Subtitles,
                        label = "ترجمة",
                        active = showCaptions,
                        onClick = { showCaptions = !showCaptions; if (showCaptions) showClip = false },
                        modifier = Modifier.weight(1f)
                    )
                }
                ToolChip(
                    icon = Icons.Rounded.ContentCut,
                    label = "قص",
                    active = showClip,
                    onClick = { showClip = !showClip; if (showClip) showCaptions = false },
                    modifier = Modifier.weight(1f)
                )
                ToolChip(
                    icon = Icons.Rounded.Lock,
                    label = "خزنة",
                    active = saveToVault,
                    onClick = { saveToVault = !saveToVault },
                    modifier = Modifier.weight(1f)
                )
            }

            // Expandable Smart Clip Panel
            AnimatedVisibility(visible = showClip) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 10.dp)
                        .glassCard(cornerRadius = 16.dp, elevation = 6.dp)
                        .padding(10.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    OutlinedTextField(
                        value = clipStartText,
                        onValueChange = { clipStartText = it },
                        label = { Text("من (مثال 0:30)", fontSize = 11.sp) },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Ascii),
                        modifier = Modifier.weight(1f)
                    )
                    OutlinedTextField(
                        value = clipEndText,
                        onValueChange = { clipEndText = it },
                        label = { Text("إلى (مثال 1:45)", fontSize = 11.sp) },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Ascii),
                        modifier = Modifier.weight(1f)
                    )
                }
            }

            // Expandable Subtitles / Transcript Picker
            AnimatedVisibility(visible = showCaptions && video.captions.isNotEmpty()) {
                LazyColumn(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 10.dp)
                        .heightIn(max = 150.dp)
                        .glassCard(cornerRadius = 16.dp, elevation = 6.dp)
                        .padding(8.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    items(video.captions.take(10)) { track ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 6.dp, vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = "${track.name}${if (track.isAuto) " (تلقائي)" else ""}",
                                style = MaterialTheme.typography.bodyMedium.copy(color = palette.textPrimary, fontSize = 12.sp),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f)
                            )
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                listOf("srt", "vtt", "txt").forEach { fmt ->
                                    Box(
                                        modifier = Modifier
                                            .clip(RoundedCornerShape(8.dp))
                                            .background(palette.accentTint)
                                            .clickable { onDownloadCaption(track, fmt) }
                                            .padding(horizontal = 8.dp, vertical = 4.dp)
                                    ) {
                                        Text(fmt.uppercase(), color = palette.accentStart, fontSize = 10.sp, fontWeight = FontWeight.Bold)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Spacer(Modifier.height(12.dp))

            // Recessed soft neumorphic segmented control: فيديو / صوت
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .neumorphicWell(cornerRadius = 20.dp)
                    .padding(5.dp)
            ) {
                SegmentTab(
                    label = "فيديو",
                    icon = Icons.Rounded.Videocam,
                    selected = !showAudio,
                    enabled = video.videoFormats.isNotEmpty(),
                    onClick = { showAudio = false },
                    modifier = Modifier.weight(1f)
                )
                SegmentTab(
                    label = "صوت",
                    icon = Icons.Rounded.MusicNote,
                    selected = showAudio,
                    enabled = video.audioFormats.isNotEmpty(),
                    onClick = { showAudio = true },
                    modifier = Modifier.weight(1f)
                )
            }

            Spacer(Modifier.height(10.dp))

            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = 260.dp),
                verticalArrangement = Arrangement.spacedBy(9.dp)
            ) {
                items(currentFormats, key = { it.id }) { fmt ->
                    QualityOptionRow(
                        format = fmt,
                        selected = fmt.id == selectedFormat?.id,
                        onClick = { selectedId = fmt.id }
                    )
                }
            }

            Spacer(Modifier.height(16.dp))

            GradientActionButton(
                text = if (saveToVault) "تحميل في الخزنة الخاصة" else "تحميل الآن",
                icon = if (saveToVault) Icons.Rounded.Lock else Icons.Rounded.Download,
                enabled = selectedFormat != null,
                onClick = {
                    if (selectedFormat != null) {
                        val s = if (showClip) Formatters.parseTimestampToSeconds(clipStartText) else null
                        val e = if (showClip) Formatters.parseTimestampToSeconds(clipEndText) else null
                        onDownload(selectedFormat, s, e, saveToVault)
                    }
                }
            )
        }
    }
}

@Composable
private fun ToolChip(
    icon: ImageVector,
    label: String,
    active: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    Row(
        modifier = modifier
            .height(36.dp)
            .glassCard(cornerRadius = 12.dp, elevation = 5.dp, highlighted = active)
            .springClickable(pressedScale = 0.94f, onClick = onClick)
            .padding(horizontal = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.Center
    ) {
        Icon(
            imageVector = icon,
            contentDescription = label,
            tint = if (active) palette.accentStart else palette.textPrimary,
            modifier = Modifier.size(14.dp)
        )
        Spacer(Modifier.width(4.dp))
        Text(
            text = label,
            color = if (active) palette.accentStart else palette.textPrimary,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1
        )
    }
}

@Composable
private fun SegmentTab(
    label: String,
    icon: ImageVector,
    selected: Boolean,
    enabled: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    val shape = RoundedCornerShape(16.dp)
    val bg by animateColorAsState(
        targetValue = if (selected) palette.pillActive else Color.Transparent,
        label = "seg_bg"
    )

    Box(
        modifier = modifier
            .height(42.dp)
            .then(
                if (selected) {
                    Modifier.shadow(
                        elevation = 8.dp,
                        shape = shape,
                        ambientColor = palette.shadowColor,
                        spotColor = palette.shadowColor
                    )
                } else Modifier
            )
            .clip(shape)
            .background(bg)
            .then(
                if (selected) {
                    Modifier.border(
                        0.8.dp,
                        Brush.verticalGradient(listOf(palette.rimBright, Color.Transparent)),
                        shape
                    )
                } else Modifier
            )
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = if (selected) palette.textPrimary else palette.textMuted,
                modifier = Modifier.size(18.dp)
            )
            Spacer(Modifier.width(6.dp))
            Text(
                text = label,
                style = MaterialTheme.typography.bodyLarge.copy(
                    color = if (selected) palette.textPrimary else palette.textMuted,
                    fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                    fontSize = 14.sp
                )
            )
        }
    }
}

@Composable
private fun QualityOptionRow(
    format: FormatOption,
    selected: Boolean,
    onClick: () -> Unit
) {
    val palette = LocalRustDropPalette.current

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .glassCard(
                cornerRadius = 18.dp,
                elevation = if (selected) 14.dp else 6.dp,
                highlighted = selected
            )
            .springClickable(pressedScale = 0.975f, onClick = onClick)
            .padding(horizontal = 15.dp, vertical = 13.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    text = format.label,
                    style = MaterialTheme.typography.titleMedium.copy(
                        color = palette.textPrimary,
                        fontWeight = FontWeight.Bold,
                        fontSize = 15.sp
                    )
                )
                Spacer(Modifier.width(7.dp))
                Box(
                    modifier = Modifier
                        .clip(RoundedCornerShape(7.dp))
                        .background(if (selected) palette.accentStart.copy(alpha = 0.22f) else palette.pillActive)
                        .border(0.6.dp, palette.rimSoft, RoundedCornerShape(7.dp))
                        .padding(horizontal = 7.dp, vertical = 2.dp)
                ) {
                    Text(
                        text = format.ext.uppercase(),
                        color = if (selected) palette.textPrimary else palette.textMuted,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.SemiBold
                    )
                }
            }
            if (format.subLabel.isNotBlank()) {
                Text(
                    text = format.subLabel,
                    color = palette.textMuted,
                    fontSize = 11.sp
                )
            }
        }

        Text(
            text = Formatters.formatBytes(format.totalSize),
            style = MaterialTheme.typography.bodyMedium.copy(
                color = if (selected) palette.accentStart else palette.textMuted,
                fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                fontSize = 13.sp
            )
        )
        Spacer(Modifier.width(12.dp))
        Box(
            modifier = Modifier
                .size(24.dp)
                .clip(CircleShape)
                .background(
                    if (selected) Brush.linearGradient(listOf(palette.accentStart, palette.accentEnd))
                    else Brush.linearGradient(listOf(Color.Transparent, Color.Transparent))
                )
                .border(
                    width = if (selected) 0.dp else 1.5.dp,
                    color = if (selected) Color.Transparent else palette.textMuted.copy(alpha = 0.55f),
                    shape = CircleShape
                ),
            contentAlignment = Alignment.Center
        ) {
            if (selected) {
                Icon(
                    imageVector = Icons.Rounded.Check,
                    contentDescription = null,
                    tint = Color.White,
                    modifier = Modifier.size(14.dp)
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PlaylistPickerSheet(
    playlist: ResolveResult.Playlist,
    onDismiss: () -> Unit,
    onBatchDownload: (List<PlaylistItem>, Boolean) -> Unit
) {
    val palette = LocalRustDropPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val selectedIds = remember(playlist.id) {
        mutableStateListOf<String>().apply { addAll(playlist.items.map { it.videoId }) }
    }
    var asAudio by remember { mutableStateOf(false) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.sheet,
        shape = RoundedCornerShape(topStart = 32.dp, topEnd = 32.dp)
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp)
                .padding(bottom = 20.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = playlist.title,
                        style = MaterialTheme.typography.titleLarge.copy(color = palette.textPrimary),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                    Text(
                        text = "${playlist.author} • ${selectedIds.size} / ${playlist.itemCount} محدد",
                        style = MaterialTheme.typography.bodyMedium.copy(color = palette.textMuted, fontSize = 12.sp)
                    )
                }
                Box(
                    modifier = Modifier
                        .glassCard(cornerRadius = 12.dp, elevation = 5.dp)
                        .clickable {
                            if (selectedIds.size == playlist.items.size) selectedIds.clear()
                            else {
                                selectedIds.clear()
                                selectedIds.addAll(playlist.items.map { it.videoId })
                            }
                        }
                        .padding(horizontal = 12.dp, vertical = 6.dp)
                ) {
                    Text(
                        text = if (selectedIds.size == playlist.items.size) "إلغاء الكل" else "تحديد الكل",
                        color = palette.accentStart,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Bold
                    )
                }
            }

            Spacer(Modifier.height(10.dp))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .neumorphicWell(cornerRadius = 16.dp)
                    .padding(4.dp)
            ) {
                SegmentTab("فيديو 720p", Icons.Rounded.Videocam, !asAudio, true, { asAudio = false }, Modifier.weight(1f))
                SegmentTab("صوت M4A", Icons.Rounded.MusicNote, asAudio, true, { asAudio = true }, Modifier.weight(1f))
            }

            Spacer(Modifier.height(12.dp))

            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = 320.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                items(playlist.items, key = { it.videoId }) { item ->
                    val checked = selectedIds.contains(item.videoId)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .glassCard(cornerRadius = 16.dp, elevation = 6.dp, highlighted = checked)
                            .clickable {
                                if (checked) selectedIds.remove(item.videoId)
                                else selectedIds.add(item.videoId)
                            }
                            .padding(10.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        VideoThumbBox(
                            url = item.thumbnailUrl,
                            width = 76.dp,
                            height = 44.dp,
                            durationBadge = Formatters.formatDuration(item.durationSeconds)
                        )
                        Spacer(Modifier.width(10.dp))
                        Text(
                            text = item.title,
                            style = MaterialTheme.typography.bodyLarge.copy(
                                color = palette.textPrimary,
                                fontSize = 13.sp,
                                fontWeight = FontWeight.SemiBold
                            ),
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f)
                        )
                        Spacer(Modifier.width(8.dp))
                        Box(
                            modifier = Modifier
                                .size(22.dp)
                                .clip(CircleShape)
                                .background(if (checked) palette.accentStart else Color.Transparent)
                                .border(1.5.dp, if (checked) palette.accentStart else palette.textMuted, CircleShape),
                            contentAlignment = Alignment.Center
                        ) {
                            if (checked) {
                                Icon(Icons.Rounded.Check, null, tint = Color.White, modifier = Modifier.size(13.dp))
                            }
                        }
                    }
                }
            }

            Spacer(Modifier.height(14.dp))

            GradientActionButton(
                text = "تحميل المحدد (${selectedIds.size})",
                icon = Icons.Rounded.Download,
                enabled = selectedIds.isNotEmpty(),
                onClick = {
                    val chosen = playlist.items.filter { selectedIds.contains(it.videoId) }
                    onBatchDownload(chosen, asAudio)
                }
            )
        }
    }
}
