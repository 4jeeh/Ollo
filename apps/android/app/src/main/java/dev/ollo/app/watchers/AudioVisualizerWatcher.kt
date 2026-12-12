package dev.ollo.app.watchers

import android.media.audiofx.Visualizer
import kotlin.math.hypot
import kotlin.math.ln
import kotlin.math.pow
import kotlin.math.sin

internal val silentBands = List(6) { 0f }

internal fun fftBands(fft: ByteArray): List<Float> {
    val bins = fft.size / 2
    if (bins < 2) return silentBands
    // The first pair packs DC and Nyquist; remaining pairs are signed real/imaginary bins.
    var start = 1
    return List(6) { band ->
        val end = if (band == 5) bins else bins.toDouble().pow((band + 1) / 6.0).toInt()
        var peak = 0.0
        for (i in start until end) {
            peak = maxOf(peak, hypot(fft[2 * i].toDouble(), fft[2 * i + 1].toDouble()))
        }
        start = end
        (ln(1 + peak) / ln(182.0)).toFloat().coerceIn(0f, 1f)
    }
}

internal class AudioVisualizerWatcher(private val permitted: () -> Boolean) : AutoCloseable {
    private var effect: Visualizer? = null
    private var fft = ByteArray(0)
    private var failed = false

    fun sample(playing: Boolean, nowMs: Long): List<Float> {
        if (!playing) {
            close()
            return silentBands
        }
        try {
            if (!permitted()) {
                close()
            } else if (!failed) {
                val capture = effect ?: Visualizer(0).also {
                    effect = it
                    fft = ByteArray(it.captureSize)
                    check(it.setEnabled(true) == Visualizer.SUCCESS)
                }
                check(capture.getFft(fft) == Visualizer.SUCCESS)
                return fftBands(fft)
            }
        } catch (_: RuntimeException) {
            close()
            failed = true
        } catch (_: LinkageError) {
            close()
            failed = true
        }
        return List(6) { band -> (.5 + .35 * sin(nowMs * (.005 + band * .0006) + band)).toFloat() }
    }

    override fun close() {
        failed = false
        val capture = effect ?: return
        effect = null
        runCatching { capture.enabled = false }
        runCatching { capture.release() }
    }
}
