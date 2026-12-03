package dev.ollo.app.overlay

import android.accessibilityservice.AccessibilityService
import android.graphics.PixelFormat
import android.view.Gravity
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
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
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.createOlloCoreBridge
import dev.ollo.app.ui.OlloIslandOverlay
import dev.ollo.app.ui.rememberOlloIslandState

/**
 * Non-focus-stealing Android overlay host using TYPE_ACCESSIBILITY_OVERLAY.
 * Screen window content retrieval remains disabled (`canRetrieveWindowContent="false"`).
 */
class OlloAccessibilityService : AccessibilityService(), LifecycleOwner, SavedStateRegistryOwner {

    private val lifecycleRegistry = LifecycleRegistry(this)
    private val savedStateController = SavedStateRegistryController.create(this)
    private var windowManager: WindowManager? = null
    private var overlayView: ComposeView? = null
    private lateinit var bridge: OlloCoreBridge

    override val lifecycle: Lifecycle
        get() = lifecycleRegistry

    override val savedStateRegistry: SavedStateRegistry
        get() = savedStateController.savedStateRegistry

    override fun onCreate() {
        super.onCreate()
        bridge = createOlloCoreBridge()
        savedStateController.performRestore(null)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_CREATE)
    }

    override fun onServiceConnected() {
        super.onServiceConnected()
        if (overlayView != null) return

        val wm = getSystemService(WINDOW_SERVICE) as? WindowManager ?: return
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)

        val initialBounds = overlayBoundsPx(bridge.currentState(), resources.displayMetrics.density)
        var appliedBounds = initialBounds
        val params = WindowManager.LayoutParams(
            initialBounds.width,
            initialBounds.height,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
            y = initialBounds.topMargin
            layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        }

        val view = ComposeView(this).apply {
            setViewTreeLifecycleOwner(this@OlloAccessibilityService)
            setViewTreeSavedStateRegistryOwner(this@OlloAccessibilityService)
            setContent {
                var uiState by rememberOlloIslandState(bridge)
                val bounds = overlayBoundsPx(uiState, LocalDensity.current.density)
                SideEffect {
                    if (bounds != appliedBounds) {
                        params.width = bounds.width
                        params.height = bounds.height
                        params.y = bounds.topMargin
                        wm.updateViewLayout(this, params)
                        appliedBounds = bounds
                    }
                }
                OlloIslandOverlay(
                    uiState = uiState,
                    onToggleExpand = { uiState = bridge.toggleExpanded() },
                )
            }
        }
        wm.addView(view, params)
        windowManager = wm
        overlayView = view
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) = Unit

    override fun onInterrupt() = Unit

    override fun onDestroy() {
        try {
            lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_DESTROY)
            overlayView?.let { windowManager?.removeViewImmediate(it) }
        } finally {
            overlayView = null
            windowManager = null
            try {
                bridge.close()
            } finally {
                super.onDestroy()
            }
        }
    }
}
