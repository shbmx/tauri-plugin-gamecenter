use serde::{Serialize, Serializer, ser::SerializeStruct};

/// Alias for a [`std::result::Result`] with the error type set to [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Error code of [`Error::Unsupported`].
pub const UNSUPPORTED: &str = "UNSUPPORTED";
/// Error code of [`Error::NotAuthenticated`].
pub const NOT_AUTHENTICATED: &str = "NOT_AUTHENTICATED";
/// Error code of [`Error::NoView`].
pub const NO_VIEW: &str = "NO_VIEW";
/// Error code of [`Error::GameKit`].
pub const GAMEKIT: &str = "GAMEKIT";

/// Errors returned by the Game Center plugin.
///
/// Across the IPC boundary an error is serialized as `{ "code": string | null, "message": string }`,
/// the same shape on iOS (Swift) and macOS (Rust). Codes:
///
/// - `UNSUPPORTED`: not running on iOS 14+ or macOS 11+.
/// - `NOT_AUTHENTICATED`: the local player is not signed in to Game Center.
/// - `NO_VIEW`: there was no window or view controller to present Game Center UI on.
/// - `GAMEKIT`: GameKit returned an error (unknown IDs, network, sandbox, ...).
///
/// On iOS the codes come from the Swift implementation through [`Error::code`]; on macOS they map
/// to the variants below.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
  /// Game Center is not available on this platform (or OS version).
  #[error("Game Center is only available on iOS and macOS")]
  Unsupported,
  /// The local player is not signed in to Game Center.
  #[error("Game Center is not signed in")]
  NotAuthenticated,
  /// There was no window to present Game Center UI on.
  #[error("No screen to show Game Center on")]
  NoView,
  /// GameKit returned an error; the message is its localized description.
  #[error("{0}")]
  GameKit(String),
  /// The call could not reach the main thread or was dropped before GameKit answered, e.g.
  /// because the app is shutting down.
  #[error("The Game Center call was interrupted")]
  Interrupted,
  /// The Swift implementation rejected the call or could not be reached.
  #[cfg(target_os = "ios")]
  #[error(transparent)]
  PluginInvoke(#[from] tauri::plugin::mobile::PluginInvokeError),
}

impl Error {
  /// The machine-readable error code, e.g. `UNSUPPORTED` or `NOT_AUTHENTICATED`, when known.
  pub fn code(&self) -> Option<&str> {
    match self {
      Self::Unsupported => Some(UNSUPPORTED),
      Self::NotAuthenticated => Some(NOT_AUTHENTICATED),
      Self::NoView => Some(NO_VIEW),
      Self::GameKit(_) => Some(GAMEKIT),
      Self::Interrupted => None,
      #[cfg(target_os = "ios")]
      Self::PluginInvoke(tauri::plugin::mobile::PluginInvokeError::InvokeRejected(response)) => {
        response.code.as_deref()
      }
      #[cfg(target_os = "ios")]
      Self::PluginInvoke(_) => None,
    }
  }
}

impl Serialize for Error {
  fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("Error", 2)?;
    state.serialize_field("code", &self.code())?;
    state.serialize_field("message", &self.to_string())?;
    state.end()
  }
}
