use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Generic wrapper for payload-based messages carried through events or requests.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payload<T> {
    pub payload: T,
}

impl<T> Payload<T> {
    pub fn new(payload: T) -> Self {
        Self { payload }
    }
}

/// Request returned by a ping-style health check (kept for potential internal use).
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingRequest {
    pub value: Option<String>,
}

/// Response returned by a ping-style health check (kept for potential internal use).
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingResponse {
    pub value: Option<String>,
}

/// Configuration placeholder (expandable in the future).
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {}

/// Token response returned from native layer.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenResponse {
    pub token: String,
}

/// Permission response representing current notification permission state.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionResponse {
    pub permission_state: String,
}

/// Foreground settings wrapper.
/// Exposed to JS as `show` for setter and `showNotificationsInForeground` for getter symmetry.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForegroundSettings {
    #[serde(rename = "show")]
    pub show_notifications_in_foreground: bool,
}

/// PushNotification represents a platform-agnostic local/push notification content + metadata.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushNotification {
    pub title: Option<String>,
    pub body: Option<String>,
    #[serde(default)]
    pub data: HashMap<String, String>,
    pub badge: Option<i32>,
    pub sound: Option<String>,
    pub channel_id: Option<String>,
    pub category: Option<String>,
}

/// Payload dispatched to JS listeners for notification events.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPayload {
    pub notification: Option<NotificationContent>,
    pub data: serde_json::Value,
}

/// Inner content structure of a notification.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NotificationContent {
    pub title: Option<String>,
    pub body: Option<String>,
}

/// Token payload used by listener events when only a new token string is sent.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TokenPayload {
    pub token: String,
}

/// Request structure for setting foreground display behaviour.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SetForegroundRequest {
    pub show: bool,
}
