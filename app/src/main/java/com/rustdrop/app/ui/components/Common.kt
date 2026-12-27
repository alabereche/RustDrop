package com.rustdrop.app.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.Home
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import com.rustdrop.app.R
import com.rustdrop.app.data.DownloadItem
import com.rustdrop.app.data.Formatters
import com.rustdrop.app.ui.NavTab
import com.rustdrop.app.ui.theme.LocalRustDropPalette

@Composable
fun RustDropLogoMark(size: Dp = 40.dp) {
    Image(
        painter = painterResource(id = R.drawable.ic_rustdrop_logo),
        contentDescription = "RustDrop",
        modifier = Modifier.size(size)
    )
}

@Composable
fun GradientActionButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    isLoading: Boolean = false,
    enabled: Boolean = true
) {
    val palette = LocalRustDropPalette.current
    val gradient = Brush.horizontalGradient(
        colors = listOf(palette.accentStart, palette.accentEnd)
    )

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(58.dp)
            .clip(RoundedCornerShape(18.dp))
            .background(
                if (enabled) gradient else Brush.horizontalGradient(
                    listOf(palette.accentStart.copy(alpha = 0.45f), palette.accentEnd.copy(alpha = 0.45f))
                )
            )
            .clickable(enabled = enabled && !isLoading, onClick = onClick),
        contentAlignment = Alignment.Center
    ) {
        if (isLoading) {
            CircularProgressIndicator(
                color = Color.White,
                strokeWidth = 2.5.dp,
                modifier = Modifier.size(24.dp)
            )
        } else {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.Center
            ) {
                if (icon != null) {
                    Icon(
                        imageVector = icon,
                        contentDescription = null,
                        tint = Color.White,
                        modifier = Modifier.size(21.dp)
                    )
                    Spacer(Modifier.width(8.dp))
                }
                Text(
                    text = text,
                    style = MaterialTheme.typography.titleMedium.copy(
                        fontWeight = FontWeight.Bold,
                        color = Color.White,
                        fontSize = 17.sp
                    )
                )
            }
        }
    }
}

@Composable
fun RustDropBottomBar(
    selectedTab: NavTab,
    activeCount: Int,
    onSelect: (NavTab) -> Unit
) {
    val palette = LocalRustDropPalette.current

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(palette.bottomBar)
            .navigationBarsPadding()
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(1.dp)
                .background(palette.divider)
        )
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(68.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically
        ) {
            // RTL layout: first item renders on the RIGHT (الرئيسية -> التحميلات -> الإعدادات)
            BottomNavItem(
                tab = NavTab.HOME,
                label = "الرئيسية",
                selected = selectedTab == NavTab.HOME,
                icon = if (selectedTab == NavTab.HOME) Icons.Rounded.Home else Icons.Outlined.Home,
                badgeCount = 0,
                onClick = { onSelect(NavTab.HOME) },
                modifier = Modifier.weight(1f)
            )
            BottomNavItem(
                tab = NavTab.DOWNLOADS,
                label = "التحميلات",
                selected = selectedTab == NavTab.DOWNLOADS,
                icon = if (selectedTab == NavTab.DOWNLOADS) Icons.Rounded.Download else Icons.Outlined.Download,
                badgeCount = activeCount,
                onClick = { onSelect(NavTab.DOWNLOADS) },
                modifier = Modifier.weight(1f)
            )
            BottomNavItem(
                tab = NavTab.SETTINGS,
                label = "الإعدادات",
                selected = selectedTab == NavTab.SETTINGS,
                icon = if (selectedTab == NavTab.SETTINGS) Icons.Rounded.Settings else Icons.Outlined.Settings,
                badgeCount = 0,
                onClick = { onSelect(NavTab.SETTINGS) },
                modifier = Modifier.weight(1f)
            )
        }
    }
}

@Composable
private fun BottomNavItem(
    tab: NavTab,
    label: String,
    selected: Boolean,
    icon: ImageVector,
    badgeCount: Int,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    val tint by animateColorAsState(
        targetValue = if (selected) palette.accentStart else palette.textMuted,
        label = "nav_tint"
    )

    Box(
        modifier = modifier
            .height(68.dp)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick
            ),
        contentAlignment = Alignment.Center
    ) {
        // Sleek top indicator pill matching Nano Banana design
        if (selected) {
            Box(
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .width(42.dp)
                    .height(3.dp)
                    .clip(RoundedCornerShape(bottomStart = 4.dp, bottomEnd = 4.dp))
                    .background(
                        Brush.horizontalGradient(
                            listOf(palette.accentStart, palette.accentEnd)
                        )
                    )
            )
        }

        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center
        ) {
            Box {
                Icon(
                    imageVector = icon,
                    contentDescription = label,
                    tint = tint,
                    modifier = Modifier.size(24.dp)
                )
                if (badgeCount > 0) {
                    Box(
                        modifier = Modifier
                            .align(Alignment.TopStart)
                            .size(16.dp)
                            .clip(CircleShape)
                            .background(palette.accentStart),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = badgeCount.coerceAtMost(9).toString(),
                            color = Color.White,
                            fontSize = 9.sp,
                            fontWeight = FontWeight.Bold
                        )
                    }
                }
            }
            Spacer(Modifier.height(3.dp))
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall.copy(
                    color = tint,
                    fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium
                )
            )
        }
    }
}

@Composable
fun CompactCompletedCard(
    item: DownloadItem,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(palette.surface)
            .border(1.dp, palette.border, RoundedCornerShape(18.dp))
            .clickable(onClick = onClick)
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
            Spacer(Modifier.height(3.dp))
            Text(
                text = "${item.qualityBadge} • ${Formatters.formatBytes(item.totalBytes)}",
                style = MaterialTheme.typography.bodyMedium.copy(
                    color = palette.textMuted,
                    fontSize = 12.sp
                ),
                maxLines = 1
            )
        }
        Spacer(Modifier.width(8.dp))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                imageVector = Icons.Rounded.CheckCircle,
                contentDescription = "مكتمل",
                tint = palette.success,
                modifier = Modifier.size(16.dp)
            )
            Spacer(Modifier.width(4.dp))
            Text(
                text = "مكتمل",
                style = MaterialTheme.typography.labelSmall.copy(
                    color = palette.success,
                    fontWeight = FontWeight.SemiBold
                )
            )
        }
    }
}

@Composable
fun VideoThumbBox(
    url: String,
    width: Dp,
    height: Dp,
    durationBadge: String = "",
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    Box(
        modifier = modifier
            .width(width)
            .height(height)
            .clip(RoundedCornerShape(12.dp))
            .background(palette.surfaceElevated)
    ) {
        if (url.isNotBlank()) {
            AsyncImage(
                model = url,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.matchParentSize()
            )
        }
        if (durationBadge.isNotBlank()) {
            Box(
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(5.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .background(Color.Black.copy(alpha = 0.78f))
                    .padding(horizontal = 6.dp, vertical = 2.dp)
            ) {
                Text(
                    text = durationBadge,
                    color = Color.White,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.SemiBold
                )
            }
        }
    }
}
