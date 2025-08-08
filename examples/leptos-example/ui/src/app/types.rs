use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TokenResponse {
    pub token: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PermissionResponse {
    #[serde(rename = "permissionState")]
    pub permission_state: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ForegroundSettings {
    #[serde(rename = "showNotificationsInForeground")]
    pub show_notifications_in_foreground: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NotificationPayload {
    pub notification: Option<NotificationContent>,
    pub data: serde_json::Value,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NotificationContent {
    pub title: Option<String>,
    pub body: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TokenPayload {
    pub token: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SetForegroundRequest {
    pub show: bool,
}
