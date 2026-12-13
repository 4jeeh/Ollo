package dev.ollo.app.storage

import android.content.ActivityNotFoundException
import android.app.Application
import android.content.Intent
import android.net.Uri
import android.os.SystemClock
import android.util.Log
import androidx.compose.runtime.mutableStateOf
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.bridge.createOlloCoreBridgeFromStorage
import dev.ollo.app.ui.IslandTickClock
import dev.ollo.app.watchers.writeClipboardRequests
import java.io.IOException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiFeatureFlag
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShelfEntry

private const val TAG = "OlloStorage"

// Hosts acquire and release on the main thread. Only the application context outlives a host.
internal object OlloSharedStore {
    private val opening = Mutex()
    private var current: OlloRuntime? = null

    suspend fun acquire(app: Application): OlloRuntime = opening.withLock {
        current?.let {
            it.retain()
            return@withLock it
        }
        val (repository, config, notes, entries) = withContext(Dispatchers.IO) {
            val storage = OlloStorageRepository(app.filesDir)
            val entries = readOrDefault<List<FfiShelfEntry>?>(null, storage::loadShelfIndex)
            if (entries != null) readOrDefault(Unit) { storage.discardInterruptedCopies(entries) }
            StoredData(
                storage,
                readOrDefault("", storage::loadConfig),
                readOrDefault("", storage::loadNotes),
                entries.orEmpty(),
            )
        }
        val locale = app.resources.configuration.locales[0].toLanguageTag()
        val bridge = createOlloCoreBridgeFromStorage(config, notes, locale)
        try {
            // Disabling the feature must not erase previously staged files across a restart.
            val shelfEnabled = bridge.currentState().config.fileShelf
            if (!shelfEnabled && entries.isNotEmpty()) bridge.setFeatureFlag(FfiFeatureFlag.FILE_SHELF, true)
            entries.forEach(bridge::stageShelfItem)
            if (!shelfEnabled) bridge.setFeatureFlag(FfiFeatureFlag.FILE_SHELF, false)
            bridge.takeConfigDirty()
            OlloRuntime(app, repository, bridge) { current = null }.also { current = it }
        } catch (failure: Throwable) {
            bridge.close()
            throw failure
        }
    }

    private data class StoredData(
        val repository: OlloStorageRepository,
        val config: String,
        val notes: String,
        val entries: List<FfiShelfEntry>,
    )

    private fun <T> readOrDefault(default: T, read: () -> T): T = try {
        read()
    } catch (_: IOException) {
        Log.w(TAG, "Could not read saved Ollo data")
        default
    } catch (_: IllegalArgumentException) {
        Log.w(TAG, "Saved Ollo data was malformed")
        default
    }
}

internal class OlloRuntime(
    private val app: Application,
    private val repository: OlloStorageRepository,
    val bridge: OlloCoreBridge,
    private val onClose: () -> Unit,
) {
    val state = mutableStateOf(bridge.currentState())
    val clock = IslandTickClock()
    val sharingIn = mutableStateOf(false)
    val shareResult = mutableStateOf<ShareResult?>(null)
    val storageError = mutableStateOf(false)

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private val intake = Mutex()
    private var references = 1
    private var writer: Job? = null
    private var pending = PendingWrites()
    private var notchWidthDp = 0f
    private var fullscreen = false

    data class ShareResult(val added: Int, val incomplete: Boolean)

    private data class PendingWrites(
        val config: String? = null,
        val notes: String? = null,
        val shelf: List<FfiShelfEntry>? = null,
        val removals: List<FfiShelfEntry> = emptyList(),
    )

    fun retain() {
        references++
    }

    fun release() {
        if (--references == 0) {
            scope.cancel()
            try {
                bridge.close()
            } finally {
                onClose()
            }
        }
    }

    fun publish(next: OlloIslandUiState) {
        if (state.value.pomodoroRunning != next.pomodoroRunning) {
            clock.runningChanged(next.pomodoroRunning, SystemClock.uptimeMillis())
        }
        state.value = next
    }

    fun setPlacement(placement: FfiPlacement) = mutate { setPlacement(placement, notchWidthDp) }

    fun setFeatureFlag(flag: FfiFeatureFlag, enabled: Boolean) {
        mutate {
            val next = setFeatureFlag(flag, enabled)
            if (flag == FfiFeatureFlag.PRIVACY_REDACTION && enabled) clearClipboard() else next
        }
    }

    fun updateOverlayInsets(notchWidthDp: Float, fullscreen: Boolean) {
        if (this.notchWidthDp != notchWidthDp) {
            this.notchWidthDp = notchWidthDp
            setPlacement(state.value.config.placement)
        }
        if (this.fullscreen != fullscreen) {
            this.fullscreen = fullscreen
            publish(bridge.setFullscreenSuppressed(fullscreen))
        }
    }

    fun mutate(action: OlloCoreBridge.() -> OlloIslandUiState) {
        val old = state.value
        val next = bridge.action()
        publish(next)
        val config = if (bridge.takeConfigDirty()) bridge.exportConfigJson() else null
        val notes = if (bridge.takeNotesDirty()) next.notesText else null
        val shelf = next.shelfItems.takeIf { it != old.shelfItems }
        if (config != null || notes != null || shelf != null) {
            pending = PendingWrites(
                config ?: pending.config, notes ?: pending.notes, shelf ?: pending.shelf,
                pending.removals + bridge.takeRemovedShelfItems(),
            )
            if (writer?.isActive != true) writer = launchOwned(::savePending)
        }
    }

    fun acceptSharedFiles(uris: List<Uri>) {
        if (uris.isEmpty()) return
        launchOwned {
            intake.withLock {
                if (!state.value.config.fileShelf) {
                    shareResult.value = ShareResult(0, incomplete = true)
                    return@withLock
                }
                var added = 0
                sharingIn.value = true
                publish(bridge.setDragHover(true, uris.size.toUInt(), SystemClock.uptimeMillis()))
                try {
                    for (uri in uris) {
                        if (!canStage()) break
                        val entry = withContext(Dispatchers.IO) {
                            shelfIo { repository.stageSharedUri(app.contentResolver, uri) }
                        } ?: continue
                        if (canStage()) mutate { stageShelfItem(entry) }
                        if (state.value.shelfItems.any { it.id == entry.id }) added++
                        else withContext(Dispatchers.IO) { shelfIo { repository.deleteShelfFile(entry) } }
                    }
                } finally {
                    publish(bridge.setDragHover(false, 0u, SystemClock.uptimeMillis()))
                    sharingIn.value = false
                    shareResult.value = ShareResult(added, incomplete = added < uris.size)
                }
                if (added > 0) publish(bridge.selectTab(FfiActiveTab.SHELF))
            }
        }
    }

    fun shareShelfItem(id: String) {
        publish(bridge.requestShelfExport(id))
        val entry = bridge.takeShelfExports().lastOrNull() ?: return
        launchOwned {
            val chooser = withContext(Dispatchers.IO) { shelfIo { repository.createShareIntent(app, entry) } }
            if (chooser == null) {
                storageError.value = true
                return@launchOwned
            }
            try {
                app.startActivity(chooser.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            } catch (_: ActivityNotFoundException) {
                storageError.value = true
            }
        }
    }

    fun copyClipboardEntry(id: ULong) {
        publish(bridge.copyClipboardEntry(id))
        writeClipboardRequests(app, bridge)
    }

    private fun canStage(): Boolean =
        state.value.config.fileShelf && state.value.shelfItems.size < MAX_SHELF_ITEMS

    private fun launchOwned(work: suspend () -> Unit): Job {
        retain()
        return scope.launch {
            try {
                work()
            } finally {
                release()
            }
        }
    }

    private suspend fun savePending() {
        while (pending != PendingWrites()) {
            val batch = pending
            pending = PendingWrites()
            val failed = withContext(Dispatchers.IO) {
                val config = batch.config?.takeUnless { save { repository.saveConfig(it) } }
                val notes = batch.notes?.takeUnless { save { repository.saveNotes(it) } }
                val shelf = batch.shelf?.takeUnless { entries -> save { repository.saveShelfIndex(entries) } }
                val removals = if (shelf == null) {
                    batch.removals.filterNot { entry -> shelfIo { repository.deleteShelfFile(entry) } == true }
                } else batch.removals
                PendingWrites(config, notes, shelf, removals)
            }
            if (failed != PendingWrites()) {
                storageError.value = true
                val newer = pending != PendingWrites()
                pending = PendingWrites(
                    pending.config ?: failed.config, pending.notes ?: failed.notes,
                    pending.shelf ?: failed.shelf, failed.removals + pending.removals,
                )
                if (!newer) return
            } else {
                storageError.value = false
            }
        }
    }

    private fun save(write: () -> Unit): Boolean = shelfIo(write) != null

    private fun <T> shelfIo(action: () -> T): T? = try {
        action()
    } catch (_: IOException) {
        Log.w(TAG, "Could not complete a storage operation")
        null
    } catch (_: SecurityException) {
        Log.w(TAG, "Storage access was denied")
        null
    } catch (_: IllegalArgumentException) {
        Log.w(TAG, "Invalid shared file")
        null
    }
}
