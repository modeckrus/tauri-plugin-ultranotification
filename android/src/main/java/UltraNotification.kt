package app.tauri.ultranotification

import android.Manifest
import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.os.Build
import android.webkit.WebView
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.firebase.messaging.FirebaseMessaging
import com.google.firebase.messaging.RemoteMessage
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

val mainScope = CoroutineScope(Dispatchers.Main + SupervisorJob())

@InvokeArg data class SetShowNotificationsArgs(val show: Boolean = true)

@InvokeArg
data class ShowNotificationArgs(
        val title: String? = null,
        val body: String? = null,
        val data: Map<String, String>? = null,
)

@TauriPlugin(
        permissions =
                [
                        Permission(
                                strings = [Manifest.permission.POST_NOTIFICATIONS],
                                alias = "notifications"
                        )]
)
class UltraNotification(private val activity: Activity) : Plugin(activity) {

    companion object {
        private const val TAG = "UltraNotification"

        var instance: UltraNotification? = null

        private const val PREF_NAME = "ultranotification_prefs"
        private const val PREF_SHOW_IN_FOREGROUND = "show_notifications_in_foreground"
        private const val CHANNEL_ID = "ultranotification_channel"
        private const val EXTRA_ULTRA_NOTIFICATION = "ultra_notification"
        private const val EXTRA_ULTRA_DATA = "ultra_notification_data"

        // Event buffer
        private const val MAX_BUFFER_SIZE = 200
        private val bufferLock = Any()
        private val eventBuffer = mutableListOf<JSObject>()
    }

    private lateinit var sharedPreferences: SharedPreferences

    override fun load(webView: WebView) {
        super.load(webView)
        instance = this
        sharedPreferences = activity.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
        try {
            createNotificationChannel()
        } catch (e: Exception) {
            android.util.Log.e(TAG, "Failed to create notification channel on load", e)
        }
    }

    // -------- Buffer helpers --------

    private fun bufferEvent(
            eventType: String,
            payload: JSObject,
            delivered: Boolean = false
    ): JSObject? {
        return try {
            val wrapper = JSObject()
            wrapper.put("type", eventType)
            wrapper.put("timestamp", System.currentTimeMillis())
            wrapper.put("delivered", delivered)
            // shallow copy payload
            val payloadCopy = JSObject()
            for (k in payload.keys()) {
                payloadCopy.put(k, payload.get(k))
            }
            wrapper.put("payload", payloadCopy)
            synchronized(bufferLock) {
                if (eventBuffer.size >= MAX_BUFFER_SIZE) {
                    eventBuffer.removeAt(0)
                }
                eventBuffer.add(wrapper)
            }
            wrapper
        } catch (e: Exception) {
            android.util.Log.e(TAG, "bufferEvent failed (type=$eventType)", e)
            null
        }
    }

    private fun drainBufferInternal(): List<JSObject> =
            synchronized(bufferLock) {
                // Drain ONLY events with delivered == false
                val (undelivered, delivered) =
                        eventBuffer.partition {
                            try {
                                !it.getBoolean("delivered")
                            } catch (_: Exception) {
                                true
                            }
                        }
                // Keep delivered events (still bounded)
                eventBuffer.clear()
                // Re-add delivered (truncate if needed to MAX_BUFFER_SIZE)
                val keep =
                        if (delivered.size > MAX_BUFFER_SIZE) {
                            delivered.takeLast(MAX_BUFFER_SIZE)
                        } else delivered
                eventBuffer.addAll(keep)
                undelivered
            }

    @Command
    fun drainEvents(invoke: Invoke) {
        try {
            val drained = drainBufferInternal()
            val arr = JSONArray()
            drained.forEach { arr.put(it) }
            val res = JSObject()
            res.put("events", arr)
            invoke.resolve(res)
        } catch (e: Exception) {
            android.util.Log.e(TAG, "drainEvents failed", e)
            invoke.reject("Failed to drain events", e)
        }
    }

    // -------- Safe trigger --------

    private fun safeTrigger(name: String, payload: JSObject) {
        mainScope.launch {
            try {
                trigger(name, payload)
            } catch (e: Exception) {
                android.util.Log.e(TAG, "safeTrigger failed for event=$name", e)
            }
        }
    }

    // -------- Commands --------

    @Command
    fun getToken(invoke: Invoke) {
        try {
            FirebaseMessaging.getInstance().token.addOnCompleteListener { task ->
                if (!task.isSuccessful) {
                    val ex = task.exception
                    android.util.Log.e(TAG, "getToken task failed", ex)
                    invoke.reject("Failed to get FCM token", ex)
                    return@addOnCompleteListener
                }
                val token = task.result
                val result = JSObject()
                result.put("token", token)
                invoke.resolve(result)
            }
        } catch (e: Exception) {
            android.util.Log.e(TAG, "getToken outer failure", e)
            invoke.reject("Failed to get FCM token (outer)", e)
        }
    }

    @Command
    override fun requestPermissions(invoke: Invoke) {
        try {
            mainScope.launch {
                try {
                    requestPermissionForAlias("notifications", invoke, "requestPermissionsCallback")
                } catch (e: Exception) {
                    android.util.Log.e(TAG, "requestPermissions inner launch failed", e)
                    invoke.reject("Failed to request permissions", e)
                }
            }
        } catch (e: Exception) {
            android.util.Log.e(TAG, "requestPermissions outer failure", e)
            invoke.reject("Failed to request permissions (outer)", e)
        }
    }

    @app.tauri.annotation.PermissionCallback
    fun requestPermissionsCallback(invoke: Invoke) {
        try {
            val permissions = JSObject()
            val state = getPermissionState("notifications")
            permissions.put("permissionState", state.toString().lowercase())
            // Not buffered
            safeTrigger("permissionStateChange", permissions)

            val result = JSObject()
            result.put("permissionState", state.toString().lowercase())
            invoke.resolve(result)
        } catch (e: Exception) {
            android.util.Log.e(TAG, "requestPermissionsCallback failed", e)
            invoke.reject("Failed in permission callback", e)
        }
    }

    @Command
    fun setShowNotificationsInForeground(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(SetShowNotificationsArgs::class.java)
            sharedPreferences.edit().putBoolean(PREF_SHOW_IN_FOREGROUND, args.show).apply()
            invoke.resolve()
        } catch (e: Exception) {
            android.util.Log.e(TAG, "setShowNotificationsInForeground failed", e)
            invoke.reject("Failed to parse arguments", e)
        }
    }

    @Command
    fun getShowNotificationsInForeground(invoke: Invoke) {
        try {
            val show = sharedPreferences.getBoolean(PREF_SHOW_IN_FOREGROUND, true)
            val result = JSObject()
            result.put("show", show)
            invoke.resolve(result)
        } catch (e: Exception) {
            android.util.Log.e(TAG, "getShowNotificationsInForeground failed", e)
            invoke.reject("Failed to get foreground show setting", e)
        }
    }

    @Command
    fun showNotification(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(ShowNotificationArgs::class.java)
            val title = args.title ?: "Hello world"
            val body = args.body ?: "Body"
            notificationReceived(title = title, body = body, dataMap = args.data)
            showLocalNotification(title = title, body = body, dataMap = args.data)
            invoke.resolve()
        } catch (e: Exception) {
            android.util.Log.e(TAG, "showNotification failed", e)
            invoke.reject("Failed to show notification", e)
        }
    }

    // -------- Push token & message integration --------

    fun handleNewToken(token: String) {
        try {
            android.util.Log.i(TAG, "RAW onNewToken: $token")
            val data = JSObject()
            data.put("token", token)
            val wrapper = bufferEvent("token-received", data, delivered = false)
            safeTrigger("token-received", data)
            // Mark as delivered after trigger
            if (wrapper != null) {
                try {
                    wrapper.put("delivered", true)
                } catch (_: Exception) {}
            }
        } catch (e: Exception) {
            android.util.Log.e(TAG, "handleNewToken failed", e)
        }
    }

    fun handleMessage(message: RemoteMessage) {
        try {
            val logTitle = message.notification?.title
            val logBody = message.notification?.body
            val logData = if (message.data.isNotEmpty()) message.data.toString() else "{}"
            android.util.Log.d(
                    TAG,
                    "FCM message received: title=$logTitle body=$logBody data=$logData"
            )
        } catch (e: Exception) {
            android.util.Log.e(TAG, "Failed while logging incoming FCM message", e)
        }

        try {
            notificationReceived(
                    title = message.notification?.title,
                    body = message.notification?.body,
                    dataMap = message.data
            )
        } catch (e: Exception) {
            android.util.Log.e(TAG, "notificationReceived wrapper failed for message", e)
        }

        if (shouldShowNotificationInForeground()) {
            try {
                val msgTitle = message.notification?.title ?: "Notification"
                val msgBody = message.notification?.body ?: ""
                showLocalNotification(
                        title = msgTitle,
                        body = msgBody,
                        dataMap = message.data.ifEmpty { null }
                )
            } catch (e: Exception) {
                android.util.Log.e(TAG, "showLocalNotification wrapper failed for message", e)
            }
        }
    }

    // -------- Internal helpers --------

    private fun shouldShowNotificationInForeground(): Boolean =
            try {
                sharedPreferences.getBoolean(PREF_SHOW_IN_FOREGROUND, true)
            } catch (e: Exception) {
                android.util.Log.e(TAG, "shouldShowNotificationInForeground read failed", e)
                true
            }

    private fun notificationReceived(
            title: String? = null,
            body: String? = null,
            dataMap: Map<String, String>? = null,
    ) {
        try {
            val payload =
                    JSObject().apply {
                        val notif = JSObject()
                        notif.put("title", title)
                        notif.put("body", body)
                        put("notification", notif)
                        val dataObj = JSObject()
                        dataObj.put("url", "/notification")
                        dataMap?.forEach { (k, v) -> dataObj.put(k, v) }
                        put("data", dataObj)
                    }
            logPrettyNotificationReceived(title, body, dataMap)
            val wrapper = bufferEvent("notification-received", payload, delivered = false)
            safeTrigger("notification-received", payload)
            if (wrapper != null) {
                try {
                    wrapper.put("delivered", true)
                } catch (_: Exception) {}
            }
        } catch (e: Exception) {
            android.util.Log.e(TAG, "notificationReceived failed", e)
        }
    }

    private fun showLocalNotification(
            title: String,
            body: String,
            dataMap: Map<String, String>? = null,
    ) {
        try {
            val notificationManager = NotificationManagerCompat.from(activity)
            if (!notificationManager.areNotificationsEnabled()) {
                android.util.Log.w(TAG, "Notifications disabled - skipping local display")
                return
            }

            val launchIntent =
                    Intent(activity, activity::class.java).apply {
                        addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                        putExtra(EXTRA_ULTRA_NOTIFICATION, true)
                        val payloadJson = JSONObject()
                        val dataJson = JSONObject()
                        dataJson.put("url", "/notification")
                        dataMap?.forEach { (k, v) -> dataJson.put(k, v) }
                        payloadJson.put("data", dataJson)
                        val notifJson = JSONObject()
                        notifJson.put("title", title)
                        notifJson.put("body", body)
                        payloadJson.put("notification", notifJson)
                        putExtra(EXTRA_ULTRA_DATA, payloadJson.toString())
                    }

            val pendingIntent =
                    PendingIntent.getActivity(
                            activity,
                            0,
                            launchIntent,
                            PendingIntent.FLAG_UPDATE_CURRENT or
                                    (if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M)
                                            PendingIntent.FLAG_IMMUTABLE
                                    else 0)
                    )

            val appIcon =
                    activity.applicationInfo.icon.takeIf { it != 0 }
                            ?: android.R.drawable.ic_dialog_info

            val notificationBuilder =
                    NotificationCompat.Builder(activity, CHANNEL_ID)
                            .setContentTitle(title)
                            .setContentText(body)
                            .setSmallIcon(appIcon)
                            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
                            .setAutoCancel(true)
                            .setContentIntent(pendingIntent)

            notificationManager.notify(
                    System.currentTimeMillis().toInt(),
                    notificationBuilder.build()
            )
        } catch (e: Exception) {
            android.util.Log.e(TAG, "showLocalNotification failed", e)
        }
    }

    private fun createNotificationChannel() {
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                val name = "UltraNotification Channel"
                val descriptionText = "Channel for UltraNotification plugin"
                val importance = NotificationManager.IMPORTANCE_DEFAULT
                val channel =
                        NotificationChannel(CHANNEL_ID, name, importance).apply {
                            description = descriptionText
                        }

                val notificationManager =
                        activity.getSystemService(Context.NOTIFICATION_SERVICE) as
                                NotificationManager
                notificationManager.createNotificationChannel(channel)
            }
        } catch (e: Exception) {
            android.util.Log.e(TAG, "createNotificationChannel failed", e)
        }
    }

    private fun logPrettyNotificationReceived(
            notifTitle: String?,
            notifBody: String?,
            dataMap: Map<String, String>?
    ) {
        try {
            val root = JSONObject()

            if (notifTitle != null || notifBody != null) {
                val notifObj = JSONObject()
                notifObj.put("title", notifTitle ?: JSONObject.NULL)
                notifObj.put("body", notifBody ?: JSONObject.NULL)
                root.put("notification", notifObj)
            }

            val dataObj = JSONObject()
            dataMap?.forEach { (k, v) -> dataObj.put(k, v) }
            root.put("data", dataObj)

            val pretty = root.toString(2)
            android.util.Log.d(TAG, "TRIGGER notification-received:\n$pretty")
        } catch (e: Exception) {
            android.util.Log.e(TAG, "Failed to build pretty notification JSON", e)
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val hasUltra =
                try {
                    intent.getBooleanExtra(EXTRA_ULTRA_NOTIFICATION, false)
                } catch (e: Exception) {
                    android.util.Log.e(TAG, "onNewIntent extra read failed", e)
                    false
                }
        if (!hasUltra) {
            return
        }
        val extra = intent.getStringExtra(EXTRA_ULTRA_DATA) ?: return
        try {
            val payloadObj = JSObject()
            val json = JSONObject(extra)
            // notification section
            when (json.has("notification")) {
                true -> {
                    try {
                        val notifJson = json.getJSONObject("notification")
                        val notification = JSObject()
                        if (notifJson.has("title")) {
                            notification.put("title", notifJson.getString("title"))
                        }
                        if (notifJson.has("body")) {
                            notification.put("body", notifJson.getString("body"))
                        }
                        payloadObj.put("notification", notification)
                    } catch (e: Exception) {
                        android.util.Log.e(TAG, "Parse notification object failed", e)
                    }
                }
                false -> {
                    // no notification object
                }
            }
            // data section
            when (json.has("data")) {
                true -> {
                    try {
                        val dataJson = json.getJSONObject("data")
                        val dataObj = JSObject()
                        val keys = dataJson.keys()
                        while (keys.hasNext()) {
                            val k = keys.next()
                            dataObj.put(k, dataJson.getString(k))
                        }
                        payloadObj.put("data", dataObj)
                    } catch (e: Exception) {
                        android.util.Log.e(TAG, "Parse data object failed", e)
                    }
                }
                false -> {
                    // no data object
                }
            }
            val wrapper = bufferEvent("notification-click", payloadObj, delivered = false)
            safeTrigger("notification-click", payloadObj)
            wrapper?.let {
                try {
                    it.put("delivered", true)
                } catch (_: Exception) {}
            }
        } catch (e: Exception) {
            android.util.Log.e(TAG, "Failed to handle notification click intent", e)
        }
    }
}
