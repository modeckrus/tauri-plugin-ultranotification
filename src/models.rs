use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    // Plugin configuration can be added here
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenResponse {
    pub token: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionResponse {
    pub permission_state: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForegroundSettings {
    pub show_notifications_in_foreground: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushNotification {
    pub title: Option<String>,
    pub body: Option<String>,
    pub data: std::collections::HashMap<String, String>,
    pub badge: Option<i32>,
    pub sound: Option<String>,
    pub channel_id: Option<String>,
    pub category: Option<String>,
}
