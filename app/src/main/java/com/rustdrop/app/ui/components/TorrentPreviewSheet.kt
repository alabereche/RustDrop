package com.rustdrop.app.ui.components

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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Save
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.Formatters
import com.rustdrop.app.data.TorrentFileEntry
import com.rustdrop.app.ui.theme.LocalRustDropPalette

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TorrentPreviewSheet(
    title: String,
    infoHash: String,
    totalBytes: Long,
    files: List<TorrentFileEntry>,
    isEditMode: Boolean,
    onDismiss: () -> Unit,
    onConfirm: (selectedIndices: List<Int>, forceStart: Boolean) -> Unit
) {
    val palette = LocalRustDropPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    var selectedSet by remember(files, isEditMode) {
        val initial = if (isEditMode) {
            files.filter { it.selected }.map { it.index }.toSet().ifEmpty {
                files.map { it.index }.toSet()
            }
        } else {
            files.map { it.index }.toSet()
        }
        mutableStateOf(initial)
    }
    var forceStart by remember { mutableStateOf(false) }

    val selectedBytes = files.filter { it.index in selectedSet }.sumOf { it.sizeBytes }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.sheet,
        shape = RoundedCornerShape(topStart = 30.dp, topEnd = 30.dp),
        dragHandle = {
            Box(
                modifier = Modifier
                    .padding(top = 12.dp, bottom = 6.dp)
                    .size(width = 42.dp, height = 5.dp)
                    .clip(RoundedCornerShape(100))
                    .background(palette.rimBright)
            )
        }
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp, vertical = 8.dp)
        ) {
            // Header
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleMedium.copy(
                            color = palette.textPrimary,
                            fontWeight = FontWeight.Bold,
                            fontSize = 16.sp
                        ),
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = "${files.size} ملف • ${Formatters.formatBytes(totalBytes)} • ${infoHash.take(12)}",
                        style = MaterialTheme.typography.bodySmall.copy(color = palette.textMuted)
                    )
                }
                Spacer(Modifier.width(8.dp))
                Box(
                    modifier = Modifier
                        .size(34.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .background(palette.well)
                        .clickable { onDismiss() },
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Close,
                        contentDescription = "إغلاق",
                        tint = palette.textMuted,
                        modifier = Modifier.size(18.dp)
                    )
                }
            }

            Spacer(Modifier.height(10.dp))

            // Select All / Deselect All toolbar
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = "المحدد: ${selectedSet.size} / ${files.size} (${Formatters.formatBytes(selectedBytes)})",
                    style = MaterialTheme.typography.bodySmall.copy(
                        color = palette.textPrimary,
                        fontWeight = FontWeight.SemiBold
                    )
                )
                Row {
                    TextButton(onClick = { selectedSet = files.map { it.index }.toSet() }) {
                        Text("الكل", color = palette.accentStart, fontSize = 13.sp)
                    }
                    TextButton(onClick = { selectedSet = emptySet() }) {
                        Text("إلغاء", color = palette.textMuted, fontSize = 13.sp)
                    }
                }
            }

            // Files list
            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 120.dp, max = 340.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                items(files, key = { it.index }) { entry ->
                    val checked = entry.index in selectedSet
                    val pct = if (entry.sizeBytes > 0 && entry.downloadedBytes > 0) {
                        " • ${((entry.downloadedBytes * 100) / entry.sizeBytes).coerceIn(0, 100)}%"
                    } else ""
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .neumorphicWell(
                                cornerRadius = 16.dp,
                                borderOverride = if (checked) palette.accentStart.copy(alpha = 0.45f) else null
                            )
                            .clickable {
                                selectedSet = if (checked) {
                                    selectedSet - entry.index
                                } else {
                                    selectedSet + entry.index
                                }
                            }
                            .padding(horizontal = 8.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Checkbox(
                            checked = checked,
                            onCheckedChange = { isOn ->
                                selectedSet = if (isOn) selectedSet + entry.index else selectedSet - entry.index
                            },
                            colors = CheckboxDefaults.colors(
                                checkedColor = palette.accentStart,
                                uncheckedColor = palette.textMuted,
                                checkmarkColor = Color.White
                            )
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = entry.name,
                                style = MaterialTheme.typography.bodyMedium.copy(
                                    color = palette.textPrimary,
                                    fontWeight = FontWeight.SemiBold
                                ),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            Text(
                                text = "${entry.path}$pct",
                                style = MaterialTheme.typography.labelSmall.copy(
                                    color = palette.textMuted,
                                    fontSize = 11.sp
                                ),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = Formatters.formatBytes(entry.sizeBytes),
                            style = MaterialTheme.typography.labelSmall.copy(
                                color = palette.textMuted,
                                fontWeight = FontWeight.Bold
                            ),
                            modifier = Modifier.padding(end = 6.dp)
                        )
                    }
                }
            }

            if (!isEditMode) {
                Spacer(Modifier.height(12.dp))
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .neumorphicWell(cornerRadius = 18.dp)
                        .padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier.weight(1f)
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Bolt,
                            contentDescription = null,
                            tint = palette.accentStart,
                            modifier = Modifier.size(20.dp)
                        )
                        Spacer(Modifier.width(8.dp))
                        Column {
                            Text(
                                text = "بدء إجباري (Force Start)",
                                style = MaterialTheme.typography.bodyMedium.copy(
                                    color = palette.textPrimary,
                                    fontWeight = FontWeight.SemiBold
                                )
                            )
                            Text(
                                text = "تجاوز حد المهام المتزامنة والبدء فوراً",
                                style = MaterialTheme.typography.labelSmall.copy(
                                    color = palette.textMuted,
                                    fontSize = 11.sp
                                )
                            )
                        }
                    }
                    Switch(
                        checked = forceStart,
                        onCheckedChange = { forceStart = it },
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = Color.White,
                            checkedTrackColor = palette.accentStart
                        )
                    )
                }
            }

            Spacer(Modifier.height(16.dp))

            GradientActionButton(
                text = if (isEditMode) "حفظ الملفات المحددة" else "بدء التحميل",
                icon = if (isEditMode) Icons.Rounded.Save else Icons.Rounded.Download,
                enabled = selectedSet.isNotEmpty(),
                onClick = { onConfirm(selectedSet.sorted(), forceStart) }
            )

            Spacer(Modifier.height(12.dp))
        }
    }
}
