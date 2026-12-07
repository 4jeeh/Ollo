package dev.ollo.app.watchers

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.hardware.camera2.CameraManager
import android.media.AudioManager
import android.media.AudioRecordingConfiguration
import android.os.BatteryManager
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import androidx.core.content.ContextCompat
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.OlloIslandUiState

internal class IslandWatchers(
    private val context: Context,
    private val bridge: OlloCoreBridge,
    private val publish: (OlloIslandUiState) -> Unit,
) : AutoCloseable {
    private val handler = Handler(Looper.getMainLooper())
    private val unregister = mutableListOf<() -> Unit>()
    private val volume = VolumeHudFilter()
    private val battery = BatteryHudFilter()
    private val privacy = PrivacySignals()
    private var closed = false

    fun start() {
        safely("volume") {
            val audio = context.getSystemService(AudioManager::class.java) ?: return@safely
            watchVolume(audio)
        }
        safely("battery") { watchBattery() }
        safely("microphone") {
            val audio = context.getSystemService(AudioManager::class.java) ?: return@safely
            watchMicrophone(audio)
        }
        safely("camera") { watchCameras() }
    }

    private fun watchVolume(audio: AudioManager) {
        val music = AudioManager.STREAM_MUSIC
        volume.seed(audio.getStreamMinVolume(music), audio.getStreamMaxVolume(music), audio.getStreamVolume(music))
        register(IntentFilter(VOLUME_CHANGED)) { intent ->
            if (intent.getIntExtra(VOLUME_STREAM_TYPE, -1) == music) {
                safely("volume read") {
                    volume.observe(audio.getStreamVolume(music))?.let {
                        publish(bridge.triggerVolumeHud(it, SystemClock.uptimeMillis()))
                    }
                }
            }
        }
    }

    private fun watchBattery() {
        val filter = IntentFilter(Intent.ACTION_BATTERY_CHANGED).apply {
            addAction(Intent.ACTION_POWER_CONNECTED)
            addAction(Intent.ACTION_POWER_DISCONNECTED)
        }
        val sticky = register(filter) { intent ->
            val percentage = when (intent.action) {
                Intent.ACTION_BATTERY_CHANGED -> observeBattery(intent)
                Intent.ACTION_POWER_CONNECTED -> battery.powerChanged(plugged = true)
                Intent.ACTION_POWER_DISCONNECTED -> battery.powerChanged(plugged = false)
                else -> null
            }
            percentage?.let { publish(bridge.triggerBatteryHud(it, SystemClock.uptimeMillis())) }
        }
        sticky?.let(::observeBattery)
    }

    private fun observeBattery(intent: Intent): Int? {
        val level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
        val scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, -1)
        val percentage = scaledPercent(level, 0, scale) ?: return null
        val plugged = intent.getIntExtra(BatteryManager.EXTRA_PLUGGED, -1)
        if (plugged < 0) return null
        val charging = when (intent.getIntExtra(BatteryManager.EXTRA_STATUS, BatteryManager.BATTERY_STATUS_UNKNOWN)) {
            BatteryManager.BATTERY_STATUS_CHARGING -> true
            BatteryManager.BATTERY_STATUS_DISCHARGING,
            BatteryManager.BATTERY_STATUS_NOT_CHARGING,
            BatteryManager.BATTERY_STATUS_FULL -> false
            else -> null
        }
        return battery.observe(percentage, plugged != 0, charging)
    }

    private fun watchMicrophone(audio: AudioManager) {
        val callback = object : AudioManager.AudioRecordingCallback() {
            override fun onRecordingConfigChanged(configs: MutableList<AudioRecordingConfiguration>) {
                if (!closed) reportPrivacy(privacy.updateMic(configs.isNotEmpty()))
            }
        }
        audio.registerAudioRecordingCallback(callback, handler)
        unregister += { audio.unregisterAudioRecordingCallback(callback) }
        reportPrivacy(privacy.updateMic(audio.activeRecordingConfigurations.isNotEmpty()))
    }

    private fun watchCameras() {
        val cameras = context.getSystemService(CameraManager::class.java) ?: return
        val callback = object : CameraManager.AvailabilityCallback() {
            override fun onCameraUnavailable(cameraId: String) {
                if (!closed) reportPrivacy(privacy.updateCamera(cameraId, active = true))
            }

            override fun onCameraAvailable(cameraId: String) {
                if (!closed) reportPrivacy(privacy.updateCamera(cameraId, active = false))
            }
        }
        cameras.registerAvailabilityCallback(callback, handler)
        unregister += { cameras.unregisterAvailabilityCallback(callback) }
    }

    private fun reportPrivacy(state: PrivacyState?) {
        if (state != null) {
            publish(bridge.updatePrivacy(SystemClock.uptimeMillis(), state.micActive, state.camActive, null))
        }
    }

    private fun register(filter: IntentFilter, receive: (Intent) -> Unit): Intent? {
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (!closed) receive(intent)
            }
        }
        val sticky = ContextCompat.registerReceiver(
            context,
            receiver,
            filter,
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
        unregister += { context.unregisterReceiver(receiver) }
        return sticky
    }

    override fun close() {
        closed = true
        try {
            unregister.asReversed().forEach { safely("watcher teardown", it) }
        } finally {
            unregister.clear()
        }
    }

    private inline fun safely(operation: String, block: () -> Unit) {
        runCatching(block).onFailure { failure ->
            if (failure !is Exception) throw failure
            Log.w("OlloWatchers", "Could not complete $operation", failure)
        }
    }
}

private const val VOLUME_CHANGED = "android.media.VOLUME_CHANGED_ACTION"
private const val VOLUME_STREAM_TYPE = "android.media.EXTRA_VOLUME_STREAM_TYPE"
