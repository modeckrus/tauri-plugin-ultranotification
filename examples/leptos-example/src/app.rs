use leptos::task::spawn_local;
use leptos::{ev::SubmitEvent, prelude::*};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"])]
    async fn listen(event: &str, handler: &Closure<dyn FnMut(JsValue)>) -> JsValue;
}

#[derive(Serialize, Deserialize, Clone)]
struct TokenResponse {
    token: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct PermissionResponse {
    #[serde(rename = "permissionState")]
    permission_state: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct ForegroundSettings {
    #[serde(rename = "showNotificationsInForeground")]
    show_notifications_in_foreground: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct NotificationPayload {
    notification: Option<NotificationContent>,
    data: serde_json::Value,
}

#[derive(Serialize, Deserialize, Clone)]
struct NotificationContent {
    title: Option<String>,
    body: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct TokenPayload {
    token: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct SetForegroundRequest {
    show: bool,
}

#[component]
pub fn App() -> impl IntoView {
    let token_msg = RwSignal::new(String::new());
    let permission_msg = RwSignal::new(String::new());
    let status_msg = RwSignal::new(String::new());
    let notifications_log = RwSignal::new(Vec::<String>::new());
    let foreground_enabled = RwSignal::new(true);
    let last_notification = RwSignal::new(String::new());

    // Настройка прослушивания уведомлений при монтировании компонента
    Effect::new(move |_| {
        spawn_local(async move {
            setup_notification_listeners(notifications_log, last_notification, status_msg).await;
        });
    });

    let get_token = move |_ev: SubmitEvent| {
        _ev.prevent_default();
        spawn_local(async move {
            status_msg.set("Getting Firebase token...".to_string());

            match invoke("plugin:ultranotification|get_token", JsValue::null()).await {
                response => match serde_wasm_bindgen::from_value::<TokenResponse>(response) {
                    Ok(token_response) => {
                        token_msg.set(format!("Token: {}", token_response.token));
                        status_msg.set("Token received successfully!".to_string());
                    }
                    Err(e) => {
                        status_msg.set(format!("Error parsing token response: {:?}", e));
                    }
                },
            }
        });
    };

    let request_permissions = move |_ev: SubmitEvent| {
        _ev.prevent_default();
        spawn_local(async move {
            status_msg.set("Requesting notification permissions...".to_string());

            match invoke(
                "plugin:ultranotification|request_permissions",
                JsValue::null(),
            )
            .await
            {
                _response => {
                    status_msg.set("Permission request completed!".to_string());
                    permission_msg.set(
                        "Permissions requested - check system notification settings".to_string(),
                    );
                }
            }
        });
    };

    let toggle_foreground = move |_ev: SubmitEvent| {
        _ev.prevent_default();
        let current = foreground_enabled.get();
        let new_value = !current;

        spawn_local(async move {
            status_msg.set("Updating foreground notification settings...".to_string());

            let request = SetForegroundRequest { show: new_value };
            match serde_wasm_bindgen::to_value(&request) {
                Ok(args) => {
                    match invoke(
                        "plugin:ultranotification|set_show_notifications_in_foreground",
                        args,
                    )
                    .await
                    {
                        response => {
                            match serde_wasm_bindgen::from_value::<ForegroundSettings>(response) {
                                Ok(settings) => {
                                    foreground_enabled
                                        .set(settings.show_notifications_in_foreground);
                                    status_msg.set(format!(
                                        "Foreground notifications: {}",
                                        if settings.show_notifications_in_foreground {
                                            "Enabled"
                                        } else {
                                            "Disabled"
                                        }
                                    ));
                                }
                                Err(e) => {
                                    status_msg
                                        .set(format!("Error parsing settings response: {:?}", e));
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    status_msg.set(format!("Error serializing request: {:?}", e));
                }
            }
        });
    };

    let get_foreground_settings = move |_ev: SubmitEvent| {
        _ev.prevent_default();
        spawn_local(async move {
            status_msg.set("Getting foreground notification settings...".to_string());

            match invoke(
                "plugin:ultranotification|get_show_notifications_in_foreground",
                JsValue::null(),
            )
            .await
            {
                response => match serde_wasm_bindgen::from_value::<ForegroundSettings>(response) {
                    Ok(settings) => {
                        foreground_enabled.set(settings.show_notifications_in_foreground);
                        status_msg.set(format!(
                            "Current setting: Foreground notifications are {}",
                            if settings.show_notifications_in_foreground {
                                "enabled"
                            } else {
                                "disabled"
                            }
                        ));
                    }
                    Err(e) => {
                        status_msg.set(format!("Error parsing settings response: {:?}", e));
                    }
                },
            }
        });
    };

    let clear_notifications = move |_ev: SubmitEvent| {
        _ev.prevent_default();
        notifications_log.set(Vec::new());
        last_notification.set(String::new());
        status_msg.set("Notifications log cleared".to_string());
    };

    view! {
        <main class="container">
            <h1>"Firebase Notifications Demo"</h1>
            <p class="description">"Demo for Firebase push notifications with foreground control"</p>

            <div class="actions">
                <div class="action-group">
                    <h3>"Basic Functions"</h3>
                    <form on:submit=get_token>
                        <button type="submit" class="btn btn-primary">"Get Firebase Token"</button>
                    </form>

                    <form on:submit=request_permissions>
                        <button type="submit" class="btn btn-secondary">"Request Permissions"</button>
                    </form>
                </div>

                <div class="action-group">
                    <h3>"Foreground Notifications"</h3>
                    <form on:submit=get_foreground_settings>
                        <button type="submit" class="btn btn-info">"Get Current Settings"</button>
                    </form>

                    <form on:submit=toggle_foreground>
                        <button type="submit" class="btn btn-warning">
                            { move || format!("{} Foreground Notifications",
                                if foreground_enabled.get() { "Disable" } else { "Enable" }) }
                        </button>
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
                <p class="status-msg">{ move || status_msg.get() }</p>
            </div>

            <div class="results">
                <div class="result-item">
                    <h4>"Token:"</h4>
                    <p class="token-msg">{ move || token_msg.get() }</p>
                </div>

                <div class="result-item">
                    <h4>"Permissions:"</h4>
                    <p class="permission-msg">{ move || permission_msg.get() }</p>
                </div>

                <div class="result-item">
                    <h4>"Foreground Settings:"</h4>
                    <p class="settings-msg">
                        { move || format!("Show in foreground: {}",
                            if foreground_enabled.get() { "✅ Enabled" } else { "❌ Disabled" }) }
                    </p>
                </div>

                <div class="result-item">
                    <h4>"Last Notification:"</h4>
                    <p class="last-notification">{ move || last_notification.get() }</p>
                </div>

                <div class="result-item">
                    <h4>"Notifications Log:"</h4>
                    <div class="notifications-log">
                        {move || {
                            let logs = notifications_log.get();
                            if logs.is_empty() {
                                view! {
                                    <div>
                                        <p class="no-notifications">"No notifications received yet"</p>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div>
                                        {logs.into_iter().enumerate().map(|(i, log)| {
                                            view! {
                                                <div class="notification-entry">
                                                    <span class="notification-index">{format!("#{}: ", i + 1)}</span>
                                                    <span class="notification-content">{log}</span>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                </div>
            </div>
        </main>
    }
}

// Функция для настройки прослушивания событий уведомлений
async fn setup_notification_listeners(
    _notifications_log: RwSignal<Vec<String>>,
    _last_notification: RwSignal<String>,
    status_msg: RwSignal<String>,
) {
    // Используем простой подход с периодической проверкой, так как у нас нет прямого доступа к event listeners в Rust
    // В реальном приложении лучше использовать JavaScript bindings
    status_msg.set("Notification listeners setup (simulated)".to_string());

    // Здесь можно добавить логику для прослушивания событий
    // Например, через JavaScript bindings или WebSocket
}
