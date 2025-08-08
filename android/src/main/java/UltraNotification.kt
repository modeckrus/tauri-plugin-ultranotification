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
        val data = JSObject()
        data.put("token", token)
        trigger("token-received", data)
    }

    fun handleMessage(message: RemoteMessage) {
        val data = JSObject()
        message.notification?.let {
            val notification = JSObject()
            notification.put("title", it.title)
            notification.put("body", it.body)
            data.put("notification", notification)
        }
        // data.put("data", message.data)
        trigger("notification-received", data)
        // Проверяем, нужно ли показывать уведомление в foreground
        if (shouldShowNotificationInForeground()) {
            showNotification(message)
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

    private fun showNotification(message: RemoteMessage) {
        val notificationManager = NotificationManagerCompat.from(activity)

        // Проверяем разрешения на уведомления
        if (!notificationManager.areNotificationsEnabled()) {
            return
        }

        val title = message.notification?.title ?: "Notification"
        val body = message.notification?.body ?: ""

        // Intent для открытия/фокуса приложения по клику
        val launchIntent =
                Intent(activity, activity::class.java).apply {
                    addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                    putExtra(EXTRA_ULTRA_NOTIFICATION, true)
                    // Упаковываем payload (data + notification part) в JSON
                    val payloadJson = JSONObject()
                    val dataJson = JSONObject()
                    for ((k, v) in message.data) {
                        dataJson.put(k, v)
                    }
                    payloadJson.put("data", dataJson)
                    message.notification?.let {
                        val notifJson = JSONObject()
                        notifJson.put("title", it.title)
                        notifJson.put("body", it.body)
                        payloadJson.put("notification", notifJson)
                    }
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

    @InvokeArg data class SetShowNotificationsArgs(val show: Boolean = true)
}
