use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Ultranotification;
#[cfg(mobile)]
use mobile::Ultranotification;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the ultranotification APIs.
pub trait UltranotificationExt<R: Runtime> {
    fn ultranotification(&self) -> &Ultranotification<R>;
}

impl<R: Runtime, T: Manager<R>> crate::UltranotificationExt<R> for T {
    fn ultranotification(&self) -> &Ultranotification<R> {
        self.state::<Ultranotification<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("ultranotification")
        .invoke_handler(tauri::generate_handler![
            commands::get_token,
            commands::request_permissions,
            commands::check_permission,
            commands::set_show_notifications_in_foreground,
            commands::get_show_notifications_in_foreground,
            commands::show_notification,
            commands::drain_events
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let ultranotification = mobile::init(app, api)?;
            #[cfg(desktop)]
            let ultranotification = desktop::init(app, api)?;
            app.manage(ultranotification);
            Ok(())
        })
        .build()
}
