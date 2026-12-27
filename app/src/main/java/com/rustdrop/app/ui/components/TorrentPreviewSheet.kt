package com.rustdrop.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Save
import androidx.compose.material.icons.rounded.Search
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
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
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
    var query by remember(files) { mutableStateOf("") }
    var extFilter by remember(files) { mutableStateOf("all") }

    val extCounts = remember(files) {
        files.mapNotNull { entry ->
            val idx = entry.name.lastIndexOf('.')
            if (idx > 0 && idx < entry.name.length - 1) {
                entry.name.substring(idx + 1).lowercase().takeIf { it.length <= 6 }
            } else null
        }.groupingBy { it }.eachCount().entries.sortedByDescending { it.value }.take(6)
    }

    val visibleFiles = remember(files, query, extFilter) {
        val q = query.trim().lowercase()
        files.filter { entry ->
            val extOk = if (extFilter == "all") {
                true
            } else {
                val idx = entry.name.lastIndexOf('.')
                idx > 0 && entry.name.substring(idx + 1).equals(extFilter, ignoreCase = true)
            }
            val qOk = q.isEmpty() || entry.name.lowercase().contains(q) || entry.path.lowercase().contains(q)
            extOk && qOk
        }
    }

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

            // Search box
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(42.dp)
                    .neumorphicWell(cornerRadius = 14.dp)
                    .padding(horizontal = 12.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Icon(
                    imageVector = Icons.Rounded.Search,
                    contentDescription = null,
                    tint = palette.textMuted,
                    modifier = Modifier.size(17.dp)
                )
                Spacer(Modifier.width(8.dp))
                Box(modifier = Modifier.weight(1f)) {
                    if (query.isEmpty()) {
                        Text(
                            text = "بحث داخل أسماء الملفات...",
                            color = palette.textMuted,
                            fontSize = 12.sp
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = { query = it },
                        singleLine = true,
                        textStyle = TextStyle(color = palette.textPrimary, fontSize = 12.sp),
                        cursorBrush = SolidColor(palette.accentStart),
                        modifier = Modifier.fillMaxWidth()
                    )
                }
                if (query.isNotEmpty()) {
                    Icon(
                        imageVector = Icons.Rounded.Close,
                        contentDescription = "مسح البحث",
                        tint = palette.textMuted,
                        modifier = Modifier
                            .size(16.dp)
                            .clickable { query = "" }
                    )
                }
            }

            if (extCounts.size > 1) {
                Spacer(Modifier.height(8.dp))
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    ExtFilterChip(
                        label = "الكل (${files.size})",
                        active = extFilter == "all",
                        onClick = { extFilter = "all" }
                    )
                    extCounts.forEach { (ext, count) ->
                        ExtFilterChip(
                            label = "\u200E.$ext ($count)",
                            active = extFilter == ext,
                            onClick = { extFilter = ext }
                        )
                    }
                }
            }

            Spacer(Modifier.height(6.dp))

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
                    TextButton(onClick = {
                        selectedSet = selectedSet + visibleFiles.map { it.index }.toSet()
                    }) {
                        Text("تحديد المطابق", color = palette.accentStart, fontSize = 12.sp)
                    }
                    TextButton(onClick = {
                        selectedSet = selectedSet - visibleFiles.map { it.index }.toSet()
                    }) {
                        Text("إلغاء المطابق", color = palette.textMuted, fontSize = 12.sp)
                    }
                }
            }

            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 120.dp, max = 300.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                items(visibleFiles, key = { it.index }) { entry ->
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
                Spacer(Modifier.height(10.dp))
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

            Spacer(Modifier.height(14.dp))

            GradientActionButton(
                text = if (isEditMode) "حفظ الملفات المحددة" else "بدء التحميل",
                icon = if (isEditMode) Icons.Rounded.Save else Icons.Rounded.Download,
                enabled = selectedSet.isNotEmpty(),
                onClick = { onConfirm(selectedSet.sorted(), forceStart) }
            )

            Spacer(Modifier.height(10.dp))
        }
    }
}

@Composable
private fun ExtFilterChip(label: String, active: Boolean, onClick: () -> Unit) {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .background(if (active) palette.accentStart else palette.well)
            .border(
                width = 0.8.dp,
                color = if (active) Color.Transparent else palette.rimSoft,
                shape = RoundedCornerShape(999.dp)
            )
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 5.dp)
    ) {
        Text(
            text = label,
            color = if (active) Color.White else palette.textMuted,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold
        )
    }
}
