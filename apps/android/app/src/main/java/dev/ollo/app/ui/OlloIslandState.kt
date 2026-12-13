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

internal fun computeMascotWakeDelayMs(nextWakeMs: ULong?, nowMs: Long): Long? {
    val deadline = nextWakeMs ?: return null
    val now = nowMs.coerceAtLeast(0L).toULong()
    if (deadline <= now) return 0L
    return (deadline - now).coerceAtMost((Long.MAX_VALUE - 1).toULong()).toLong()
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
    val nextWakeMs = state.value.mascot.nextWakeMs
    LaunchedEffect(bridge, nextWakeMs) {
        // Core uses null to park the mascot; a non-null deadline may be a reactive expiry in any mood.
        while (state.value.mascot.nextWakeMs == nextWakeMs) {
            val delayMs = computeMascotWakeDelayMs(nextWakeMs, SystemClock.uptimeMillis()) ?: break
            if (delayMs > 0L) {
                delay(delayMs)
            } else {
                runtime.publish(bridge.tick(0u, SystemClock.uptimeMillis()))
                if (state.value.mascot.nextWakeMs == nextWakeMs) break
            }
        }
    }
    return state
}
