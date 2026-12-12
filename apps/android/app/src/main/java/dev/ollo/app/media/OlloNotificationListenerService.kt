package dev.ollo.app.media

import android.app.Notification
import android.content.ComponentName
import android.content.Intent
import android.media.AudioManager
import android.media.session.MediaSessionManager
import android.os.SystemClock
import android.provider.Settings
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import uniffi.ollo_ffi.FfiCallState

internal fun notificationSettingsIntent() =
    Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

internal inline fun withSessionAccess(block: () -> Unit): Boolean = try {
    block()
    true
} catch (_: SecurityException) {
    false
}

internal fun isCall(ongoing: Boolean, category: String?, callStyle: Boolean, callAction: Boolean) =
    ongoing && category != Notification.CATEGORY_MISSED_CALL &&
        (category == Notification.CATEGORY_CALL || callStyle || callAction)

class OlloNotificationListenerService : NotificationListenerService() {
    private data class Call(val caller: String, val startedAt: Long)

    private val calls = linkedMapOf<String, Call>()
    private val scope = CoroutineScope(Dispatchers.Main.immediate + Job())
    private val audio by lazy { getSystemService(AudioManager::class.java) }
    private var timer: Job? = null
    private var listening = false
    private var coordinator: MediaSessionCoordinator? = null
    private val sessions = MediaSessionManager.OnActiveSessionsChangedListener {
        coordinator?.observe(it.orEmpty())
    }

    override fun onListenerConnected() {
        super.onListenerConnected()
        disconnect()
        val manager = getSystemService(MediaSessionManager::class.java) ?: return
        val component = ComponentName(this, javaClass)
        val source = MediaSessionCoordinator(this, ::disconnect, ::mute)
        coordinator = source
        if (!withSessionAccess {
                manager.addOnActiveSessionsChangedListener(sessions, component)
                listening = true
                source.observe(manager.getActiveSessions(component))
                if (coordinator === source) {
                    activeNotifications?.forEach { update(it) }
                    refreshCall()
                    connected.value = source
                }
            }) disconnect()
    }

    private fun update(sbn: StatusBarNotification): Boolean {
        val n = sbn.notification
        val active = isCall(
            sbn.isOngoing, n.category,
            n.extras.getString(Notification.EXTRA_TEMPLATE) == Notification.CallStyle::class.java.name,
            n.actions?.any { it.semanticAction == Notification.Action.SEMANTIC_ACTION_CALL } == true,
        )
        if (!active) return calls.remove(sbn.key) != null
        val caller = if (n.visibility == Notification.VISIBILITY_SECRET) "" else
            n.extras.getCharSequence(Notification.EXTRA_TITLE)?.take(128)?.toString().orEmpty()
        val started = calls[sbn.key]?.startedAt ?: run {
            val posted = n.`when`.takeIf { it > 0 && it <= sbn.postTime } ?: sbn.postTime
            SystemClock.elapsedRealtime() - (System.currentTimeMillis() - posted).coerceAtLeast(0)
        }
        calls[sbn.key] = Call(caller, started)
        return true
    }

    override fun onNotificationPosted(sbn: StatusBarNotification) {
        if (coordinator != null && update(sbn)) refreshCall()
    }

    override fun onNotificationRemoved(sbn: StatusBarNotification) {
        if (calls.remove(sbn.key) != null) refreshCall()
    }

    private fun refreshCall() {
        timer?.cancel()
        val source = coordinator ?: return
        val call = calls.values.lastOrNull()
        if (call == null) {
            source.call.value = null
            return
        }
        timer = scope.launch {
            while (true) {
                val elapsed = (SystemClock.elapsedRealtime() - call.startedAt).coerceAtLeast(0)
                val muted = runCatching { audio?.isMicrophoneMute == true }.getOrDefault(false)
                source.call.value = FfiCallState(call.caller, (elapsed / 1000).toUInt(), muted)
                delay(1000 - elapsed % 1000)
            }
        }
    }

    private fun mute(muted: Boolean): Boolean {
        val manager = audio ?: return false
        if (calls.isEmpty()) return false
        return runCatching {
            manager.isMicrophoneMute = muted
            refreshCall()
            manager.isMicrophoneMute == muted
        }.getOrDefault(false)
    }

    private fun disconnect() {
        val source = coordinator ?: return
        coordinator = null
        if (connected.value === source) connected.value = null
        if (listening) withSessionAccess {
            getSystemService(MediaSessionManager::class.java)?.removeOnActiveSessionsChangedListener(sessions)
        }
        listening = false
        timer?.cancel()
        calls.clear()
        source.close()
    }

    override fun onListenerDisconnected() {
        disconnect()
        super.onListenerDisconnected()
    }

    override fun onDestroy() {
        disconnect()
        scope.cancel()
        super.onDestroy()
    }

    internal companion object {
        val connected = MutableStateFlow<MediaSessionCoordinator?>(null)
    }
}
