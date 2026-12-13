package dev.ollo.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.R
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.storage.OlloRuntime
import uniffi.ollo_ffi.FfiClipboardEntry

@Composable
internal fun IslandFocusContent(
    state: OlloIslandUiState,
    localize: (String) -> String,
    runtime: OlloRuntime,
    onCaptureClipboard: (() -> Unit)?,
) {
    if (state.config.pomodoro) {
        Row(
            Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp),
        ) {
            Text(
                state.focusTime(), Modifier.weight(1f), color = Color(Colors.ACCENT_EMERALD),
                fontSize = Typography.HEADLINE_SP.sp, fontWeight = FontWeight.SemiBold,
            )
            val action = if (state.pomodoroRunning) "ollo-action-focus-pause" else "ollo-action-focus-start"
            IslandAction(localize(action)) { runtime.publish(runtime.bridge.togglePomodoro()) }
            IslandAction(localize("ollo-action-focus-reset")) { runtime.publish(runtime.bridge.resetPomodoro()) }
        }
    }
    FocusHeading(localize("ollo-notes-title"))
    val preview = state.notesText.lineSequence().firstOrNull { it.isNotBlank() }
    Text(
        preview ?: localize("ollo-notes-empty"), color = Color(Colors.TEXT_SECONDARY),
        fontSize = Typography.BODY_SP.sp, maxLines = 2, overflow = TextOverflow.Ellipsis,
    )
    ClipboardHistory(state.localeTag, state.clipboard, localize, runtime, onCaptureClipboard)
}

@Composable
internal fun ClipboardHistory(
    localeTag: String,
    entries: List<FfiClipboardEntry>,
    localize: (String) -> String,
    runtime: OlloRuntime,
    onCaptureClipboard: (() -> Unit)?,
) {
    FocusHeading(localize("ollo-clipboard-title"))
    if (entries.isEmpty()) {
        Text(
            localize("ollo-clipboard-empty"), color = Color(Colors.TEXT_SECONDARY),
            fontSize = Typography.BODY_SP.sp,
        )
    }
    for (entry in entries.take(3)) key(entry.id) {
        Row(
            Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp),
        ) {
            Text(
                if (entry.redacted) localize("ollo-clipboard-redacted") else entry.preview,
                Modifier.weight(1f), color = Color(Colors.TEXT_SECONDARY),
                fontSize = Typography.BODY_SP.sp, maxLines = 2, overflow = TextOverflow.Ellipsis,
            )
            if (!entry.redacted) {
                IslandAction(localize("ollo-clipboard-copy"), description = entry.preview) {
                    runtime.copyClipboardEntry(entry.id)
                }
            }
        }
    }
    Row(horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp)) {
        if (onCaptureClipboard != null) {
            IslandAction(olloAndroidString(localeTag, R.string.clipboard_capture), onClick = onCaptureClipboard)
        }
        if (entries.isNotEmpty()) {
            IslandAction(localize("ollo-clipboard-clear")) { runtime.publish(runtime.bridge.clearClipboard()) }
        }
    }
}

@Composable
private fun FocusHeading(text: String) {
    Text(
        text, color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.TITLE_SP.sp,
        fontWeight = FontWeight.SemiBold,
    )
}
