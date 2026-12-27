package com.rustdrop.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import com.rustdrop.app.data.ThemeMode

@Immutable
data class RustDropPalette(
    val isDark: Boolean,
    val bg: Color,
    val orbPrimary: Color,
    val orbSecondary: Color,
    val orbCool: Color,
    val surfaceTop: Color,
    val surfaceBottom: Color,
    val well: Color,
    val sheet: Color,
    val rimBright: Color,
    val rimSoft: Color,
    val rimBottom: Color,
    val shadowColor: Color,
    val highlightColor: Color,
    val divider: Color,
    val pillActive: Color,
    val textPrimary: Color,
    val textMuted: Color,
    val toggleOff: Color,
    val accentStart: Color = AccentStart,
    val accentEnd: Color = AccentEnd,
    val accentTint: Color,
    val success: Color = SuccessGreen
) {
    // Convenience aliases
    val surface: Color get() = surfaceTop
    val surfaceElevated: Color get() = pillActive
    val border: Color get() = rimSoft
}

private val DarkPalette = RustDropPalette(
    isDark = true,
    bg = GlassDarkBg,
    orbPrimary = GlassDarkOrbPrimary,
    orbSecondary = GlassDarkOrbSecondary,
    orbCool = GlassDarkOrbCool,
    surfaceTop = GlassDarkSurfaceTop,
    surfaceBottom = GlassDarkSurfaceBottom,
    well = GlassDarkWell,
    sheet = GlassDarkSheet,
    rimBright = GlassDarkRimBright,
    rimSoft = GlassDarkRimSoft,
    rimBottom = GlassDarkRimBottom,
    shadowColor = GlassDarkShadow,
    highlightColor = GlassDarkHighlight,
    divider = GlassDarkDivider,
    pillActive = GlassDarkPillActive,
    textPrimary = GlassDarkTextPrimary,
    textMuted = GlassDarkTextMuted,
    toggleOff = GlassDarkToggleOff,
    accentTint = AccentTintDark
)

private val LightPalette = RustDropPalette(
    isDark = false,
    bg = GlassLightBg,
    orbPrimary = GlassLightOrbPrimary,
    orbSecondary = GlassLightOrbSecondary,
    orbCool = GlassLightOrbCool,
    surfaceTop = GlassLightSurfaceTop,
    surfaceBottom = GlassLightSurfaceBottom,
    well = GlassLightWell,
    sheet = GlassLightSheet,
    rimBright = GlassLightRimBright,
    rimSoft = GlassLightRimSoft,
    rimBottom = GlassLightRimBottom,
    shadowColor = GlassLightShadow,
    highlightColor = GlassLightHighlight,
    divider = GlassLightDivider,
    pillActive = GlassLightPillActive,
    textPrimary = GlassLightTextPrimary,
    textMuted = GlassLightTextMuted,
    toggleOff = GlassLightToggleOff,
    accentTint = AccentTintLight
)

val LocalRustDropPalette = staticCompositionLocalOf { DarkPalette }

@Composable
fun RustDropTheme(
    themeMode: ThemeMode = ThemeMode.DARK,
    content: @Composable () -> Unit
) {
    val isDark = when (themeMode) {
        ThemeMode.DARK -> true
        ThemeMode.LIGHT -> false
        ThemeMode.SYSTEM -> isSystemInDarkTheme()
    }
    val palette = if (isDark) DarkPalette else LightPalette
    val colorScheme = if (isDark) {
        darkColorScheme(
            primary = AccentStart,
            secondary = AccentEnd,
            background = GlassDarkBg,
            surface = GlassDarkSheet,
            onPrimary = Color.White,
            onBackground = GlassDarkTextPrimary,
            onSurface = GlassDarkTextPrimary
        )
    } else {
        lightColorScheme(
            primary = AccentStart,
            secondary = AccentEnd,
            background = GlassLightBg,
            surface = GlassLightSheet,
            onPrimary = Color.White,
            onBackground = GlassLightTextPrimary,
            onSurface = GlassLightTextPrimary
        )
    }

    CompositionLocalProvider(
        LocalRustDropPalette provides palette,
        LocalLayoutDirection provides LayoutDirection.Rtl
    ) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = RustDropTypography,
            content = content
        )
    }
}
