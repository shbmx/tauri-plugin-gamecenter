# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

Planned as 0.2.0.

### Added

- macOS support (macOS 11+): every command works through GameKit, implemented in Rust with the
  `objc2` bindings. Same results and error codes as iOS, including quiet sign-in that holds
  GameKit's sign-in sheet until an interactive call. The sign-in sheet and dashboard are shown as
  sheets on the key window.
- `Error::NotAuthenticated`, `Error::NoView`, `Error::GameKit` and `Error::Interrupted`, plus the
  `NOT_AUTHENTICATED`, `NO_VIEW` and `GAMEKIT` code constants.
- Example app: macOS entitlements file and `tauri.conf.json` wiring.

### Changed

- The `UNSUPPORTED` message now reads "Game Center is only available on iOS and macOS".
- iOS: `submitScore` and `showDashboard` reject with `UNSUPPORTED` below iOS 14 instead of failing
  to compile when the app's deployment target is lower than 14.

## [0.1.0] - 2026-12-02

### Added

- iOS Game Center support: `authenticate` (quiet or interactive), `is_authenticated`,
  `submit_score` (with optional context), `report_achievement` (with optional completion banner)
  and `show_dashboard`.
- Quiet sign-in keeps GameKit's sign-in sheet until the player asks for Game Center.
- Typed Rust API through `GamecenterExt::gamecenter()`.
- JavaScript/TypeScript bindings: `tauri-plugin-gamecenter-api`, with `GameCenterError` codes.
- Default permission set and per-command permissions.
- Every other platform rejects each command with the `UNSUPPORTED` error code.

[Unreleased]: https://github.com/shbmx/tauri-plugin-gamecenter/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/shbmx/tauri-plugin-gamecenter/releases/tag/v0.1.0
