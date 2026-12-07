package dev.ollo.app.watchers

import kotlin.math.abs
import kotlin.math.roundToInt

internal const val CRITICAL_BATTERY_PERCENT = 15
internal const val LOW_BATTERY_PERCENT = 30
private const val NOTABLE_CHANGE_PERCENT = 5

internal fun scaledPercent(value: Int, minimum: Int, maximum: Int): Int? {
    if (maximum <= minimum || value !in minimum..maximum) return null
    return ((value.toDouble() - minimum) * 100 / (maximum.toDouble() - minimum)).roundToInt()
}

internal class VolumeHudFilter {
    private var minimum = 0
    private var maximum = 0
    private var lastPercentage: Int? = null

    fun seed(minimum: Int, maximum: Int, current: Int) {
        this.minimum = minimum
        this.maximum = maximum
        lastPercentage = scaledPercent(current, minimum, maximum)
    }

    fun observe(current: Int): Int? {
        val percentage = scaledPercent(current, minimum, maximum) ?: return null
        if (percentage == lastPercentage) return null
        lastPercentage = percentage
        return percentage
    }
}

internal class BatteryHudFilter {
    private var percentage: Int? = null
    private var reportedPercentage: Int? = null
    private var plugged: Boolean? = null
    private var charging: Boolean? = null

    fun observe(percentage: Int, plugged: Boolean, charging: Boolean? = null): Int? {
        val previousPercentage = this.percentage
        val previousReported = reportedPercentage ?: percentage
        val powerChanged = this.plugged != null && this.plugged != plugged
        val chargingChanged = charging != null && this.charging != null && this.charging != charging
        this.percentage = percentage
        this.plugged = plugged
        this.charging = charging
        if (previousPercentage == null) {
            reportedPercentage = percentage
            return null
        }
        if (!powerChanged && !chargingChanged && !thresholdCrossed(previousPercentage, percentage) &&
            abs(percentage - previousReported) < NOTABLE_CHANGE_PERCENT
        ) return null

        reportedPercentage = percentage
        return percentage
    }

    fun powerChanged(plugged: Boolean): Int? {
        if (this.plugged == plugged) return null
        this.plugged = plugged
        charging = null
        return percentage.also { reportedPercentage = it }
    }

    private fun thresholdCrossed(previous: Int, current: Int): Boolean =
        (previous <= CRITICAL_BATTERY_PERCENT) != (current <= CRITICAL_BATTERY_PERCENT) ||
            (previous <= LOW_BATTERY_PERCENT) != (current <= LOW_BATTERY_PERCENT)
}

internal data class PrivacyState(val micActive: Boolean, val camActive: Boolean)

internal class PrivacySignals {
    private var micActive = false
    private val activeCameras = mutableSetOf<String>()
    private var reported = PrivacyState(false, false)

    fun updateMic(active: Boolean): PrivacyState? {
        micActive = active
        return changedState()
    }

    fun updateCamera(id: String, active: Boolean): PrivacyState? {
        if (active) activeCameras.add(id) else activeCameras.remove(id)
        return changedState()
    }

    private fun changedState(): PrivacyState? {
        val current = PrivacyState(micActive, activeCameras.isNotEmpty())
        if (current == reported) return null
        reported = current
        return current
    }
}
