//! On every platform but iOS the Rust API returns `Error::Unsupported`, which crosses the IPC
//! boundary as `{ code: "UNSUPPORTED", message }`. These tests run on the host.
//! (The command handlers only forward to this API, so they behave the same.)
#![cfg(not(target_os = "ios"))]

use serde_json::json;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri_plugin_gamecenter::{Error, GamecenterExt, UNSUPPORTED};

fn app() -> tauri::App<MockRuntime> {
  mock_builder()
    .plugin(tauri_plugin_gamecenter::init())
    .build(mock_context(noop_assets()))
    .expect("failed to build app")
}

#[test]
fn rust_api_returns_unsupported() {
  let app = app();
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
    let error = error.expect("call should fail off iOS");
    assert!(matches!(error, Error::Unsupported));
    assert_eq!(error.code(), Some(UNSUPPORTED));
  }
}

#[test]
fn error_serializes_with_code_and_message() {
  let value = serde_json::to_value(Error::Unsupported).unwrap();
  assert_eq!(
    value,
    json!({ "code": "UNSUPPORTED", "message": "Game Center is only available on iOS" })
  );
}
