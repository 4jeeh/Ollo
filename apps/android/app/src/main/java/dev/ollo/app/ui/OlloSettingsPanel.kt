package dev.ollo.app.ui

import android.content.res.Configuration
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.R
import dev.ollo.app.bridge.tag
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.storage.OlloRuntime
import java.util.Locale
import uniffi.ollo_ffi.FfiFeatureFlag
import uniffi.ollo_ffi.FfiMascotTintMode
import uniffi.ollo_ffi.FfiPlacement

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun OlloSettingsPanel(
    runtime: OlloRuntime,
    micGranted: Boolean,
    onRequestMic: () -> Unit,
    onCaptureClipboard: () -> Unit,
) {
    val (config, notesText, clipboard) = remember(runtime) {
        derivedStateOf { runtime.state.value.run { Triple(config, notesText, clipboard) } }
    }.value
    val localeTag = config.locale.tag
    val labels = remember(runtime, localeTag) { mutableMapOf<String, String>() }
    fun label(key: String): String = labels.getOrPut(key) { runtime.bridge.localize(key) }
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.LG_DP.dp)) {
        Text(
            label("ollo-settings-title"), Modifier.semantics { heading() },
            color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.HEADLINE_SP.sp,
            fontWeight = FontWeight.SemiBold,
        )
        SettingSection(label("ollo-settings-locale")) {
            FlowRow(Modifier.selectableGroup(), horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp)) {
                for ((tag, name) in listOf("en-US" to "English", "id-ID" to "Bahasa Indonesia")) {
                    SettingOption(
                        name,
                        selected = localeTag == tag,
                        onClick = { runtime.mutate { setLocale(tag) } },
                    )
                }
            }
        }
        SettingSection(label("ollo-settings-placement")) {
            FlowRow(Modifier.selectableGroup(), horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp)) {
                for ((placement, suffix) in placements) {
                    SettingOption(
                        label("ollo-settings-placement-$suffix"),
                        selected = config.placement == placement,
                        onClick = { runtime.setPlacement(placement) },
                    )
                }
            }
            SettingSwitch(label("ollo-settings-autoshrink"), config.autoShrinkFullscreen) { checked ->
                runtime.mutate { setAutoShrinkFullscreen(checked) }
            }
        }
        SettingSection(label("ollo-settings-mascot-tint")) {
            FlowRow(Modifier.selectableGroup(), horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp)) {
                for (mode in FfiMascotTintMode.entries) {
                    val key = when (mode) {
                        FfiMascotTintMode.ORGANIC_MOOD -> "ollo-settings-mascot-tint-organic"
                        FfiMascotTintMode.MONOCHROME -> "ollo-settings-mascot-tint-mono"
                    }
                    SettingOption(label(key), config.mascotTintMode == mode) {
                        runtime.mutate { setMascotTintMode(mode) }
                    }
                }
            }
        }
        HorizontalDivider(color = Color(Colors.BORDER_SUBTLE))
        SettingSection(label("ollo-settings-features")) {
            for (flag in FfiFeatureFlag.entries) {
                val (flagLabel, checked) = when (flag) {
                    FfiFeatureFlag.MEDIA_LYRICS -> label("ollo-settings-feature-media") to config.mediaLyrics
                    FfiFeatureFlag.AUDIO_VISUALIZER -> label("ollo-settings-feature-visualizer") to config.audioVisualizer
                    FfiFeatureFlag.TRANSIENT_HUDS -> label("ollo-settings-feature-hud") to config.transientHuds
                    FfiFeatureFlag.SMART_NOTIFICATIONS ->
                        label("ollo-settings-feature-notifications") to config.smartNotifications
                    FfiFeatureFlag.FILE_SHELF -> label("ollo-settings-feature-shelf") to config.fileShelf
                    FfiFeatureFlag.POMODORO -> label("ollo-settings-feature-pomodoro") to config.pomodoro
                    FfiFeatureFlag.MASCOT_COMPANION -> label("ollo-settings-feature-mascot") to config.mascotCompanion
                    FfiFeatureFlag.PRIVACY_REDACTION -> label("ollo-settings-feature-privacy-redaction") to config.privacyRedaction
                }
                SettingSwitch(flagLabel, checked) { enabled -> runtime.setFeatureFlag(flag, enabled) }
                if (flag == FfiFeatureFlag.AUDIO_VISUALIZER) {
                    if (micGranted) {
                        Text(
                            olloAndroidString(localeTag, R.string.mic_permission_granted),
                            color = Color(Colors.TEXT_SECONDARY), fontSize = Typography.BODY_SP.sp,
                        )
                    } else {
                        TextButton(onClick = onRequestMic) { Text(label("ollo-action-mic-permission")) }
                    }
                }
            }
        }
        HorizontalDivider(color = Color(Colors.BORDER_SUBTLE))
        OutlinedTextField(
            value = notesText,
            onValueChange = { text -> runtime.mutate { updateNotes(text) } },
            modifier = Modifier.fillMaxWidth(),
            label = { Text(label("ollo-notes-title")) },
            placeholder = { Text(label("ollo-notes-empty")) },
            minLines = 3,
            maxLines = 6,
        )
        Column(verticalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp)) {
            ClipboardHistory(localeTag, clipboard, ::label, runtime, onCaptureClipboard)
        }
    }
}

@Composable
private fun SettingSection(title: String, content: @Composable () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp)) {
        Text(
            title, Modifier.semantics { heading() },
            color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.TITLE_SP.sp, fontWeight = FontWeight.SemiBold,
        )
        content()
    }
}

@Composable
private fun SettingSwitch(label: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = Geometry.MIN_TOUCH_TARGET_DP.dp)
            .toggleable(value = checked, role = Role.Switch, onValueChange = onChange)
            .semantics { contentDescription = label },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Spacing.MD_DP.dp),
    ) {
        Text(
            label, Modifier.weight(1f).clearAndSetSemantics { }, color = Color(Colors.TEXT_PRIMARY),
            fontSize = Typography.BODY_SP.sp,
        )
        Switch(checked = checked, onCheckedChange = null)
    }
}

@Composable
private fun SettingOption(label: String, selected: Boolean, onClick: () -> Unit) {
    FilterChip(
        selected = selected,
        onClick = onClick,
        modifier = Modifier.sizeIn(minWidth = Geometry.MIN_TOUCH_TARGET_DP.dp, minHeight = Geometry.MIN_TOUCH_TARGET_DP.dp)
            .semantics {
                role = Role.RadioButton
                contentDescription = label
            },
        label = { Text(label, Modifier.clearAndSetSemantics { }) },
    )
}

@Composable
internal fun olloAndroidString(localeTag: String, @StringRes id: Int, vararg args: Any): String {
    val context = LocalContext.current
    val configuration = LocalConfiguration.current
    val resources = remember(context, configuration, localeTag) {
        context.createConfigurationContext(Configuration(configuration).apply {
            setLocale(Locale.forLanguageTag(localeTag))
        }).resources
    }
    return if (args.isEmpty()) resources.getString(id) else resources.getString(id, *args)
}

private val placements = listOf(
    FfiPlacement.NOTCH_ATTACHED to "notch",
    FfiPlacement.FLOATING_CAPSULE to "floating",
    FfiPlacement.NOTCH_SPLIT to "split",
)
