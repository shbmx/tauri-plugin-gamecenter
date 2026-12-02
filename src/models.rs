use serde::{Deserialize, Serialize};

/// Arguments of the `authenticate` command.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticateRequest {
  /// When `true`, the sign-in sheet GameKit asked for may be shown. When `false`, no UI is shown.
  #[serde(default)]
  pub interactive: bool,
}

/// The local player's Game Center sign-in state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthState {
  /// `true` when the local player is signed in to Game Center.
  pub authenticated: bool,
}

/// Arguments of the `submit_score` command.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitScoreRequest {
  /// The leaderboard ID as created in App Store Connect.
  pub leaderboard_id: String,
  /// The score to submit.
  pub score: i64,
  /// An optional value stored with the score, opaque to Game Center. Defaults to `0`.
  #[serde(default)]
  pub context: i64,
}

/// Arguments of the `report_achievement` command.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportAchievementRequest {
  /// The achievement ID as created in App Store Connect.
  pub achievement_id: String,
  /// Progress towards the achievement, from `0` to `100`. Values outside are clamped.
  pub percent: f64,
  /// Whether GameKit shows its banner when the achievement completes. Defaults to `true`.
  #[serde(default = "default_true")]
  pub show_completion_banner: bool,
}

fn default_true() -> bool {
  true
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn requests_use_camel_case_and_defaults() {
    let score: SubmitScoreRequest = from_json(r#"{"leaderboardId":"board","score":-3}"#);
    assert_eq!(score.leaderboard_id, "board");
    assert_eq!(score.score, -3);
    assert_eq!(score.context, 0);

    let achievement: ReportAchievementRequest =
      from_json(r#"{"achievementId":"a","percent":12.5}"#);
    assert!(achievement.show_completion_banner);

    let auth: AuthenticateRequest = from_json("{}");
    assert!(!auth.interactive);
  }

  fn from_json<T: serde::de::DeserializeOwned>(json: &str) -> T {
    serde_json::from_str(json).expect("valid request")
  }
}
