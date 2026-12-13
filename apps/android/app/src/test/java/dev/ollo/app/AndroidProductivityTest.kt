package dev.ollo.app

import dev.ollo.app.bridge.NativeOlloCoreBridge
import dev.ollo.app.bridge.createOlloCoreBridgeFromStorage
import dev.ollo.app.storage.MAX_SHELF_FILE_BYTES
import dev.ollo.app.storage.OlloStorageRepository
import dev.ollo.app.storage.formatBytesCompact
import dev.ollo.app.storage.sanitizeAndroidShelfFilename
import dev.ollo.app.ui.IslandTickClock
import dev.ollo.app.watchers.captureClipboardText
import dev.ollo.app.watchers.isClipboardSensitive
import java.io.ByteArrayInputStream
import java.io.File
import java.io.InputStream
import java.nio.file.FileSystemException
import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeNoException
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import uniffi.ollo_ffi.FfiPlacement

class AndroidProductivityTest {
    @get:Rule val temp = TemporaryFolder()

    @Test
    fun rejectsUnsafeShelfNamesWithoutRewritingValidNames() {
        val invalid = listOf(
            "", " ", ".", "..", "../photo.jpg", "folder\\photo.jpg", "C:photo.jpg",
            "file\u0000.jpg", "file\n.jpg", "file\u007f.jpg", "CON.txt", "lPt1", "NUL .txt",
            "AUX", "COM¹.bin", "file.", "x".repeat(201), " ".repeat(200) + "x",
        )
        invalid.forEach { assertNull(it, sanitizeAndroidShelfFilename(it)) }
        assertEquals("résumé 2026.pdf", sanitizeAndroidShelfFilename("résumé 2026.pdf"))
        assertEquals("x".repeat(200), sanitizeAndroidShelfFilename("x".repeat(200)))
        assertEquals("1.5 KB", formatBytesCompact(1536))
    }

    @Test
    fun restartsWithLatestConfigAndScratchNotesIgnoringUncommittedTempFiles() {
        val initial = OlloStorageRepository(temp.root)
        initial.saveConfig("{}")
        initial.saveNotes("previous")
        withNativeCore { bridge ->
            bridge.setLocale("id-ID")
            bridge.setPlacement(FfiPlacement.NOTCH_SPLIT)
            bridge.setAutoShrinkFullscreen(false)
            bridge.updateNotes("Baris 1\r\nBaris 2")
            assertTrue(bridge.takeConfigDirty())
            assertTrue(bridge.takeNotesDirty())
            initial.saveConfig(bridge.exportConfigJson())
            initial.saveNotes(bridge.currentState().notesText)
        }
        File(temp.root, "notes.txt.tmp").writeText("interrupted")
        File(temp.root, "config.json.tmp").writeText("interrupted")

        val restarted = OlloStorageRepository(temp.root)
        val config = restarted.loadConfig()
        assertEquals("Baris 1\nBaris 2", restarted.loadNotes())
        createOlloCoreBridgeFromStorage(config, restarted.loadNotes()).use { bridge ->
            assertTrue(bridge is NativeOlloCoreBridge)
            val restored = bridge.currentState()
            assertEquals("id-ID", restored.localeTag)
            assertEquals(FfiPlacement.NOTCH_SPLIT, restored.config.placement)
            assertFalse(restored.config.autoShrinkFullscreen)
            assertEquals("Baris 1\nBaris 2", restored.notesText)
        }
    }

    @Test
    fun stagesReloadsExportsAndRemovesOnlySandboxCopies() {
        val repository = OlloStorageRepository(temp.root)
        val original = File(temp.root, "original.txt").apply { writeText("hello") }
        val item = requireNotNull(repository.stageShelfFile("original.txt", "text/plain") {
            original.inputStream()
        })
        repository.saveShelfIndex(listOf(item))
        val restarted = OlloStorageRepository(temp.root)
        assertEquals(listOf(item), restarted.loadShelfIndex())
        withNativeCore { bridge ->
            assertEquals(1u, bridge.stageShelfItem(item).shelfCount)
            bridge.requestShelfExport(item.id)
            val exported = bridge.takeShelfExports().single()
            val copy = requireNotNull(restarted.resolveShelfFile(exported.safeRelPath))
            assertEquals("hello", copy.readText())

            val outside = item.copy(safeRelPath = "../original.txt")
            assertNull(restarted.resolveShelfFile(outside.safeRelPath))
            assertFalse(restarted.deleteShelfFile(outside))

            bridge.removeShelfItem(item.id)
            restarted.saveShelfIndex(bridge.currentState().shelfItems)
            assertTrue(restarted.deleteShelfFile(bridge.takeRemovedShelfItems().single()))
            assertFalse(copy.exists())
            assertEquals("hello", original.readText())
            assertTrue(restarted.loadShelfIndex().isEmpty())
        }
    }

    @Test
    fun oversizedCopyLeavesNoShelfFile() {
        val repository = OlloStorageRepository(temp.root)
        val oversized = object : InputStream() {
            private var remaining = MAX_SHELF_FILE_BYTES + 1
            override fun read(): Int = error("Use bulk reads")
            override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
                if (remaining == 0L) return -1
                val size = minOf(remaining, length.toLong()).toInt()
                remaining -= size
                return size
            }
        }
        assertNull(repository.stageShelfFile("huge.bin", "application/octet-stream") { oversized })
        assertTrue(File(temp.root, "shelf").listFiles().orEmpty().isEmpty())
    }

    @Test
    fun recoveryKeepsIndexedCopiesAndDiscardsInterruptedCopies() {
        val repository = OlloStorageRepository(temp.root)
        val saved = requireNotNull(repository.stageShelfFile("saved.txt", "text/plain") {
            ByteArrayInputStream(byteArrayOf(1))
        })
        val interrupted = requireNotNull(repository.stageShelfFile("unfinished.txt", "text/plain") {
            ByteArrayInputStream(byteArrayOf(2))
        })
        repository.saveShelfIndex(listOf(saved))
        repository.discardInterruptedCopies(repository.loadShelfIndex())
        assertTrue(repository.resolveShelfFile(saved.safeRelPath)?.isFile == true)
        assertFalse(repository.resolveShelfFile(interrupted.safeRelPath)?.exists() == true)
    }

    @Test
    fun canonicalCheckRejectsAShelfSymlinkPointingOutsideTheSandbox() {
        val external = temp.newFolder("other")
        val original = File(external, "original.txt").apply { writeText("keep me") }
        try {
            Files.createSymbolicLink(File(temp.root, "shelf").toPath(), external.toPath())
        } catch (unsupported: UnsupportedOperationException) {
            assumeNoException(unsupported)
        } catch (denied: FileSystemException) {
            assumeNoException(denied)
        }
        val repository = OlloStorageRepository(temp.root)
        assertNull(repository.resolveShelfFile("original.txt"))
        assertNull(repository.stageShelfFile("another.txt", "text/plain") { original.inputStream() })
        assertEquals("keep me", original.readText())
    }

    @Test
    fun markedClipsOtpsAndTokensNeverEnterClipboardHistoryAsRawText() {
        val clips = listOf(
            true to "arbitrary private text",
            false to "839-102",
            false to "Kode verifikasi: 472901",
            false to "github_pat_synthetic",
            false to "eyJheader.body.signature",
            false to "api_key = synthetic",
        )
        withNativeCore { bridge ->
            clips.forEach { (marked, secret) ->
                assertTrue(isClipboardSensitive(marked, secret))
                val entry = captureClipboardText(bridge, marked, secret, 42L).clipboard.single()
                assertTrue(entry.redacted)
                assertEquals("", entry.preview)
                bridge.copyClipboardEntry(entry.id)
                assertTrue(bridge.takeClipboardRequests().isEmpty())
            }
            assertFalse(isClipboardSensitive(false, "Planning notes"))
            val normal = captureClipboardText(bridge, false, "Planning notes", 43L).clipboard.first()
            bridge.copyClipboardEntry(normal.id)
            assertEquals(listOf("Planning notes"), bridge.takeClipboardRequests())
        }
    }

    @Test
    fun animationAndOneSecondTicksShareElapsedTimeAndPauseStopsTheCountdown() {
        val clock = IslandTickClock()
        withNativeCore { bridge ->
            bridge.togglePomodoro()
            clock.runningChanged(true, 100L)
            bridge.tick(clock.elapsed(120L), 120L)
            assertEquals(1499u, bridge.tick(clock.elapsed(1100L), 1100L).pomodoroRemainingSecs)
            assertEquals(0u, clock.elapsed(1100L))

            bridge.togglePomodoro()
            clock.runningChanged(false, 1500L)
            assertEquals(1499u, bridge.tick(clock.elapsed(5000L), 5000L).pomodoroRemainingSecs)
            assertEquals(1500u, bridge.resetPomodoro().pomodoroRemainingSecs)
            assertFalse(bridge.currentState().pomodoroRunning)
        }
    }
}
