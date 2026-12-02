// The commands are implemented in Swift on iOS (ios/Sources) and in Rust on macOS (src/macos.rs).
// This generates their permissions and, when targeting iOS, builds and links the Swift package.
const COMMANDS: &[&str] = &[
  "authenticate",
  "is_authenticated",
  "submit_score",
  "report_achievement",
  "show_dashboard",
];

fn main() {
  let result = tauri_plugin::Builder::new(COMMANDS)
    .ios_path("ios")
    .try_build();

  // docs.rs mounts the sources read-only, so the build step can fail there; it is irrelevant to
  // the documentation. `cfg(docsrs)` does not reach build scripts, hence the env var.
  if std::env::var_os("DOCS_RS").is_none() {
    result.unwrap();
  }
}
