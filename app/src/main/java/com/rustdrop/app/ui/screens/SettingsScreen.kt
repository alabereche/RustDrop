package com.rustdrop.app.ui.screens

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Bolt
import androidx.compose.material.icons.outlined.BugReport
import androidx.compose.material.icons.outlined.ContentPaste
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.SystemUpdate
import androidx.compose.material.icons.outlined.Tune
import androidx.compose.material.icons.outlined.Wifi
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.AppSettings
import com.rustdrop.app.data.DiagEntry
import com.rustdrop.app.data.ThemeMode
import com.rustdrop.app.data.UpdateCheckResult
import com.rustdrop.app.ui.components.RustDropLogoMark
import com.rustdrop.app.ui.components.glassCard
import com.rustdrop.app.ui.components.neumorphicWell
import com.rustdrop.app.ui.components.springClickable
import com.rustdrop.app.ui.theme.LocalRustDropPalette

@Composable
fun SettingsScreen(
    settings: AppSettings,
    engineVersion: String,
    configStatus: String,
    isRefreshingConfig: Boolean,
    diagLogs: List<DiagEntry>,
    updateResult: UpdateCheckResult?,
    isCheckingUpdate: Boolean,
    onRefreshConfig: () -> Unit,
    onCheckUpdate: () -> Unit,
    onOpenUpdateUrl: (String) -> Unit,
    onRefreshDiagLogs: () -> Unit,
    onCopyLastDiagError: () -> Unit,
    onClearDiagLogs: () -> Unit,
    onQualityChange: (String) -> Unit,
    onConcurrencyChange: (Int) -> Unit,
    onAutoPasteChange: (Boolean) -> Unit,
    onWifiOnlyChange: (Boolean) -> Unit,
    onThemeChange: (ThemeMode) -> Unit,
    onCookiesChange: (String) -> Unit,
    onClientChange: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    var showQualityDialog by remember { mutableStateOf(false) }
    var showConcurrencyDialog by remember { mutableStateOf(false) }
    var showThemeDialog by remember { mutableStateOf(false) }
    var showAdvancedDialog by remember { mutableStateOf(false) }

    LaunchedEffect(Unit) {
        onRefreshDiagLogs()
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp)
            .padding(top = 14.dp, bottom = 156.dp)
    ) {
        Text(
            text = "الإعدادات",
            style = MaterialTheme.typography.headlineMedium.copy(
                color = palette.textPrimary,
                fontWeight = FontWeight.Bold,
                fontSize = 28.sp,
                letterSpacing = (-0.3).sp
            ),
            modifier = Modifier.padding(bottom = 20.dp)
        )

        // Group 1: التحميل
        SectionLabel("التحميل")
        Spacer(Modifier.height(10.dp))
        GlassGroupedCard {
            SettingsRow(
                icon = Icons.Outlined.Folder,
                title = "مجلد الحفظ",
                subtitle = settings.saveFolderName,
                trailingText = null,
                showChevron = true,
                onClick = {}
            )
            HairlineDivider()
            SettingsRow(
                icon = Icons.Outlined.Tune,
                title = "الجودة الافتراضية",
                subtitle = null,
                trailingText = settings.defaultQuality,
                showChevron = true,
                onClick = { showQualityDialog = true }
            )
            HairlineDivider()
            SettingsRow(
                icon = Icons.Outlined.Bolt,
                title = "اتصالات التحميل المتزامنة",
                subtitle = null,
                trailingText = settings.concurrentConnections.toString(),
                showChevron = false,
                onClick = { showConcurrencyDialog = true }
            )
        }

        Spacer(Modifier.height(22.dp))

        // Group 2: التفضيلات
        SectionLabel("التفضيلات")
        Spacer(Modifier.height(10.dp))
        GlassGroupedCard {
            SettingsToggleRow(
                icon = Icons.Outlined.ContentPaste,
                title = "لصق تلقائي من الحافظة",
                checked = settings.autoPasteClipboard,
                onCheckedChange = onAutoPasteChange
            )
            HairlineDivider()
            SettingsToggleRow(
                icon = Icons.Outlined.Wifi,
                title = "التحميل عبر Wi-Fi فقط (استئناف تلقائي)",
                checked = settings.wifiOnly,
                onCheckedChange = onWifiOnlyChange
            )
            HairlineDivider()
            SettingsRow(
                icon = Icons.Outlined.DarkMode,
                title = "المظهر",
                subtitle = null,
                trailingText = settings.themeMode.labelAr,
                showChevron = true,
                onClick = { showThemeDialog = true }
            )
        }

        Spacer(Modifier.height(22.dp))

        // Bottom frosted glass engine card with remote self-healing clients.json update!
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glassCard(cornerRadius = 24.dp, elevation = 14.dp)
                .padding(horizontal = 18.dp, vertical = 16.dp)
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { showAdvancedDialog = true },
                verticalAlignment = Alignment.CenterVertically
            ) {
                RustDropLogoMark(size = 42.dp)
                Spacer(Modifier.width(14.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "محرك RustDrop",
                        style = MaterialTheme.typography.titleMedium.copy(
                            color = palette.textPrimary,
                            fontWeight = FontWeight.Bold,
                            fontSize = 15.sp
                        )
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = "$engineVersion • عملاء: $configStatus",
                        style = MaterialTheme.typography.bodyMedium.copy(
                            color = palette.textMuted,
                            fontSize = 11.sp
                        )
                    )
                }
                Icon(
                    imageVector = Icons.Rounded.ChevronLeft,
                    contentDescription = "إعدادات المحرك المتقدمة",
                    tint = palette.textMuted,
                    modifier = Modifier.size(20.dp)
                )
            }
            Spacer(Modifier.height(12.dp))
            HairlineDivider()
            Spacer(Modifier.height(10.dp))
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .glassCard(cornerRadius = 14.dp, elevation = 5.dp, highlighted = true)
                    .springClickable(enabled = !isRefreshingConfig, onClick = onRefreshConfig)
                    .padding(vertical = 10.dp),
                contentAlignment = Alignment.Center
            ) {
                Text(
                    text = if (isRefreshingConfig) "جاري تحديث عملاء يوتيوب..." else "تحديث عملاء YouTube عن بُعد",
                    color = palette.accentStart,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.Bold
                )
            }
        }

        Spacer(Modifier.height(18.dp))

        // Group 3: التحديثات
        SectionLabel("التحديثات")
        Spacer(Modifier.height(10.dp))
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glassCard(cornerRadius = 24.dp, elevation = 14.dp)
                .padding(horizontal = 18.dp, vertical = 16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(34.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(palette.pillActive)
                        .border(0.6.dp, palette.rimSoft, RoundedCornerShape(10.dp)),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Outlined.SystemUpdate,
                        contentDescription = null,
                        tint = palette.textPrimary,
                        modifier = Modifier.size(18.dp)
                    )
                }
                Spacer(Modifier.width(12.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "التحقق من التحديثات",
                        color = palette.textPrimary,
                        fontSize = 15.sp,
                        fontWeight = FontWeight.SemiBold
                    )
                    Text(
                        text = when {
                            updateResult == null -> "يتحقق بأمان عبر HTTPS من GitHub"
                            updateResult.updateAvailable -> "يتوفر تحديث جديد: v${updateResult.latestVersion}"
                            else -> "أنت على أحدث إصدار (v${updateResult.currentVersion})"
                        },
                        color = if (updateResult?.updateAvailable == true) palette.success else palette.textMuted,
                        fontSize = 11.sp
                    )
                }
            }
            if (updateResult?.notesAr?.isNotBlank() == true) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .neumorphicWell(cornerRadius = 12.dp)
                        .padding(10.dp)
                ) {
                    Text(
                        text = updateResult.notesAr,
                        color = palette.textMuted,
                        fontSize = 11.sp
                    )
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .glassCard(cornerRadius = 14.dp, elevation = 5.dp, highlighted = true)
                        .springClickable(enabled = !isCheckingUpdate, onClick = onCheckUpdate)
                        .padding(vertical = 10.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        text = if (isCheckingUpdate) "جاري الفحص..." else "فحص التحديثات",
                        color = palette.accentStart,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Bold
                    )
                }
                if (updateResult?.updateAvailable == true && updateResult.downloadUrl.isNotBlank()) {
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(14.dp))
                            .background(palette.accentStart)
                            .springClickable { onOpenUpdateUrl(updateResult.downloadUrl) }
                            .padding(vertical = 10.dp),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = "تحميل التحديث",
                            color = Color.White,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold
                        )
                    }
                }
            }
        }

        Spacer(Modifier.height(18.dp))

        // Group 4: سجل الأخطاء التشخيصي (منقّى من الأسرار تلقائياً)
        SectionLabel("التشخيص والدعم")
        Spacer(Modifier.height(10.dp))
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glassCard(cornerRadius = 24.dp, elevation = 14.dp)
                .padding(horizontal = 18.dp, vertical = 16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(34.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(palette.pillActive)
                        .border(0.6.dp, palette.rimSoft, RoundedCornerShape(10.dp)),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Outlined.BugReport,
                        contentDescription = null,
                        tint = palette.textPrimary,
                        modifier = Modifier.size(18.dp)
                    )
                }
                Spacer(Modifier.width(12.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "سجل الأخطاء التشخيصي",
                        color = palette.textPrimary,
                        fontSize = 15.sp,
                        fontWeight = FontWeight.SemiBold
                    )
                    Text(
                        text = if (diagLogs.isEmpty()) "لا توجد أخطاء مسجّلة" else "${diagLogs.size} حدث مسجّل (تمت إزالة المفاتيح والكوكيز)",
                        color = palette.textMuted,
                        fontSize = 11.sp
                    )
                }
            }

            if (diagLogs.isNotEmpty()) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .neumorphicWell(cornerRadius = 12.dp)
                        .padding(10.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    diagLogs.take(5).forEach { entry ->
                        Text(
                            text = "[${entry.module}] ${entry.message}",
                            color = palette.textPrimary,
                            fontSize = 11.sp,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            style = MaterialTheme.typography.bodySmall.copy(textDirection = TextDirection.Ltr)
                        )
                    }
                }
            }

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .glassCard(cornerRadius = 12.dp, elevation = 4.dp)
                        .springClickable(onClick = onRefreshDiagLogs)
                        .padding(vertical = 8.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text("تحديث", color = palette.textPrimary, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                }
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .glassCard(cornerRadius = 12.dp, elevation = 4.dp, highlighted = diagLogs.isNotEmpty())
                        .springClickable(enabled = diagLogs.isNotEmpty(), onClick = onCopyLastDiagError)
                        .padding(vertical = 8.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        "نسخ آخر خطأ",
                        color = if (diagLogs.isNotEmpty()) palette.accentStart else palette.textMuted,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.SemiBold
                    )
                }
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .glassCard(cornerRadius = 12.dp, elevation = 4.dp)
                        .springClickable(enabled = diagLogs.isNotEmpty(), onClick = onClearDiagLogs)
                        .padding(vertical = 8.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        "مسح",
                        color = if (diagLogs.isNotEmpty()) palette.textPrimary else palette.textMuted,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.SemiBold
                    )
                }
            }
        }
    }

    if (showQualityDialog) {
        val qualities = listOf("2160p 4K", "1440p 2K", "1080p HD", "720p HD", "480p", "360p")
        SimpleOptionDialog(
            title = "الجودة الافتراضية",
            options = qualities,
            selected = settings.defaultQuality,
            onDismiss = { showQualityDialog = false },
            onSelect = {
                onQualityChange(it)
                showQualityDialog = false
            }
        )
    }

    if (showConcurrencyDialog) {
        val counts = listOf("1", "2", "4", "6", "8")
        SimpleOptionDialog(
            title = "اتصالات التحميل المتزامنة",
            options = counts,
            selected = settings.concurrentConnections.toString(),
            onDismiss = { showConcurrencyDialog = false },
            onSelect = {
                onConcurrencyChange(it.toIntOrNull() ?: 4)
                showConcurrencyDialog = false
            }
        )
    }

    if (showThemeDialog) {
        val modes = ThemeMode.entries
        AlertDialog(
            onDismissRequest = { showThemeDialog = false },
            containerColor = palette.sheet,
            shape = RoundedCornerShape(26.dp),
            title = { Text("اختر المظهر", color = palette.textPrimary, fontWeight = FontWeight.Bold) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    modes.forEach { mode ->
                        val active = mode == settings.themeMode
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .glassCard(cornerRadius = 14.dp, elevation = 6.dp, highlighted = active)
                                .clickable {
                                    onThemeChange(mode)
                                    showThemeDialog = false
                                }
                                .padding(14.dp)
                        ) {
                            Text(
                                text = mode.labelAr,
                                color = if (active) palette.accentStart else palette.textPrimary,
                                fontWeight = if (active) FontWeight.Bold else FontWeight.Medium
                            )
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { showThemeDialog = false }) {
                    Text("إغلاق", color = palette.textMuted)
                }
            }
        )
    }

    if (showAdvancedDialog) {
        var cookieText by remember { mutableStateOf(settings.cookies) }
        var selectedClient by remember { mutableStateOf(settings.preferredClient) }
        val clients = listOf("auto", "visionos", "ios_producer", "ios", "android", "web_embedded")

        AlertDialog(
            onDismissRequest = { showAdvancedDialog = false },
            containerColor = palette.sheet,
            shape = RoundedCornerShape(26.dp),
            title = { Text("خيارات المحرك المتقدمة", color = palette.textPrimary, fontWeight = FontWeight.Bold) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        text = "عميل InnerTube المفضل:",
                        style = MaterialTheme.typography.labelMedium.copy(color = palette.textMuted)
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        clients.take(3).forEach { c ->
                            ClientChip(c, selectedClient == c) { selectedClient = c }
                        }
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        clients.drop(3).take(3).forEach { c ->
                            ClientChip(c, selectedClient == c) { selectedClient = c }
                        }
                    }
                    OutlinedTextField(
                        value = cookieText,
                        onValueChange = { cookieText = it },
                        label = { Text("YouTube Cookies (اختياري)", fontSize = 12.sp) },
                        placeholder = { Text("SOCS=...; ...", fontSize = 12.sp) },
                        maxLines = 3,
                        modifier = Modifier.fillMaxWidth()
                    )
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    onCookiesChange(cookieText)
                    onClientChange(selectedClient)
                    showAdvancedDialog = false
                }) {
                    Text("حفظ", color = palette.accentStart, fontWeight = FontWeight.Bold)
                }
            },
            dismissButton = {
                TextButton(onClick = { showAdvancedDialog = false }) {
                    Text("إلغاء", color = palette.textMuted)
                }
            }
        )
    }
}

/**
 * Authentic iOS-style tactile pill switch with silky spring thumb and subtle inner shadow.
 */
@Composable
private fun IosGlassSwitch(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    val palette = LocalRustDropPalette.current
    val trackColor by animateColorAsState(
        targetValue = if (checked) palette.accentStart else palette.toggleOff,
        animationSpec = spring(stiffness = Spring.StiffnessMediumLow),
        label = "ios_switch_track"
    )
    // RTL aware: ON moves thumb toward the start/end consistently
    val thumbOffset by animateDpAsState(
        targetValue = if (checked) 22.dp else 2.dp,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessMedium
        ),
        label = "ios_switch_thumb"
    )

    Box(
        modifier = Modifier
            .width(52.dp)
            .height(30.dp)
            .clip(RoundedCornerShape(15.dp))
            .background(trackColor)
            .border(0.6.dp, palette.rimSoft, RoundedCornerShape(15.dp))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null
            ) { onCheckedChange(!checked) },
        contentAlignment = Alignment.CenterStart
    ) {
        Box(
            modifier = Modifier
                .offset(x = thumbOffset)
                .size(26.dp)
                .shadow(
                    elevation = 5.dp,
                    shape = CircleShape,
                    ambientColor = Color.Black.copy(alpha = 0.25f),
                    spotColor = Color.Black.copy(alpha = 0.28f)
                )
                .clip(CircleShape)
                .background(Color.White)
        )
    }
}

@Composable
private fun ClientChip(label: String, selected: Boolean, onClick: () -> Unit) {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = Modifier
            .glassCard(cornerRadius = 10.dp, elevation = 4.dp, highlighted = selected)
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 6.dp)
    ) {
        Text(
            text = label,
            color = if (selected) palette.accentStart else palette.textMuted,
            fontSize = 11.sp,
            fontWeight = FontWeight.Medium
        )
    }
}

@Composable
private fun SectionLabel(text: String) {
    val palette = LocalRustDropPalette.current
    Text(
        text = text,
        style = MaterialTheme.typography.titleMedium.copy(
            color = palette.textMuted,
            fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold
        ),
        modifier = Modifier.padding(horizontal = 6.dp)
    )
}

@Composable
private fun GlassGroupedCard(content: @Composable () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .glassCard(cornerRadius = 24.dp, elevation = 14.dp)
    ) {
        content()
    }
}

@Composable
private fun HairlineDivider() {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 18.dp)
            .height(0.8.dp)
            .background(palette.divider)
    )
}

@Composable
private fun SettingsRow(
    icon: ImageVector,
    title: String,
    subtitle: String?,
    trailingText: String?,
    showChevron: Boolean,
    onClick: () -> Unit
) {
    val palette = LocalRustDropPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(horizontal = 18.dp, vertical = 17.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(palette.pillActive)
                .border(0.6.dp, palette.rimSoft, RoundedCornerShape(10.dp)),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = palette.textPrimary,
                modifier = Modifier.size(18.dp)
            )
        }
        Spacer(Modifier.width(13.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyLarge.copy(
                    color = palette.textPrimary,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 15.sp
                )
            )
            if (!subtitle.isNullOrBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        color = palette.textMuted,
                        fontSize = 12.sp
                    )
                )
            }
        }
        if (!trailingText.isNullOrBlank()) {
            Text(
                text = trailingText,
                style = MaterialTheme.typography.bodyMedium.copy(
                    color = palette.textMuted,
                    fontSize = 14.sp
                )
            )
        }
        if (showChevron) {
            Spacer(Modifier.width(6.dp))
            Icon(
                imageVector = Icons.Rounded.ChevronLeft,
                contentDescription = null,
                tint = palette.textMuted,
                modifier = Modifier.size(20.dp)
            )
        }
    }
}

@Composable
private fun SettingsToggleRow(
    icon: ImageVector,
    title: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    val palette = LocalRustDropPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { onCheckedChange(!checked) }
            .padding(horizontal = 18.dp, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier
                .size(34.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(palette.pillActive)
                .border(0.6.dp, palette.rimSoft, RoundedCornerShape(10.dp)),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = palette.textPrimary,
                modifier = Modifier.size(18.dp)
            )
        }
        Spacer(Modifier.width(13.dp))
        Text(
            text = title,
            style = MaterialTheme.typography.bodyLarge.copy(
                color = palette.textPrimary,
                fontWeight = FontWeight.SemiBold,
                fontSize = 15.sp
            ),
            modifier = Modifier.weight(1f)
        )
        IosGlassSwitch(
            checked = checked,
            onCheckedChange = onCheckedChange
        )
    }
}

@Composable
private fun SimpleOptionDialog(
    title: String,
    options: List<String>,
    selected: String,
    onDismiss: () -> Unit,
    onSelect: (String) -> Unit
) {
    val palette = LocalRustDropPalette.current
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = palette.sheet,
        shape = RoundedCornerShape(26.dp),
        title = { Text(title, color = palette.textPrimary, fontWeight = FontWeight.Bold) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                options.forEach { opt ->
                    val active = opt == selected
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .glassCard(cornerRadius = 14.dp, elevation = 6.dp, highlighted = active)
                            .clickable { onSelect(opt) }
                            .padding(14.dp)
                    ) {
                        Text(
                            text = opt,
                            color = if (active) palette.accentStart else palette.textPrimary,
                            fontWeight = if (active) FontWeight.Bold else FontWeight.Medium
                        )
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text("إغلاق", color = palette.textMuted)
            }
        }
    )
}
