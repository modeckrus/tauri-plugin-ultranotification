use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::models::*;

pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> crate::Result<Ultranotification<R>> {
    Ok(Ultranotification(app.clone()))
}

/// Access to the ultranotification APIs.
pub struct Ultranotification<R: Runtime>(AppHandle<R>);

impl<R: Runtime> Ultranotification<R> {
    pub fn get_token(&self) -> crate::Result<TokenResponse> {
        // Desktop implementation - return dummy token for testing
        Ok(TokenResponse {
            token: "desktop-dummy-token".to_string(),
        })
    }

    pub fn request_permissions(&self) -> crate::Result<PermissionResponse> {
        // Desktop implementation - always grant permissions
        Ok(PermissionResponse {
            permission_state: "granted".to_string(),
        })
    }

    pub fn set_show_notifications_in_foreground(&self, _show: bool) -> crate::Result<()> {
        // Desktop implementation - no-op
        Ok(())
    }

    pub fn get_show_notifications_in_foreground(&self) -> crate::Result<bool> {
        // Desktop implementation - always return true
        Ok(true)
    }
}
