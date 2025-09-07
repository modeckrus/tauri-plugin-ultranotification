use crate::app::types::*;
use serde::{de::DeserializeOwned, Serialize};
use serde_wasm_bindgen::{from_value, to_value};
use thiserror::Error;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;

    // Raw internal (not public TS API) functions used by addPluginListener in @tauri-apps/api/core
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    fn transformCallback(callback: &Closure<dyn FnMut(JsValue)>, once: bool) -> String;

    // -------- Variant C global bridge bindings (window.__ULTRA__) --------
    #[wasm_bindgen(js_namespace = ["window", "__ULTRA__"])]
    async fn getToken() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__ULTRA__"])]
    async fn requestPermissions() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__ULTRA__"])]
    async fn checkPermission() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__ULTRA__"])]
    async fn setShowNotificationsInForeground(show: bool);

    #[wasm_bindgen(js_namespace = ["window", "__ULTRA__"])]
    async fn getShowNotificationsInForeground() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__ULTRA__"])]
    async fn showNotification(notification: JsValue);
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("serialize error: {0}")]
    Serialize(serde_wasm_bindgen::Error),
    #[error("invoke error: {0:?}")]
    Invoke(JsValue),
    #[error("deserialize error: {0}")]
    Deserialize(serde_wasm_bindgen::Error),
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct BufferedEvent {
    #[serde(rename = "type")]
    pub r#type: String,
    pub timestamp: f64,
    pub delivered: Option<bool>,
    pub payload: serde_json::Value,
}

pub async fn drain_events() -> Result<Vec<BufferedEvent>, ApiError> {
    let raw = invoke("plugin:ultranotification|drain_events", JsValue::NULL)
        .await
        .map_err(ApiError::Invoke)?;
    if let Ok(events_val) = js_sys::Reflect::get(&raw, &JsValue::from_str("events")) {
        from_value(events_val).map_err(ApiError::Deserialize)
    } else {
        Ok(vec![])
    }
}
async fn invoke_typed<Req, Resp>(cmd: &str, req: Option<&Req>) -> Result<Resp, ApiError>
where
    Req: Serialize,
    Resp: DeserializeOwned,
{
    let args = if let Some(r) = req {
        to_value(r).map_err(ApiError::Serialize)?
    } else {
        JsValue::NULL
    };
    let raw = invoke(cmd, args).await.map_err(ApiError::Invoke)?;
    from_value(raw).map_err(ApiError::Deserialize)
}

// ---------- Plugin Event Listener Abstraction ----------

pub struct PluginListenerHandle;

impl PluginListenerHandle {
    pub async fn unregister(self) -> Result<(), ApiError> {
        // No-op in the refactored global-event version.
        Ok(())
    }
}

fn listen_global(
    event: &str,
    mut handler: Box<dyn FnMut(JsValue)>,
) -> Result<PluginListenerHandle, ApiError> {
    // Use the Tauri event API exposed in JS:
    // window.__TAURI__.event.listen(event, callback)
    if let Some(event_ns) =
        js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__TAURI__")).ok()
    {
        if let Ok(core_obj) = js_sys::Reflect::get(&event_ns, &JsValue::from_str("event")) {
            if let Ok(listen_fn) = js_sys::Reflect::get(&core_obj, &JsValue::from_str("listen")) {
                if listen_fn.is_function() {
                    let cb = Closure::wrap(handler);
                    // call listen(event, cb)
                    let _ = js_sys::Reflect::apply(
                        &listen_fn
                            .dyn_into::<js_sys::Function>()
                            .expect("listen is function"),
                        &core_obj,
                        &js_sys::Array::of2(&JsValue::from_str(event), cb.as_ref().unchecked_ref()),
                    );
                    // leak closure intentionally (lifetime = app)
                    cb.forget();
                    return Ok(PluginListenerHandle);
                }
            }
        }
    }
    Err(ApiError::Invoke(JsValue::from_str(
        "Global event API not available",
    )))
}

// ---------- High-level Typed Listener Registration ----------

pub async fn on_token_received<F>(mut handler: F) -> Result<PluginListenerHandle, ApiError>
where
    F: FnMut(TokenPayload) + 'static,
{
    listen_global(
        "token-received",
        Box::new(move |js_val: JsValue| {
            if let Ok(obj) = js_sys::Reflect::get(&js_val, &"payload".into()) {
                if let Ok(parsed) = from_value::<TokenPayload>(obj) {
                    handler(parsed);
                }
            }
        }),
    )
}

pub async fn on_permission_state_change<F>(mut handler: F) -> Result<PluginListenerHandle, ApiError>
where
    F: FnMut(PermissionResponse) + 'static,
{
    listen_global(
        "permissionStateChange",
        Box::new(move |js_val: JsValue| {
            if let Ok(obj) = js_sys::Reflect::get(&js_val, &"payload".into()) {
                if let Ok(parsed) = from_value::<PermissionResponse>(obj) {
                    handler(parsed);
                }
            }
        }),
    )
}

pub async fn on_notification_received<F>(mut handler: F) -> Result<PluginListenerHandle, ApiError>
where
    F: FnMut(NotificationPayload) + 'static,
{
    listen_global(
        "notification-received",
        Box::new(move |js_val: JsValue| {
            if let Ok(obj) = js_sys::Reflect::get(&js_val, &"payload".into()) {
                if let Ok(parsed) = from_value::<NotificationPayload>(obj) {
                    handler(parsed);
                }
            }
        }),
    )
}

pub async fn on_notification_click<F>(mut handler: F) -> Result<PluginListenerHandle, ApiError>
where
    F: FnMut(NotificationPayload) + 'static,
{
    listen_global(
        "notification-click",
        Box::new(move |js_val: JsValue| {
            if let Ok(obj) = js_sys::Reflect::get(&js_val, &"payload".into()) {
                if let Ok(parsed) = from_value::<NotificationPayload>(obj) {
                    handler(parsed);
                }
            }
        }),
    )
}

// Public high-level API
pub async fn get_token() -> Result<TokenResponse, ApiError> {
    // Try global bridge first
    let js_val = getToken().await;
    from_value(js_val).map_err(ApiError::Deserialize)
}

pub async fn request_permissions() -> Result<PermissionResponse, ApiError> {
    let js_val = requestPermissions().await;
    from_value(js_val).map_err(ApiError::Deserialize)
}

pub async fn check_permission() -> Result<PermissionResponse, ApiError> {
    let js_val = checkPermission().await;
    from_value(js_val).map_err(ApiError::Deserialize)
}

pub async fn set_show_notifications_in_foreground(
    show: bool,
) -> Result<ForegroundSettings, ApiError> {
    setShowNotificationsInForeground(show).await;
    Ok(ForegroundSettings {
        show_notifications_in_foreground: show,
    })
}

pub async fn get_show_notifications_in_foreground() -> Result<ForegroundSettings, ApiError> {
    let js_val = getShowNotificationsInForeground().await;
    from_value(js_val).map_err(ApiError::Deserialize)
}

pub async fn show_notification() -> Result<(), ApiError> {
    leptos::logging::warn!("show_notification called");
    invoke_typed::<(), ()>("plugin:ultranotification|show_notification", None).await
}
