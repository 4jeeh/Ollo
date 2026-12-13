package dev.ollo.app.ui

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.R
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.generated.OlloDesignTokens.MascotBounds
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.generated.OlloDesignTokens.Typography
import dev.ollo.app.storage.OlloRuntime
import kotlin.math.abs
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiPetIntensity

internal val FfiMascotMood.labelKey: String
    get() = when (this) {
        FfiMascotMood.CALM -> "ollo-mascot-mood-calm"
        FfiMascotMood.CURIOUS -> "ollo-mascot-mood-curious"
        FfiMascotMood.FOCUSED -> "ollo-mascot-mood-focused"
        FfiMascotMood.SLEEPY -> "ollo-mascot-mood-sleepy"
        FfiMascotMood.PLAYFUL -> "ollo-mascot-mood-playful"
        FfiMascotMood.ALERT -> "ollo-mascot-mood-alert"
        FfiMascotMood.PROUD -> "ollo-mascot-mood-proud"
    }

internal enum class CompanionChip(val suffix: String, private val prompt: String? = null) {
    FOCUS("focus", "focus"),
    SHELF("shelf", "shelf"),
    STATUS("status", "status"),
    ASK("ask"),
    ;

    fun dispatch(bridge: OlloCoreBridge, nowMs: Long): OlloIslandUiState =
        if (prompt == null) bridge.toggleAssistantInput(true) else bridge.queryAssistant(prompt, nowMs)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun IslandCompanionContent(
    state: OlloIslandUiState,
    localize: (String) -> String,
    runtime: OlloRuntime,
) {
    val mood = localize(state.mascot.mood.labelKey)
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val targetWidth = (Geometry.COLLAPSED_WIDTH_DP + Spacing.XL_DP).dp
        val expandedContentWidth = Geometry.EXPANDED_WIDTH_DP - 2 * Spacing.MD_DP
        val stageWidth = minOf(targetWidth, maxWidth * (targetWidth.value / expandedContentWidth))
        Row(horizontalArrangement = Arrangement.spacedBy(Spacing.SM_DP.dp)) {
            if (state.config.mascotCompanion) {
                CompanionStage(state, mood, localize, runtime, Modifier.width(stageWidth))
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp)) {
                Text(
                    mood, color = Color(Colors.TEXT_SECONDARY), fontSize = Typography.CAPTION_SP.sp,
                    fontWeight = FontWeight.SemiBold,
                )
                val reply = state.assistantReply
                Text(
                    reply?.summary ?: state.mascot.speechText ?: localize("ollo-mascot-greeting"),
                    modifier = Modifier.semantics { if (reply != null) liveRegion = LiveRegionMode.Polite },
                    color = Color(Colors.TEXT_PRIMARY), fontSize = Typography.BODY_SP.sp,
                )
                if (state.assistantInputOpen) {
                    AssistantInput(state.localeTag, localize, runtime)
                } else {
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp),
                        maxItemsInEachRow = 2,
                    ) {
                        for (chip in CompanionChip.entries) {
                            IslandAction(localize("ollo-assistant-chip-${chip.suffix}"), secondary = true) {
                                runtime.publish(chip.dispatch(runtime.bridge, SystemClock.uptimeMillis()))
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun CompanionStage(
    state: OlloIslandUiState,
    mood: String,
    localize: (String) -> String,
    runtime: OlloRuntime,
    modifier: Modifier,
) {
    val mascot = state.mascot
    val status = if (mascot.focusStreak == 0u) mood else
        olloAndroidString(state.localeTag, R.string.mascot_status_streak, mood, mascot.focusStreak.toLong())
    val petLabel = localize("ollo-action-pet-mascot")
    val appName = localize("ollo-app-name")
    val shape = RoundedCornerShape(Spacing.MD_DP.dp)
    val minimumHeight = (Geometry.PEEK_HEIGHT_DP + Geometry.MIN_TOUCH_TARGET_DP + Spacing.XL_DP).dp
    Column(
        modifier.heightIn(min = minimumHeight)
            .background(Color(Colors.BG_ELEVATED), shape)
            .background(Color(mascotStageHazeColorArgb(mascot.mood)), shape)
            .pettingInput(runtime)
            .clearAndSetSemantics {
                role = Role.Button
                contentDescription = appName
                stateDescription = status
                onClick(label = petLabel) {
                    runtime.petMascot(FfiPetIntensity.TAP)
                    true
                }
            }
            .padding(Spacing.XS_DP.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp, Alignment.CenterVertically),
    ) {
        val unitH = Geometry.COMPACT_HEIGHT_DP.dp
        OlloMascotCanvas(
            mascot, unitH, Modifier.fillMaxWidth().height(unitH + Spacing.LG_DP.dp),
            state.media?.spectrumBands,
        )
        Text(
            status, color = Color(Colors.TEXT_SECONDARY), fontSize = Typography.CAPTION_SP.sp,
            textAlign = TextAlign.Center,
        )
    }
}

private fun Modifier.pettingInput(runtime: OlloRuntime) = pointerInput(runtime) {
    val rubDistance = Spacing.XL_DP.dp.toPx()
    awaitEachGesture {
        val down = awaitFirstDown()
        val gesture = MascotPetGesture(rubDistance, viewConfiguration.touchSlop, viewConfiguration.longPressTimeoutMillis)
        while (true) {
            val event = awaitPointerEvent()
            val change = event.changes.firstOrNull { it.id == down.id } ?: break
            if (change.isConsumed || event.changes.any { it.id != down.id && it.pressed }) break
            if (!change.pressed) {
                if (change.position.x in 0f..size.width.toFloat() && change.position.y in 0f..size.height.toFloat()) {
                    gesture.release(change.uptimeMillis - down.uptimeMillis)?.let(runtime::petMascot)
                }
                break
            }
            val movement = change.position - change.previousPosition
            val intensity = gesture.move(movement.x, movement.y)
            if (gesture.isHorizontalDrag) {
                change.consume()
                val norm = MascotBounds.MAX_EYE_OFFSET_NORM
                val x = (2f * change.position.x / size.width - 1f).coerceIn(-norm, norm)
                val y = (2f * change.position.y / size.height - 1f).coerceIn(-norm, norm)
                runtime.publish(runtime.bridge.setMascotGaze(x, y))
            }
            intensity?.let(runtime::petMascot)
        }
    }
}

private fun OlloRuntime.petMascot(intensity: FfiPetIntensity) {
    publish(bridge.petMascotWithIntensity(intensity, SystemClock.uptimeMillis()))
}

internal class MascotPetGesture(private val rubDistance: Float, private val touchSlop: Float, private val tapTimeoutMs: Long) {
    private var horizontalDistance = 0f
    private var verticalDistance = 0f
    private var rubbed = false
    val isHorizontalDrag: Boolean get() = rubbed || horizontalDistance > maxOf(touchSlop, verticalDistance)

    fun move(dx: Float, dy: Float): FfiPetIntensity? {
        horizontalDistance += abs(dx)
        verticalDistance += abs(dy)
        if (rubbed || horizontalDistance < rubDistance || horizontalDistance <= verticalDistance) return null
        rubbed = true
        return FfiPetIntensity.RUB
    }

    fun release(elapsedMs: Long): FfiPetIntensity? =
        FfiPetIntensity.TAP.takeIf {
            !rubbed && elapsedMs <= tapTimeoutMs && horizontalDistance <= touchSlop && verticalDistance <= touchSlop
        }
}

@Composable
private fun AssistantInput(localeTag: String, localize: (String) -> String, runtime: OlloRuntime) {
    var draft by remember { mutableStateOf("") }
    val focus = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current
    val windowFocused = LocalWindowInfo.current.isWindowFocused
    LaunchedEffect(windowFocused) {
        if (windowFocused) {
            focus.requestFocus()
            keyboard?.show()
        }
    }
    val submit = {
        val prompt = draft.trim()
        if (prompt.isNotEmpty()) {
            keyboard?.hide()
            runtime.publish(runtime.bridge.queryAssistant(prompt, SystemClock.uptimeMillis()))
        }
    }
    val label = olloAndroidString(localeTag, R.string.assistant_prompt)
    OutlinedTextField(
        value = draft,
        onValueChange = { draft = sanitizeAssistantPrompt(it) },
        modifier = Modifier.fillMaxWidth().focusRequester(focus),
        singleLine = true,
        label = { Text(label) },
        placeholder = { Text(localize("ollo-assistant-input-placeholder")) },
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
        keyboardActions = KeyboardActions(onSend = { submit() }),
    )
    Row(horizontalArrangement = Arrangement.spacedBy(Spacing.XS_DP.dp)) {
        IslandAction(olloAndroidString(localeTag, R.string.assistant_cancel), secondary = true) {
            keyboard?.hide()
            runtime.publish(runtime.bridge.toggleAssistantInput(false))
        }
        IslandAction(localize("ollo-assistant-send"), enabled = draft.isNotBlank(), onClick = submit)
    }
}

internal fun sanitizeAssistantPrompt(input: String): String = buildString {
    var bytes = 0
    var index = 0
    while (index < input.length) {
        val codePoint = input.codePointAt(index)
        index += Character.charCount(codePoint)
        val safe = when (codePoint) {
            9, 10, 13, 0x2028, 0x2029 -> ' '.code
            else -> codePoint
        }
        if (Character.isISOControl(safe) || safe in 0xD800..0xDFFF) continue
        bytes += when {
            safe <= 0x7F -> 1
            safe <= 0x7FF -> 2
            safe <= 0xFFFF -> 3
            else -> 4
        }
        if (bytes > 128) break
        appendCodePoint(safe)
    }
}
