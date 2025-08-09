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
        var instance: UltraNotification? = null
        private const val PREF_NAME = "ultranotification_prefs"
        private const val PREF_SHOW_IN_FOREGROUND = "show_notifications_in_foreground"
        private const val CHANNEL_ID = "ultranotification_channel"
        private const val EXTRA_ULTRA_NOTIFICATION = "ultra_notification"
        private const val EXTRA_ULTRA_DATA = "ultra_notification_data"
    }

    private lateinit var sharedPreferences: SharedPreferences

    override fun load(webView: WebView) {
        super.load(webView)
        instance = this
        sharedPreferences = activity.getSharedPreferences(PREF_NAME, Context.MODE_PRIVATE)
        createNotificationChannel()
    }

    @Command
    fun getToken(invoke: Invoke) {
        FirebaseMessaging.getInstance().token.addOnCompleteListener { task ->
            if (!task.isSuccessful) {
                invoke.reject("Failed to get FCM token", task.exception)
                return@addOnCompleteListener
            }
            val token = task.result
            val result = JSObject()
            result.put("token", token)
            invoke.resolve(result)
        }
    }

    @Command
    override fun requestPermissions(invoke: Invoke) {
        mainScope.launch {
            requestPermissionForAlias("notifications", invoke, "requestPermissionsCallback")
        }
    }

    @app.tauri.annotation.PermissionCallback
    fun requestPermissionsCallback(invoke: Invoke) {
        val permissions = JSObject()
        val state = getPermissionState("notifications")
        permissions.put("permissionState", state.toString().lowercase())
        trigger("permissionStateChange", permissions)

        // Возвращаем результат с состоянием разрешения
        val result = JSObject()
        result.put("permissionState", state.toString().lowercase())
        invoke.resolve(result)
    }

    fun handleNewToken(token: String) {
        System.out.println("UltraNotification RAW onNewToken: $token")
        val data = JSObject()
        data.put("token", token)
        trigger("token-received", data)
    }

    fun handleMessage(message: RemoteMessage) {
        // Logging the full message (notification + data)
        try {
            val logTitle = message.notification?.title
            val logBody = message.notification?.body
            val logData = if (message.data.isNotEmpty()) message.data.toString() else "{}"
            android.util.Log.w(
                    "UltraNotification",
                    "FCM message received: title=$logTitle body=$logBody data=$logData"
            )
        } catch (_: Exception) {
            // swallow logging errors
        }
        notificationReceived(
                title = message.notification?.title,
                body = message.notification?.body,
                dataMap = message.data
        )

        // Проверяем, нужно ли показывать уведомление в foreground
        if (shouldShowNotificationInForeground()) {
            // Use unified helper for local display + event emission
            val msgTitle = message.notification?.title ?: "Notification"
            val msgBody = message.notification?.body ?: ""
            showLocalNotification(
                    title = msgTitle,
                    body = msgBody,
                    dataMap = message.data.ifEmpty { null }
            )
        }
    }

    @Command
    fun setShowNotificationsInForeground(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(SetShowNotificationsArgs::class.java)
            sharedPreferences.edit().putBoolean(PREF_SHOW_IN_FOREGROUND, args.show).apply()
            invoke.resolve()
        } catch (e: Exception) {
            invoke.reject("Failed to parse arguments", e)
        }
    }

    @Command
    fun getShowNotificationsInForeground(invoke: Invoke) {
        val show = sharedPreferences.getBoolean(PREF_SHOW_IN_FOREGROUND, true)
        val result = JSObject()
        result.put("show", show)
        invoke.resolve(result)
    }

    private fun shouldShowNotificationInForeground(): Boolean {
        return sharedPreferences.getBoolean(PREF_SHOW_IN_FOREGROUND, true)
    }

    private fun notificationReceived(
            title: String? = null,
            body: String? = null,
            dataMap: Map<String, String>? = null,
    ) {
        // Emit event (parity: include notification + optional data)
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
        logPrettyNotificationReceived(notifTitle = title, notifBody = body, dataMap = dataMap)
        trigger("notification-received", payload)
    }

    private fun showLocalNotification(
            title: String,
            body: String,
            dataMap: Map<String, String>? = null,
    ) {
        val notificationManager = NotificationManagerCompat.from(activity)
        if (!notificationManager.areNotificationsEnabled()) {
            return
        }

        // Intent to focus app.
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
                        (PendingIntent.FLAG_UPDATE_CURRENT or
                                (if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M)
                                        PendingIntent.FLAG_IMMUTABLE
                                else 0))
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

        notificationManager.notify(System.currentTimeMillis().toInt(), notificationBuilder.build())
    }

    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val name = "UltraNotification Channel"
            val descriptionText = "Channel for UltraNotification plugin"
            val importance = NotificationManager.IMPORTANCE_DEFAULT
            val channel =
                    NotificationChannel(CHANNEL_ID, name, importance).apply {
                        description = descriptionText
                    }

            val notificationManager: NotificationManager =
                    activity.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            notificationManager.createNotificationChannel(channel)
        }
    }

    // Pretty JSON logging helper (class scope)
    private fun logPrettyNotificationReceived(
            notifTitle: String?,
            notifBody: String?,
            dataMap: Map<String, String>?
    ) {
        try {
            val root = org.json.JSONObject()

            if (notifTitle != null || notifBody != null) {
                val notifObj = org.json.JSONObject()
                notifObj.put("title", notifTitle ?: org.json.JSONObject.NULL)
                notifObj.put("body", notifBody ?: org.json.JSONObject.NULL)
                root.put("notification", notifObj)
            }

            val dataObj = org.json.JSONObject()
            dataMap?.forEach { (k, v) -> dataObj.put(k, v) }
            root.put("data", dataObj)

            val pretty = root.toString(2)
            System.out.println("UltraNotification TRIGGER notification-received:\n$pretty")
        } catch (_: Exception) {
            // ignore json logging failures
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        // Обработка клика по уведомлению
        if (intent.getBooleanExtra(EXTRA_ULTRA_NOTIFICATION, false)) {
            intent.getStringExtra(EXTRA_ULTRA_DATA)?.let { jsonStr ->
                try {
                    val payloadObj = JSObject()
                    val json = JSONObject(jsonStr)
                    if (json.has("notification")) {
                        val notifJson = json.getJSONObject("notification")
                        val notification = JSObject()
                        if (notifJson.has("title"))
                                notification.put("title", notifJson.getString("title"))
                        if (notifJson.has("body"))
                                notification.put("body", notifJson.getString("body"))
                        payloadObj.put("notification", notification)
                    }
                    if (json.has("data")) {
                        val dataJson = json.getJSONObject("data")
                        val dataObj = JSObject()
                        val keys = dataJson.keys()
                        while (keys.hasNext()) {
                            val k = keys.next()
                            dataObj.put(k, dataJson.getString(k))
                        }
                        payloadObj.put("data", dataObj)
                    }
                    trigger("notification-click", payloadObj)
                } catch (e: Exception) {
                    // Silent failure; optionally could log
                }
            }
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
            invoke.reject("Failed to show notification", e)
        }
    }
}
