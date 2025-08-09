use crate::app::context::AppContext;
use crate::app::tauri_api;
use crate::app::types::*;
use leptos::prelude::*;

#[allow(dead_code)]
pub struct ActiveListeners {
    pub notification: Option<tauri_api::PluginListenerHandle>,
    pub token: Option<tauri_api::PluginListenerHandle>,
    pub permission: Option<tauri_api::PluginListenerHandle>,
    pub notification_click: Option<tauri_api::PluginListenerHandle>,
}

pub async fn setup_notification_listeners<F>(ctx: AppContext, nav: F) -> ActiveListeners
where
    F: Fn(&str) + Clone + 'static,
{
    ctx.status_msg
        .set("Setting up notification listeners...".to_string());
    let mut handles = ActiveListeners::new();

    // 1. Replay buffered events before registering live listeners
    if let Ok(buffered) = tauri_api::drain_events().await {
        for ev in buffered {
            match ev.r#type.as_str() {
                "notification-received" => {
                    if let Ok(parsed) =
                        serde_json::from_value::<NotificationPayload>(ev.payload.clone())
                    {
                        handle_notification_received(&ctx, &nav, parsed);
                    }
                }
                "token-received" => {
                    if let Ok(parsed) = serde_json::from_value::<TokenPayload>(ev.payload.clone()) {
                        ctx.token_msg.set(format!("Token: {}", parsed.token));
                    }
                }
                "notification-click" => {
                    if let Ok(parsed) =
                        serde_json::from_value::<NotificationPayload>(ev.payload.clone())
                    {
                        handle_notification_click(&ctx, parsed);
                    }
                }
                _ => {}
            }
        }
    }

    // 2. Register live listeners

    // notification-received
    {
        let ctx_clone = ctx.clone();
        let nav_fn = nav.clone();
        let h = tauri_api::on_notification_received(
            move |notification_payload: NotificationPayload| {
                handle_notification_received(&ctx_clone, &nav_fn, notification_payload);
            },
        )
        .await;
        if let Ok(listener) = h {
            handles.notification = Some(listener);
        }
    }

    // token-received
    {
        let ctx_clone2 = ctx.clone();
        if let Ok(l) = tauri_api::on_token_received(move |token_payload: TokenPayload| {
            ctx_clone2
                .token_msg
                .set(format!("Token: {}", token_payload.token));
        })
        .await
        {
            handles.token = Some(l);
        }
    }

    // permissionStateChange
    {
        let ctx_clone3 = ctx.clone();
        if let Ok(l) =
            tauri_api::on_permission_state_change(move |perm_payload: PermissionResponse| {
                ctx_clone3
                    .permission_msg
                    .set(format!("Permission: {}", perm_payload.permission_state));
            })
            .await
        {
            handles.permission = Some(l);
        }
    }

    // notification-click
    {
        let ctx_clone4 = ctx.clone();
        if let Ok(l) = tauri_api::on_notification_click(move |payload: NotificationPayload| {
            handle_notification_click(&ctx_clone4, payload);
        })
        .await
        {
            handles.notification_click = Some(l);
        }
    }

    ctx.status_msg
        .set("Notification listeners active".to_string());
    handles
}
impl ActiveListeners {
    pub fn new() -> Self {
        Self {
            notification: None,
            token: None,
            permission: None,
            notification_click: None,
        }
    }
}

// --- Helper handlers (shared by replay + live listeners) ---

fn handle_notification_received<F: Fn(&str)>(
    ctx: &AppContext,
    nav: &F,
    notification_payload: NotificationPayload,
) {
    leptos::logging::warn!("on_notification_received: {:?}", notification_payload);
    let mut log_entry = String::new();
    if let Some(notif) = &notification_payload.notification {
        log_entry.push_str(&format!(
            "{} - {}",
            notif.title.clone().unwrap_or_default(),
            notif.body.clone().unwrap_or_default()
        ));
    } else {
        log_entry.push_str(&format!("Data: {:?}", notification_payload.data));
    }
    let mut logs = ctx.notifications_log.get_untracked();
    logs.push(log_entry.clone());
    ctx.notifications_log.set(logs);
    ctx.last_notification.set(log_entry);

    if let Some(url_val) = notification_payload
        .data
        .as_object()
        .and_then(|m| m.get("url"))
        .and_then(|v| v.as_str())
    {
        if url_val == "/notification" {
            nav(url_val);
        }
    }
}

fn handle_notification_click(ctx: &AppContext, payload: NotificationPayload) {
    let mut log_entry = String::from("Click: ");
    if let Some(notif) = &payload.notification {
        log_entry.push_str(&format!(
            "{} - {}",
            notif.title.clone().unwrap_or_default(),
            notif.body.clone().unwrap_or_default()
        ));
    }
    let mut logs = ctx.notifications_log.get();
    logs.push(log_entry.clone());
    ctx.notifications_log.set(logs);
    ctx.last_notification.set(log_entry);
}
