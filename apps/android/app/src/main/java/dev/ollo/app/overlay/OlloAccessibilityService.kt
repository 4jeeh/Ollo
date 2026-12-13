package dev.ollo.app.overlay

import android.accessibilityservice.AccessibilityService
import android.content.res.Configuration
import android.graphics.PixelFormat
import android.view.Gravity
import android.view.WindowInsets
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.LocalDensity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.setViewTreeLifecycleOwner
import androidx.savedstate.SavedStateRegistry
import androidx.savedstate.SavedStateRegistryController
import androidx.savedstate.SavedStateRegistryOwner
import androidx.savedstate.setViewTreeSavedStateRegistryOwner
import androidx.lifecycle.lifecycleScope
import dev.ollo.app.storage.OlloRuntime
import dev.ollo.app.storage.OlloSharedStore
import dev.ollo.app.ui.OlloIslandHost
import dev.ollo.app.ui.rememberOlloIslandState
import dev.ollo.app.watchers.IslandWatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

/**
 * Non-focus-stealing Android overlay host using TYPE_ACCESSIBILITY_OVERLAY.
 * Screen window content retrieval remains disabled (`canRetrieveWindowContent="false"`).
 */
class OlloAccessibilityService : AccessibilityService(), LifecycleOwner, SavedStateRegistryOwner {
    internal companion object {
        var overlayVisible by mutableStateOf(false)
            private set
    }

    private val lifecycleRegistry = LifecycleRegistry(this)
    private val savedStateController = SavedStateRegistryController.create(this)
    private var windowManager: WindowManager? = null
    private var overlayView: ComposeView? = null
    private var runtime: OlloRuntime? = null
    private var connecting: Job? = null
    private var displayRevision by mutableIntStateOf(0)
    private var watchers: IslandWatchers? = null

    override val lifecycle: Lifecycle
        get() = lifecycleRegistry

    override val savedStateRegistry: SavedStateRegistry
        get() = savedStateController.savedStateRegistry

    override fun onCreate() {
        super.onCreate()
        savedStateController.performRestore(null)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_CREATE)
    }

    override fun onServiceConnected() {
        super.onServiceConnected()
        if (overlayView != null || connecting?.isActive == true) return
        connecting = lifecycleScope.launch {
            val shared = OlloSharedStore.acquire(application)
            runtime = shared
            attachOverlay(shared)
        }
    }

    private fun attachOverlay(shared: OlloRuntime) {
        val wm = getSystemService(WindowManager::class.java) ?: return
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)

        val initialBounds = overlayBoundsPx(shared.state.value, resources.displayMetrics.density, wm.currentWindowMetrics)
        var appliedBounds = initialBounds
        val params = WindowManager.LayoutParams(
            initialBounds.width,
            initialBounds.height,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
            x = initialBounds.centerOffsetX
            y = initialBounds.topMargin
            setFitInsetsTypes(0)
            layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        }

        val view = ComposeView(this).apply {
            setViewTreeLifecycleOwner(this@OlloAccessibilityService)
            setViewTreeSavedStateRegistryOwner(this@OlloAccessibilityService)
            setOnApplyWindowInsetsListener { _, insets ->
                displayRevision++
                val notchWidth = insets.displayCutout?.boundingRectTop?.width() ?: 0
                shared.updateOverlayInsets(
                    notchWidth / resources.displayMetrics.density,
                    fullscreen = !insets.isVisible(WindowInsets.Type.statusBars()),
                )
                insets
            }
            setContent {
                val uiState = rememberOlloIslandState(shared)
                val density = LocalDensity.current.density
                val metrics = remember(displayRevision) { wm.currentWindowMetrics }
                val bounds = overlayBoundsPx(uiState.value, density, metrics)
                SideEffect {
                    if (bounds != appliedBounds) {
                        params.width = bounds.width
                        params.height = bounds.height
                        params.x = bounds.centerOffsetX
                        params.y = bounds.topMargin
                        wm.updateViewLayout(this, params)
                        appliedBounds = bounds
                    }
                }
                OlloIslandHost(shared, uiState)
            }
        }
        wm.addView(view, params)
        windowManager = wm
        overlayView = view
        overlayVisible = true
        watchers = IslandWatchers(this, shared.bridge, shared::publish).also { it.start() }
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        displayRevision++
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) = Unit

    override fun onInterrupt() = Unit

    override fun onDestroy() {
        connecting?.cancel()
        try {
            watchers?.close()
        } finally {
            try {
                removeOverlay()
            } finally {
                watchers = null
                try {
                    runtime?.updateOverlayInsets(0f, fullscreen = false)
                    runtime?.release()
                    runtime = null
                } finally {
                    super.onDestroy()
                }
            }
        }
    }

    private fun removeOverlay() {
        overlayVisible = false
        try {
            lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_DESTROY)
        } finally {
            val view = overlayView
            overlayView = null
            val wm = windowManager
            windowManager = null
            if (view != null) {
                view.disposeComposition()
                wm?.removeViewImmediate(view)
            }
        }
    }
}
