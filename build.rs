const COMMANDS: &[&str] = &[
    "ping",
    "get_token",
    "request_permissions",
    "set_show_notifications_in_foreground",
    "get_show_notifications_in_foreground",
    "show_notification",
    "drain_events",
    "registerListener",
    "unregister_listener",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
