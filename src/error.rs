use serde::{Serialize, Serializer, ser::SerializeStruct};

/// Alias for a [`std::result::Result`] with the error type set to [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Error code of [`Error::Unsupported`].
pub const UNSUPPORTED: &str = "UNSUPPORTED";

/// Errors returned by the Game Center plugin.
///
/// Across the IPC boundary an error is serialized as `{ "code": string | null, "message": string }`,
/// the same shape the Swift implementation rejects with. Codes:
///
/// - `UNSUPPORTED`: not running on iOS.
/// - `NOT_AUTHENTICATED`: the local player is not signed in to Game Center.
/// - `NO_VIEW`: there was no view controller to present Game Center UI on.
/// - `GAMEKIT`: GameKit returned an error (unknown IDs, network, sandbox, ...).
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
  /// Game Center is only available on iOS. Every command returns this on other platforms.
  #[error("Game Center is only available on iOS")]
  Unsupported,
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
