package dev.ollo.app.media

import android.content.ComponentName
import android.content.Context
import android.media.session.MediaSessionManager
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification

/**
 * Bridges MediaSessionManager active sessions and privacy-filtered notifications into Ollo.
 */
class OlloNotificationListenerService : NotificationListenerService() {

    private var sessionManager: MediaSessionManager? = null

    override fun onListenerConnected() {
        super.onListenerConnected()
        sessionManager = getSystemService(Context.MEDIA_SESSION_SERVICE) as? MediaSessionManager
        val component = ComponentName(this, OlloNotificationListenerService::class.java)
        sessionManager?.getActiveSessions(component)
    }

    override fun onNotificationPosted(sbn: StatusBarNotification?) {
        // Phase 2: Forward metadata summary (never persist raw notification text when redacted).
    }

    override fun onNotificationRemoved(sbn: StatusBarNotification?) {
        // Phase 2: Dismiss corresponding smart notification slot in ollo-core.
    }
}
