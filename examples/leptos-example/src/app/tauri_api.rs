use crate::app::types::*;
use serde::{de::DeserializeOwned, Serialize};
use serde_wasm_bindgen::{from_value, to_value};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"])]
    async fn listen(event: &str, handler: &Closure<dyn FnMut(JsValue)>) -> JsValue;
}

#[derive(Debug)]
pub enum ApiError {
    Serialize(String),
    Invoke(String),
    Deserialize(String),
}

impl core::fmt::Display for ApiError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ApiError::Serialize(e) => write!(f, "serialize error: {e}"),
            ApiError::Invoke(e) => write!(f, "invoke error: {e}"),
            ApiError::Deserialize(e) => write!(f, "deserialize error: {e}"),
        }
    }
}

impl std::error::Error for ApiError {}

async fn invoke_typed<Req, Resp>(cmd: &str, req: Option<&Req>) -> Result<Resp, ApiError>
where
    Req: Serialize,
    Resp: DeserializeOwned,
{
    let args = if let Some(r) = req {
        to_value(r).map_err(|e| ApiError::Serialize(e.to_string()))?
    } else {
        JsValue::NULL
    };
    let raw = invoke(cmd, args).await; // Tauri returns JsValue or rejection (handled in JS layer)
    from_value(raw).map_err(|e| ApiError::Deserialize(e.to_string()))
}

// Public high-level API
pub async fn get_token() -> Result<TokenResponse, ApiError> {
    invoke_typed::<(), TokenResponse>("plugin:ultranotification|get_token", None).await
}

pub async fn request_permissions() -> Result<PermissionResponse, ApiError> {
    invoke_typed::<(), PermissionResponse>("plugin:ultranotification|request_permissions", None)
        .await
}

pub async fn set_show_notifications_in_foreground(
    show: bool,
) -> Result<ForegroundSettings, ApiError> {
    let req = SetForegroundRequest { show };
    invoke_typed(
        "plugin:ultranotification|set_show_notifications_in_foreground",
        Some(&req),
    )
    .await
}

pub async fn get_show_notifications_in_foreground() -> Result<ForegroundSettings, ApiError> {
    invoke_typed::<(), ForegroundSettings>(
        "plugin:ultranotification|get_show_notifications_in_foreground",
        None,
    )
    .await
}

// Event listening helper. Consumes closure and leaks it intentionally to keep it alive for app lifetime.
pub async fn listen_event(event: &str, handler: Closure<dyn FnMut(JsValue)>) {
    let _id = listen(event, &handler).await;
    handler.forget();
}
