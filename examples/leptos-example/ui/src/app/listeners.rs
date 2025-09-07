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
    // notification-received
    {
        let ctx_clone = ctx.clone();
        let nav_fn = nav.clone();
        let h = tauri_api::on_notification_received(
            move |notification_payload: NotificationPayload| {
                handle_notification_received(&ctx_clone, notification_payload);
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
            handle_notification_click(&ctx_clone4, &nav, payload);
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

/// Запускает бесконечный опрос `drain_events` каждые 500 мс.
/// Логи выводятся только если буфер не пуст.
pub fn start_drain_events_polling(ctx: AppContext, nav: impl Fn(&str) + Clone + 'static) {
    use gloo_timers::future::sleep;
    use leptos::reactive::spawn_local;
    use std::time::Duration;

    // Контекст сейчас не используется внутри, но оставляем на будущее (например,
    // для записи событий в сигналы). Если пока не нужен, можно убрать параметр.
    let _ = ctx;

    spawn_local(async move {
        loop {
            match tauri_api::drain_events().await {
                Ok(events) => {
                    if !events.is_empty() {
                        for ev in &events {
                            leptos::logging::warn!(
                                "[poll drain_events] type={} ts={} payload={}",
                                ev.r#type,
                                ev.timestamp,
                                ev.payload
                            );
                            if ev.delivered == Some(false) {
                                continue;
                            }
                            match ev.r#type.as_str() {
                                "notification-received" => {
                                    handle_notification_received(
                                        &ctx,
                                        serde_json::from_value(ev.payload.clone()).unwrap(),
                                    );
                                }
                                "notification-click" => {
                                    handle_notification_click(
                                        &ctx,
                                        &nav,
                                        serde_json::from_value(ev.payload.clone()).unwrap(),
                                    );
                                }

                                _ => {
                                    leptos::logging::warn!("Unknown event type: {}", ev.r#type);
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    leptos::logging::error!("drain_events poll error: {e}");
                }
            }
            sleep(Duration::from_millis(500)).await;
        }
    });
}

// --- Helper handlers (shared by replay + live listeners) ---

fn handle_notification_received(ctx: &AppContext, notification_payload: NotificationPayload) {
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
}

fn handle_notification_click<F: Fn(&str)>(ctx: &AppContext, nav: &F, payload: NotificationPayload) {
    let mut log_entry = String::from("Click: ");
    if let Some(notif) = &payload.notification {
        log_entry.push_str(&format!(
            "{} - {}",
            notif.title.clone().unwrap_or_default(),
            notif.body.clone().unwrap_or_default()
        ));
    }
    let mut logs = ctx.notifications_log.get_untracked();
    logs.push(log_entry.clone());
    ctx.notifications_log.set(logs);
    ctx.last_notification.set(log_entry);
    if let Some(url_val) = payload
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
