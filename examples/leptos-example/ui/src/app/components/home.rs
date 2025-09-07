use crate::app::listeners::{setup_notification_listeners, start_drain_events_polling};
use crate::app::tauri_api;
use crate::app::{context::AppContext, tauri_api::show_notification};
use leptos::prelude::*;
use leptos::reactive::spawn_local;
use leptos_router::{components::A, hooks::use_navigate};

#[component]
pub fn HomePage() -> impl IntoView {
    // Create shared signals
    let ctx = expect_context::<AppContext>();
    let navigate = use_navigate();
    // Setup listeners once at mount (no storage of handles to avoid Send/Sync bounds in wasm)
    {
        use std::cell::Cell;
        use std::rc::Rc;
        let mounted = Rc::new(Cell::new(false));
        let mounted_check = mounted.clone();
        Effect::new(move |_| {
            if !mounted_check.get() {
                mounted_check.set(true);
                let ctx_clone = ctx.clone();
                let nav = {
                    let navigate = navigate.clone();
                    move |url: &str| {
                        leptos::logging::warn!("Navigation requested");
                        navigate(url, Default::default());
                    }
                };
                spawn_local(async move {
                    // Ignore handles; they live for app lifetime
                    let _ = setup_notification_listeners(ctx_clone.clone(), nav.clone()).await;
                    // Start periodic drain_events polling
                    start_drain_events_polling(ctx_clone.clone(), nav.clone());

                    // Check permissions on startup
                    match tauri_api::check_permission().await {
                        Ok(resp) => {
                            ctx_clone
                                .permission_msg
                                .set(format!("Permission: {}", resp.permission_state));
                            ctx_clone
                                .status_msg
                                .set("Permission status loaded".to_string());
                        }
                        Err(e) => {
                            ctx_clone
                                .status_msg
                                .set(format!("Failed to check permission on startup: {e}"));
                        }
                    }
                });
            }
        });
    }

    let get_token = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let ctx = ctx.clone();
        spawn_local(async move {
            ctx.status_msg.set("Getting Firebase token...".to_string());
            match tauri_api::get_token().await {
                Ok(token_response) => {
                    ctx.token_msg
                        .set(format!("Token: {}", token_response.token));
                    ctx.status_msg
                        .set("Token received successfully!".to_string());
                }
                Err(e) => ctx.status_msg.set(format!("Error: {e}")),
            }
        });
    };

    let request_permissions = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let ctx = ctx.clone();
        spawn_local(async move {
            ctx.status_msg
                .set("Requesting notification permissions...".to_string());
            match tauri_api::request_permissions().await {
                Ok(resp) => {
                    ctx.status_msg
                        .set("Permission request completed!".to_string());
                    ctx.permission_msg
                        .set(format!("Permission: {}", resp.permission_state));
                }
                Err(e) => ctx.status_msg.set(format!("Error: {e}")),
            }
        });
    };

    let check_permission = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let ctx = ctx.clone();
        spawn_local(async move {
            ctx.status_msg
                .set("Checking notification permissions...".to_string());
            match tauri_api::check_permission().await {
                Ok(resp) => {
                    ctx.status_msg
                        .set("Permission check completed!".to_string());
                    ctx.permission_msg
                        .set(format!("Permission: {}", resp.permission_state));
                }
                Err(e) => ctx.status_msg.set(format!("Error: {e}")),
            }
        });
    };

    let toggle_foreground = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let ctx = ctx.clone();
        let new_value = !ctx.foreground_enabled.get();
        spawn_local(async move {
            ctx.status_msg
                .set("Updating foreground notification settings...".to_string());
            match tauri_api::set_show_notifications_in_foreground(new_value).await {
                Ok(settings) => {
                    ctx.foreground_enabled
                        .set(settings.show_notifications_in_foreground);
                    ctx.status_msg.set(format!(
                        "Foreground notifications: {}",
                        if settings.show_notifications_in_foreground {
                            "Enabled"
                        } else {
                            "Disabled"
                        }
                    ));
                }
                Err(e) => ctx.status_msg.set(format!("Error: {e}")),
            }
        });
    };

    let get_foreground_settings = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let ctx = ctx.clone();
        spawn_local(async move {
            ctx.status_msg
                .set("Getting foreground notification settings...".to_string());
            match tauri_api::get_show_notifications_in_foreground().await {
                Ok(settings) => {
                    ctx.foreground_enabled
                        .set(settings.show_notifications_in_foreground);
                    ctx.status_msg.set(format!(
                        "Current setting: Foreground notifications are {}",
                        if settings.show_notifications_in_foreground {
                            "enabled"
                        } else {
                            "disabled"
                        }
                    ));
                }
                Err(e) => ctx.status_msg.set(format!("Error: {e}")),
            }
        });
    };

    let clear_notifications = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        ctx.notifications_log.set(Vec::new());
        ctx.last_notification.set(String::new());
        ctx.status_msg.set("Notifications log cleared".to_string());
    };

    let click_show_notification = move |ev: leptos::ev::MouseEvent| {
        ev.prevent_default();
        spawn_local(async move {
            if let Err(err) = show_notification().await {
                leptos::logging::error!("Error showing notification: {}", err);
            }
        });
    };

    view! {
        <main class="container">
            <h1>"Firebase Notifications Demo"</h1>
            <p class="description">"Demo for Firebase push notifications with foreground control"</p>
            <A href="/notification">"Go to Notification Page"</A>
            <button type="button" class="btn btn-danger" on:click=click_show_notification>"Show Notifications"</button>
            <div class="actions">
                <div class="action-group">
                    <h3>"Basic Functions"</h3>
                    <form on:submit=get_token>
                        <button type="submit" class="btn btn-primary">"Get Firebase Token"</button>
                    </form>
                    <form on:submit=check_permission>
                        <button type="submit" class="btn btn-secondary">"Check Permissions"</button>
                    </form>
                    <form on:submit=request_permissions>
                        <button type="submit" class="btn btn-warning">"Request Permissions"</button>
                    </form>
                </div>
                <div class="action-group">
                    <h3>"Foreground Notifications"</h3>
                    <form on:submit=get_foreground_settings>
                        <button type="submit" class="btn btn-info">"Get Current Settings"</button>
                    </form>
                    <form on:submit=toggle_foreground>
                        <button type="submit" class="btn btn-warning">{ move || format!("{} Foreground Notifications", if ctx.foreground_enabled.get() { "Disable" } else { "Enable" }) }</button>
                    </form>
                </div>
                <div class="action-group">
                    <h3>"Notifications Log"</h3>
                    <form on:submit=clear_notifications>
                        <button type="submit" class="btn btn-danger">"Clear Notifications"</button>
                    </form>
                </div>
            </div>
            <div class="status">
                <p class="status-msg">{ move || ctx.status_msg.get() }</p>
            </div>
            <div class="results">
                <div class="result-item">
                    <h4>"Token:"</h4>
                    <p class="token-msg">{ move || ctx.token_msg.get() }</p>
                </div>
                <div class="result-item">
                    <h4>"Permissions:"</h4>
                    <p class="permission-msg">{ move || ctx.permission_msg.get() }</p>
                </div>
                <div class="result-item">
                    <h4>"Foreground Settings:"</h4>
                    <p class="settings-msg">{ move || format!("Show in foreground: {}", if ctx.foreground_enabled.get() { "✅ Enabled" } else { "❌ Disabled" }) }</p>
                </div>
                <div class="result-item">
                    <h4>"Last Notification:"</h4>
                    <p class="last-notification">{ move || ctx.last_notification.get() }</p>
                </div>
                <div class="result-item">
                    <h4>"Notifications Log:"</h4>
                    <div class="notifications-log">{move || {
                        let logs = ctx.notifications_log.get();
                        if logs.is_empty() { view! { <div><p class="no-notifications">"No notifications received yet"</p></div> }.into_any() } else { view! { <div>{logs.into_iter().enumerate().map(|(i, log)| view! { <div class="notification-entry"><span class="notification-index">{format!("#{}: ", i + 1)}</span><span class="notification-content">{log}</span></div> }).collect_view()}</div> }.into_any() }
                    }}</div>
                </div>
            </div>
        </main>
    }
}
