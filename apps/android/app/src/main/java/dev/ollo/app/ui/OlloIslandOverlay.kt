package dev.ollo.app.ui

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.DateRange
import androidx.compose.material.icons.filled.Notifications
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.R
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.media.OlloNotificationListenerService
import dev.ollo.app.overlay.minimumOverlayTouchHeightDp
import dev.ollo.app.storage.OlloRuntime
import java.util.Locale
import kotlinx.coroutines.launch
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSlotKind

internal val olloColors = darkColorScheme(
    primary = Color(Colors.ACCENT_EMERALD),
    onPrimary = Color(Colors.BG_OBSIDIAN),
    secondaryContainer = Color(Colors.BG_ELEVATED),
    onSecondaryContainer = Color(Colors.TEXT_PRIMARY),
    surface = Color(Colors.BG_OBSIDIAN),
    onSurface = Color(Colors.TEXT_PRIMARY),
    onSurfaceVariant = Color(Colors.TEXT_SECONDARY),
    outline = Color(Colors.TEXT_MUTED),
    error = Color(Colors.ACCENT_CRIMSON),
)

@Composable
internal fun OlloIslandHost(
    runtime: OlloRuntime,
    state: MutableState<OlloIslandUiState>,
    modifier: Modifier = Modifier,
    onCaptureClipboard: (() -> Unit)? = null,
) {
    val bridge = runtime.bridge
    val source by OlloNotificationListenerService.connected.collectAsState()
    LaunchedEffect(bridge, source) {
        val session = source
        if (session == null) {
            bridge.updateCall(SystemClock.uptimeMillis(), null)
            runtime.publish(bridge.updateMedia(SystemClock.uptimeMillis(), null))
        } else {
            launch {
                snapshotFlow { state.value.config.let { it.mediaLyrics to it.audioVisualizer } }
                    .collect { (lyrics, visualizer) -> session.setPresentationFeatures(lyrics, visualizer) }
            }
            launch { session.media.collect { runtime.publish(bridge.updateMedia(SystemClock.uptimeMillis(), it)) } }
            launch { session.call.collect { runtime.publish(bridge.updateCall(SystemClock.uptimeMillis(), it)) } }
        }
    }
    val uiState = state.value.copy(notificationAccessGranted = source != null)
    val labels = remember(bridge, uiState.localeTag) { mutableMapOf<String, String>() }
    OlloIslandOverlay(
        uiState = uiState,
        localize = { key -> labels.getOrPut(key) { bridge.localize(key) } },
        runtime = runtime,
        onToggleExpand = { runtime.publish(bridge.toggleExpanded()) },
        onSelectTab = { runtime.publish(bridge.selectTab(it)) },
        onCaptureClipboard = onCaptureClipboard,
        onCommand = { command ->
            runtime.publish(bridge.requestMediaCommand(command))
            bridge.takeMediaCommands().forEach { source?.execute(it) }
        },
        onMute = {
            val call = state.value.call
            if (call != null && source?.mute?.invoke(!call.muted) == true && state.value.call?.muted == call.muted) {
                runtime.publish(bridge.toggleCallMute())
            }
        },
        modifier = modifier,
    )
}

@Composable
internal fun OlloIslandOverlay(
    uiState: OlloIslandUiState,
    localize: (String) -> String,
    runtime: OlloRuntime,
    onToggleExpand: () -> Unit,
    onSelectTab: (FfiActiveTab) -> Unit,
    onCaptureClipboard: (() -> Unit)?,
    onCommand: (FfiMediaCommand) -> Unit,
    onMute: () -> Unit,
    modifier: Modifier = Modifier,
) {
    if (uiState.shellMode == FfiShellMode.HIDDEN) return
    val shape = RoundedCornerShape(uiState.cornerRadiusDp.dp)
    val appName = localize("ollo-app-name")
    val collapsed = uiState.shellMode == FfiShellMode.COLLAPSED
    val status = if (collapsed && uiState.config.mascotCompanion) localize(uiState.mascot.mood.labelKey)
        else uiState.summaryText
    val interaction = if (uiState.isExpanded || uiState.shellMode == FfiShellMode.DRAG_TARGET) Modifier
        else Modifier.clickable(
            role = Role.Button,
            onClickLabel = localize("ollo-action-expand"),
            onClick = onToggleExpand,
        ).then(if (collapsed) Modifier.semantics {
            contentDescription = appName
            if (status.isNotBlank()) stateDescription = status
        } else Modifier)
    Box(modifier.fillMaxWidth(), contentAlignment = Alignment.TopCenter) {
        Box(
            Modifier
                .width(uiState.widthDp.dp)
                .height(uiState.minimumOverlayTouchHeightDp.dp)
                .then(interaction),
            contentAlignment = Alignment.TopCenter,
        ) {
            Box(
                Modifier.fillMaxWidth().height(uiState.touchHeightDp.dp)
                    .clip(shape).background(Color(Colors.BG_OBSIDIAN))
                    .border(androidx.compose.ui.unit.Dp.Hairline, Color(Colors.BORDER_SUBTLE), shape),
                contentAlignment = Alignment.Center,
            ) {
                val content = Modifier.fillMaxSize().graphicsLayer { alpha = uiState.contentOpacity }
                when {
                    uiState.isExpanded -> IslandExpandedContent(
                        uiState, localize, runtime, onToggleExpand, onSelectTab, onCaptureClipboard, onCommand, onMute, content,
                    )
                    collapsed -> CollapsedContent(uiState, appName, content)
                    uiState.shellMode == FfiShellMode.PEEK -> IslandPeekContent(uiState, localize, content)
                    uiState.shellMode == FfiShellMode.DRAG_TARGET -> Text(
                        if (runtime.sharingIn.value) olloAndroidString(uiState.localeTag, R.string.shelf_importing)
                        else uiState.summaryText.ifBlank { localize("ollo-shelf-drop-hint") },
                        Modifier.padding(horizontal = Spacing.MD_DP.dp),
                        color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.TITLE_SP.sp,
                        maxLines = 2, overflow = TextOverflow.Ellipsis,
                    )
                    uiState.slotKind == FfiSlotKind.CRITICAL_CALL && uiState.call != null ->
                        IslandCallContent(uiState.call, localize, onMute, content)
                    uiState.slotKind == FfiSlotKind.MEDIA_LIVE && uiState.media != null ->
                        CompactMedia(uiState.media, content, uiState.config.audioVisualizer)
                    else -> CompactContent(uiState, content)
                }
            }
        }
    }
}

@Composable
private fun CollapsedContent(state: OlloIslandUiState, appName: String, modifier: Modifier) {
    Box(modifier.padding(horizontal = Spacing.MD_DP.dp), contentAlignment = Alignment.Center) {
        if (state.config.mascotCompanion) {
            OlloMascotCanvas(state.mascot, Spacing.LG_DP.dp, Modifier.fillMaxSize(), state.media?.spectrumBands)
        } else {
            Text(
                appName, Modifier.clearAndSetSemantics { }, color = Color(Colors.TEXT_PRIMARY),
                fontSize = Typography.BODY_SP.sp, fontWeight = FontWeight.SemiBold, maxLines = 1,
            )
        }
        Box(Modifier.align(Alignment.CenterEnd).size(Spacing.XS_DP.dp).background(Color(Colors.ACCENT_EMERALD), CircleShape))
    }
}

@Composable
private fun CompactContent(state: OlloIslandUiState, modifier: Modifier) {
    Row(
        modifier.padding(horizontal = Spacing.MD_DP.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp),
    ) {
        val icon = when (state.slotKind) {
            FfiSlotKind.FOCUS_TIMER -> Icons.Filled.DateRange
            else -> Icons.Filled.Notifications
        }
        Icon(icon, null, Modifier.size(Spacing.LG_DP.dp), tint = Color(Colors.ACCENT_EMERALD))
        Text(
            state.summaryText, Modifier.weight(1f), color = Color(Colors.TEXT_PRIMARY),
            fontSize = Typography.BODY_SP.sp, maxLines = 1, overflow = TextOverflow.Ellipsis,
        )
        when (state.slotKind) {
            FfiSlotKind.FOCUS_TIMER -> if (state.pomodoroRemainingSecs > 0u) {
                Text(
                    state.focusTime(), color = Color(Colors.ACCENT_EMERALD), fontSize = Typography.CAPTION_SP.sp,
                    modifier = Modifier.background(Color(Colors.BG_ELEVATED), CircleShape)
                        .padding(horizontal = Spacing.SM_DP.dp, vertical = Spacing.XS_DP.dp),
                )
            }
            else -> Unit
        }
    }
}

internal fun OlloIslandUiState.focusTime(): String =
    String.format(
        Locale.forLanguageTag(localeTag),
        "%d:%02d",
        (pomodoroRemainingSecs / 60u).toInt(),
        (pomodoroRemainingSecs % 60u).toInt(),
    )
