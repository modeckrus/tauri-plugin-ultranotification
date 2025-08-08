use leptos::prelude::*;

#[derive(Copy, Clone)]
pub struct AppContext {
    pub token_msg: RwSignal<String>,
    pub permission_msg: RwSignal<String>,
    pub status_msg: RwSignal<String>,
    pub notifications_log: RwSignal<Vec<String>>,
    pub foreground_enabled: RwSignal<bool>,
    pub last_notification: RwSignal<String>,
}

impl AppContext {
    pub fn new() -> Self {
        Self {
            token_msg: RwSignal::new(String::new()),
            permission_msg: RwSignal::new(String::new()),
            status_msg: RwSignal::new(String::new()),
            notifications_log: RwSignal::new(Vec::new()),
            foreground_enabled: RwSignal::new(true),
            last_notification: RwSignal::new(String::new()),
        }
    }
}
