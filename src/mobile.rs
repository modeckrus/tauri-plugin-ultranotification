use serde::de::DeserializeOwned;
use serde_json;
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Emitter, Runtime,
};

use models::*;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_ultranotification);

// initializes the Kotlin or Swift plugin classes
pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<Ultranotification<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin("app.tauri.ultranotification", "UltraNotification")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_ultranotification)?;
    Ok(Ultranotification {
        plugin: handle,
        app: app.clone(),
    })
}

/// Access to the ultranotification APIs.
pub struct Ultranotification<R: Runtime> {
    plugin: PluginHandle<R>,
    app: AppHandle<R>,
}

impl<R: Runtime> Ultranotification<R> {
    pub fn get_token(&self) -> crate::Result<TokenResponse> {
        self.plugin
            .run_mobile_plugin("getToken", ())
            .map_err(Into::into)
    }

    pub fn request_permissions(&self) -> crate::Result<PermissionResponse> {
        self.plugin
            .run_mobile_plugin("requestPermissions", ())
            .map_err(Into::into)
    }

    pub fn check_permission(&self) -> crate::Result<PermissionResponse> {
        self.plugin
            .run_mobile_plugin("checkPermission", ())
            .map_err(Into::into)
    }

    pub fn set_show_notifications_in_foreground(&self, show: bool) -> crate::Result<()> {
        self.plugin
            .run_mobile_plugin::<()>(
                "setShowNotificationsInForeground",
                serde_json::json!({ "show": show }),
            )
            .map_err(crate::Error::PluginInvoke)?;
        Ok(())
    }

    pub fn get_show_notifications_in_foreground(&self) -> crate::Result<bool> {
        let result: serde_json::Value = self
            .plugin
            .run_mobile_plugin("getShowNotificationsInForeground", ())
            .map_err(crate::Error::PluginInvoke)?;

        Ok(result
            .get("showNotificationsInForeground")
            .and_then(|v| v.as_bool())
            .unwrap_or(true))
    }

    pub fn drain_events(&self) -> crate::Result<serde_json::Value> {
        self.plugin
            .run_mobile_plugin("drainEvents", ())
            .map_err(Into::into)
    }

    pub async fn show_notification(&self, notification: PushNotification) -> crate::Result<()> {
        // Try to call native layer (future enhancement: pass full struct)
        // For now we pass a minimal subset; native side can create a local notification.
        let _ = self
            .plugin
            .run_mobile_plugin::<()>(
                "showNotification",
                serde_json::json!({
                    "title": notification.title,
                    "body": notification.body,
                    "data": notification.data,
                }),
            )
            // If native method not implemented yet, ignore the error and still emit event for parity
            .ok();

        // Emit JS event to keep behavior consistent with desktop fallback
        let data_json = serde_json::json!({ "url": "/notification" });
        self.app.emit(
            "notification-received",
            NotificationPayload {
                notification: Some(NotificationContent {
                    title: notification.title,
                    body: notification.body,
                }),
                data: data_json,
            },
        )?;
        Ok(())
    }
}
