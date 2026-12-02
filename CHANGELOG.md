# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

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

[0.1.0]: https://github.com/shbmx/tauri-plugin-gamecenter/releases/tag/v0.1.0
