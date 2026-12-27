package com.rustdrop.app.ui.components

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rustdrop.app.ui.theme.LocalRustDropPalette

/**
 * Full-bleed Apple-style ambient aurora mesh behind frosted glass cards so translucent
 * surfaces genuinely catch subtle warm & cool light.
 */
@Composable
fun GlassAmbientBackdrop(modifier: Modifier = Modifier) {
    val palette = LocalRustDropPalette.current
    val primaryAlpha = if (palette.isDark) 0.22f else 0.12f
    val secondaryAlpha = if (palette.isDark) 0.16f else 0.10f
    val coolAlpha = if (palette.isDark) 0.18f else 0.11f

    Box(modifier = modifier.fillMaxSize().background(palette.bg)) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            // Top-right warm crimson-rose glow
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(
                        palette.orbPrimary.copy(alpha = primaryAlpha),
                        Color.Transparent
                    ),
                    center = Offset(size.width * 0.85f, size.height * 0.10f),
                    radius = size.width * 0.95f
                ),
                center = Offset(size.width * 0.85f, size.height * 0.10f),
                radius = size.width * 0.95f
            )
            // Mid-left soft cool sapphire light
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(
                        palette.orbCool.copy(alpha = coolAlpha),
                        Color.Transparent
                    ),
                    center = Offset(size.width * 0.08f, size.height * 0.44f),
                    radius = size.width * 0.90f
                ),
                center = Offset(size.width * 0.08f, size.height * 0.44f),
                radius = size.width * 0.90f
            )
            // Bottom-center coral sheen under floating glass tab bar
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(
                        palette.orbSecondary.copy(alpha = secondaryAlpha),
                        Color.Transparent
                    ),
                    center = Offset(size.width * 0.55f, size.height * 0.92f),
                    radius = size.width * 0.88f
                ),
                center = Offset(size.width * 0.55f, size.height * 0.92f),
                radius = size.width * 0.88f
            )
        }
    }
}

/**
 * Elevated Apple Liquid Glass card with subtle soft-UI neumorphic shadow & diagonal specular rim.
 */
fun Modifier.glassCard(
    cornerRadius: Dp = 24.dp,
    elevation: Dp = 14.dp,
    highlighted: Boolean = false
): Modifier = composed {
    val palette = LocalRustDropPalette.current
    val shape = RoundedCornerShape(cornerRadius)
    val fillBrush = if (highlighted) {
        Brush.verticalGradient(
            colors = listOf(
                palette.accentStart.copy(alpha = if (palette.isDark) 0.24f else 0.14f),
                palette.accentEnd.copy(alpha = if (palette.isDark) 0.14f else 0.08f)
            )
        )
    } else {
        Brush.verticalGradient(
            colors = listOf(palette.surfaceTop, palette.surfaceBottom)
        )
    }
    val rimBrush = if (highlighted) {
        Brush.linearGradient(
            colors = listOf(
                palette.accentStart.copy(alpha = 0.85f),
                palette.accentEnd.copy(alpha = 0.55f),
                palette.accentStart.copy(alpha = 0.72f)
            )
        )
    } else {
        Brush.linearGradient(
            colors = listOf(palette.rimBright, palette.rimSoft, palette.rimBottom)
        )
    }

    this
        .shadow(
            elevation = elevation,
            shape = shape,
            ambientColor = if (highlighted) palette.accentStart.copy(alpha = 0.35f) else palette.shadowColor,
            spotColor = if (highlighted) palette.accentStart.copy(alpha = 0.45f) else palette.shadowColor
        )
        .clip(shape)
        .background(fillBrush)
        .drawWithContent {
            drawContent()
            // Whisper-thin inner top specular reflection strip (Apple glass signature)
            val inset = 1.dp.toPx()
            drawRoundRect(
                brush = Brush.verticalGradient(
                    colors = listOf(
                        palette.highlightColor,
                        Color.Transparent
                    ),
                    startY = 0f,
                    endY = size.height * 0.32f
                ),
                topLeft = Offset(inset, inset),
                size = Size(size.width - inset * 2, size.height * 0.32f),
                cornerRadius = CornerRadius(cornerRadius.toPx(), cornerRadius.toPx())
            )
        }
        .border(
            width = if (highlighted) 1.35.dp else 0.9.dp,
            brush = rimBrush,
            shape = shape
        )
}

/**
 * Recessed soft neumorphic glass well for inputs, segmented tracks, and progress channels.
 */
fun Modifier.neumorphicWell(
    cornerRadius: Dp = 20.dp,
    borderOverride: Color? = null
): Modifier = composed {
    val palette = LocalRustDropPalette.current
    val shape = RoundedCornerShape(cornerRadius)
    val innerTopShade = if (palette.isDark) Color.Black.copy(alpha = 0.45f) else Color(0xFF0F172A).copy(alpha = 0.08f)
    val innerBottomGlow = if (palette.isDark) Color.White.copy(alpha = 0.08f) else Color.White.copy(alpha = 0.92f)

    this
        .clip(shape)
        .background(palette.well)
        .drawWithContent {
            drawContent()
            // Subtle top-inner shadow + bottom-inner highlight = authentic tactile inset
            val r = cornerRadius.toPx()
            drawRoundRect(
                brush = Brush.verticalGradient(
                    colors = listOf(innerTopShade, Color.Transparent, innerBottomGlow),
                    startY = 0f,
                    endY = size.height
                ),
                style = Stroke(width = 2.2.dp.toPx()),
                cornerRadius = CornerRadius(r, r)
            )
        }
        .border(
            width = if (borderOverride != null) 1.2.dp else 0.8.dp,
            color = borderOverride ?: palette.rimSoft,
            shape = shape
        )
}

/**
 * Apple-style tactile spring press scale for any clickable glass element.
 */
fun Modifier.springClickable(
    enabled: Boolean = true,
    pressedScale: Float = 0.965f,
    onClick: () -> Unit
): Modifier = composed {
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed && enabled) pressedScale else 1f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessMedium
        ),
        label = "spring_scale"
    )

    this
        .graphicsLayer {
            scaleX = scale
            scaleY = scale
        }
        .clickable(
            interactionSource = interaction,
            indication = null,
            enabled = enabled,
            onClick = onClick
        )
}
