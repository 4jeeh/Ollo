package dev.ollo.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.progressSemantics
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.watchers.CRITICAL_BATTERY_PERCENT
import dev.ollo.app.watchers.LOW_BATTERY_PERCENT
import uniffi.ollo_ffi.FfiSlotKind

@Composable
internal fun IslandPeekContent(state: OlloIslandUiState, localize: (String) -> String, modifier: Modifier) {
    val privacy = state.slotKind == FfiSlotKind.PRIVACY_ALERT
    val percent = state.hudPercent?.toInt()?.coerceIn(0, 100)
    val accent = when {
        privacy && state.privacyCamActive -> Colors.ACCENT_CRIMSON
        privacy || state.activeSlotKey == "hud:brightness" -> Colors.ACCENT_AMBER
        state.activeSlotKey == "hud:battery" && percent != null && percent <= CRITICAL_BATTERY_PERCENT ->
            Colors.ACCENT_CRIMSON
        state.activeSlotKey == "hud:battery" && percent != null && percent <= LOW_BATTERY_PERCENT ->
            Colors.ACCENT_AMBER
        else -> Colors.ACCENT_EMERALD
    }

    Column(
        modifier.padding(horizontal = Spacing.MD_DP.dp),
        verticalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp, Alignment.CenterVertically),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp),
        ) {
            if (privacy) {
                Icon(Icons.Filled.Lock, null, Modifier.size(Spacing.LG_DP.dp), Color(accent))
            } else {
                HudIcon(state.activeSlotKey, Color(accent))
            }
            Text(
                state.summaryText,
                Modifier.weight(1f),
                color = Color(Colors.TEXT_PRIMARY),
                fontSize = Typography.BODY_SP.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (privacy && state.privacyMicActive) {
                PrivacyPill("Mic", localize("ollo-hud-mic-active"), Color(Colors.ACCENT_AMBER))
            }
            if (privacy && state.privacyCamActive) {
                PrivacyPill("Cam", localize("ollo-hud-cam-active"), Color(Colors.ACCENT_CRIMSON))
            }
        }
        if (!privacy && percent != null) {
            val progress = percent / 100f
            Box(
                Modifier.fillMaxWidth().height(Spacing.XS_DP.dp).progressSemantics(progress)
                    .background(Color(Colors.BG_ELEVATED), CircleShape),
            ) {
                Box(
                    Modifier.fillMaxWidth(progress).height(Spacing.XS_DP.dp)
                        .background(Color(accent), CircleShape),
                )
            }
        }
    }
}

@Composable
private fun PrivacyPill(label: String, description: String, accent: Color) {
    Text(
        label,
        Modifier.background(Color(Colors.BG_ELEVATED), CircleShape)
            .border(Dp.Hairline, accent, CircleShape)
            .padding(horizontal = Spacing.SM_DP.dp, vertical = Spacing.XS_DP.dp)
            .clearAndSetSemantics { contentDescription = description },
        color = accent,
        fontSize = Typography.CAPTION_SP.sp,
        maxLines = 1,
    )
}

@Composable
private fun HudIcon(key: String?, accent: Color) {
    Canvas(Modifier.size(Spacing.LG_DP.dp)) {
        val unit = size.width / 16f
        val outline = Stroke(width = unit, cap = StrokeCap.Round)
        when (key) {
            "hud:battery" -> {
                drawRect(accent, Offset(1f, 4f) * unit, Size(12f * unit, 8f * unit), style = outline)
                drawLine(accent, Offset(15f, 7f) * unit, Offset(15f, 9f) * unit, unit, StrokeCap.Round)
                drawRect(accent, Offset(3f, 6f) * unit, Size(5f * unit, 4f * unit))
            }
            "hud:brightness" -> {
                drawCircle(accent, radius = 3f * unit, style = outline)
                for (direction in listOf(Offset(1f, 0f), Offset(0f, 1f), Offset(-1f, 0f), Offset(0f, -1f))) {
                    drawLine(accent, center + direction * (5f * unit), center + direction * (7f * unit), unit)
                }
            }
            else -> {
                val speaker = Path().apply {
                    moveTo(unit, 6f * unit)
                    lineTo(4f * unit, 6f * unit)
                    lineTo(8f * unit, 2f * unit)
                    lineTo(8f * unit, 14f * unit)
                    lineTo(4f * unit, 10f * unit)
                    lineTo(unit, 10f * unit)
                    close()
                }
                drawPath(speaker, accent)
                drawArc(accent, -55f, 110f, false, Offset(4f, 2f) * unit, Size(11f * unit, 12f * unit), style = outline)
            }
        }
    }
}
