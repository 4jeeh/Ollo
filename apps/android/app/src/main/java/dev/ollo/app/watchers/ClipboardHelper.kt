package dev.ollo.app.watchers

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.ClipDescription
import android.os.Build
import android.os.SystemClock
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.OlloIslandUiState

private val standaloneOtp = Regex("[0-9]+(?:[ -][0-9]+)?")
private val otpKeyword = Regex("otp|verification code|kode verifikasi|passcode|one-time|2fa", RegexOption.IGNORE_CASE)
private val otpDigits = Regex("[0-9]{4,8}")
private val secretPattern = Regex(
    "gh[pousr]_|github_pat_|sk-|[sp]k_live_|AKIA|AIza|xox[bp]-|bearer\\s+|-----BEGIN |" +
        "(?:password|passwd|secret|api[_-]?key|token|private[_-]?key)\\s*[:=]",
    RegexOption.IGNORE_CASE,
)
private val jwt = Regex("eyJ[A-Za-z0-9_=-]*\\.[A-Za-z0-9_=-]+\\.[A-Za-z0-9_=-]+")

internal fun isClipboardSensitive(isExtraSensitive: Boolean, text: String): Boolean {
    if (isExtraSensitive) return true
    val value = text.trim()
    return (standaloneOtp.matches(value) && value.count(Char::isDigit) in 4..8) ||
        (otpKeyword.containsMatchIn(value) && otpDigits.containsMatchIn(value)) ||
        secretPattern.containsMatchIn(value) || jwt.containsMatchIn(value)
}

internal fun captureClipboardText(
    bridge: OlloCoreBridge,
    isExtraSensitive: Boolean,
    text: String,
    nowMs: Long,
): OlloIslandUiState {
    val state = bridge.currentState()
    if (!isExtraSensitive && text.isBlank()) return state
    if (state.config.privacyRedaction || isClipboardSensitive(isExtraSensitive, text)) {
        // Send a non-empty marker; the core drops empty captures before applying redaction.
        return bridge.pushClipboardEntry("•", sensitive = true, nowMs = nowMs)
    }
    return bridge.pushClipboardEntry(text, sensitive = false, nowMs = nowMs)
}

internal fun captureForegroundClipboard(context: Context, bridge: OlloCoreBridge): OlloIslandUiState? {
    val clipboard = context.getSystemService(ClipboardManager::class.java) ?: return null
    val clip = try {
        clipboard.primaryClip
    } catch (_: SecurityException) {
        null
    } ?: return null
    val sensitiveKey = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) ClipDescription.EXTRA_IS_SENSITIVE
        else "android.content.extra.IS_SENSITIVE"
    val isSensitive = clip.description.extras?.getBoolean(sensitiveKey, false) == true
    val text = if (isSensitive) ""
        else clip.takeIf { it.itemCount > 0 }?.getItemAt(0)?.text?.toString() ?: return null
    return captureClipboardText(bridge, isSensitive, text, SystemClock.uptimeMillis())
}

internal fun writeClipboardRequests(context: Context, bridge: OlloCoreBridge) {
    val requests = bridge.takeClipboardRequests()
    val clipboard = context.getSystemService(ClipboardManager::class.java) ?: return
    for (text in requests) {
        try {
            clipboard.setPrimaryClip(ClipData.newPlainText(bridge.localize("ollo-app-name"), text))
        } catch (_: SecurityException) {
            return
        }
    }
}
