package dev.ollo.app.ui

import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.withFrameMillis
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.OlloIslandUiState
import kotlinx.coroutines.delay

@Composable
internal fun rememberOlloIslandState(
    bridge: OlloCoreBridge,
    state: MutableState<OlloIslandUiState> = remember(bridge) { mutableStateOf(bridge.currentState()) },
): MutableState<OlloIslandUiState> {
    if (state.value.isAnimating) {
        LaunchedEffect(bridge, state) {
            var lastFrameMs = SystemClock.uptimeMillis()
            while (state.value.isAnimating) {
                val nowMs = withFrameMillis { SystemClock.uptimeMillis() }
                if (!state.value.isAnimating) break
                state.value = bridge.tick((nowMs - lastFrameMs).toUInt(), nowMs)
                lastFrameMs = nowMs
            }
        }
    }
    state.value.nextTickAtMs?.let { deadline ->
        LaunchedEffect(bridge, state, deadline) {
            delay((deadline - SystemClock.uptimeMillis()).coerceAtLeast(0))
            if (state.value.nextTickAtMs == deadline) {
                state.value = bridge.tick(0u, SystemClock.uptimeMillis())
            }
        }
    }
    return state
}
