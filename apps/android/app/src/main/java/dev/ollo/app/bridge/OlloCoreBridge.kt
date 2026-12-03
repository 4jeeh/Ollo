package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens
import java.util.logging.Level
import java.util.logging.Logger
import uniffi.ollo_ffi.FfiLocale
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.OlloCoreHandle

data class OlloIslandUiState(
    val widthDp: Float = OlloDesignTokens.Geometry.COLLAPSED_WIDTH_DP,
    val heightDp: Float = OlloDesignTokens.Geometry.COLLAPSED_HEIGHT_DP,
    val cornerRadiusDp: Float = OlloDesignTokens.Geometry.PILL_CORNER_RADIUS_DP,
    val summaryText: String = "Ollo",
    val isExpanded: Boolean = false,
    val isAnimating: Boolean = false,
    val localeTag: String = "en-US",
    val nextTickAtMs: Long? = null,
)

interface OlloCoreBridge : AutoCloseable {
    fun currentState(): OlloIslandUiState
    fun toggleExpanded(): OlloIslandUiState
    fun triggerVolumeHud(percent: Int, nowMs: Long): OlloIslandUiState
    fun setLocale(localeTag: String): OlloIslandUiState
    fun tick(dtMs: UInt, nowMs: Long): OlloIslandUiState
}

fun createOlloCoreBridge(localeTag: String = "en-US"): OlloCoreBridge {
    val locale = localeTag.toFfiLocale()
    return runCatching<OlloCoreBridge> {
        NativeOlloCoreBridge(OlloCoreHandle(locale, FfiPlacement.FLOATING_CAPSULE))
    }.getOrElse { failure ->
        if (failure !is Exception && failure !is LinkageError) throw failure
        Logger.getLogger("dev.ollo.app.bridge").log(Level.WARNING, "Ollo native core unavailable", failure)
        FallbackOlloCoreBridge(locale.tag)
    }
}

internal fun String.toFfiLocale(): FfiLocale =
    if (substringBefore('-').equals("id", ignoreCase = true)) FfiLocale.ID_ID else FfiLocale.EN_US

internal val FfiLocale.tag: String
    get() = when (this) {
        FfiLocale.EN_US -> "en-US"
        FfiLocale.ID_ID -> "id-ID"
    }

internal class FallbackOlloCoreBridge(localeTag: String) : OlloCoreBridge {
    private var state = OlloIslandUiState(localeTag = localeTag)

    override fun currentState(): OlloIslandUiState = state

    override fun toggleExpanded(): OlloIslandUiState {
        val nextExpanded = !state.isExpanded
        state = state.copy(
            isExpanded = nextExpanded,
            widthDp = if (nextExpanded) {
                OlloDesignTokens.Geometry.EXPANDED_WIDTH_DP
            } else {
                OlloDesignTokens.Geometry.COLLAPSED_WIDTH_DP
            },
            heightDp = if (nextExpanded) {
                OlloDesignTokens.Geometry.EXPANDED_HEIGHT_DP
            } else {
                OlloDesignTokens.Geometry.COLLAPSED_HEIGHT_DP
            },
            cornerRadiusDp = if (nextExpanded) {
                OlloDesignTokens.Geometry.CARD_CORNER_RADIUS_DP
            } else {
                OlloDesignTokens.Geometry.PILL_CORNER_RADIUS_DP
            },
        )
        return state
    }

    override fun triggerVolumeHud(percent: Int, nowMs: Long): OlloIslandUiState {
        val clamped = percent.coerceIn(0, 100)
        state = state.copy(
            widthDp = OlloDesignTokens.Geometry.PEEK_WIDTH_DP,
            heightDp = OlloDesignTokens.Geometry.PEEK_HEIGHT_DP,
            summaryText = "Volume: $clamped%",
        )
        return state
    }

    override fun setLocale(localeTag: String): OlloIslandUiState {
        val locale = localeTag.toFfiLocale()
        val summary = if (locale == FfiLocale.ID_ID) "Siap" else "Ready"
        state = state.copy(localeTag = locale.tag, summaryText = summary)
        return state
    }

    override fun tick(dtMs: UInt, nowMs: Long): OlloIslandUiState = state

    override fun close() = Unit
}
