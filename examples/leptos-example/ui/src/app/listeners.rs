use crate::app::context::AppContext;
use crate::app::types::*;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"])]
    async fn listen(event: &str, handler: &Closure<dyn FnMut(JsValue)>) -> JsValue;
}

pub async fn setup_notification_listeners<F>(ctx: AppContext, nav: F)
where
    F: Fn(&str) + Clone + 'static,
{
    ctx.status_msg
        .set("Setting up notification listeners...".to_string());

    // notification-received
    let ctx_clone = ctx.clone();
    let nav_fn = nav.clone();
    let handler = Closure::wrap(Box::new(move |event: JsValue| {
        leptos::logging::log!("Notification receiver triggered");
        if let Ok(payload) = js_sys::Reflect::get(&event, &JsValue::from_str("payload")) {
            leptos::logging::warn!("Received notification: {:?}", payload);
            if let Ok(notification_payload) =
                serde_wasm_bindgen::from_value::<NotificationPayload>(payload.clone())
            {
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
                let mut logs = ctx_clone.notifications_log.get();
                logs.push(log_entry.clone());
                ctx_clone.notifications_log.set(logs);
                ctx_clone.last_notification.set(log_entry);
                if let Some(url_val) = notification_payload.data.get("url") {
                    if url_val.is_string() {
                        let url = url_val.as_str().unwrap_or("");
                        if url == "/notification" {
                            nav_fn(url);
                        }
                    }
                }
            }
        }
    }) as Box<dyn FnMut(JsValue)>);
    let _listener = listen("notification-received", &handler).await;
    handler.forget();
    leptos::logging::log!("Notification receiver registered");
    // token-received
    let ctx_clone2 = ctx.clone();
    let token_handler = Closure::wrap(Box::new(move |event: JsValue| {
        if let Ok(payload) = js_sys::Reflect::get(&event, &JsValue::from_str("payload")) {
            if let Ok(token_payload) = serde_wasm_bindgen::from_value::<TokenPayload>(payload) {
                ctx_clone2
                    .token_msg
                    .set(format!("Token: {}", token_payload.token));
            }
        }
    }) as Box<dyn FnMut(JsValue)>);
    let _token_listener = listen("token-received", &token_handler).await;
    token_handler.forget();

    // permissionStateChange
    let ctx_clone3 = ctx.clone();
    let perm_handler = Closure::wrap(Box::new(move |event: JsValue| {
        if let Ok(payload) = js_sys::Reflect::get(&event, &JsValue::from_str("payload")) {
            if let Ok(perm_payload) = serde_wasm_bindgen::from_value::<PermissionResponse>(payload)
            {
                ctx_clone3
                    .permission_msg
                    .set(format!("Permission: {}", perm_payload.permission_state));
            }
        }
    }) as Box<dyn FnMut(JsValue)>);
    let _perm_listener = listen("permissionStateChange", &perm_handler).await;
    perm_handler.forget();

    ctx.status_msg
        .set("Notification listeners active".to_string());
}
