//! Apple Game Center (GameKit) for Tauri apps: sign-in, leaderboard scores, achievements and the
//! Game Center dashboard.
//!
//! Supported on **iOS 14+** (Swift, `ios/Sources/GameCenterPlugin.swift`) and **macOS 11+**
//! (Rust through the `objc2` GameKit bindings), with the same commands, results and error codes.
//! On every other platform the plugin still registers, so one codebase can ship everywhere, but
//! every command and every [`Gamecenter`] method fails with [`Error::Unsupported`]
//! (error code `UNSUPPORTED`).
//!
//! # Setup
//!
//! ```rust,ignore
//! tauri::Builder::default()
//!   .plugin(tauri_plugin_gamecenter::init())
//!   .run(tauri::generate_context!())
//!   .expect("error while running tauri application");
//! ```
//!
//! Then allow the commands in a capability (`"gamecenter:default"`) and add the
//! `com.apple.developer.game-center` entitlement to the iOS and/or macOS app. See the README for the full
//! setup, including App Store Connect.
//!
//! # From Rust
//!
//! ```rust,ignore
//! use tauri_plugin_gamecenter::GamecenterExt;
//!
//! async fn on_game_over<R: tauri::Runtime>(app: tauri::AppHandle<R>, score: i64) {
//!   let gamecenter = app.gamecenter();
//!   if gamecenter.authenticate(false).await.is_ok_and(|state| state.authenticated) {
//!     let _ = gamecenter.submit_score("com.example.highscores", score, 0).await;
//!   }
//! }
//! ```

use tauri::{
  Manager, Runtime,
  plugin::{Builder, TauriPlugin},
};

#[cfg(not(target_os = "ios"))]
mod commands;
mod error;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "ios")]
mod mobile;
mod models;
#[cfg(not(any(target_os = "ios", target_os = "macos")))]
mod unsupported;

pub use error::{Error, GAMEKIT, NO_VIEW, NOT_AUTHENTICATED, Result, UNSUPPORTED};
pub use models::*;

#[cfg(target_os = "macos")]
pub use macos::Gamecenter;
#[cfg(target_os = "ios")]
pub use mobile::Gamecenter;
#[cfg(not(any(target_os = "ios", target_os = "macos")))]
pub use unsupported::Gamecenter;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`], [`tauri::WebviewWindow`] and any other
/// [`Manager`] to access the Game Center APIs.
pub trait GamecenterExt<R: Runtime> {
  /// The plugin's Game Center API. Panics if the plugin was not registered with [`init`].
  fn gamecenter(&self) -> &Gamecenter<R>;
}

impl<R: Runtime, T: Manager<R>> GamecenterExt<R> for T {
  fn gamecenter(&self) -> &Gamecenter<R> {
    self.state::<Gamecenter<R>>().inner()
  }
}

/// Initializes the plugin. Register it with [`tauri::Builder::plugin`].
pub fn init<R: Runtime>() -> TauriPlugin<R> {
  let builder = Builder::new("gamecenter");
  // On iOS the commands have no Rust handler: Tauri forwards them to the Swift plugin.
  #[cfg(not(target_os = "ios"))]
  let builder = builder.invoke_handler(tauri::generate_handler![
    commands::authenticate,
    commands::is_authenticated,
    commands::submit_score,
    commands::report_achievement,
    commands::show_dashboard,
  ]);
  builder
    .setup(|app, api| {
      #[cfg(target_os = "ios")]
      let gamecenter = mobile::init(app, api)?;
      #[cfg(target_os = "macos")]
      let gamecenter = macos::init(app, api)?;
      #[cfg(not(any(target_os = "ios", target_os = "macos")))]
      let gamecenter = unsupported::init(app, api)?;
      app.manage(gamecenter);
      Ok(())
    })
    .build()
}
