package dev.ollo.app

import dev.ollo.app.media.*
import dev.ollo.app.watchers.AudioVisualizerWatcher
import dev.ollo.app.watchers.fftBands
import org.junit.Assert.*
import org.junit.Test
import uniffi.ollo_ffi.*

class MediaTest {
    private val media = FfiMediaInput("A & B", "Artist", "Album", "app", 300u, 60000u, true, "line", List(6) { .4f })

    @Test fun callPreemptsPrivacyHudMediaAndFocusThenRestoresEach() = withNativeCore("id") { bridge ->
        bridge.togglePomodoro()
        val playing = bridge.updateMedia(0, media).media
        assertEquals("line", playing?.lyricLine)
        assertEquals(media.spectrumBands, playing?.spectrumBands)
        bridge.triggerVolumeHud(50, 1)
        bridge.updatePrivacy(2, true, false, null)
        val active = bridge.updateCall(3, FfiCallState("Ada", 4u, false))
        assertEquals(FfiSlotKind.CRITICAL_CALL, active.slotKind)
        assertNull(active.hudPercent)
        assertEquals("Bisukan", bridge.localize("ollo-call-mute"))
        assertTrue(bridge.toggleCallMute().call!!.muted)
        assertEquals(FfiSlotKind.PRIVACY_ALERT, bridge.updateCall(4, null).slotKind)
        assertEquals(FfiSlotKind.TRANSIENT_HUD, bridge.updatePrivacy(5, false, false, null).slotKind)
        assertEquals(FfiSlotKind.MEDIA_LIVE, bridge.tick(0u, 2000).slotKind)
        assertEquals(FfiSlotKind.FOCUS_TIMER, bridge.updateMedia(2001, null).slotKind)
    }

    @Test fun transportDrainsOnceInOrder() = withNativeCore { bridge ->
        FfiMediaCommand.entries.forEach { bridge.requestMediaCommand(it) }
        assertEquals(FfiMediaCommand.entries, bridge.takeMediaCommands())
        assertTrue(bridge.takeMediaCommands().isEmpty())
    }

    @Test fun responseLimitRejectsRatherThanTruncating() {
        val max = 256 * 1024
        assertEquals(max, ByteArray(max).inputStream().readLyricsBody()?.size)
        assertNull(ByteArray(max + 1).inputStream().readLyricsBody())
    }

    @Test fun cacheIgnoresPositionButDistinguishesTrackAndCachesMisses() {
        val requests = mutableListOf<String>()
        val client = LrclibClient(
            url = { title, artist, album, duration -> "$title/$artist/$album/$duration" },
            fetch = { requests.add(it); if (it.startsWith("A")) byteArrayOf(1) else null },
            parse = { FfiLyricsDocument(emptyList(), "verse", false) },
            resolve = { doc, position, latency -> "${doc.plainFirstLine}:$position:$latency" },
        )
        assertEquals("verse:300:0", client.line(media))
        assertEquals("verse:900:0", client.line(media.copy(positionMs = 900u)))
        repeat(3) { assertNull(client.line(media.copy(title = "missing"))) }
        assertEquals(listOf("A & B/Artist/Album/60", "missing/Artist/Album/60"), requests)
    }

    @Test fun linkageErrorDegradesToNoLyrics() {
        val client = LrclibClient(
            url = { _, _, _, _ -> throw UnsatisfiedLinkError("missing") },
            fetch = { error("No URL should be fetched") },
        )
        assertNull(client.line(media))
    }

    @Test fun nativeLyricsEncodeTrackAndResolveSyncedLinesOffline() {
        val sampleJson = """{"syncedLyrics":"[00:00.00]Intro\n[00:01.00]Verse"}""".toByteArray()
        val client = LrclibClient(fetch = { url ->
            assertTrue(url.contains("track_name=A%20%26%20B"))
            sampleJson
        })
        assertEquals("Intro", client.line(media))
        assertEquals("Verse", client.line(media.copy(positionMs = 1500u)))
    }

    @Test fun lruEvictsColdTracksAndCachesFailures() {
        val requests = mutableListOf<String>()
        val client = LrclibClient(
            url = { title, _, _, _ -> title },
            fetch = { requests.add(it); throw java.io.IOException("offline") },
        )
        fun visit(id: Int) = assertNull(client.line(media.copy(title = id.toString())))
        repeat(16) { visit(it) }
        visit(0)
        visit(16)
        visit(0)
        visit(1)
        assertEquals(1, requests.count { it == "0" })
        assertEquals(2, requests.count { it == "1" })
    }

    @Test fun spectrumIgnoresDcAndNormalizesSignedComplexBins() {
        val bytes = ByteArray(128)
        bytes[0] = 127
        assertEquals(List(6) { 0f }, fftBands(bytes))
        bytes[2] = -128
        bytes[3] = 127
        bytes[127] = -80
        val bands = fftBands(bytes)
        assertEquals(6, bands.size)
        assertTrue(bands.all { it in 0f..1f })
        assertTrue(bands.first() > 0f && bands.last() > 0f)
    }

    @Test fun deniedCapturePulsesOnlyDuringPlayback() {
        val watcher = AudioVisualizerWatcher { false }
        val a = watcher.sample(true, 100)
        assertEquals(6, a.size)
        assertTrue(a.all { it in 0f..1f })
        assertNotEquals(a, watcher.sample(true, 200))
        assertEquals(List(6) { 0f }, watcher.sample(false, 300))
        watcher.close()
    }

    @Test fun revokedPermissionDegradesLikeDeniedCapture() {
        val revoked = AudioVisualizerWatcher { throw SecurityException() }
        assertEquals(AudioVisualizerWatcher { false }.sample(true, 200), revoked.sample(true, 200))
        assertEquals(List(6) { 0f }, revoked.sample(false, 500))
    }

    @Test fun onlyOngoingCallsPreemptAndRevocationDoesNotThrow() {
        assertTrue(isCall(true, "call", false, false))
        assertTrue(isCall(true, null, true, false))
        assertTrue(isCall(true, "service", false, true))
        assertFalse(isCall(false, "call", true, false))
        assertFalse(isCall(true, "transport", false, false))
        assertFalse(withSessionAccess { throw SecurityException() })
    }

    @Test fun playbackExtrapolatesAtReportedSpeedAndFreezesOnPause() {
        assertEquals(1800L, playbackPosition(300, 1000, 2000, 1.5f, true, 3000))
        assertEquals(300L, playbackPosition(300, 1000, 2000, 1.5f, false, 3000))
        assertEquals(900L, playbackPosition(300, 1000, 2000, 1.5f, true, 900))
    }
}
