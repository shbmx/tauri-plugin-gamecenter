//! macOS: GameKit through the `objc2` bindings. Tauri's Swift plugins are mobile-only, so this
//! mirrors `ios/Sources/GameCenterPlugin.swift` in Rust: same commands, same results, same error
//! codes. All GameKit and AppKit work happens on the main thread; each call waits for its answer on
//! a oneshot channel.

// GKGameCenterViewController and its delegate are deprecated in the macOS 26 SDK but remain the way
// to show the dashboard on macOS 11 and later.
#![allow(deprecated)]

use std::{cell::RefCell, sync::Mutex};

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::{
  AllocAnyThread as _, MainThreadMarker, MainThreadOnly, define_class, msg_send,
  rc::Retained,
  runtime::{AnyObject, AnyProtocol, NSObject, NSObjectProtocol, ProtocolObject},
};
use objc2_app_kit::{NSApplication, NSViewController, NSWindow};
use objc2_foundation::{NSArray, NSError, NSOperatingSystemVersion, NSProcessInfo, NSString};
use objc2_game_kit::{
  GKAchievement, GKDialogController, GKGameCenterControllerDelegate, GKGameCenterViewController,
  GKGameCenterViewControllerState, GKLeaderboard, GKLocalPlayer,
};
use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime, plugin::PluginApi};
use tokio::sync::oneshot;

use crate::{AuthState, Error, Result};

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> Result<Gamecenter<R>> {
  Ok(Gamecenter(app.clone()))
}

/// Access to the Game Center APIs. Get it with [`GamecenterExt::gamecenter`](crate::GamecenterExt::gamecenter).
pub struct Gamecenter<R: Runtime>(AppHandle<R>);

impl<R: Runtime> Gamecenter<R> {
  /// Signs the local player in. With `interactive` false no UI is ever shown; with it true the
  /// sign-in sheet GameKit asked for may be shown, and the call resolves once it closes.
  /// Never fails because the player declined: that resolves `authenticated: false`.
  pub async fn authenticate(&self, interactive: bool) -> Result<AuthState> {
    let authenticated = self
      .on_main(move |mtm, reply| start_authentication(mtm, reply, interactive))
      .await?;
    Ok(AuthState { authenticated })
  }

  /// Whether the local player is signed in.
  pub async fn is_authenticated(&self) -> Result<bool> {
    self
      .on_main(|_, reply| {
        let _ = reply.send(local_player_authenticated());
      })
      .await
  }

  /// Submits a score to a leaderboard. Fails with `NOT_AUTHENTICATED` when signed out.
  pub async fn submit_score(
    &self,
    leaderboard_id: impl Into<String>,
    score: i64,
    context: i64,
  ) -> Result<()> {
    let leaderboard_id = leaderboard_id.into();
    self
      .on_main(move |_, reply| {
        if !local_player_authenticated() {
          let _ = reply.send(Err(Error::NotAuthenticated));
          return;
        }
        let player = unsafe { GKLocalPlayer::local() };
        let ids = NSArray::from_retained_slice(&[NSString::from_str(&leaderboard_id)]);
        let done = completion(reply);
        // `context` is an NSUInteger in Objective-C; Swift passes its Int bit for bit, as here.
        unsafe {
          GKLeaderboard::submitScore_context_player_leaderboardIDs_completionHandler(
            score as isize,
            context as usize,
            &player,
            &ids,
            &done,
          );
        }
      })
      .await?
  }

  /// Reports progress (0 to 100) towards an achievement. Fails with `NOT_AUTHENTICATED` when
  /// signed out.
  pub async fn report_achievement(
    &self,
    achievement_id: impl Into<String>,
    percent: f64,
    show_completion_banner: bool,
  ) -> Result<()> {
    let achievement_id = achievement_id.into();
    let percent = if percent.is_nan() {
      0.0
    } else {
      percent.clamp(0.0, 100.0)
    };
    self
      .on_main(move |_, reply| {
        if !local_player_authenticated() {
          let _ = reply.send(Err(Error::NotAuthenticated));
          return;
        }
        let id = NSString::from_str(&achievement_id);
        let achievement = unsafe { GKAchievement::initWithIdentifier(GKAchievement::alloc(), &id) };
        unsafe {
          achievement.setPercentComplete(percent);
          achievement.setShowsCompletionBanner(show_completion_banner);
        }
        let achievements = NSArray::from_retained_slice(&[achievement]);
        let done = completion(reply);
        unsafe {
          GKAchievement::reportAchievements_withCompletionHandler(&achievements, Some(&done))
        };
      })
      .await?
  }

  /// Opens the Game Center dashboard and resolves once it is on screen. Fails with
  /// `NOT_AUTHENTICATED` when signed out and `NO_VIEW` when there is no window to show it on.
  pub async fn show_dashboard(&self) -> Result<()> {
    self
      .on_main(|mtm, reply| {
        if !local_player_authenticated() {
          let _ = reply.send(Err(Error::NotAuthenticated));
          return;
        }
        let controller = unsafe {
          GKGameCenterViewController::initWithState(
            GKGameCenterViewController::alloc(mtm),
            GKGameCenterViewControllerState::Default,
          )
        };
        let delegate = dashboard_delegate(mtm);
        unsafe { controller.setGameCenterDelegate(Some(ProtocolObject::from_ref(&*delegate))) };
        let shown = present(mtm, &controller);
        let _ = reply.send(if shown { Ok(()) } else { Err(Error::NoView) });
      })
      .await?
  }

  /// Runs `work` on the main thread and waits for the value it sends back. Fails with
  /// `UNSUPPORTED` below macOS 11 and `Interrupted` if `work` never answers.
  async fn on_main<T: Send + 'static>(
    &self,
    work: impl FnOnce(MainThreadMarker, oneshot::Sender<T>) + Send + 'static,
  ) -> Result<T> {
    if !os_supported() {
      return Err(Error::Unsupported);
    }
    let (reply, answer) = oneshot::channel();
    self
      .0
      .run_on_main_thread(move || {
        // Dropping `reply` off the main thread resolves the call with `Interrupted`.
        if let Some(mtm) = MainThreadMarker::new() {
          work(mtm, reply);
        }
      })
      .map_err(|_| Error::Interrupted)?;
    answer.await.map_err(|_| Error::Interrupted)
  }
}

/// GKLeaderboard.submitScore(_:context:player:leaderboardIDs:) and
/// GKGameCenterViewController(state:) need macOS 11.
fn os_supported() -> bool {
  NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(NSOperatingSystemVersion {
    majorVersion: 11,
    minorVersion: 0,
    patchVersion: 0,
  })
}

fn local_player_authenticated() -> bool {
  unsafe { GKLocalPlayer::local().isAuthenticated() }
}

/// A GameKit completion handler that sends `Ok` or `GAMEKIT` with the error's description. GameKit
/// may call it on any thread; the sender is taken on the first call.
fn completion(reply: oneshot::Sender<Result<()>>) -> RcBlock<dyn Fn(*mut NSError)> {
  let reply = Mutex::new(Some(reply));
  RcBlock::new(move |error: *mut NSError| {
    let Some(reply) = reply.lock().ok().and_then(|mut reply| reply.take()) else {
      return;
    };
    let result = match unsafe { error.as_ref() } {
      Some(error) => Err(Error::GameKit(error.localizedDescription().to_string())),
      None => Ok(()),
    };
    let _ = reply.send(result);
  })
}

// MARK: Sign-in

/// Sign-in state, only touched on the main thread.
#[derive(Default)]
struct SignIn {
  /// Sign-in calls waiting for GameKit to answer, and whether each may show the sign-in sheet.
  waiting: Vec<(oneshot::Sender<bool>, bool)>,
  /// True once `GKLocalPlayer.local.authenticateHandler` is set. GameKit allows setting it once per
  /// launch; later sign-in attempts reuse the sheet it hands over.
  handler_set: bool,
  /// True until GameKit answers after the handler is set or a sign-in sheet is shown.
  settling: bool,
  /// The sign-in sheet GameKit handed over during a quiet sign-in, kept for when the player asks.
  held: Option<Retained<NSViewController>>,
}

thread_local! {
  static SIGN_IN: RefCell<SignIn> = RefCell::default();
}

fn start_authentication(mtm: MainThreadMarker, reply: oneshot::Sender<bool>, interactive: bool) {
  if local_player_authenticated() {
    let _ = reply.send(true);
    return;
  }
  if interactive && let Some(controller) = SIGN_IN.with_borrow_mut(|state| state.held.take()) {
    if !present(mtm, &controller) {
      SIGN_IN.with_borrow_mut(|state| state.held = Some(controller));
      let _ = reply.send(false);
      return;
    }
    SIGN_IN.with_borrow_mut(|state| {
      state.settling = true;
      state.waiting.push((reply, true));
    });
    return;
  }
  let set_handler = SIGN_IN.with_borrow_mut(|state| {
    // GameKit already answered (declined, cancelled or unavailable): it won't call back again.
    if state.handler_set && !state.settling {
      return Err(reply);
    }
    state.waiting.push((reply, interactive));
    let first = !state.handler_set;
    state.handler_set = true;
    state.settling = true;
    Ok(first)
  });
  match set_handler {
    Err(reply) => {
      let _ = reply.send(false);
    }
    Ok(true) => set_authenticate_handler(),
    Ok(false) => {}
  }
}

/// A view controller handed to the main queue. Only touched again on the main thread.
struct MainThreadController(Option<Retained<NSViewController>>);
// SAFETY: the controller is only moved through the queue, never used off the main thread.
unsafe impl Send for MainThreadController {}

fn set_authenticate_handler() {
  let handler = RcBlock::new(|controller: *mut NSViewController, _error: *mut NSError| {
    let controller = MainThreadController(unsafe { Retained::retain(controller) });
    match MainThreadMarker::new() {
      Some(mtm) => authentication_changed(mtm, controller.0),
      None => DispatchQueue::main().exec_async(move || {
        let controller = controller;
        if let Some(mtm) = MainThreadMarker::new() {
          authentication_changed(mtm, controller.0);
        }
      }),
    }
  });
  unsafe { GKLocalPlayer::local().setAuthenticateHandler(Some(&handler)) };
}

/// GameKit's answer: a sheet to sign in with, or the outcome (also after the sheet closes).
fn authentication_changed(mtm: MainThreadMarker, controller: Option<Retained<NSViewController>>) {
  close_sheet(mtm);
  let Some(controller) = controller else {
    let calls = SIGN_IN.with_borrow_mut(|state| {
      state.settling = false;
      state.held = None;
      std::mem::take(&mut state.waiting)
    });
    resolve(calls, local_player_authenticated());
    return;
  };
  let wants_sheet = SIGN_IN.with_borrow(|state| state.waiting.iter().any(|(_, i)| *i));
  if wants_sheet && present(mtm, &controller) {
    return; // GameKit calls back again once the sheet closes.
  }
  let calls = SIGN_IN.with_borrow_mut(|state| {
    state.held = Some(controller);
    state.settling = false;
    std::mem::take(&mut state.waiting)
  });
  resolve(calls, false);
}

fn resolve(calls: Vec<(oneshot::Sender<bool>, bool)>, authenticated: bool) {
  for (reply, _) in calls {
    let _ = reply.send(authenticated);
  }
}

// MARK: Presenting

thread_local! {
  /// A sheet window this plugin opened for a controller GKDialogController can't present.
  static SHEET: RefCell<Option<Retained<NSWindow>>> = const { RefCell::new(None) };
  /// Dismisses the dashboard. GameKit keeps its delegate weakly, so it lives here.
  static DASHBOARD_DELEGATE: RefCell<Option<Retained<DashboardDelegate>>> = const { RefCell::new(None) };
}

/// Shows `controller` over the app's key (or main, or first visible) window. False when there is
/// no window or something is already shown there.
fn present(mtm: MainThreadMarker, controller: &NSViewController) -> bool {
  let Some(window) = parent_window(mtm) else {
    return false;
  };
  if unsafe { controller.presentingViewController() }.is_some() || window.attachedSheet().is_some()
  {
    return false;
  }
  if is_gamekit_view_controller(controller) {
    let dialog = unsafe { GKDialogController::sharedDialogController(mtm) };
    unsafe { dialog.setParentWindow(Some(&window)) };
    // SAFETY: `controller` conforms to GKViewController (checked above).
    return unsafe { dialog.presentViewController(controller) };
  }
  // Not a GameKit view controller: show it in a sheet of our own, closed when GameKit answers.
  let sheet = NSWindow::windowWithContentViewController(controller);
  window.beginSheet_completionHandler(&sheet, None);
  SHEET.with_borrow_mut(|slot| *slot = Some(sheet));
  true
}

fn close_sheet(_mtm: MainThreadMarker) {
  if let Some(sheet) = SHEET.with_borrow_mut(Option::take)
    && let Some(parent) = sheet.sheetParent()
  {
    parent.endSheet(&sheet);
  }
}

fn parent_window(mtm: MainThreadMarker) -> Option<Retained<NSWindow>> {
  let app = NSApplication::sharedApplication(mtm);
  app
    .keyWindow()
    .or_else(|| app.mainWindow())
    .or_else(|| app.windows().iter().find(|window| window.isVisible()))
}

fn is_gamekit_view_controller(controller: &NSViewController) -> bool {
  AnyProtocol::get(c"GKViewController")
    .is_some_and(|protocol| controller.conformsToProtocol(protocol))
}

// MARK: Dashboard

define_class!(
  /// Dismisses the Game Center dashboard when the player closes it.
  #[unsafe(super(NSObject))]
  #[thread_kind = MainThreadOnly]
  #[name = "TauriPluginGamecenterDashboardDelegate"]
  struct DashboardDelegate;

  unsafe impl NSObjectProtocol for DashboardDelegate {}

  unsafe impl GKGameCenterControllerDelegate for DashboardDelegate {
    #[unsafe(method(gameCenterViewControllerDidFinish:))]
    fn game_center_view_controller_did_finish(&self, controller: &GKGameCenterViewController) {
      let sender: &AnyObject = controller.as_ref();
      unsafe { GKDialogController::sharedDialogController(self.mtm()).dismiss(sender) };
    }
  }
);

fn dashboard_delegate(mtm: MainThreadMarker) -> Retained<DashboardDelegate> {
  DASHBOARD_DELEGATE.with_borrow_mut(|slot| {
    slot
      .get_or_insert_with(|| {
        let this = DashboardDelegate::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
      })
      .clone()
  })
}
