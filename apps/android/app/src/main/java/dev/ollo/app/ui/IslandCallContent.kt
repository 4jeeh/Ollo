package dev.ollo.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Phone
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import uniffi.ollo_ffi.FfiCallState

@Composable
internal fun IslandCallContent(
    call: FfiCallState,
    localize: (String) -> String,
    onMute: () -> Unit,
    modifier: Modifier,
) {
    val status = localize(if (call.muted) "ollo-call-muted" else "ollo-call-active")
    val accent = Color(if (call.muted) Colors.ACCENT_AMBER else Colors.ACCENT_EMERALD)
    Row(
        modifier.padding(horizontal = Spacing.SM_DP.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp),
    ) {
        Icon(Icons.Filled.Phone, status, Modifier.size(Spacing.LG_DP.dp), tint = accent)
        Text(
            call.caller.ifBlank { status }, Modifier.weight(1f), color = Color(Colors.TEXT_PRIMARY),
            fontSize = Typography.BODY_SP.sp, maxLines = 1, overflow = TextOverflow.Ellipsis,
        )
        Text(clock(call.elapsedSecs.toULong()), color = accent, fontSize = Typography.BODY_SP.sp)
        IslandAction(localize(if (call.muted) "ollo-call-unmute" else "ollo-call-mute"), status, onClick = onMute)
    }
}
