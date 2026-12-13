package dev.ollo.app.overlay

import android.accessibilityservice.AccessibilityService
import android.content.res.Configuration
import android.graphics.PixelFormat
import android.os.Build
import android.view.Gravity
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.WindowInsets
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.widget.FrameLayout
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.DisposableEffect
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
import dev.ollo.app.ui.olloColors
import dev.ollo.app.ui.rememberOlloIslandState
import dev.ollo.app.watchers.IslandWatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import uniffi.ollo_ffi.FfiActiveTab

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
    private var overlayView: FrameLayout? = null
    private var composeView: ComposeView? = null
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
            overlayWindowFlags(isExpanded = false, assistantInputOpen = false),
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
            x = initialBounds.centerOffsetX
            y = initialBounds.topMargin
            setFitInsetsTypes(0)
            layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        }

        fun closeAssistant() {
            val state = shared.state.value
            if (state.isExpanded && state.assistantInputOpen) {
                shared.publish(shared.bridge.toggleAssistantInput(false))
            }
        }
        val root = object : FrameLayout(this) {
            override fun dispatchKeyEventPreIme(event: KeyEvent): Boolean {
                if (handleBackKey(event)) return true
                return super.dispatchKeyEventPreIme(event)
            }

            override fun dispatchKeyEvent(event: KeyEvent): Boolean {
                if (handleBackKey(event)) return true
                return super.dispatchKeyEvent(event)
            }

            override fun dispatchTouchEvent(event: MotionEvent): Boolean {
                if (event.action == MotionEvent.ACTION_OUTSIDE) {
                    closeAssistant()
                    return true
                }
                return super.dispatchTouchEvent(event)
            }

            private fun handleBackKey(event: KeyEvent): Boolean {
                val state = shared.state.value
                if (event.keyCode != KeyEvent.KEYCODE_BACK || !state.isExpanded || !state.assistantInputOpen) return false
                if (event.action == KeyEvent.ACTION_UP && !event.isCanceled) closeAssistant()
                return true
            }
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
                val state = uiState.value
                val inputOpen = state.assistantInputOpen && state.activeTab == FfiActiveTab.COMPANION
                val flags = overlayWindowFlags(state.isExpanded, inputOpen)
                val bounds = overlayBoundsPx(state, density, metrics)
                SideEffect {
                    if (bounds != appliedBounds || params.flags != flags) {
                        params.width = bounds.width
                        params.height = bounds.height
                        params.x = bounds.centerOffsetX
                        params.y = bounds.topMargin
                        params.flags = flags
                        wm.updateViewLayout(root, params)
                        appliedBounds = bounds
                    }
                }
                if (Build.VERSION.SDK_INT >= 33 && state.isExpanded && inputOpen) {
                    DisposableEffect(Unit) {
                        val dispatcher = root.findOnBackInvokedDispatcher()
                        val callback = OnBackInvokedCallback { closeAssistant() }
                        dispatcher?.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_OVERLAY, callback)
                        onDispose { dispatcher?.unregisterOnBackInvokedCallback(callback) }
                    }
                }
                MaterialTheme(colorScheme = olloColors) {
                    OlloIslandHost(shared, uiState)
                }
            }
        }
        root.addView(view)
        wm.addView(root, params)
        windowManager = wm
        overlayView = root
        composeView = view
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
                    runtime?.let { shared ->
                        if (shared.state.value.assistantInputOpen) shared.publish(shared.bridge.toggleAssistantInput(false))
                    }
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
            val composition = composeView
            composeView = null
            val wm = windowManager
            windowManager = null
            if (view != null) {
                composition?.disposeComposition()
                wm?.removeViewImmediate(view)
            }
        }
    }
}
