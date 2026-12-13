package dev.ollo.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.R
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.storage.OlloRuntime
import dev.ollo.app.storage.formatBytesCompact

@Composable
internal fun IslandShelfContent(
    state: OlloIslandUiState,
    localize: (String) -> String,
    runtime: OlloRuntime,
) {
    if (runtime.storageError.value) {
        Text(olloAndroidString(state.localeTag, R.string.storage_error), color = Color(Colors.ACCENT_CRIMSON))
    }
    if (state.shelfItems.isEmpty()) {
        Text(
            olloAndroidString(state.localeTag, R.string.shelf_share_hint), color = Color(Colors.TEXT_SECONDARY),
            fontSize = Typography.BODY_SP.sp,
        )
        return
    }
    for (entry in state.shelfItems) key(entry.id) {
        Row(
            Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Text(
                    entry.displayName, color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.BODY_SP.sp,
                    maxLines = 2, overflow = TextOverflow.Ellipsis,
                )
                Text(
                    formatBytesCompact(entry.sizeBytes.toLong()), color = Color(Colors.TEXT_SECONDARY),
                    fontSize = Typography.CAPTION_SP.sp,
                )
            }
            IslandAction(localize("ollo-shelf-share"), description = entry.displayName) {
                runtime.shareShelfItem(entry.id)
            }
            IslandAction(localize("ollo-shelf-remove"), description = entry.displayName) {
                runtime.mutate { removeShelfItem(entry.id) }
            }
        }
    }
    IslandAction(localize("ollo-shelf-clear")) { runtime.mutate { clearShelf() } }
}
