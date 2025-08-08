package app.tauri.ultranotification

import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage

class FCMService : FirebaseMessagingService() {
    override fun onMessageReceived(remoteMessage: RemoteMessage) {
        UltraNotification.instance?.handleMessage(remoteMessage)
    }

    override fun onNewToken(token: String) {
        UltraNotification.instance?.handleNewToken(token)
    }
}
