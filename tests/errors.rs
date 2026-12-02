//! Errors cross the IPC boundary as `{ code, message }`, and off iOS and macOS the Rust API returns
//! `Error::Unsupported`. These tests run on the host. (The command handlers only forward to this
//! API, so they behave the same.)
#![cfg(not(target_os = "ios"))]

use serde_json::json;
use tauri_plugin_gamecenter::{Error, GAMEKIT, NO_VIEW, NOT_AUTHENTICATED, UNSUPPORTED};

#[cfg(not(target_os = "macos"))]
#[test]
fn rust_api_returns_unsupported() {
  use tauri::test::{mock_builder, mock_context, noop_assets};
  use tauri_plugin_gamecenter::GamecenterExt;

  let app = mock_builder()
    .plugin(tauri_plugin_gamecenter::init())
    .build(mock_context(noop_assets()))
    .expect("failed to build app");
  let gamecenter = app.gamecenter();
  let results = tauri::async_runtime::block_on(async {
    [
      gamecenter.authenticate(false).await.err(),
      gamecenter.is_authenticated().await.err(),
      gamecenter.submit_score("board", 1, 0).await.err(),
      gamecenter.report_achievement("a", 50.0, true).await.err(),
      gamecenter.show_dashboard().await.err(),
    ]
  });
  for error in results {
    let error = error.expect("call should fail off iOS and macOS");
    assert!(matches!(error, Error::Unsupported));
    assert_eq!(error.code(), Some(UNSUPPORTED));
  }
}

#[test]
fn errors_serialize_with_code_and_message() {
  let cases = [
    (
      Error::Unsupported,
      json!(UNSUPPORTED),
      "Game Center is only available on iOS and macOS",
    ),
    (
      Error::NotAuthenticated,
      json!(NOT_AUTHENTICATED),
      "Game Center is not signed in",
    ),
    (
      Error::NoView,
      json!(NO_VIEW),
      "No screen to show Game Center on",
    ),
    (
      Error::GameKit("unknown leaderboard".into()),
      json!(GAMEKIT),
      "unknown leaderboard",
    ),
    (
      Error::Interrupted,
      json!(null),
      "The Game Center call was interrupted",
    ),
  ];
  for (error, code, message) in cases {
    let value = serde_json::to_value(error).unwrap();
    assert_eq!(value, json!({ "code": code, "message": message }));
  }
}
