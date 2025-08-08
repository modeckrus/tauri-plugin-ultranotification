use crate::app::types::*;
use serde::{de::DeserializeOwned, Serialize};
use serde_wasm_bindgen::{from_value, to_value};
use thiserror::Error;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"])]
    async fn listen(event: &str, handler: &Closure<dyn FnMut(JsValue)>) -> JsValue;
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
