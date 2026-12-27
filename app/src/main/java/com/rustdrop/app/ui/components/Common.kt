package com.rustdrop.app.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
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
import androidx.compose.material.icons.outlined.Hub
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.Hub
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
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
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

/**
 * Apple-style squircle app badge with crimson-coral gradient, top specular sheen, and crisp shadow.
 */
@Composable
fun RustDropLogoMark(size: Dp = 42.dp) {
    val palette = LocalRustDropPalette.current
    val radius = size * 0.30f
    val shape = RoundedCornerShape(radius)

    Box(
        modifier = Modifier
            .size(size)
            .shadow(
                elevation = 12.dp,
                shape = shape,
                ambientColor = palette.accentStart.copy(alpha = 0.48f),
                spotColor = palette.accentStart.copy(alpha = 0.55f)
            )
            .clip(shape)
            .background(
                Brush.linearGradient(
                    colors = listOf(palette.accentStart, palette.accentEnd)
                )
            )
            .drawWithContent {
                drawContent()
                drawRoundRect(
                    brush = Brush.verticalGradient(
                        colors = listOf(Color.White.copy(alpha = 0.34f), Color.Transparent),
                        startY = 0f,
                        endY = this.size.height * 0.48f
                    ),
                    cornerRadius = CornerRadius(radius.toPx(), radius.toPx())
                )
            }
            .border(
                width = 0.9.dp,
                brush = Brush.verticalGradient(
                    colors = listOf(Color.White.copy(alpha = 0.48f), Color.White.copy(alpha = 0.08f))
                ),
                shape = shape
            ),
        contentAlignment = Alignment.Center
    ) {
        Image(
            painter = painterResource(id = R.drawable.ic_rustdrop_logo),
            contentDescription = "RustDrop",
            modifier = Modifier.size(size * 0.66f)
        )
    }
}

/**
 * Tactile Apple Liquid Glass primary button with glowing depth, top specular sheen, and spring bounce.
 */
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
    val shape = RoundedCornerShape(22.dp)
    val gradient = Brush.horizontalGradient(
        colors = listOf(palette.accentStart, palette.accentEnd)
    )

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(60.dp)
            .shadow(
                elevation = if (enabled) 18.dp else 4.dp,
                shape = shape,
                ambientColor = palette.accentStart.copy(alpha = 0.42f),
                spotColor = palette.accentStart.copy(alpha = 0.50f)
            )
            .clip(shape)
            .background(
                if (enabled) gradient else Brush.horizontalGradient(
                    listOf(palette.accentStart.copy(alpha = 0.45f), palette.accentEnd.copy(alpha = 0.45f))
                )
            )
            .drawWithContent {
                drawContent()
                // Crisp liquid-glass top sheen arc
                drawRoundRect(
                    brush = Brush.verticalGradient(
                        colors = listOf(Color.White.copy(alpha = 0.28f), Color.Transparent),
                        startY = 0f,
                        endY = size.height * 0.46f
                    ),
                    topLeft = Offset(1.dp.toPx(), 1.dp.toPx()),
                    size = Size(size.width - 2.dp.toPx(), size.height * 0.46f),
                    cornerRadius = CornerRadius(22.dp.toPx(), 22.dp.toPx())
                )
            }
            .border(
                width = 1.dp,
                brush = Brush.verticalGradient(
                    listOf(Color.White.copy(alpha = 0.45f), Color.White.copy(alpha = 0.08f))
                ),
                shape = shape
            )
            .springClickable(enabled = enabled && !isLoading, pressedScale = 0.965f, onClick = onClick),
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
                        fontSize = 17.sp,
                        letterSpacing = 0.1.sp
                    )
                )
            }
        }
    }
}

/**
 * Floating iOS 26-inspired Liquid Glass capsule tab bar with specular rim & elevated active pill.
 */
@Composable
fun RustDropBottomBar(
    selectedTab: NavTab,
    activeCount: Int,
    activeTorrentCount: Int = 0,
    onSelect: (NavTab) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalRustDropPalette.current
    val capsuleShape = RoundedCornerShape(32.dp)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .navigationBarsPadding()
            .padding(horizontal = 20.dp, vertical = 12.dp),
        contentAlignment = Alignment.Center
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(68.dp)
                .shadow(
                    elevation = 24.dp,
                    shape = capsuleShape,
                    ambientColor = palette.shadowColor,
                    spotColor = palette.shadowColor
                )
                .clip(capsuleShape)
                .background(
                    Brush.verticalGradient(
                        colors = listOf(
                            if (palette.isDark) Color(0xCC1E2230) else Color(0xEBFFFFFF),
                            if (palette.isDark) Color(0xC2131622) else Color(0xDCF6F8FC)
                        )
                    )
                )
                .drawWithContent {
                    drawContent()
                    drawRoundRect(
                        brush = Brush.verticalGradient(
                            colors = listOf(
                                Color.White.copy(alpha = if (palette.isDark) 0.14f else 0.72f),
                                Color.Transparent
                            ),
                            startY = 0f,
                            endY = size.height * 0.42f
                        ),
                        cornerRadius = CornerRadius(32.dp.toPx(), 32.dp.toPx())
                    )
                }
                .border(
                    width = 1.dp,
                    brush = Brush.linearGradient(
                        colors = listOf(palette.rimBright, palette.rimSoft, palette.rimBottom)
                    ),
                    shape = capsuleShape
                )
                .padding(horizontal = 6.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically
        ) {
            BottomNavItem(
                label = "الرئيسية",
                selected = selectedTab == NavTab.HOME,
                icon = if (selectedTab == NavTab.HOME) Icons.Rounded.Home else Icons.Outlined.Home,
                badgeCount = 0,
                onClick = { onSelect(NavTab.HOME) },
                modifier = Modifier.weight(1f)
            )
            BottomNavItem(
                label = "التحميلات",
                selected = selectedTab == NavTab.DOWNLOADS,
                icon = if (selectedTab == NavTab.DOWNLOADS) Icons.Rounded.Download else Icons.Outlined.Download,
                badgeCount = activeCount,
                onClick = { onSelect(NavTab.DOWNLOADS) },
                modifier = Modifier.weight(1f)
            )
            BottomNavItem(
                label = "التورنت",
                selected = selectedTab == NavTab.TORRENT,
                icon = if (selectedTab == NavTab.TORRENT) Icons.Rounded.Hub else Icons.Outlined.Hub,
                badgeCount = activeTorrentCount,
                onClick = { onSelect(NavTab.TORRENT) },
                modifier = Modifier.weight(1f)
            )
            BottomNavItem(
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
        animationSpec = spring(stiffness = Spring.StiffnessMediumLow),
        label = "nav_tint"
    )
    val pillBg by animateColorAsState(
        targetValue = if (selected) {
            if (palette.isDark) Color.White.copy(alpha = 0.13f) else palette.accentTint
        } else {
            Color.Transparent
        },
        animationSpec = spring(stiffness = Spring.StiffnessMediumLow),
        label = "nav_pill"
    )
    val pillShape = RoundedCornerShape(26.dp)

    Box(
        modifier = modifier
            .height(56.dp)
            .clip(pillShape)
            .background(pillBg)
            .then(
                if (selected) {
                    Modifier.border(
                        width = 0.8.dp,
                        brush = Brush.verticalGradient(
                            colors = listOf(
                                if (palette.isDark) Color.White.copy(alpha = 0.24f) else palette.accentStart.copy(alpha = 0.22f),
                                Color.Transparent
                            )
                        ),
                        shape = pillShape
                    )
                } else Modifier
            )
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick
            ),
        contentAlignment = Alignment.Center
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center
        ) {
            Box {
                Icon(
                    imageVector = icon,
                    contentDescription = label,
                    tint = tint,
                    modifier = Modifier.size(22.dp)
                )
                if (badgeCount > 0) {
                    Box(
                        modifier = Modifier
                            .align(Alignment.TopStart)
                            .size(16.dp)
                            .clip(CircleShape)
                            .background(palette.accentStart)
                            .border(1.dp, Color.White.copy(alpha = 0.7f), CircleShape),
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
            Spacer(Modifier.height(2.dp))
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall.copy(
                    color = tint,
                    fontSize = 11.sp,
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
            .glassCard(cornerRadius = 22.dp, elevation = 12.dp)
            .springClickable(pressedScale = 0.98f, onClick = onClick)
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        VideoThumbBox(
            url = item.thumbnailUrl,
            width = 88.dp,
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
        Row(
            modifier = Modifier
                .clip(RoundedCornerShape(12.dp))
                .background(palette.success.copy(alpha = 0.14f))
                .padding(horizontal = 8.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Icon(
                imageVector = Icons.Rounded.CheckCircle,
                contentDescription = "مكتمل",
                tint = palette.success,
                modifier = Modifier.size(14.dp)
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
    val shape = RoundedCornerShape(14.dp)
    Box(
        modifier = modifier
            .width(width)
            .height(height)
            .shadow(
                elevation = 8.dp,
                shape = shape,
                ambientColor = palette.shadowColor,
                spotColor = palette.shadowColor
            )
            .clip(shape)
            .background(palette.well)
            .border(0.7.dp, palette.rimSoft, shape)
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
                    .clip(RoundedCornerShape(8.dp))
                    .background(Color.Black.copy(alpha = 0.72f))
                    .border(0.5.dp, Color.White.copy(alpha = 0.22f), RoundedCornerShape(8.dp))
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
