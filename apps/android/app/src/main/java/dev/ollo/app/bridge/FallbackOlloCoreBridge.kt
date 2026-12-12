package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.generated.OlloDesignTokens.Motion
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.FfiMediaState
import uniffi.ollo_ffi.FfiLocale
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSlotKind

internal class FallbackOlloCoreBridge(localeTag: String) : OlloCoreBridge {
    private data class Hud(val metric: String, val percent: UByte, val expiresAtMs: Long)

    private var state = OlloIslandUiState(localeTag = localeTag.toFfiLocale().tag)
    private var expanded = false
    private var hud: Hud? = null
    private val commands = ArrayDeque<FfiMediaCommand>()

    override fun currentState(): OlloIslandUiState {
        val privacyKey = when {
            state.privacyMicActive && state.privacyCamActive -> "ollo-hud-mic-cam-active"
            state.privacyMicActive -> "ollo-hud-mic-active"
            state.privacyCamActive -> "ollo-hud-cam-active"
            else -> null
        }
        val call = state.call
        val media = state.media
        val visibleHud = hud.takeIf { privacyKey == null && call == null }
        val mode = when {
            expanded -> FfiShellMode.EXPANDED
            call != null -> FfiShellMode.COMPACT
            privacyKey != null || visibleHud != null -> FfiShellMode.PEEK
            media != null || state.pomodoroRunning -> FfiShellMode.COMPACT
            else -> FfiShellMode.COLLAPSED
        }
        val (width, height) = when (mode) {
            FfiShellMode.EXPANDED -> Geometry.EXPANDED_WIDTH_DP to Geometry.EXPANDED_HEIGHT_DP
            FfiShellMode.PEEK -> Geometry.PEEK_WIDTH_DP to Geometry.PEEK_HEIGHT_DP
            FfiShellMode.COMPACT -> Geometry.COMPACT_WIDTH_DP to Geometry.COMPACT_HEIGHT_DP
            else -> Geometry.COLLAPSED_WIDTH_DP to Geometry.COLLAPSED_HEIGHT_DP
        }
        return state.copy(
            widthDp = width,
            heightDp = height,
            cornerRadiusDp = if (expanded) Geometry.CARD_CORNER_RADIUS_DP else Geometry.PILL_CORNER_RADIUS_DP,
            shellMode = mode,
            summaryText = when {
                call != null -> call.caller.ifBlank { localize("ollo-call-active") }
                privacyKey != null -> localize(privacyKey)
                visibleHud != null -> "${localize("ollo-hud-${visibleHud.metric}")} ${visibleHud.percent}%"
                media != null -> media.lyricLine ?: media.title
                state.pomodoroRunning -> localize("ollo-tab-focus")
                else -> localize("ollo-status-idle")
            },
            nextTickAtMs = hud?.expiresAtMs,
            activeSlotKey = when {
                call != null -> "call:active"
                privacyKey != null -> "privacy:sensors"
                visibleHud != null -> "hud:${visibleHud.metric}"
                media != null -> "media:active"
                state.pomodoroRunning -> "focus:pomodoro"
                else -> null
            },
            slotKind = when {
                call != null -> FfiSlotKind.CRITICAL_CALL
                privacyKey != null -> FfiSlotKind.PRIVACY_ALERT
                visibleHud != null -> FfiSlotKind.TRANSIENT_HUD
                media != null -> FfiSlotKind.MEDIA_LIVE
                state.pomodoroRunning -> FfiSlotKind.FOCUS_TIMER
                else -> null
            },
            hudPercent = visibleHud?.percent,
        )
    }

    override fun updateMedia(nowMs: Long, media: FfiMediaInput?): OlloIslandUiState {
        state = state.copy(media = media?.run {
            FfiMediaState(title, artist, album, sourceApp, positionMs, durationMs, isPlaying, lyricLine, spectrumBands)
        })
        return tick(0u, nowMs)
    }

    override fun requestMediaCommand(command: FfiMediaCommand): OlloIslandUiState {
        if (commands.size >= 32) commands.removeFirst()
        commands.addLast(command)
        return currentState()
    }

    override fun takeMediaCommands() = commands.toList().also { commands.clear() }

    override fun updateCall(nowMs: Long, call: FfiCallState?): OlloIslandUiState {
        state = state.copy(call = call)
        return tick(0u, nowMs)
    }

    override fun toggleCallMute(): OlloIslandUiState {
        state.call?.let { state = state.copy(call = it.copy(muted = !it.muted)) }
        return currentState()
    }

    override fun toggleExpanded(): OlloIslandUiState {
        expanded = !expanded
        return currentState()
    }

    override fun selectTab(tab: FfiActiveTab): OlloIslandUiState {
        expanded = true
        state = state.copy(activeTab = tab)
        return currentState()
    }

    override fun togglePomodoro(): OlloIslandUiState {
        state = state.copy(pomodoroRunning = !state.pomodoroRunning)
        return currentState()
    }

    override fun petMascot(): OlloIslandUiState {
        state = state.copy(mascot = state.mascot.copy(mood = FfiMascotMood.PLAYFUL))
        return currentState()
    }

    override fun updatePrivacy(
        nowMs: Long,
        micActive: Boolean,
        camActive: Boolean,
        appName: String?,
    ): OlloIslandUiState {
        state = state.copy(privacyMicActive = micActive, privacyCamActive = camActive)
        return tick(0u, nowMs)
    }

    override fun triggerVolumeHud(percent: Int, nowMs: Long): OlloIslandUiState =
        triggerHud("volume", percent, nowMs)

    override fun triggerBatteryHud(percent: Int, nowMs: Long): OlloIslandUiState =
        triggerHud("battery", percent, nowMs)

    private fun triggerHud(metric: String, percent: Int, nowMs: Long): OlloIslandUiState {
        hud = Hud(metric, percent.coerceIn(0, 100).toUByte(), nowMs + Motion.HUD_AUTO_DISMISS_MS)
        return currentState()
    }

    override fun setLocale(localeTag: String): OlloIslandUiState {
        state = state.copy(localeTag = localeTag.toFfiLocale().tag)
        return currentState()
    }

    override fun localize(key: String): String {
        val (english, indonesian) = fallbackStrings[key] ?: return key
        return if (state.localeTag == FfiLocale.ID_ID.tag) indonesian else english
    }

    override fun tick(dtMs: UInt, nowMs: Long): OlloIslandUiState {
        if (hud?.let { nowMs >= it.expiresAtMs } == true) hud = null
        return currentState()
    }

    override fun close() = Unit
}

private val fallbackStrings = mapOf(
    "ollo-app-name" to ("Ollo" to "Ollo"),
    "ollo-status-idle" to ("Ready" to "Siap"),
    "ollo-tab-media" to ("Media" to "Media"),
    "ollo-tab-shelf" to ("Shelf" to "Rak File"),
    "ollo-tab-focus" to ("Focus" to "Fokus"),
    "ollo-tab-alerts" to ("Alerts" to "Notifikasi"),
    "ollo-tab-mascot" to ("Companion" to "Maskot"),
    "ollo-action-expand" to ("Expand Ollo" to "Perluas Ollo"),
    "ollo-action-collapse" to ("Collapse Ollo" to "Ciutkan Ollo"),
    "ollo-action-focus-start" to ("Start Focus" to "Mulai Fokus"),
    "ollo-action-focus-pause" to ("Pause Focus" to "Jeda Fokus"),
    "ollo-action-pet-mascot" to ("Pet Companion" to "Elus Maskot"),
    "ollo-media-empty" to ("No active media playback" to "Tidak ada media diputar"),
    "ollo-media-play" to ("Play" to "Putar"),
    "ollo-media-pause" to ("Pause" to "Jeda"),
    "ollo-media-next" to ("Next" to "Berikutnya"),
    "ollo-media-prev" to ("Previous" to "Sebelumnya"),
    "ollo-lyrics-empty" to ("No synced lyrics" to "Lirik tidak tersedia"),
    "ollo-media-permission-required" to ("Enable notification access for media" to "Aktifkan akses notifikasi untuk media"),
    "ollo-action-open-settings" to ("Open Settings" to "Buka Pengaturan"),
    "ollo-call-active" to ("In call" to "Dalam panggilan"),
    "ollo-call-muted" to ("Muted" to "Mikrofon bisu"),
    "ollo-call-mute" to ("Mute" to "Bisukan"),
    "ollo-call-unmute" to ("Unmute" to "Aktifkan"),
    "ollo-shelf-empty" to ("Drop files here to hold them briefly" to "Tarik file ke sini untuk disimpan sementara"),
    "ollo-alerts-empty" to ("No active alerts" to "Tidak ada notifikasi aktif"),
    "ollo-mascot-greeting" to ("Ready when you are." to "Siap menemani kerjamu."),
    "ollo-hud-volume" to ("Volume" to "Volume"),
    "ollo-hud-battery" to ("Battery" to "Baterai"),
    "ollo-hud-mic-active" to ("Microphone active" to "Mikrofon aktif"),
    "ollo-hud-cam-active" to ("Camera active" to "Kamera aktif"),
    "ollo-hud-mic-cam-active" to ("Mic & Camera active" to "Mikrofon & Kamera aktif"),
)
