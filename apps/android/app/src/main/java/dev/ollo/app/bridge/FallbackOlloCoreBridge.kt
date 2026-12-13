package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.generated.OlloDesignTokens.MascotTiming
import dev.ollo.app.generated.OlloDesignTokens.Motion
import dev.ollo.app.watchers.isClipboardSensitive
import org.json.JSONException
import org.json.JSONObject
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiAssistantReply
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiClipboardEntry
import uniffi.ollo_ffi.FfiConfigState
import uniffi.ollo_ffi.FfiFeatureFlag
import uniffi.ollo_ffi.FfiLocale
import uniffi.ollo_ffi.FfiMascotActivity
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiMascotTintMode
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.FfiMediaState
import uniffi.ollo_ffi.FfiPetIntensity
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShelfEntry
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSlotKind

internal class FallbackOlloCoreBridge(
    localeTag: String,
    initialNotes: String = "",
    initialConfig: FfiConfigState = defaultFfiConfigState(locale = localeTag.toFfiLocale()),
) : OlloCoreBridge {
    private data class Hud(val metric: String, val percent: UByte, val expiresAtMs: Long)
    private data class StoredClip(val entry: FfiClipboardEntry, val rawText: String?)

    private var state = OlloIslandUiState(
        localeTag = initialConfig.locale.tag,
        config = initialConfig,
        notesText = initialNotes,
    ).let { initial ->
        initial.copy(
            mascot = initial.mascot.copy(
                moodTintMonochrome = initialConfig.mascotTintMode == FfiMascotTintMode.MONOCHROME,
            ),
        )
    }
    private var expanded = false
    private var fullscreenSuppressed = false
    private var dragHoverCount: UInt? = null
    private var hud: Hud? = null
    private var mascotDecayAtMs: Long? = null
    private var pomodoroAccumMs = 0u
    private var nextClipId = 1uL
    private var configDirty = false
    private var notesDirty = false
    private val commands = ArrayDeque<FfiMediaCommand>()
    private val clipboardRequests = ArrayDeque<String>()
    private val shelfExports = ArrayDeque<FfiShelfEntry>()
    private val shelfRemovals = ArrayDeque<FfiShelfEntry>()
    private val shelfEntries = mutableListOf<FfiShelfEntry>()
    private val clipEntries = mutableListOf<StoredClip>()

    override fun currentState(): OlloIslandUiState {
        val privacyKey = when {
            state.privacyMicActive && state.privacyCamActive -> "ollo-hud-mic-cam-active"
            state.privacyMicActive -> "ollo-hud-mic-active"
            state.privacyCamActive -> "ollo-hud-cam-active"
            else -> null
        }
        val call = state.call
        val media = state.media
        val dragCount = dragHoverCount.takeIf { call == null && privacyKey == null }
        val visibleHud = hud.takeIf { privacyKey == null && call == null && dragCount == null }
        val mode = when {
            fullscreenSuppressed && state.config.autoShrinkFullscreen && call == null && privacyKey == null ->
                FfiShellMode.COLLAPSED
            expanded -> FfiShellMode.EXPANDED
            call != null -> FfiShellMode.COMPACT
            privacyKey != null || visibleHud != null -> FfiShellMode.PEEK
            dragCount != null -> FfiShellMode.DRAG_TARGET
            media != null || state.pomodoroRunning -> FfiShellMode.COMPACT
            else -> FfiShellMode.COLLAPSED
        }
        val (width, height) = when (mode) {
            FfiShellMode.EXPANDED -> Geometry.EXPANDED_WIDTH_DP to Geometry.EXPANDED_HEIGHT_DP
            FfiShellMode.DRAG_TARGET -> Geometry.DRAG_TARGET_WIDTH_DP to Geometry.DRAG_TARGET_HEIGHT_DP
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
                dragCount != null -> localize("ollo-shelf-drop-hint")
                visibleHud != null -> "${localize("ollo-hud-${visibleHud.metric}")} ${visibleHud.percent}%"
                media != null -> media.lyricLine ?: media.title
                state.pomodoroRunning -> localize("ollo-tab-focus")
                else -> localize("ollo-status-idle")
            },
            nextTickAtMs = hud?.expiresAtMs,
            activeSlotKey = when {
                call != null -> "call:active"
                privacyKey != null -> "privacy:sensors"
                dragCount != null -> "drag:hover"
                visibleHud != null -> "hud:${visibleHud.metric}"
                media != null -> "media:active"
                state.pomodoroRunning -> "focus:pomodoro"
                else -> null
            },
            slotKind = when {
                call != null -> FfiSlotKind.CRITICAL_CALL
                privacyKey != null -> FfiSlotKind.PRIVACY_ALERT
                dragCount != null -> FfiSlotKind.DRAG_HOVER
                visibleHud != null -> FfiSlotKind.TRANSIENT_HUD
                media != null -> FfiSlotKind.MEDIA_LIVE
                state.pomodoroRunning -> FfiSlotKind.FOCUS_TIMER
                else -> null
            },
            hudPercent = visibleHud?.percent,
            shelfCount = shelfEntries.size.toUInt(),
            shelfItems = shelfEntries.toList(),
            clipboard = clipEntries.map { it.entry },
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
        if (!expanded) state = state.copy(assistantInputOpen = false, assistantInputText = "")
        return currentState()
    }

    override fun selectTab(tab: FfiActiveTab): OlloIslandUiState {
        expanded = true
        if (tab != FfiActiveTab.COMPANION) {
            state = state.copy(assistantInputOpen = false, assistantInputText = "")
        }
        state = state.copy(activeTab = tab)
        return currentState()
    }

    override fun togglePomodoro(): OlloIslandUiState {
        if (!state.config.pomodoro && !state.pomodoroRunning) return currentState()
        pomodoroAccumMs = 0u
        val running = !state.pomodoroRunning
        state = state.copy(
            pomodoroRunning = running,
            mascot = state.mascot.copy(
                mood = if (running) FfiMascotMood.FOCUSED else FfiMascotMood.CALM,
                activity = if (running) FfiMascotActivity.WORKING_FOCUS else FfiMascotActivity.IDLE,
                nextWakeMs = if (running) null else state.mascot.nextWakeMs,
            ),
        )
        return currentState()
    }

    override fun resetPomodoro(): OlloIslandUiState {
        pomodoroAccumMs = 0u
        state = state.copy(
            pomodoroRunning = false,
            pomodoroRemainingSecs = 1500u,
            mascot = state.mascot.copy(mood = FfiMascotMood.CALM, activity = FfiMascotActivity.IDLE),
        )
        return currentState()
    }

    override fun petMascot(): OlloIslandUiState = petMascotWithIntensity(FfiPetIntensity.TAP, 0L)

    override fun petMascotWithIntensity(intensity: FfiPetIntensity, nowMs: Long): OlloIslandUiState {
        val ttl = if (state.pomodoroRunning) MascotTiming.PLAYFUL_FOCUSED_TTL_MS else MascotTiming.PLAYFUL_TTL_MS
        val decayAt = nowMs + ttl
        mascotDecayAtMs = decayAt
        val mood = if (state.privacyMicActive || state.privacyCamActive) FfiMascotMood.ALERT else FfiMascotMood.PLAYFUL
        state = state.copy(
            mascot = state.mascot.copy(
                mood = mood,
                petBoost = if (intensity == FfiPetIntensity.RUB) 1f else 0.65f,
                nextWakeMs = decayAt.toULong(),
                speechText = localize(
                    if (intensity == FfiPetIntensity.RUB) "ollo-mascot-pet-rub" else "ollo-mascot-pet-tap",
                ),
            ),
        )
        return currentState()
    }

    override fun setPointerHover(hovered: Boolean, nowMs: Long): OlloIslandUiState {
        val mood = when {
            state.privacyMicActive || state.privacyCamActive -> FfiMascotMood.ALERT
            state.pomodoroRunning -> FfiMascotMood.FOCUSED
            hovered -> FfiMascotMood.CURIOUS
            else -> FfiMascotMood.CALM
        }
        state = state.copy(mascot = state.mascot.copy(mood = mood))
        return currentState()
    }

    override fun setMascotGaze(xNorm: Float, yNorm: Float): OlloIslandUiState {
        state = state.copy(
            mascot = state.mascot.copy(
                gazeXNorm = xNorm.coerceIn(-1f, 1f),
                gazeYNorm = yNorm.coerceIn(-1f, 1f),
            ),
        )
        return currentState()
    }

    override fun queryAssistant(prompt: String, nowMs: Long): OlloIslandUiState {
        val clean = prompt.filterNot { it.isISOControl() }.trim().take(128)
        val lower = clean.lowercase()
        state = state.copy(assistantInputOpen = false, assistantInputText = "")
        val reply = when {
            listOf("focus", "fokus", "pomodoro", "timer").any { lower.contains(it) } -> {
                togglePomodoro()
                val key = if (state.pomodoroRunning) "ollo-assistant-reply-focus-started"
                    else "ollo-assistant-reply-focus-paused"
                FfiAssistantReply(localize(key), "timer:toggle_focus")
            }
            listOf("shelf", "rak", "file", "berkas").any { lower.contains(it) } -> {
                selectTab(FfiActiveTab.SHELF)
                val summary = if (shelfEntries.isEmpty()) localize("ollo-assistant-reply-shelf-empty")
                    else "${shelfEntries.size} ${localize("ollo-tab-shelf")}"
                FfiAssistantReply(summary, "tab:shelf")
            }
            listOf("status", "ringkasan", "streak", "mood").any { lower.contains(it) } -> {
                val moodLabel = localize(state.mascot.mood.fallbackLabelKey)
                FfiAssistantReply(
                    "$moodLabel · Streak ${state.mascot.focusStreak} · ${shelfEntries.size} shelf",
                    null,
                )
            }
            else -> FfiAssistantReply(localize("ollo-assistant-reply-default"), null)
        }
        if (!state.pomodoroRunning && !state.privacyMicActive && !state.privacyCamActive) {
            val decayAt = nowMs + MascotTiming.CURIOUS_TTL_MS
            mascotDecayAtMs = decayAt
            state = state.copy(
                mascot = state.mascot.copy(
                    mood = FfiMascotMood.CURIOUS,
                    nextWakeMs = decayAt.toULong(),
                ),
            )
        }
        state = state.copy(assistantReply = reply)
        return currentState()
    }

    override fun toggleAssistantInput(open: Boolean): OlloIslandUiState {
        if (open) {
            expanded = true
            state = state.copy(activeTab = FfiActiveTab.COMPANION, assistantInputOpen = true)
        } else {
            state = state.copy(assistantInputOpen = false, assistantInputText = "")
        }
        return currentState()
    }

    override fun setMascotTintMode(mode: FfiMascotTintMode): OlloIslandUiState {
        if (state.config.mascotTintMode != mode) {
            state = state.copy(
                config = state.config.copy(mascotTintMode = mode),
                mascot = state.mascot.copy(moodTintMonochrome = mode == FfiMascotTintMode.MONOCHROME),
            )
            configDirty = true
        }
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
        if (state.config.transientHuds) {
            hud = Hud(metric, percent.coerceIn(0, 100).toUByte(), nowMs + Motion.HUD_AUTO_DISMISS_MS)
        }
        return currentState()
    }

    override fun setDragHover(active: Boolean, fileCount: UInt, nowMs: Long): OlloIslandUiState {
        dragHoverCount = if (active && state.config.fileShelf) fileCount else null
        return currentState()
    }

    override fun stageShelfItem(entry: FfiShelfEntry): OlloIslandUiState {
        if (state.config.fileShelf && shelfEntries.size < 24) {
            shelfEntries.removeAll { it.id == entry.id }
            shelfEntries.add(entry)
        }
        return currentState()
    }

    override fun removeShelfItem(id: String): OlloIslandUiState {
        val idx = shelfEntries.indexOfFirst { it.id == id }
        if (idx >= 0) shelfRemovals.addLast(shelfEntries.removeAt(idx))
        return currentState()
    }

    override fun clearShelf(): OlloIslandUiState {
        shelfEntries.forEach { shelfRemovals.addLast(it) }
        shelfEntries.clear()
        return currentState()
    }

    override fun requestShelfExport(id: String): OlloIslandUiState {
        shelfEntries.firstOrNull { it.id == id }?.let { shelfExports.addLast(it) }
        return currentState()
    }

    override fun takeShelfExports(): List<FfiShelfEntry> =
        shelfExports.toList().also { shelfExports.clear() }

    override fun takeRemovedShelfItems(): List<FfiShelfEntry> =
        shelfRemovals.toList().also { shelfRemovals.clear() }

    override fun updateNotes(text: String): OlloIslandUiState {
        val normalized = text.replace("\r\n", "\n").replace("\r", "\n")
        if (state.notesText != normalized) {
            state = state.copy(notesText = normalized)
            notesDirty = true
        }
        return currentState()
    }

    override fun pushClipboardEntry(text: String, sensitive: Boolean, nowMs: Long): OlloIslandUiState {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return currentState()
        val redact = state.config.privacyRedaction || isClipboardSensitive(sensitive, trimmed)
        if (redact) {
            if (clipEntries.firstOrNull()?.entry?.redacted == true) {
                val top = clipEntries[0]
                clipEntries[0] = top.copy(entry = top.entry.copy(capturedAtMs = nowMs.toULong()))
            } else {
                clipEntries.add(
                    0,
                    StoredClip(FfiClipboardEntry(nextClipId++, "", true, nowMs.toULong()), null),
                )
            }
        } else {
            clipEntries.removeAll { !it.entry.redacted && it.rawText == text }
            val preview = trimmed.replace(Regex("\\s+"), " ").take(80)
            clipEntries.add(
                0,
                StoredClip(FfiClipboardEntry(nextClipId++, preview, false, nowMs.toULong()), text),
            )
        }
        while (clipEntries.size > 12) clipEntries.removeAt(clipEntries.lastIndex)
        return currentState()
    }

    override fun copyClipboardEntry(id: ULong): OlloIslandUiState {
        clipEntries.firstOrNull { it.entry.id == id && !it.entry.redacted }?.rawText?.let {
            clipboardRequests.addLast(it)
        }
        return currentState()
    }

    override fun takeClipboardRequests(): List<String> =
        clipboardRequests.toList().also { clipboardRequests.clear() }

    override fun clearClipboard(): OlloIslandUiState {
        clipEntries.clear()
        return currentState()
    }

    override fun setLocale(localeTag: String): OlloIslandUiState {
        val locale = localeTag.toFfiLocale()
        if (state.config.locale != locale) {
            state = state.copy(localeTag = locale.tag, config = state.config.copy(locale = locale))
            configDirty = true
        }
        return currentState()
    }

    override fun setPlacement(placement: FfiPlacement, physicalNotchWidthDp: Float): OlloIslandUiState {
        if (state.config.placement != placement) {
            state = state.copy(config = state.config.copy(placement = placement))
            configDirty = true
        }
        return currentState()
    }

    override fun setAutoShrinkFullscreen(enabled: Boolean): OlloIslandUiState {
        if (state.config.autoShrinkFullscreen != enabled) {
            state = state.copy(config = state.config.copy(autoShrinkFullscreen = enabled))
            configDirty = true
        }
        return currentState()
    }

    override fun setFullscreenSuppressed(suppressed: Boolean): OlloIslandUiState {
        fullscreenSuppressed = suppressed
        if (suppressed && state.config.autoShrinkFullscreen) expanded = false
        return currentState()
    }

    override fun setFeatureFlag(flag: FfiFeatureFlag, enabled: Boolean): OlloIslandUiState {
        val cfg = state.config
        val updated = when (flag) {
            FfiFeatureFlag.MEDIA_LYRICS -> cfg.copy(mediaLyrics = enabled)
            FfiFeatureFlag.AUDIO_VISUALIZER -> cfg.copy(audioVisualizer = enabled)
            FfiFeatureFlag.TRANSIENT_HUDS -> cfg.copy(transientHuds = enabled)
            FfiFeatureFlag.SMART_NOTIFICATIONS -> cfg.copy(smartNotifications = enabled)
            FfiFeatureFlag.FILE_SHELF -> cfg.copy(fileShelf = enabled)
            FfiFeatureFlag.POMODORO -> cfg.copy(pomodoro = enabled)
            FfiFeatureFlag.MASCOT_COMPANION -> cfg.copy(mascotCompanion = enabled)
            FfiFeatureFlag.PRIVACY_REDACTION -> cfg.copy(privacyRedaction = enabled)
        }
        if (updated != cfg) {
            if (!enabled && flag == FfiFeatureFlag.FILE_SHELF) dragHoverCount = null
            if (!enabled && flag == FfiFeatureFlag.POMODORO) {
                state = state.copy(pomodoroRunning = false)
                pomodoroAccumMs = 0u
            }
            state = state.copy(config = updated)
            configDirty = true
        }
        return currentState()
    }

    override fun takeConfigDirty(): Boolean = configDirty.also { configDirty = false }

    override fun takeNotesDirty(): Boolean = notesDirty.also { notesDirty = false }

    override fun exportConfigJson(): String {
        val cfg = state.config
        val localeStr = if (cfg.locale == FfiLocale.ID_ID) "id-id" else "en-us"
        val placementStr = when (cfg.placement) {
            FfiPlacement.NOTCH_ATTACHED -> "notch_attached"
            FfiPlacement.FLOATING_CAPSULE -> "floating_capsule"
            FfiPlacement.NOTCH_SPLIT -> "notch_split"
        }
        val tintStr = when (cfg.mascotTintMode) {
            FfiMascotTintMode.ORGANIC_MOOD -> "organic_mood"
            FfiMascotTintMode.MONOCHROME -> "monochrome"
        }
        return """{"locale":"$localeStr","placement":"$placementStr","auto_shrink_fullscreen":${cfg.autoShrinkFullscreen},"mascot_tint_mode":"$tintStr","features":{"media_lyrics":${cfg.mediaLyrics},"audio_visualizer":${cfg.audioVisualizer},"transient_huds":${cfg.transientHuds},"smart_notifications":${cfg.smartNotifications},"file_shelf":${cfg.fileShelf},"pomodoro":${cfg.pomodoro},"mascot_companion":${cfg.mascotCompanion},"privacy_redaction":${cfg.privacyRedaction}}}"""
    }

    override fun localize(key: String): String {
        val (english, indonesian) = fallbackStrings[key] ?: return key
        return if (state.localeTag == FfiLocale.ID_ID.tag) indonesian else english
    }

    override fun tick(dtMs: UInt, nowMs: Long): OlloIslandUiState {
        if (hud?.let { nowMs >= it.expiresAtMs } == true) hud = null
        if (mascotDecayAtMs?.let { nowMs >= it } == true) {
            mascotDecayAtMs = null
            val restored = when {
                state.privacyMicActive || state.privacyCamActive -> FfiMascotMood.ALERT
                state.pomodoroRunning -> FfiMascotMood.FOCUSED
                else -> FfiMascotMood.CALM
            }
            state = state.copy(
                mascot = state.mascot.copy(
                    mood = restored,
                    petBoost = 0f,
                    nextWakeMs = if (restored == FfiMascotMood.FOCUSED) null else (nowMs + MascotTiming.CALM_BLINK_INTERVAL_MS).toULong(),
                ),
            )
        }
        if (state.pomodoroRunning && dtMs > 0u) {
            pomodoroAccumMs += dtMs
            val secs = pomodoroAccumMs / 1000u
            if (secs > 0u) {
                pomodoroAccumMs %= 1000u
                if (secs < state.pomodoroRemainingSecs) {
                    state = state.copy(pomodoroRemainingSecs = state.pomodoroRemainingSecs - secs)
                } else {
                    state = state.copy(
                        pomodoroRunning = false,
                        pomodoroRemainingSecs = 300u,
                        mascot = state.mascot.copy(mood = FfiMascotMood.PROUD),
                    )
                }
            }
        }
        return currentState()
    }

    override fun close() = Unit
}

internal fun fallbackStoredConfig(json: String, locale: FfiLocale): FfiConfigState {
    val defaults = defaultFfiConfigState(locale)
    if (json.isBlank()) return defaults
    val config = try {
        JSONObject(json)
    } catch (_: JSONException) {
        return defaults
    }
    val features = config.optJSONObject("features")
    fun flag(name: String, default: Boolean) = features?.optBoolean(name, default) ?: default
    return defaults.copy(
        locale = config.optString("locale", locale.tag).toFfiLocale(),
        placement = when (config.optString("placement")) {
            "notch_attached" -> FfiPlacement.NOTCH_ATTACHED
            "notch_split" -> FfiPlacement.NOTCH_SPLIT
            else -> FfiPlacement.FLOATING_CAPSULE
        },
        autoShrinkFullscreen = config.optBoolean("auto_shrink_fullscreen", defaults.autoShrinkFullscreen),
        mascotTintMode = when (config.optString("mascot_tint_mode")) {
            "monochrome" -> FfiMascotTintMode.MONOCHROME
            else -> FfiMascotTintMode.ORGANIC_MOOD
        },
        mediaLyrics = flag("media_lyrics", defaults.mediaLyrics),
        audioVisualizer = flag("audio_visualizer", defaults.audioVisualizer),
        transientHuds = flag("transient_huds", defaults.transientHuds),
        smartNotifications = flag("smart_notifications", defaults.smartNotifications),
        fileShelf = flag("file_shelf", defaults.fileShelf),
        pomodoro = flag("pomodoro", defaults.pomodoro),
        mascotCompanion = flag("mascot_companion", defaults.mascotCompanion),
        privacyRedaction = flag("privacy_redaction", defaults.privacyRedaction),
    )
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
    "ollo-action-focus-reset" to ("Reset" to "Atur Ulang"),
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
    "ollo-shelf-drop-hint" to ("Drop files to add to Shelf" to "Lepas file untuk simpan ke Rak"),
    "ollo-shelf-clear" to ("Clear" to "Bersihkan"),
    "ollo-shelf-remove" to ("Remove" to "Hapus"),
    "ollo-shelf-share" to ("Share" to "Bagikan"),
    "ollo-notes-title" to ("Notes" to "Catatan"),
    "ollo-notes-empty" to ("No scratch notes yet" to "Belum ada catatan singkat"),
    "ollo-clipboard-title" to ("Clipboard" to "Papan Klip"),
    "ollo-clipboard-empty" to ("Clipboard history is empty" to "Riwayat papan klip kosong"),
    "ollo-clipboard-copy" to ("Copy" to "Salin"),
    "ollo-clipboard-clear" to ("Clear" to "Bersihkan"),
    "ollo-clipboard-redacted" to ("Sensitive content hidden" to "Konten sensitif disembunyikan"),
    "ollo-settings-title" to ("Ollo Settings" to "Pengaturan Ollo"),
    "ollo-settings-locale" to ("Language" to "Bahasa"),
    "ollo-settings-placement" to ("Placement" to "Posisi"),
    "ollo-settings-features" to ("Features" to "Fitur"),
    "ollo-settings-placement-notch" to ("Notch" to "Notch"),
    "ollo-settings-placement-floating" to ("Floating" to "Mengambang"),
    "ollo-settings-placement-split" to ("Split" to "Terpisah"),
    "ollo-settings-autoshrink" to ("Auto-shrink in fullscreen" to "Ciutkan otomatis saat layar penuh"),
    "ollo-settings-feature-media" to ("Media & Lyrics" to "Media & Lirik"),
    "ollo-settings-feature-visualizer" to ("Visualizer" to "Visualizer"),
    "ollo-settings-feature-hud" to ("System HUDs" to "HUD Sistem"),
    "ollo-settings-feature-notifications" to ("Smart Alerts" to "Notifikasi Cerdas"),
    "ollo-settings-feature-shelf" to ("File Shelf" to "Rak File"),
    "ollo-settings-feature-pomodoro" to ("Focus Timer" to "Timer Fokus"),
    "ollo-settings-feature-privacy-redaction" to ("Privacy Redaction" to "Sensor Privasi"),
    "ollo-settings-feature-mascot" to ("Companion" to "Maskot"),
    "ollo-action-mic-permission" to ("Allow Audio Visualizer (Mic)" to "Izinkan Visualizer Audio (Mikrofon)"),
    "ollo-alerts-empty" to ("No active alerts" to "Tidak ada notifikasi aktif"),
    "ollo-mascot-greeting" to ("Ready when you are." to "Siap menemani kerjamu."),
    "ollo-hud-volume" to ("Volume" to "Volume"),
    "ollo-hud-battery" to ("Battery" to "Baterai"),
    "ollo-hud-mic-active" to ("Microphone active" to "Mikrofon aktif"),
    "ollo-hud-cam-active" to ("Camera active" to "Kamera aktif"),
    "ollo-hud-mic-cam-active" to ("Mic & Camera active" to "Mikrofon & Kamera aktif"),
    "ollo-mascot-mood-calm" to ("Calm" to "Tenang"),
    "ollo-mascot-mood-curious" to ("Curious" to "Penasaran"),
    "ollo-mascot-mood-focused" to ("Focused" to "Fokus"),
    "ollo-mascot-mood-sleepy" to ("Sleepy" to "Mengantuk"),
    "ollo-mascot-mood-playful" to ("Playful" to "Ceria"),
    "ollo-mascot-mood-alert" to ("Alert" to "Waspada"),
    "ollo-mascot-mood-proud" to ("Proud" to "Bangga"),
    "ollo-mascot-pet-tap" to ("That feels nice." to "Hehe, nyaman banget."),
    "ollo-mascot-pet-rub" to ("Warm headpats! Ready for anything." to "Elusan hangat! Siap nemenin terus."),
    "ollo-mascot-pet-warm" to ("Always happy to work beside you." to "Selalu senang kerja bareng kamu."),
    "ollo-mascot-sleepy" to ("Resting quietly until you need me." to "Istirahat tenang sampai kamu panggil."),
    "ollo-mascot-proud" to ("Focus sprint complete! Nice work." to "Sesi fokus selesai! Keren banget."),
    "ollo-mascot-alert" to ("Privacy sensor is active." to "Sensor privasi sedang aktif."),
    "ollo-assistant-chip-focus" to ("Focus 25m" to "Fokus 25m"),
    "ollo-assistant-chip-shelf" to ("File Shelf" to "Rak File"),
    "ollo-assistant-chip-status" to ("Status" to "Status"),
    "ollo-assistant-chip-ask" to ("Ask..." to "Tanya..."),
    "ollo-assistant-input-placeholder" to ("Ask offline (e.g. 24*7, status, focus)" to "Tanya offline (mis. 24*7, status, fokus)"),
    "ollo-assistant-send" to ("Send" to "Kirim"),
    "ollo-assistant-reply-focus-started" to ("Focus sprint started (25m)." to "Sesi fokus dimulai (25m)."),
    "ollo-assistant-reply-focus-paused" to ("Focus sprint paused." to "Sesi fokus dijeda."),
    "ollo-assistant-reply-shelf-empty" to ("Shelf is empty. Drop files to hold them." to "Rak masih kosong. Tarik file ke sini."),
    "ollo-assistant-reply-default" to ("Offline ready: try focus, shelf, status, or math." to "Siap offline: coba fokus, rak, status, atau hitungan."),
    "ollo-settings-mascot-tint" to ("Mascot Tint" to "Warna Maskot"),
    "ollo-settings-mascot-tint-organic" to ("Organic" to "Organik"),
    "ollo-settings-mascot-tint-mono" to ("Monochrome" to "Monokrom"),
    "ollo-a11y-assistant-reply" to ("Assistant reply" to "Balasan asisten"),
)

private val FfiMascotMood.fallbackLabelKey: String
    get() = when (this) {
        FfiMascotMood.CALM -> "ollo-mascot-mood-calm"
        FfiMascotMood.CURIOUS -> "ollo-mascot-mood-curious"
        FfiMascotMood.FOCUSED -> "ollo-mascot-mood-focused"
        FfiMascotMood.SLEEPY -> "ollo-mascot-mood-sleepy"
        FfiMascotMood.PLAYFUL -> "ollo-mascot-mood-playful"
        FfiMascotMood.ALERT -> "ollo-mascot-mood-alert"
        FfiMascotMood.PROUD -> "ollo-mascot-mood-proud"
    }
