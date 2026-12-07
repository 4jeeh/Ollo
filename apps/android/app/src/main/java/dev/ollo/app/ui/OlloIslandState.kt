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
                val dtMs = (nowMs - lastFrameMs).coerceAtLeast(0L).toUInt()
                state.value = bridge.tick(dtMs, nowMs)
                lastFrameMs = nowMs
            }
        }
    }
    state.value.nextTickAtMs?.let { deadline ->
        LaunchedEffect(bridge, state, deadline) {
            while (state.value.nextTickAtMs == deadline) {
                val remainingMs = deadline - SystemClock.uptimeMillis()
                if (remainingMs > 0L) {
                    delay(remainingMs)
                } else {
                    state.value = bridge.tick(0u, SystemClock.uptimeMillis())
                    if (state.value.nextTickAtMs == deadline) break
                }
            }
        }
    }
    return state
}
