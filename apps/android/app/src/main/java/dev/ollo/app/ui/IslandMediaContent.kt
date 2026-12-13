package dev.ollo.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.progressSemantics
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.media.notificationSettingsIntent
import java.util.Locale
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaState

internal fun clock(seconds: ULong): String =
    String.format(Locale.ROOT, "%02d:%02d", (seconds / 60u).toLong(), (seconds % 60u).toInt())

@Composable
internal fun CompactMedia(media: FfiMediaState, modifier: Modifier, showVisualizer: Boolean) {
    Row(
        modifier.padding(horizontal = Spacing.LG_DP.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp),
    ) {
        Text(
            media.lyricLine ?: media.title.ifBlank { media.sourceApp }, Modifier.weight(1f),
            color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.BODY_SP.sp,
            maxLines = 1, overflow = TextOverflow.Ellipsis,
        )
        if (showVisualizer) Row(
            horizontalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            for (band in media.spectrumBands) {
                Box(
                    Modifier.width(Spacing.XS_DP.dp).height((Spacing.XS_DP + Spacing.LG_DP * band).dp)
                        .background(Color(if (media.isPlaying) Colors.ACCENT_EMERALD else Colors.TEXT_SECONDARY), CircleShape),
                )
            }
        }
    }
}

@Composable
internal fun IslandMediaContent(
    state: OlloIslandUiState,
    localize: (String) -> String,
    onCommand: (FfiMediaCommand) -> Unit,
) {
    val media = state.media
    if (!state.notificationAccessGranted || media == null) {
        val context = LocalContext.current
        val key = if (state.notificationAccessGranted) "ollo-media-empty" else "ollo-media-permission-required"
        Text(localize(key), color = Color(Colors.TEXT_SECONDARY), fontSize = Typography.BODY_SP.sp)
        if (!state.notificationAccessGranted) {
            IslandAction(localize("ollo-action-open-settings")) {
                runCatching { context.startActivity(notificationSettingsIntent()) }
            }
        }
        return
    }
    Row(horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(
            media.title.ifBlank { media.sourceApp }, Modifier.weight(1f), color = Color(Colors.TEXT_PRIMARY),
            fontSize = Typography.TITLE_SP.sp, fontWeight = FontWeight.SemiBold,
            maxLines = 1, overflow = TextOverflow.Ellipsis,
        )
        if (media.artist.isNotBlank()) Text(
            media.artist, Modifier.weight(1f, fill = false), color = Color(Colors.TEXT_SECONDARY),
            fontSize = Typography.BODY_SP.sp, maxLines = 1, overflow = TextOverflow.Ellipsis,
        )
    }
    if (state.config.mediaLyrics) {
        Text(
            media.lyricLine ?: localize("ollo-lyrics-empty"),
            color = Color(if (media.lyricLine != null) Colors.ACCENT_EMERALD else Colors.TEXT_SECONDARY),
            fontSize = Typography.BODY_SP.sp, maxLines = 1, overflow = TextOverflow.Ellipsis,
        )
    }
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp)) {
        val progress = (media.positionMs.toFloat() / media.durationMs.coerceAtLeast(1u).toFloat()).coerceIn(0f, 1f)
        Box(
            Modifier.weight(1f).height(Spacing.XS_DP.dp).progressSemantics(progress)
                .background(Color(Colors.BORDER_SUBTLE), CircleShape),
        ) {
            Box(Modifier.fillMaxWidth(progress).height(Spacing.XS_DP.dp).background(Color(Colors.ACCENT_EMERALD), CircleShape))
        }
        Text(
            "${clock(media.positionMs / 1000u)} / ${clock(media.durationMs / 1000u)}",
            color = Color(Colors.TEXT_SECONDARY), fontSize = Typography.CAPTION_SP.sp,
        )
    }
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
        TransportButton(localize("ollo-media-prev")) { onCommand(FfiMediaCommand.PREVIOUS) }
        IslandAction(localize(if (media.isPlaying) "ollo-media-pause" else "ollo-media-play")) {
            onCommand(FfiMediaCommand.PLAY_PAUSE)
        }
        TransportButton(localize("ollo-media-next")) { onCommand(FfiMediaCommand.NEXT) }
    }
}

@Composable
private fun TransportButton(label: String, onClick: () -> Unit) {
    Box(
        Modifier.sizeIn(minWidth = Geometry.MIN_TOUCH_TARGET_DP.dp, minHeight = Geometry.MIN_TOUCH_TARGET_DP.dp)
            .clip(CircleShape).clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label }
            .padding(horizontal = Spacing.SM_DP.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, Modifier.clearAndSetSemantics { }, color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.BODY_SP.sp)
    }
}
