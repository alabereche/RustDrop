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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Bolt
import androidx.compose.material.icons.outlined.ContentPaste
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.Tune
import androidx.compose.material.icons.outlined.Wifi
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.data.AppSettings
import com.rustdrop.app.data.ThemeMode
import com.rustdrop.app.ui.components.RustDropLogoMark
import com.rustdrop.app.ui.theme.LocalRustDropPalette

@Composable
fun SettingsScreen(
    settings: AppSettings,
    engineVersion: String,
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

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(palette.bg)
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp)
            .padding(top = 14.dp, bottom = 28.dp)
    ) {
        Text(
            text = "الإعدادات",
            style = MaterialTheme.typography.headlineMedium.copy(
                color = palette.textPrimary,
                fontWeight = FontWeight.Bold,
                fontSize = 26.sp
            ),
            modifier = Modifier.padding(bottom = 18.dp)
        )

        // Group 1: التحميل
        SectionLabel("التحميل")
        Spacer(Modifier.height(10.dp))
        GroupedCard {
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
        GroupedCard {
            SettingsToggleRow(
                icon = Icons.Outlined.ContentPaste,
                title = "لصق تلقائي من الحافظة",
                checked = settings.autoPasteClipboard,
                onCheckedChange = onAutoPasteChange
            )
            HairlineDivider()
            SettingsToggleRow(
                icon = Icons.Outlined.Wifi,
                title = "التحميل عبر Wi-Fi فقط",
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

        // Bottom engine info card matching settings_screen_ui verbatim (tap for advanced options)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(20.dp))
                .background(palette.surface)
                .border(1.dp, palette.border, RoundedCornerShape(20.dp))
                .clickable { showAdvancedDialog = true }
                .padding(horizontal = 18.dp, vertical = 18.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            RustDropLogoMark(size = 38.dp)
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
                    text = engineVersion,
                    style = MaterialTheme.typography.bodyMedium.copy(
                        color = palette.textMuted,
                        fontSize = 12.sp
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
            title = { Text("اختر المظهر", color = palette.textPrimary) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    modes.forEach { mode ->
                        val active = mode == settings.themeMode
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(12.dp))
                                .background(if (active) palette.accentTint else palette.surfaceElevated)
                                .border(
                                    1.dp,
                                    if (active) palette.accentStart else palette.border,
                                    RoundedCornerShape(12.dp)
                                )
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
        val clients = listOf("auto", "visionos", "ios_producer", "ios", "android", "web_embedded", "android_vr")

        AlertDialog(
            onDismissRequest = { showAdvancedDialog = false },
            containerColor = palette.sheet,
            title = { Text("خيارات المحرك المتقدمة", color = palette.textPrimary) },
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

@Composable
private fun ClientChip(label: String, selected: Boolean, onClick: () -> Unit) {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(10.dp))
            .background(if (selected) palette.accentTint else palette.surfaceElevated)
            .border(1.dp, if (selected) palette.accentStart else palette.border, RoundedCornerShape(10.dp))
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
            fontSize = 14.sp,
            fontWeight = FontWeight.Medium
        ),
        modifier = Modifier.padding(horizontal = 4.dp)
    )
}

@Composable
private fun GroupedCard(content: @Composable () -> Unit) {
    val palette = LocalRustDropPalette.current
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(20.dp))
            .background(palette.surface)
            .border(1.dp, palette.border, RoundedCornerShape(20.dp))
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
            .padding(horizontal = 16.dp)
            .height(1.dp)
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
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = palette.textMuted,
            modifier = Modifier.size(22.dp)
        )
        Spacer(Modifier.width(14.dp))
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
            .padding(horizontal = 18.dp, vertical = 13.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = palette.textMuted,
            modifier = Modifier.size(22.dp)
        )
        Spacer(Modifier.width(14.dp))
        Text(
            text = title,
            style = MaterialTheme.typography.bodyLarge.copy(
                color = palette.textPrimary,
                fontWeight = FontWeight.SemiBold,
                fontSize = 15.sp
            ),
            modifier = Modifier.weight(1f)
        )
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = Color.White,
                checkedTrackColor = palette.accentStart,
                uncheckedThumbColor = palette.textMuted,
                uncheckedTrackColor = palette.toggleOff,
                uncheckedBorderColor = Color.Transparent
            )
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
        title = { Text(title, color = palette.textPrimary) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                options.forEach { opt ->
                    val active = opt == selected
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(if (active) palette.accentTint else palette.surfaceElevated)
                            .border(
                                1.dp,
                                if (active) palette.accentStart else palette.border,
                                RoundedCornerShape(12.dp)
                            )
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
