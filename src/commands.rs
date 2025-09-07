use tauri::{command, AppHandle, Runtime};

use crate::Result;
use crate::UltranotificationExt;
use models::*;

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
pub(crate) async fn check_permission<R: Runtime>(app: AppHandle<R>) -> Result<PermissionResponse> {
    app.ultranotification().check_permission()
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

#[command]
pub(crate) async fn show_notification<R: Runtime>(
    app: AppHandle<R>,
    mut notification: Option<PushNotification>,
) -> Result<()> {
    // Ensure defaults so platform impls can rely on title/body existing.
    if notification.is_none() {
        notification = Some(PushNotification {
            title: Some("Hello world".into()),
            body: Some("Body".into()),
            data: Default::default(),
            badge: None,
            sound: None,
            channel_id: None,
            category: None,
        });
    } else if let Some(ref mut n) = notification {
        if n.title.is_none() {
            n.title = Some("Hello world".into());
        }
        if n.body.is_none() {
            n.body = Some("Body".into());
        }
    }

    // Delegate to platform-specific implementation (desktop / mobile).
    // Desktop implementation should mimic the prior inline event emission.
    // Mobile (Kotlin) implementation should display a local test notification.
    #[cfg(any(desktop, mobile))]
    {
        let notif = notification.unwrap();
        app.ultranotification().show_notification(notif).await?;
    }

    Ok(())
}

#[command]
pub(crate) async fn clear_notifications<R: Runtime>(app: AppHandle<R>) -> Result<()> {
    //TODO: real implementaion
    Ok(())
}

#[command]
pub(crate) async fn drain_events<R: Runtime>(app: AppHandle<R>) -> Result<serde_json::Value> {
    #[cfg(mobile)]
    {
        let v = app.ultranotification().drain_events()?;
        Ok(v)
    }
    #[cfg(not(mobile))]
    {
        Ok(serde_json::json!({ "events": [] }))
    }
}
