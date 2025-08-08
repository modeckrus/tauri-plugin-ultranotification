use tauri::{command, AppHandle, Runtime};

use crate::models::*;
use crate::Result;
use crate::UltranotificationExt;

#[command]
pub(crate) async fn get_token<R: Runtime>(app: AppHandle<R>) -> Result<TokenResponse> {
    app.ultranotification().get_token()
}

#[command]
pub(crate) async fn request_permissions<R: Runtime>(
    app: AppHandle<R>,
) -> Result<PermissionResponse> {
    app.ultranotification().request_permissions()
}

#[command]
pub(crate) async fn set_show_notifications_in_foreground<R: Runtime>(
    app: AppHandle<R>,
    show: bool,
) -> Result<ForegroundSettings> {
    app.ultranotification()
        .set_show_notifications_in_foreground(show)?;
    Ok(ForegroundSettings {
        show_notifications_in_foreground: show,
    })
}

#[command]
pub(crate) async fn get_show_notifications_in_foreground<R: Runtime>(
    app: AppHandle<R>,
) -> Result<ForegroundSettings> {
    let show = app
        .ultranotification()
        .get_show_notifications_in_foreground()?;
    Ok(ForegroundSettings {
        show_notifications_in_foreground: show,
    })
}
