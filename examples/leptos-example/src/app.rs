use leptos::prelude::*;
use leptos_router::prelude::*;

pub mod context;
pub mod listeners;
pub mod tauri_api;
pub mod types;
pub mod components {
    pub mod home;
    pub mod notification;
}

use components::home::HomePage;
use components::notification::NotificationPage;
use context::AppContext;
use listeners::setup_notification_listeners;

#[component]
pub fn App() -> impl IntoView {
    // Create shared signals
    let ctx = AppContext::new();
    provide_context(ctx.clone());

    // Setup listeners once at mount
    Effect::new(move |_| {
        let ctx_clone = ctx.clone();
        spawn_local(async move {
            setup_notification_listeners(ctx_clone).await;
        });
    });

    view! {
        <Router>
            <Routes>
                <Route path="/" view=HomePage/>
                <Route path="/notification" view=NotificationPage/>
            </Routes>
        </Router>
    }
}
