//! Rust command handlers, registered on every platform but iOS. They forward to
//! [`Gamecenter`](crate::Gamecenter): GameKit on macOS, an `UNSUPPORTED` error elsewhere. On iOS no
//! handler is registered and Tauri forwards `plugin:gamecenter|<command>` straight to the Swift
//! plugin.

use tauri::{AppHandle, Runtime, command};

use crate::{AuthState, GamecenterExt, Result};

#[command]
pub(crate) async fn authenticate<R: Runtime>(
  app: AppHandle<R>,
  interactive: Option<bool>,
) -> Result<AuthState> {
  let interactive = interactive.unwrap_or(false);
  app.gamecenter().authenticate(interactive).await
}

#[command]
pub(crate) async fn is_authenticated<R: Runtime>(app: AppHandle<R>) -> Result<AuthState> {
  let authenticated = app.gamecenter().is_authenticated().await?;
  Ok(AuthState { authenticated })
}

#[command(rename_all = "camelCase")]
pub(crate) async fn submit_score<R: Runtime>(
  app: AppHandle<R>,
  leaderboard_id: String,
  score: i64,
  context: Option<i64>,
) -> Result<()> {
  let context = context.unwrap_or(0);
  app
    .gamecenter()
    .submit_score(leaderboard_id, score, context)
    .await
}

#[command(rename_all = "camelCase")]
pub(crate) async fn report_achievement<R: Runtime>(
  app: AppHandle<R>,
  achievement_id: String,
  percent: f64,
  show_completion_banner: Option<bool>,
) -> Result<()> {
  let show_completion_banner = show_completion_banner.unwrap_or(true);
  app
    .gamecenter()
    .report_achievement(achievement_id, percent, show_completion_banner)
    .await
}

#[command]
pub(crate) async fn show_dashboard<R: Runtime>(app: AppHandle<R>) -> Result<()> {
  app.gamecenter().show_dashboard().await
}
