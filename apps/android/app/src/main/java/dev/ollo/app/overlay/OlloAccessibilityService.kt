package dev.ollo.app.overlay

import android.accessibilityservice.AccessibilityService
import android.graphics.PixelFormat
import android.view.Gravity
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.ComposeView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.setViewTreeLifecycleOwner
import androidx.savedstate.SavedStateRegistry
import androidx.savedstate.SavedStateRegistryController
import androidx.savedstate.SavedStateRegistryOwner
import androidx.savedstate.setViewTreeSavedStateRegistryOwner
import dev.ollo.app.bridge.FallbackOlloCoreBridge
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.ui.OlloIslandOverlay

/**
 * Non-focus-stealing Android overlay host using TYPE_ACCESSIBILITY_OVERLAY.
 * Screen window content retrieval remains disabled (`canRetrieveWindowContent="false"`).
 */
class OlloAccessibilityService : AccessibilityService(), LifecycleOwner, SavedStateRegistryOwner {

    private val lifecycleRegistry = LifecycleRegistry(this)
    private val savedStateController = SavedStateRegistryController.create(this)
    private var windowManager: WindowManager? = null
    private var overlayView: ComposeView? = null
    private val bridge: OlloCoreBridge = FallbackOlloCoreBridge()
    private var uiState by mutableStateOf(bridge.currentState())

    override val lifecycle: Lifecycle
        get() = lifecycleRegistry

    override val savedStateRegistry: SavedStateRegistry
        get() = savedStateController.savedStateRegistry

    override fun onServiceConnected() {
        super.onServiceConnected()
        savedStateController.performRestore(null)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_CREATE)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_START)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)

        val wm = getSystemService(WINDOW_SERVICE) as? WindowManager ?: return
        windowManager = wm

        val params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
            layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        }

        val view = ComposeView(this).apply {
            setViewTreeLifecycleOwner(this@OlloAccessibilityService)
            setViewTreeSavedStateRegistryOwner(this@OlloAccessibilityService)
            setContent {
                OlloIslandOverlay(
                    uiState = uiState,
                    onToggleExpand = { uiState = bridge.toggleExpanded() },
                )
            }
        }
        overlayView = view
        wm.addView(view, params)
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        // Phase 0: Intentionally passive until explicit opt-in triggers are added.
    }

    override fun onInterrupt() {
        // Required override.
    }

    override fun onDestroy() {
        overlayView?.let { view ->
            windowManager?.removeViewImmediate(view)
        }
        overlayView = null
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_PAUSE)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_STOP)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_DESTROY)
        super.onDestroy()
    }
}
