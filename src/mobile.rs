//! iOS: every call is forwarded to the Swift plugin (ios/Sources/GameCenterPlugin.swift).

use serde::de::{DeserializeOwned, IgnoredAny};
use tauri::{
  AppHandle, Runtime,
  plugin::{PluginApi, PluginHandle},
};

use crate::{
  AuthState, Result,
  models::{AuthenticateRequest, ReportAchievementRequest, SubmitScoreRequest},
};

tauri::ios_plugin_binding!(init_plugin_gamecenter);

pub fn init<R: Runtime, C: DeserializeOwned>(
  _app: &AppHandle<R>,
  api: PluginApi<R, C>,
) -> Result<Gamecenter<R>> {
  let handle = api.register_ios_plugin(init_plugin_gamecenter)?;
  Ok(Gamecenter(handle))
}

/// Access to the Game Center APIs. Get it with [`GamecenterExt::gamecenter`](crate::GamecenterExt::gamecenter).
pub struct Gamecenter<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Gamecenter<R> {
  /// Signs the local player in. With `interactive` false no UI is ever shown; with it true the
  /// sign-in sheet GameKit asked for may be shown, and the call resolves once it closes.
  /// Never fails because the player declined: that resolves `authenticated: false`.
  pub async fn authenticate(&self, interactive: bool) -> Result<AuthState> {
    let request = AuthenticateRequest { interactive };
    Ok(
      self
        .0
        .run_mobile_plugin_async("authenticate", request)
        .await?,
    )
  }

  /// Whether the local player is signed in.
  pub async fn is_authenticated(&self) -> Result<bool> {
    let state: AuthState = self
      .0
      .run_mobile_plugin_async("isAuthenticated", ())
      .await?;
    Ok(state.authenticated)
  }

  /// Submits a score to a leaderboard. Fails with `NOT_AUTHENTICATED` when signed out.
  pub async fn submit_score(
    &self,
    leaderboard_id: impl Into<String>,
    score: i64,
    context: i64,
  ) -> Result<()> {
    let request = SubmitScoreRequest {
      leaderboard_id: leaderboard_id.into(),
      score,
      context,
    };
    self.run("submitScore", request).await
  }

  /// Reports progress (0 to 100) towards an achievement. Fails with `NOT_AUTHENTICATED` when
  /// signed out.
  pub async fn report_achievement(
    &self,
    achievement_id: impl Into<String>,
    percent: f64,
    show_completion_banner: bool,
  ) -> Result<()> {
    let request = ReportAchievementRequest {
      achievement_id: achievement_id.into(),
      percent,
      show_completion_banner,
    };
    self.run("reportAchievement", request).await
  }

  /// Opens the Game Center dashboard. Fails with `NOT_AUTHENTICATED` when signed out.
  pub async fn show_dashboard(&self) -> Result<()> {
    self.run("showDashboard", ()).await
  }

  async fn run(&self, command: &str, payload: impl serde::Serialize) -> Result<()> {
    let _: IgnoredAny = self.0.run_mobile_plugin_async(command, payload).await?;
    Ok(())
  }
}
