package dev.ollo.app

import dev.ollo.app.watchers.BatteryHudFilter
import dev.ollo.app.watchers.PrivacySignals
import dev.ollo.app.watchers.PrivacyState
import dev.ollo.app.watchers.VolumeHudFilter
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class WatcherStateTest {
    @Test
    fun volume_ignores_baseline_duplicates_and_invalid_input() {
        val filter = VolumeHudFilter()
        filter.seed(minimum = 2, maximum = 17, current = 5)
        assertNull(filter.observe(5))
        assertEquals(33, filter.observe(7))
        assertNull(filter.observe(7))
        assertNull(filter.observe(-1))
        assertEquals(100, filter.observe(17))
    }

    @Test
    fun battery_reports_notable_changes_and_crossings_in_both_directions() {
        val filter = BatteryHudFilter()
        assertNull(filter.observe(percentage = 34, plugged = false))
        assertNull(filter.observe(percentage = 33, plugged = false))
        assertEquals(30, filter.observe(percentage = 30, plugged = false))
        assertNull(filter.observe(percentage = 29, plugged = false))
        assertEquals(16, filter.observe(percentage = 16, plugged = false))
        assertEquals(15, filter.observe(percentage = 15, plugged = false))
        assertEquals(16, filter.observe(percentage = 16, plugged = false))
    }

    @Test
    fun battery_coalesces_power_broadcasts_and_sticky_updates_in_either_order() {
        val filter = BatteryHudFilter()
        assertNull(filter.observe(75, plugged = false))
        assertEquals(75, filter.powerChanged(plugged = true))
        assertNull(filter.observe(75, plugged = true))
        assertNull(filter.powerChanged(plugged = true))
        assertEquals(75, filter.observe(75, plugged = false, charging = false))
        assertNull(filter.powerChanged(plugged = false))
        assertEquals(75, filter.observe(75, plugged = false, charging = true))
        assertNull(filter.observe(75, plugged = false, charging = true))
    }

    @Test
    fun privacy_reports_combined_transitions_without_clearing_other_cameras() {
        val signals = PrivacySignals()
        assertNull(signals.updateMic(false))
        assertEquals(PrivacyState(false, true), signals.updateCamera("0", active = true))
        assertNull(signals.updateCamera("1", active = true))
        assertEquals(PrivacyState(true, true), signals.updateMic(true))
        assertNull(signals.updateCamera("0", active = false))
        assertNull(signals.updateCamera("0", active = false))
        assertEquals(PrivacyState(true, false), signals.updateCamera("1", active = false))
        assertEquals(PrivacyState(false, false), signals.updateMic(false))
    }
}
