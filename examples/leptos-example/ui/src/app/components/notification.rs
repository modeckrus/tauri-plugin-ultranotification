use crate::app::context::AppContext;
use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_navigate};

#[component]
pub fn NotificationPage() -> impl IntoView {
    let navigate = use_navigate();
    let ctx = use_context::<AppContext>();
    let last = ctx
        .as_ref()
        .map(|c| c.last_notification.get_untracked())
        .unwrap_or_default();
    view! { <div style="display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:100vh;gap:1rem;">
        <h2>"Notification Page"</h2>
        <p>{ last }</p>
        <button class="btn btn-primary" on:click=move |_| { navigate("/", Default::default()); } >"Back"</button>
        <A href="/">"Go Home"</A>
    </div> }
}
