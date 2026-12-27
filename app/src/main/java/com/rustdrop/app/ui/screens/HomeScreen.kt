package com.rustdrop.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.HighQuality
import androidx.compose.material.icons.rounded.Link
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Videocam
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.DownloadItem
import com.rustdrop.app.data.DownloadStatus
import com.rustdrop.app.ui.components.CompactCompletedCard
import com.rustdrop.app.ui.components.GradientActionButton
import com.rustdrop.app.ui.components.RustDropLogoMark
import com.rustdrop.app.ui.components.glassCard
import com.rustdrop.app.ui.components.neumorphicWell
import com.rustdrop.app.ui.components.springClickable
import com.rustdrop.app.ui.theme.LocalRustDropPalette

@Composable
fun HomeScreen(
    urlInput: String,
    isAnalyzing: Boolean,
    errorMessage: String?,
    recentDownloads: List<DownloadItem>,
    onUrlChange: (String) -> Unit,
    onPasteClick: () -> Unit,
    onAnalyzeClick: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenDownload: (DownloadItem) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    val completedRecent = recentDownloads
        .filter { it.status == DownloadStatus.COMPLETED }
        .take(3)

    Column(
        modifier = modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp)
            .padding(top = 14.dp, bottom = 112.dp)
    ) {
        // 1) Minimal Apple glass header
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                RustDropLogoMark(size = 44.dp)
                Spacer(Modifier.width(12.dp))
                Column {
                    Text(
                        text = "RustDrop",
                        style = MaterialTheme.typography.titleLarge.copy(
                            color = palette.textPrimary,
                            fontWeight = FontWeight.Bold,
                            fontSize = 21.sp,
                            letterSpacing = (-0.2).sp
                        )
                    )
                    Text(
                        text = "رست دروب",
                        style = MaterialTheme.typography.labelSmall.copy(
                            color = palette.textMuted,
                            fontSize = 11.sp
                        )
                    )
                }
            }

            Box(
                modifier = Modifier
                    .size(44.dp)
                    .glassCard(cornerRadius = 22.dp, elevation = 10.dp)
                    .springClickable(pressedScale = 0.90f, onClick = onOpenSettings),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    imageVector = Icons.Rounded.Tune,
                    contentDescription = "الإعدادات",
                    tint = palette.textPrimary,
                    modifier = Modifier.size(20.dp)
                )
            }
        }

        Spacer(Modifier.height(44.dp))

        // 2) Airy Apple-proportioned hero typography
        Column(
            modifier = Modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            Text(
                text = "حمّل أي فيديو بسهولة",
                style = MaterialTheme.typography.headlineLarge.copy(
                    color = palette.textPrimary,
                    fontWeight = FontWeight.Bold,
                    fontSize = 32.sp,
                    letterSpacing = (-0.3).sp
                ),
                textAlign = TextAlign.Center
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "أعلى جودة وبأقصى سرعة",
                style = MaterialTheme.typography.bodyLarge.copy(
                    color = palette.textMuted,
                    fontWeight = FontWeight.Normal,
                    fontSize = 16.sp
                ),
                textAlign = TextAlign.Center
            )
        }

        Spacer(Modifier.height(30.dp))

        // 3) Elevated Liquid Glass hero control panel wrapping the recessed URL well + glowing CTA
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glassCard(cornerRadius = 30.dp, elevation = 20.dp)
                .padding(16.dp)
        ) {
            // Recessed soft neumorphic URL well
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(60.dp)
                    .neumorphicWell(
                        cornerRadius = 20.dp,
                        borderOverride = if (errorMessage != null) palette.accentStart else null
                    )
                    .padding(horizontal = 12.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Icon(
                    imageVector = Icons.Rounded.Link,
                    contentDescription = null,
                    tint = palette.textMuted,
                    modifier = Modifier
                        .padding(horizontal = 6.dp)
                        .size(22.dp)
                )

                Box(
                    modifier = Modifier
                        .weight(1f)
                        .padding(horizontal = 6.dp),
                    contentAlignment = Alignment.CenterStart
                ) {
                    if (urlInput.isEmpty()) {
                        Text(
                            text = "الصق رابط الفيديو هنا...",
                            style = MaterialTheme.typography.bodyLarge.copy(
                                color = palette.textMuted,
                                fontSize = 14.sp
                            ),
                            maxLines = 1
                        )
                    }
                    BasicTextField(
                        value = urlInput,
                        onValueChange = onUrlChange,
                        singleLine = true,
                        textStyle = MaterialTheme.typography.bodyLarge.copy(
                            color = palette.textPrimary,
                            fontSize = 15.sp,
                            textDirection = TextDirection.Ltr
                        ),
                        cursorBrush = SolidColor(palette.accentStart),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                        keyboardActions = KeyboardActions(onSearch = { onAnalyzeClick() }),
                        modifier = Modifier.fillMaxWidth()
                    )
                }

                if (urlInput.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .size(30.dp)
                            .clip(CircleShape)
                            .clickable { onUrlChange("") },
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "مسح",
                            tint = palette.textMuted,
                            modifier = Modifier.size(17.dp)
                        )
                    }
                    Spacer(Modifier.width(4.dp))
                }

                // Floating glass paste pill inside the well
                Row(
                    modifier = Modifier
                        .glassCard(cornerRadius = 14.dp, elevation = 6.dp)
                        .springClickable(pressedScale = 0.93f, onClick = onPasteClick)
                        .padding(horizontal = 13.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Icon(
                        imageVector = Icons.Rounded.ContentPaste,
                        contentDescription = "لصق",
                        tint = palette.textPrimary,
                        modifier = Modifier.size(15.dp)
                    )
                    Spacer(Modifier.width(5.dp))
                    Text(
                        text = "لصق",
                        style = MaterialTheme.typography.labelMedium.copy(
                            color = palette.textPrimary,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.SemiBold
                        )
                    )
                }
            }

            if (errorMessage != null) {
                Spacer(Modifier.height(10.dp))
                Text(
                    text = errorMessage,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        color = palette.accentStart,
                        fontSize = 12.sp
                    ),
                    modifier = Modifier.padding(horizontal = 6.dp)
                )
            }

            Spacer(Modifier.height(14.dp))

            GradientActionButton(
                text = "تحليل الرابط",
                icon = Icons.Rounded.Download,
                isLoading = isAnalyzing,
                onClick = onAnalyzeClick
            )
        }

        Spacer(Modifier.height(22.dp))

        // 4) Tactile frosted glass format chips
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically
        ) {
            FormatGlassPill(icon = Icons.Rounded.MusicNote, label = "M4A / MP3")
            Spacer(Modifier.width(10.dp))
            FormatGlassPill(icon = Icons.Rounded.HighQuality, label = "1080p")
            Spacer(Modifier.width(10.dp))
            FormatGlassPill(icon = Icons.Rounded.Videocam, label = "4K")
        }

        Spacer(Modifier.height(38.dp))

        // 5) Recent downloads section
        Text(
            text = "آخر التحميلات",
            style = MaterialTheme.typography.titleMedium.copy(
                color = palette.textMuted,
                fontSize = 14.sp,
                fontWeight = FontWeight.SemiBold
            ),
            modifier = Modifier.padding(bottom = 12.dp, start = 4.dp)
        )

        if (completedRecent.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .glassCard(cornerRadius = 24.dp, elevation = 10.dp)
                    .padding(vertical = 30.dp, horizontal = 20.dp),
                contentAlignment = Alignment.Center
            ) {
                Text(
                    text = "لا توجد تحميلات بعد — الصق رابطاً أعلاه للبدء",
                    style = MaterialTheme.typography.bodyMedium.copy(
                        color = palette.textMuted,
                        textAlign = TextAlign.Center
                    )
                )
            }
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                completedRecent.forEach { item ->
                    CompactCompletedCard(
                        item = item,
                        onClick = { onOpenDownload(item) }
                    )
                }
            }
        }
    }
}

@Composable
private fun FormatGlassPill(
    icon: ImageVector,
    label: String
) {
    val palette = LocalRustDropPalette.current
    Row(
        modifier = Modifier
            .glassCard(cornerRadius = 18.dp, elevation = 8.dp)
            .padding(horizontal = 14.dp, vertical = 9.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = palette.textMuted,
            modifier = Modifier.size(15.dp)
        )
        Spacer(Modifier.width(6.dp))
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium.copy(
                color = palette.textMuted,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold
            )
        )
    }
}
