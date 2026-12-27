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
    val surface: Color,
    val surfaceElevated: Color,
    val sheet: Color,
    val bottomBar: Color,
    val border: Color,
    val divider: Color,
    val pillActive: Color,
    val textPrimary: Color,
    val textMuted: Color,
    val toggleOff: Color,
    val accentStart: Color = CrimsonStart,
    val accentEnd: Color = CoralEnd,
    val accentTint: Color = CrimsonTint,
    val success: Color = SuccessGreen
)

private val DarkPalette = RustDropPalette(
    isDark = true,
    bg = ObsidianBg,
    surface = ObsidianSurface,
    surfaceElevated = ObsidianSurfaceElevated,
    sheet = ObsidianSheet,
    bottomBar = ObsidianBottomBar,
    border = ObsidianBorder,
    divider = ObsidianDivider,
    pillActive = ObsidianPillActive,
    textPrimary = TextPrimaryDark,
    textMuted = TextMutedDark,
    toggleOff = ToggleOffDark
)

private val LightPalette = RustDropPalette(
    isDark = false,
    bg = LightBg,
    surface = LightSurface,
    surfaceElevated = LightSurfaceElevated,
    sheet = LightSurface,
    bottomBar = LightBottomBar,
    border = LightBorder,
    divider = LightDivider,
    pillActive = LightSurfaceElevated,
    textPrimary = TextPrimaryLight,
    textMuted = TextMutedLight,
    toggleOff = ToggleOffLight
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
            primary = CrimsonStart,
            secondary = CoralEnd,
            background = ObsidianBg,
            surface = ObsidianSurface,
            onPrimary = Color.White,
            onBackground = TextPrimaryDark,
            onSurface = TextPrimaryDark
        )
    } else {
        lightColorScheme(
            primary = CrimsonStart,
            secondary = CoralEnd,
            background = LightBg,
            surface = LightSurface,
            onPrimary = Color.White,
            onBackground = TextPrimaryLight,
            onSurface = TextPrimaryLight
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
