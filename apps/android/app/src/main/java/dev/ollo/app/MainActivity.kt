package dev.ollo.app

import android.Manifest
import android.content.ContentResolver
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.BadParcelableException
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.core.content.IntentCompat
import androidx.lifecycle.lifecycleScope
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import dev.ollo.app.overlay.OlloAccessibilityService
import dev.ollo.app.storage.MAX_SHELF_ITEMS
import dev.ollo.app.storage.OlloRuntime
import dev.ollo.app.storage.OlloSharedStore
import dev.ollo.app.ui.OlloIslandHost
import dev.ollo.app.ui.OlloSettingsPanel
import dev.ollo.app.ui.olloAndroidString
import dev.ollo.app.ui.rememberOlloIslandState
import dev.ollo.app.watchers.captureForegroundClipboard
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private var runtime by mutableStateOf<OlloRuntime?>(null)
    private var micGranted by mutableStateOf(false)
    private var opening: Job? = null
    private val pendingShares = ArrayDeque<List<Uri>>()
    private val micPermission = registerForActivityResult(ActivityResultContracts.RequestPermission()) {
        micGranted = it
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) receiveShare(intent)
        opening = lifecycleScope.launch {
            val shared = OlloSharedStore.acquire(application)
            runtime = shared
            pendingShares.forEach(shared::acceptSharedFiles)
            pendingShares.clear()
        }
        setContent {
            MaterialTheme(colorScheme = settingsColors) {
                Box(
                    Modifier.fillMaxSize().background(Color(Colors.BG_OBSIDIAN))
                        .windowInsetsPadding(WindowInsets.safeDrawing),
                    contentAlignment = Alignment.TopCenter,
                ) {
                    runtime?.let { SettingsContent(it) }
                }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        micGranted = checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        receiveShare(intent)
    }

    private fun receiveShare(intent: Intent) {
        val uris = intent.sharedFileUris()
        if (uris.isEmpty()) return
        val shared = runtime
        if (shared != null) shared.acceptSharedFiles(uris)
        else if (pendingShares.size < MAX_SHELF_ITEMS) pendingShares.addLast(uris)
    }

    @Composable
    private fun SettingsContent(shared: OlloRuntime) {
        val (localeTag, expanded) = remember(shared) {
            derivedStateOf { shared.state.value.run { localeTag to isExpanded } }
        }.value
        val captureClipboard = {
            if (hasWindowFocus()) captureForegroundClipboard(this, shared.bridge)?.let(shared::publish)
            Unit
        }
        Column(
            Modifier.widthIn(max = Geometry.SETTINGS_WIDTH_DP.dp).fillMaxWidth()
                .verticalScroll(rememberScrollState()).padding(Spacing.LG_DP.dp),
            verticalArrangement = Arrangement.spacedBy(Spacing.MD_DP.dp),
        ) {
            if (!OlloAccessibilityService.overlayVisible) {
                OlloIslandHost(shared, rememberOlloIslandState(shared), onCaptureClipboard = captureClipboard)
            } else {
                val reserved = if (expanded) Geometry.EXPANDED_HEIGHT_DP else Geometry.MIN_TOUCH_TARGET_DP
                Spacer(Modifier.height(reserved.dp))
            }
            val result = shared.shareResult.value
            val status = when {
                shared.sharingIn.value -> olloAndroidString(localeTag, R.string.shelf_importing)
                result?.incomplete == true -> olloAndroidString(localeTag, R.string.shelf_import_incomplete, result.added)
                result != null -> olloAndroidString(localeTag, R.string.shelf_import_result, result.added)
                else -> null
            }
            if (status != null) Text(status, Modifier.semantics { liveRegion = LiveRegionMode.Polite })
            if (shared.storageError.value) {
                Text(olloAndroidString(localeTag, R.string.storage_error), color = Color(Colors.ACCENT_CRIMSON))
            }
            OlloSettingsPanel(
                shared, micGranted,
                onRequestMic = { micPermission.launch(Manifest.permission.RECORD_AUDIO) },
                onCaptureClipboard = captureClipboard,
            )
            if (!OlloAccessibilityService.overlayVisible) {
                TextButton(onClick = { startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)) }) {
                    Text(olloAndroidString(localeTag, R.string.enable_overlay))
                }
            }
            TextButton(onClick = { startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)) }) {
                Text(shared.bridge.localize("ollo-media-permission-required"))
            }
        }
    }

    override fun onDestroy() {
        opening?.cancel()
        val shared = runtime
        runtime = null
        try {
            super.onDestroy()
        } finally {
            shared?.release()
        }
    }
}

private fun Intent.sharedFileUris(): List<Uri> {
    if (action != Intent.ACTION_SEND && action != Intent.ACTION_SEND_MULTIPLE) return emptyList()
    return try {
        val streams: List<*> = if (action == Intent.ACTION_SEND_MULTIPLE) {
            IntentCompat.getParcelableArrayListExtra(this, Intent.EXTRA_STREAM, Uri::class.java).orEmpty()
        } else {
            listOfNotNull(IntentCompat.getParcelableExtra(this, Intent.EXTRA_STREAM, Uri::class.java))
        }
        val clips = clipData
        val clipUris = (0 until (clips?.itemCount ?: 0)).asSequence().mapNotNull { clips?.getItemAt(it)?.uri }
        (streams.asSequence().filterIsInstance<Uri>() + clipUris)
            .filter { it.scheme == ContentResolver.SCHEME_CONTENT }
            .distinct()
            .take(MAX_SHELF_ITEMS + 1)
            .toList()
    } catch (_: BadParcelableException) {
        emptyList()
    }
}

private val settingsColors = darkColorScheme(
    primary = Color(Colors.ACCENT_EMERALD),
    onPrimary = Color(Colors.BG_OBSIDIAN),
    secondaryContainer = Color(Colors.BG_ELEVATED),
    onSecondaryContainer = Color(Colors.TEXT_PRIMARY),
    surface = Color(Colors.BG_OBSIDIAN),
    onSurface = Color(Colors.TEXT_PRIMARY),
    onSurfaceVariant = Color(Colors.TEXT_SECONDARY),
    outline = Color(Colors.TEXT_MUTED),
    error = Color(Colors.ACCENT_CRIMSON),
)
