package dev.ollo.app.media

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.media.MediaMetadata
import android.media.session.MediaController
import android.media.session.PlaybackState
import android.os.SystemClock
import dev.ollo.app.watchers.AudioVisualizerWatcher
import dev.ollo.app.watchers.silentBands
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput

internal fun playbackPosition(
    base: Long, updated: Long, now: Long, speed: Float, playing: Boolean, duration: Long,
): Long {
    val delta = if (playing && updated > 0 && base >= 0) (now - updated).coerceAtLeast(0) * speed.toDouble() else 0.0
    return (base + delta).toLong().coerceIn(0, duration.takeIf { it > 0 } ?: Long.MAX_VALUE)
}

internal class MediaSessionCoordinator(
    context: Context,
    private val accessLost: () -> Unit,
    val mute: (Boolean) -> Boolean,
) : AutoCloseable {
    val media = MutableStateFlow<FfiMediaInput?>(null)
    val call = MutableStateFlow<FfiCallState?>(null)
    private val scope = CoroutineScope(Dispatchers.Main.immediate + Job())
    private val callbacks = linkedMapOf<MediaController, MediaController.Callback>()
    private var selected: MediaController? = null
    private val lyrics = Channel<FfiMediaInput>(Channel.CONFLATED)
    private val playing = MutableStateFlow(false)
    private var playback: PlaybackState? = null
    @Volatile private var lyricsEnabled = true
    @Volatile private var visualizerEnabled = true

    init {
        scope.launch(Dispatchers.IO) {
            val client = LrclibClient()
            for (input in lyrics) {
                if (!lyricsEnabled) continue
                val line = client.line(input)
                withContext(Dispatchers.Main.immediate) {
                    val current = media.value
                    val drift = current?.let {
                        if (it.positionMs >= input.positionMs) it.positionMs - input.positionMs
                        else input.positionMs - it.positionMs
                    } ?: ULong.MAX_VALUE
                    if (lyricsEnabled && current != null && current.isPlaying && Track(current) == Track(input) && drift < 1000u) {
                        media.value = current.copy(lyricLine = line)
                    }
                }
            }
        }
        scope.launch(Dispatchers.Default) {
            playing.collectLatest { active ->
                if (!active) return@collectLatest
                AudioVisualizerWatcher {
                    context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
                }.use { visualizer ->
                    var lastPosition: ULong? = null
                    while (isActive) {
                        val now = SystemClock.elapsedRealtime()
                        val bands = visualizer.sample(visualizerEnabled, now)
                        withContext(Dispatchers.Main.immediate) {
                            val current = media.value ?: return@withContext
                            val state = playback ?: return@withContext
                            if (!current.isPlaying) return@withContext
                            val position = state.positionAt(now, current.durationMs.toLong())
                            val next = current.copy(positionMs = position, spectrumBands = bands)
                            media.value = next
                            if (lyricsEnabled && lastPosition != position / 250u) {
                                lastPosition = position / 250u
                                lyrics.trySend(next)
                            }
                        }
                        delay(64)
                    }
                }
            }
        }
    }

    fun setPresentationFeatures(lyrics: Boolean, visualizer: Boolean) {
        lyricsEnabled = lyrics
        visualizerEnabled = visualizer
        val current = media.value ?: return
        media.value = current.copy(
            lyricLine = current.lyricLine.takeIf { lyrics },
            spectrumBands = if (visualizer) current.spectrumBands else silentBands,
        )
    }

    fun observe(controllers: List<MediaController>) = guarded {
        unregister()
        for (controller in controllers) {
            val callback = object : MediaController.Callback() {
                override fun onPlaybackStateChanged(state: PlaybackState?) = guarded { refresh() }
                override fun onMetadataChanged(metadata: MediaMetadata?) = guarded { refresh() }
                override fun onSessionDestroyed() = guarded {
                    callbacks.remove(controller)?.let { controller.unregisterCallback(it) }
                    refresh()
                }
            }
            callbacks[controller] = callback
            controller.registerCallback(callback)
        }
        refresh()
    }

    private fun refresh() {
        val candidates = callbacks.keys.mapNotNull { controller ->
            val state = controller.playbackState ?: return@mapNotNull null
            when (state.state) {
                PlaybackState.STATE_NONE, PlaybackState.STATE_STOPPED, PlaybackState.STATE_ERROR -> null
                else -> controller to state
            }
        }
        val session = candidates.firstOrNull { it.second.state == PlaybackState.STATE_PLAYING }
            ?: candidates.firstOrNull()
        selected = session?.first
        playback = session?.second
        if (session == null) {
            playing.value = false
            media.value = null
            return
        }
        val (controller, state) = session
        val metadata = controller.metadata
        fun field(key: String) = metadata?.getText(key)?.take(256)?.toString()?.trim().orEmpty()
        val duration = metadata?.getLong(MediaMetadata.METADATA_KEY_DURATION)?.coerceAtLeast(0) ?: 0L
        val active = state.state == PlaybackState.STATE_PLAYING
        val input = FfiMediaInput(
            field(MediaMetadata.METADATA_KEY_TITLE).ifBlank { field(MediaMetadata.METADATA_KEY_DISPLAY_TITLE) },
            field(MediaMetadata.METADATA_KEY_ARTIST).ifBlank { field(MediaMetadata.METADATA_KEY_ALBUM_ARTIST) },
            field(MediaMetadata.METADATA_KEY_ALBUM), controller.packageName,
            state.positionAt(SystemClock.elapsedRealtime(), duration), duration.toULong(), active, null, silentBands,
        )
        val previous = media.value?.takeIf { Track(it) == Track(input) }
        media.value = input.copy(
            lyricLine = previous?.lyricLine,
            spectrumBands = if (active) previous?.spectrumBands ?: silentBands else silentBands,
        )
        playing.value = active
        if (lyricsEnabled && active && previous == null) lyrics.trySend(input)
    }

    private fun PlaybackState.positionAt(now: Long, duration: Long) =
        playbackPosition(position, lastPositionUpdateTime, now, playbackSpeed, state == PlaybackState.STATE_PLAYING, duration)
            .toULong()

    fun execute(command: FfiMediaCommand) = guarded {
        val controller = selected ?: return@guarded
        val controls = controller.transportControls
        when (command) {
            FfiMediaCommand.PREVIOUS -> controls.skipToPrevious()
            FfiMediaCommand.NEXT -> controls.skipToNext()
            FfiMediaCommand.PLAY_PAUSE -> if (controller.playbackState?.state == PlaybackState.STATE_PLAYING)
                controls.pause() else controls.play()
        }
    }

    private inline fun guarded(block: () -> Unit) {
        if (scope.isActive && !withSessionAccess(block)) accessLost()
    }

    private fun unregister() {
        callbacks.forEach { (controller, callback) -> withSessionAccess { controller.unregisterCallback(callback) } }
        callbacks.clear()
    }

    override fun close() {
        scope.cancel()
        lyrics.cancel()
        unregister()
        selected = null
    }
}
