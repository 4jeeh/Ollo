package dev.ollo.app.ui

import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.withFrameMillis
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.storage.OlloRuntime
import kotlinx.coroutines.delay

internal class IslandTickClock {
    private var lastTickMs: Long? = null

    fun runningChanged(running: Boolean, nowMs: Long) {
        lastTickMs = nowMs.takeIf { running }
    }

    fun elapsed(nowMs: Long): UInt {
        val previous = lastTickMs ?: return 0u
        lastTickMs = maxOf(previous, nowMs)
        return (nowMs - previous).coerceIn(0L, UInt.MAX_VALUE.toLong()).toUInt()
    }
}

@Composable
internal fun rememberOlloIslandState(runtime: OlloRuntime): MutableState<OlloIslandUiState> {
    val bridge = runtime.bridge
    val state = runtime.state
    LaunchedEffect(bridge, state, state.value.pomodoroRunning) {
        while (state.value.pomodoroRunning) {
            delay(1000L)
            if (!state.value.pomodoroRunning) break
            val nowMs = SystemClock.uptimeMillis()
            runtime.publish(bridge.tick(runtime.clock.elapsed(nowMs), nowMs))
        }
    }
    if (state.value.isAnimating) {
        LaunchedEffect(bridge, state) {
            var lastFrameMs = SystemClock.uptimeMillis()
            while (state.value.isAnimating) {
                val nowMs = withFrameMillis { SystemClock.uptimeMillis() }
                if (!state.value.isAnimating) break
                // The same core tick advances the spring and the timer; count elapsed time once.
                val dtMs = if (state.value.pomodoroRunning) runtime.clock.elapsed(nowMs)
                    else (nowMs - lastFrameMs).coerceAtLeast(0L).toUInt()
                runtime.publish(bridge.tick(dtMs, nowMs))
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
                    runtime.publish(bridge.tick(0u, SystemClock.uptimeMillis()))
                    if (state.value.nextTickAtMs == deadline) break
                }
            }
        }
    }
    return state
}
