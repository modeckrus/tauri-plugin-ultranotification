import SwiftRs
import Tauri
import UIKit
import WebKit
import UserNotifications
import FirebaseCore
import FirebaseMessaging

class UltraNotification: Plugin, UIApplicationDelegate, UNUserNotificationCenterDelegate, MessagingDelegate {
    private var eventBuffer: [JSObject] = []
    private let maxBufferSize = 200
    private var showInForeground = true

    override func load(webview: WKWebView) {
        super.load(webview: webview)
        FirebaseApp.configure()
        Messaging.messaging().delegate = self
        UNUserNotificationCenter.current().delegate = self
        // Register for remote notifications
        UIApplication.shared.registerForRemoteNotifications()
    }

    @objc func getToken(_ invoke: Invoke) {
        Messaging.messaging().token { token, error in
            if let error = error {
                invoke.reject("Failed to get FCM token", code: nil, error: error)
            } else if let token = token {
                var result = JSObject()
                result["token"] = token
                invoke.resolve(result)
            }
        }
    }

    @objc override func requestPermissions(_ invoke: Invoke) {
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge]) { granted, error in
            if let error = error {
                invoke.reject("Failed to request permissions", code: nil, error: error)
            } else {
                let state = granted ? "granted" : "denied"
                var result = JSObject()
                result["permissionState"] = state
                invoke.resolve(result)
                var triggerData = JSObject()
                triggerData["permissionState"] = state
                self.trigger("permissionStateChange", data: triggerData)
            }
        }
    }

    @objc func checkPermission(_ invoke: Invoke) {
        UNUserNotificationCenter.current().getNotificationSettings { settings in
            let state: String
            switch settings.authorizationStatus {
            case .authorized:
                state = "granted"
            case .denied:
                state = "denied"
            case .notDetermined:
                state = "prompt"
            default:
                state = "unknown"
            }
            var result = JSObject()
            result["permissionState"] = state
            invoke.resolve(result)
        }
    }

    @objc func setShowNotificationsInForeground(_ invoke: Invoke) {
        struct Args: Decodable {
            let show: Bool
        }
        do {
            let args = try invoke.parseArgs(Args.self)
            self.showInForeground = args.show
            invoke.resolve()
        } catch {
            invoke.reject("Failed to parse arguments", code: nil, error: error)
        }
    }

    @objc func getShowNotificationsInForeground(_ invoke: Invoke) {
        var result = JSObject()
        result["show"] = self.showInForeground
        invoke.resolve(result)
    }

    @objc func showNotification(_ invoke: Invoke) {
        struct Args: Decodable {
            let title: String?
            let body: String?
            let data: [String: String]?
        }
        do {
            let args = try invoke.parseArgs(Args.self)
            let title = args.title ?? "Hello world"
            let body = args.body ?? "Body"
            self.showLocalNotification(title: title, body: body, data: args.data)
            invoke.resolve()
        } catch {
            invoke.reject("Failed to show notification", code: nil, error: error)
        }
    }

    @objc func clearNotifications(_ invoke: Invoke) {
        UNUserNotificationCenter.current().removeAllDeliveredNotifications()
        invoke.resolve()
    }

    @objc func drainEvents(_ invoke: Invoke) {
        let events = self.eventBuffer
        self.eventBuffer = []
        var arr = JSArray()
        for event in events {
            arr.append(event)
        }
        var result = JSObject()
        result["events"] = arr
        invoke.resolve(result)
    }

    // MessagingDelegate
    func messaging(_ messaging: Messaging, didReceiveRegistrationToken fcmToken: String?) {
        if let token = fcmToken {
            var data = JSObject()
            data["token"] = token
            self.bufferEvent("token-received", data)
            self.trigger("token-received", data: data)
        }
    }

    // UNUserNotificationCenterDelegate
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification, withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
        let userInfo = notification.request.content.userInfo
        self.handleNotification(userInfo: userInfo)
        if self.showInForeground {
            completionHandler([.alert, .sound, .badge])
        } else {
            completionHandler([])
        }
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse, withCompletionHandler completionHandler: @escaping () -> Void) {
        let userInfo = response.notification.request.content.userInfo
        self.handleNotificationClick(userInfo: userInfo)
        completionHandler()
    }

    private func handleNotification(userInfo: [AnyHashable: Any]) {
        let aps = userInfo["aps"] as? [String: Any]
        let alert = aps?["alert"] as? [String: Any]
        let title = alert?["title"] as? String
        let body = alert?["body"] as? String
        let data = userInfo["data"] as? [String: String]

        var payload = JSObject()
        var notif = JSObject()
        notif["title"] = title
        notif["body"] = body
        payload["notification"] = notif
        var dataObj = JSObject()
        dataObj["url"] = "/notification"
        if let data = data {
            for (k, v) in data {
                dataObj[k] = v
            }
        }
        payload["data"] = dataObj
        self.bufferEvent("notification-received", payload)
        self.trigger("notification-received", data: payload)
    }

    private func handleNotificationClick(userInfo: [AnyHashable: Any]) {
        let aps = userInfo["aps"] as? [String: Any]
        let alert = aps?["alert"] as? [String: Any]
        let title = alert?["title"] as? String
        let body = alert?["body"] as? String
        let data = userInfo["data"] as? [String: String]

        var payload = JSObject()
        var notif = JSObject()
        notif["title"] = title
        notif["body"] = body
        payload["notification"] = notif
        var dataObj = JSObject()
        dataObj["url"] = "/notification"
        if let data = data {
            for (k, v) in data {
                dataObj[k] = v
            }
        }
        payload["data"] = dataObj
        self.bufferEvent("notification-click", payload)
        self.trigger("notification-click", data: payload)
    }

    private func showLocalNotification(title: String, body: String, data: [String: String]?) {
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        content.sound = .default
        var userInfo: [String: Any] = [:]
        userInfo["title"] = title
        userInfo["body"] = body
        if let data = data {
            userInfo["data"] = data
        }
        content.userInfo = userInfo
        let request = UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)
        UNUserNotificationCenter.current().add(request) { error in
            if let error = error {
                print("Error showing notification: \(error)")
            }
        }
    }

    private func bufferEvent(_ type: String, _ payload: JSObject) {
        var wrapper = JSObject()
        wrapper["type"] = type
        wrapper["timestamp"] = Date().timeIntervalSince1970 * 1000
        wrapper["delivered"] = false
        wrapper["payload"] = payload
        if self.eventBuffer.count >= self.maxBufferSize {
            self.eventBuffer.removeFirst()
        }
        self.eventBuffer.append(wrapper)
    }

    // App Delegate methods for FCM
    func application(_ application: UIApplication, didRegisterForRemoteNotificationsWithDeviceToken deviceToken: Data) {
        Messaging.messaging().apnsToken = deviceToken
    }

    func application(_ application: UIApplication, didFailToRegisterForRemoteNotificationsWithError error: Error) {
        print("Failed to register for remote notifications: \(error)")
    }

    func application(_ application: UIApplication, didReceiveRemoteNotification userInfo: [AnyHashable: Any], fetchCompletionHandler completionHandler: @escaping (UIBackgroundFetchResult) -> Void) {
        self.handleNotification(userInfo: userInfo)
        completionHandler(.newData)
    }
}

@_cdecl("init_plugin_ultranotification")
func initPlugin() -> Plugin {
    return UltraNotification()
}
