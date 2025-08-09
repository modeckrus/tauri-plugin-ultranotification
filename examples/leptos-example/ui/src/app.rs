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
use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

use crate::app::context::AppContext;

#[component]
pub fn App() -> impl IntoView {
    let ctx = AppContext::new();
    provide_context(ctx.clone());
    view! {
        <Router>
        <Routes fallback=HomePage>
            <Route path=path!("/") view=HomePage/>
            <Route path=path!("/notification") view=NotificationPage/>
        </Routes>
        </Router>
    }
}
