//! Every platform but iOS and macOS: Game Center is unavailable and every call returns
//! [`Error::Unsupported`](crate::Error::Unsupported).

use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime, plugin::PluginApi};

use crate::{AuthState, Error, Result};

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> Result<Gamecenter<R>> {
  Ok(Gamecenter(app.clone()))
}

/// Access to the Game Center APIs. Get it with [`GamecenterExt::gamecenter`](crate::GamecenterExt::gamecenter).
///
/// On this platform every method returns [`Error::Unsupported`].
pub struct Gamecenter<R: Runtime>(#[allow(dead_code)] AppHandle<R>);

impl<R: Runtime> Gamecenter<R> {
  /// Signs the local player in. See the iOS or macOS documentation of this method.
  pub async fn authenticate(&self, _interactive: bool) -> Result<AuthState> {
    Err(Error::Unsupported)
  }

  /// Whether the local player is signed in.
  pub async fn is_authenticated(&self) -> Result<bool> {
    Err(Error::Unsupported)
  }

  /// Submits a score to a leaderboard.
  pub async fn submit_score(
    &self,
    _leaderboard_id: impl Into<String>,
    _score: i64,
    _context: i64,
  ) -> Result<()> {
    Err(Error::Unsupported)
  }

  /// Reports progress towards an achievement.
  pub async fn report_achievement(
    &self,
    _achievement_id: impl Into<String>,
    _percent: f64,
    _show_completion_banner: bool,
  ) -> Result<()> {
    Err(Error::Unsupported)
  }

  /// Opens the Game Center dashboard.
  pub async fn show_dashboard(&self) -> Result<()> {
    Err(Error::Unsupported)
  }
}
