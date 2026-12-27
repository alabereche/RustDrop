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
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.PhotoLibrary
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rustdrop.app.ui.theme.LocalRustDropPalette

private data class ConvTarget(val id: String, val label: String, val desc: String)

private val CONVERTER_TARGETS = listOf(
    ConvTarget("compress:whatsapp", "ضغط واتساب", "أقصى بُعد 1080px — حجم صغير جداً"),
    ConvTarget("compress:compact", "ضغط مضغوط", "أقصى بُعد 1280px — توفير ممتاز"),
    ConvTarget("compress:balanced", "ضغط متوازن", "أقصى بُعد 1920px — جودة عالية"),
    ConvTarget("jpg", "JPG", "جودة عالية وحجم مناسب للجميع"),
    ConvTarget("png", "PNG", "بدون فقد جودة + شفافية"),
    ConvTarget("webp", "WEBP", "صيغة ويب حديثة وخفيفة"),
    ConvTarget("pdf", "PDF", "تحويل الصورة إلى مستند PDF")
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ConverterSheet(
    isBusy: Boolean,
    statusText: String?,
    onDismiss: () -> Unit,
    onPickAndProcess: (targetFormat: String) -> Unit
) {
    val palette = LocalRustDropPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var selectedId by remember { mutableStateOf("compress:whatsapp") }
    val active = CONVERTER_TARGETS.first { it.id == selectedId }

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
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        imageVector = Icons.Rounded.AutoAwesome,
                        contentDescription = null,
                        tint = palette.accentStart,
                        modifier = Modifier.size(22.dp)
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = "تحويل وضغط الصور (دفعة)",
                        style = MaterialTheme.typography.titleMedium.copy(
                            color = palette.textPrimary,
                            fontWeight = FontWeight.Bold
                        )
                    )
                }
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

            Text(
                text = "اختر صورة واحدة أو عدة صور لتحويلها أو ضغطها فوراً بمحرك Rust النقي داخل Downloads/RustDrop/Converted.",
                style = MaterialTheme.typography.bodySmall.copy(color = palette.textMuted)
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                CONVERTER_TARGETS.forEach { target ->
                    val isSel = target.id == selectedId
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(14.dp))
                            .background(if (isSel) palette.accentStart else palette.well)
                            .border(
                                width = 0.9.dp,
                                color = if (isSel) Color.Transparent else palette.rimSoft,
                                shape = RoundedCornerShape(14.dp)
                            )
                            .clickable { selectedId = target.id }
                            .padding(horizontal = 14.dp, vertical = 9.dp)
                    ) {
                        Text(
                            text = target.label,
                            color = if (isSel) Color.White else palette.textPrimary,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold
                        )
                    }
                }
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .neumorphicWell(cornerRadius = 14.dp)
                    .padding(12.dp)
            ) {
                Text(
                    text = active.desc,
                    color = palette.textPrimary,
                    fontSize = 12.sp
                )
            }

            if (!statusText.isNullOrBlank()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .neumorphicWell(
                            cornerRadius = 14.dp,
                            borderOverride = palette.success.copy(alpha = 0.5f)
                        )
                        .padding(12.dp)
                ) {
                    Text(
                        text = statusText,
                        color = palette.success,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.SemiBold
                    )
                }
            }

            GradientActionButton(
                text = if (isBusy) "جاري التحويل والضغط..." else "اختيار صورة أو عدة صور",
                icon = Icons.Rounded.PhotoLibrary,
                isLoading = isBusy,
                enabled = !isBusy,
                onClick = { onPickAndProcess(selectedId) }
            )

            Spacer(Modifier.height(8.dp))
        }
    }
}
