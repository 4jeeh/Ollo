package dev.ollo.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.KeyboardArrowUp
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.storage.OlloRuntime
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiSlotKind

@Composable
internal fun IslandExpandedContent(
    state: OlloIslandUiState,
    localize: (String) -> String,
    runtime: OlloRuntime,
    onCollapse: () -> Unit,
    onSelectTab: (FfiActiveTab) -> Unit,
    onCaptureClipboard: (() -> Unit)?,
    onPetMascot: () -> Unit,
    onCommand: (FfiMediaCommand) -> Unit,
    onMute: () -> Unit,
    modifier: Modifier,
) {
    val collapse = localize("ollo-action-collapse")
    val withCall = state.call != null
    val scroll = key(state.activeTab) { rememberScrollState() }
    Column(
        modifier.verticalScroll(scroll).padding(
            horizontal = Spacing.MD_DP.dp,
            vertical = if (withCall) Spacing.XS_DP.dp else Spacing.MD_DP.dp,
        ),
        verticalArrangement = if (withCall) Arrangement.Top else Arrangement.spacedBy(Spacing.XS_DP.dp),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            IslandTabs(state, localize, onSelectTab, Modifier.weight(1f))
            Box(
                Modifier.size(Geometry.MIN_TOUCH_TARGET_DP.dp)
                    .clip(CircleShape)
                    .clickable(role = Role.Button, onClick = onCollapse),
                contentAlignment = Alignment.Center,
            ) {
                Icon(Icons.Filled.KeyboardArrowUp, collapse, tint = Color(Colors.TEXT_PRIMARY))
            }
        }
        state.call?.let { IslandCallContent(it, localize, onMute, Modifier.fillMaxWidth()) }
        when (state.activeTab) {
            FfiActiveTab.MEDIA -> IslandMediaContent(state, localize, onCommand)
            FfiActiveTab.SHELF -> IslandShelfContent(state, localize, runtime)
            FfiActiveTab.FOCUS -> IslandFocusContent(state, localize, runtime, onCaptureClipboard)
            else -> ExpandedTabPanel(state, localize, onPetMascot)
        }
    }
}

@Composable
private fun IslandTabs(
    state: OlloIslandUiState,
    localize: (String) -> String,
    onSelectTab: (FfiActiveTab) -> Unit,
    modifier: Modifier,
) {
    Row(
        modifier.horizontalScroll(rememberScrollState()).selectableGroup(),
        horizontalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp),
    ) {
        for (tab in FfiActiveTab.entries) {
            val selected = tab == state.activeTab
            val outline = if (selected) Modifier.border(Dp.Hairline, Color(Colors.BORDER_FOCUS), CircleShape)
                else Modifier
            Box(
                Modifier.heightIn(min = Geometry.MIN_TOUCH_TARGET_DP.dp)
                    .clip(CircleShape)
                    .selectable(selected, role = Role.Tab, onClick = { onSelectTab(tab) })
                    .then(outline)
                    .padding(horizontal = Spacing.MD_DP.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    localize(tab.labelKey),
                    color = Color(if (selected) Colors.TEXT_PRIMARY else Colors.TEXT_SECONDARY),
                    fontSize = Typography.CAPTION_SP.sp,
                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                    maxLines = 1,
                )
            }
        }
    }
}

@Composable
private fun ExpandedTabPanel(
    state: OlloIslandUiState,
    localize: (String) -> String,
    onPetMascot: () -> Unit,
) {
    val label = when (state.activeTab) {
        FfiActiveTab.MEDIA, FfiActiveTab.SHELF, FfiActiveTab.FOCUS -> return
        FfiActiveTab.ALERTS -> when (state.slotKind) {
            FfiSlotKind.CRITICAL_CALL, FfiSlotKind.PRIVACY_ALERT, FfiSlotKind.SMART_NOTIFICATION -> state.summaryText
            else -> localize("ollo-alerts-empty")
        }
        FfiActiveTab.COMPANION -> state.mascot.speechText ?: localize("ollo-mascot-greeting")
    }
    Row(
        Modifier.fillMaxWidth()
            .background(Color(Colors.BG_ELEVATED), RoundedCornerShape(Geometry.PILL_CORNER_RADIUS_DP.dp))
            .padding(Spacing.SM_DP.dp),
        horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (state.activeTab == FfiActiveTab.COMPANION && state.config.mascotCompanion) MascotOrb(state.mascot)
        Text(
            label, Modifier.weight(1f), color = Color(Colors.TEXT_PRIMARY),
            fontSize = Typography.BODY_SP.sp,
        )
        if (state.activeTab == FfiActiveTab.COMPANION && state.config.mascotCompanion) {
            IslandAction(localize("ollo-action-pet-mascot"), onClick = onPetMascot)
        }
    }
}

@Composable
internal fun IslandAction(label: String, description: String? = null, onClick: () -> Unit) {
    Box(
        Modifier.sizeIn(minWidth = Geometry.MIN_TOUCH_TARGET_DP.dp, minHeight = Geometry.MIN_TOUCH_TARGET_DP.dp)
            .clip(CircleShape)
            .background(Color(Colors.ACCENT_EMERALD))
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { if (description != null) stateDescription = description }
            .padding(horizontal = Spacing.MD_DP.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, color = Color(Colors.BG_OBSIDIAN), fontSize = Typography.CAPTION_SP.sp, fontWeight = FontWeight.SemiBold)
    }
}

private val FfiActiveTab.labelKey: String
    get() = when (this) {
        FfiActiveTab.MEDIA -> "ollo-tab-media"
        FfiActiveTab.SHELF -> "ollo-tab-shelf"
        FfiActiveTab.FOCUS -> "ollo-tab-focus"
        FfiActiveTab.ALERTS -> "ollo-tab-alerts"
        FfiActiveTab.COMPANION -> "ollo-tab-mascot"
    }
