use serde::de::DeserializeOwned;
use serde_json;
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::models::*;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_ultranotification);

// initializes the Kotlin or Swift plugin classes
pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<Ultranotification<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin("app.tauri.ultranotification", "UltraNotification")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_ultranotification)?;
    Ok(Ultranotification(handle))
}

/// Access to the ultranotification APIs.
pub struct Ultranotification<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Ultranotification<R> {
    pub fn get_token(&self) -> crate::Result<TokenResponse> {
        self.0.run_mobile_plugin("getToken", ()).map_err(Into::into)
    }

    pub fn request_permissions(&self) -> crate::Result<PermissionResponse> {
        self.0
            .run_mobile_plugin("requestPermissions", ())
            .map_err(Into::into)
    }

    pub fn set_show_notifications_in_foreground(&self, show: bool) -> crate::Result<()> {
        self.0
            .run_mobile_plugin::<()>(
                "setShowNotificationsInForeground",
                serde_json::json!({ "show": show }),
            )
            .map_err(crate::Error::PluginInvoke)?;
        Ok(())
    }

    pub fn get_show_notifications_in_foreground(&self) -> crate::Result<bool> {
        let result: serde_json::Value = self
            .0
            .run_mobile_plugin("getShowNotificationsInForeground", ())
            .map_err(crate::Error::PluginInvoke)?;

        Ok(result
            .get("showNotificationsInForeground")
            .and_then(|v| v.as_bool())
            .unwrap_or(true))
    }
}
