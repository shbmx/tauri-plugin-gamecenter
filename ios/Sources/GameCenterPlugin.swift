// Game Center for Tauri: sign-in, leaderboard scores, achievements and the dashboard.
//
// The web side calls these through `plugin:gamecenter|<command>` (see guest-js/index.ts); the Rust
// side through `app.gamecenter()`. Rejections carry one of these codes:
//   NOT_AUTHENTICATED  the local player is not signed in to Game Center
//   NO_VIEW            there is no view controller to present Game Center UI on
//   GAMEKIT            GameKit returned an error (unknown ID, network, sandbox, ...)
//   UNSUPPORTED        the call needs a newer iOS (submitScore and showDashboard need iOS 14)

import GameKit
import SwiftRs
import Tauri
import UIKit
import WebKit

struct AuthenticateArgs: Decodable {
  /// True when the player asked for Game Center: a pending sign-in sheet may be shown.
  let interactive: Bool?
}

struct SubmitScoreArgs: Decodable {
  let leaderboardId: String
  let score: Int
  /// Opaque value stored with the score. Defaults to 0.
  let context: Int?
}

struct ReportAchievementArgs: Decodable {
  let achievementId: String
  /// Progress from 0 to 100; clamped.
  let percent: Double
  /// Whether GameKit shows its banner when the achievement completes. Defaults to true.
  let showCompletionBanner: Bool?
}

struct AuthState: Encodable {
  let authenticated: Bool
}

class GameCenterPlugin: Plugin, GKGameCenterControllerDelegate {
  /// Sign-in calls waiting for GameKit to answer, and whether each may show the sign-in sheet.
  private var waiting: [(invoke: Invoke, interactive: Bool)] = []
  /// True once `GKLocalPlayer.local.authenticateHandler` is set. GameKit allows setting it once
  /// per launch; later sign-in attempts reuse the sheet it hands over.
  private var handlerSet = false
  /// True until GameKit answers after the handler is set or a sign-in sheet is shown.
  private var settling = false
  /// The sign-in sheet GameKit handed over during a quiet sign-in, kept for when the player asks.
  private var signInController: UIViewController?

  // MARK: Sign-in

  /// Resolves `{ authenticated }`. A quiet call (`interactive` false) never shows UI; an
  /// interactive one may show the sign-in sheet GameKit asked for and resolves once it closes.
  /// Never rejects: declined, cancelled or unavailable all resolve `{ authenticated: false }`.
  @objc public func authenticate(_ invoke: Invoke) {
    let interactive = (try? invoke.parseArgs(AuthenticateArgs.self))?.interactive ?? false
    DispatchQueue.main.async {
      self.startAuthentication(invoke, interactive: interactive)
    }
  }

  /// Resolves `{ authenticated }` without starting a sign-in.
  @objc public func isAuthenticated(_ invoke: Invoke) {
    DispatchQueue.main.async {
      invoke.resolve(AuthState(authenticated: GKLocalPlayer.local.isAuthenticated))
    }
  }

  private func startAuthentication(_ invoke: Invoke, interactive: Bool) {
    if GKLocalPlayer.local.isAuthenticated {
      return invoke.resolve(AuthState(authenticated: true))
    }
    if interactive, let controller = signInController {
      signInController = nil
      guard present(controller, from: invoke) else {
        return invoke.resolve(AuthState(authenticated: false))
      }
      settling = true
      waiting.append((invoke, interactive))
      return
    }
    // GameKit already answered (declined, cancelled or unavailable): it won't call back again.
    if handlerSet && !settling {
      return invoke.resolve(AuthState(authenticated: false))
    }
    waiting.append((invoke, interactive))
    guard !handlerSet else { return }
    handlerSet = true
    settling = true
    GKLocalPlayer.local.authenticateHandler = { [weak self] controller, _ in
      DispatchQueue.main.async {
        self?.authenticationChanged(controller)
      }
    }
  }

  /// GameKit's answer: a sheet to sign in with, or the outcome (also after the sheet closes).
  private func authenticationChanged(_ controller: UIViewController?) {
    if let controller = controller {
      if let asker = waiting.first(where: { $0.interactive }), present(controller, from: asker.invoke) {
        return  // GameKit calls back again once the sheet closes.
      }
      signInController = controller
      settling = false
      return resolveWaiting(false)
    }
    settling = false
    signInController = nil
    resolveWaiting(GKLocalPlayer.local.isAuthenticated)
  }

  private func resolveWaiting(_ authenticated: Bool) {
    let calls = waiting
    waiting = []
    for call in calls {
      call.invoke.resolve(AuthState(authenticated: authenticated))
    }
  }

  // MARK: Scores and achievements

  /// Submits a score to one leaderboard. Rejects with NOT_AUTHENTICATED or GAMEKIT.
  @objc public func submitScore(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(SubmitScoreArgs.self)
    DispatchQueue.main.async {
      guard #available(iOS 14.0, *) else {
        return invoke.reject(Self.needsIOS14, code: "UNSUPPORTED")
      }
      guard GKLocalPlayer.local.isAuthenticated else {
        return invoke.reject("Game Center is not signed in", code: "NOT_AUTHENTICATED")
      }
      GKLeaderboard.submitScore(
        args.score, context: args.context ?? 0, player: GKLocalPlayer.local,
        leaderboardIDs: [args.leaderboardId]
      ) { error in
        if let error = error {
          invoke.reject(error.localizedDescription, code: "GAMEKIT")
        } else {
          invoke.resolve()
        }
      }
    }
  }

  /// Reports progress towards one achievement. Rejects with NOT_AUTHENTICATED or GAMEKIT.
  @objc public func reportAchievement(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ReportAchievementArgs.self)
    DispatchQueue.main.async {
      guard GKLocalPlayer.local.isAuthenticated else {
        return invoke.reject("Game Center is not signed in", code: "NOT_AUTHENTICATED")
      }
      let achievement = GKAchievement(identifier: args.achievementId)
      achievement.percentComplete = min(100, max(0, args.percent))
      achievement.showsCompletionBanner = args.showCompletionBanner ?? true
      GKAchievement.report([achievement]) { error in
        if let error = error {
          invoke.reject(error.localizedDescription, code: "GAMEKIT")
        } else {
          invoke.resolve()
        }
      }
    }
  }

  // MARK: Dashboard

  /// Presents the Game Center dashboard and resolves once it is on screen.
  /// Rejects with NOT_AUTHENTICATED or NO_VIEW.
  @objc public func showDashboard(_ invoke: Invoke) {
    DispatchQueue.main.async {
      guard #available(iOS 14.0, *) else {
        return invoke.reject(Self.needsIOS14, code: "UNSUPPORTED")
      }
      guard GKLocalPlayer.local.isAuthenticated else {
        return invoke.reject("Game Center is not signed in", code: "NOT_AUTHENTICATED")
      }
      let controller = GKGameCenterViewController(state: .default)
      controller.gameCenterDelegate = self
      guard self.present(controller, from: invoke) else {
        return invoke.reject("No screen to show Game Center on", code: "NO_VIEW")
      }
      invoke.resolve()
    }
  }

  func gameCenterViewControllerDidFinish(_ gameCenterViewController: GKGameCenterViewController) {
    gameCenterViewController.dismiss(animated: true)
  }

  // MARK: Helpers

  /// Tauri may compile this package for an older deployment target than Package.swift states, so
  /// iOS 14 APIs are guarded at runtime as well.
  private static let needsIOS14 = "This Game Center call needs iOS 14 or newer"

  /// Shows `controller` over whatever is on screen. False when there is nothing to show it on.
  private func present(_ controller: UIViewController, from invoke: Invoke) -> Bool {
    guard var presenter = invoke.presentingViewController() else { return false }
    while let presented = presenter.presentedViewController, !presented.isBeingDismissed {
      presenter = presented
    }
    guard presenter.viewIfLoaded?.window != nil, controller.presentingViewController == nil else {
      return false
    }
    presenter.present(controller, animated: true)
    return true
  }
}

@_cdecl("init_plugin_gamecenter")
func initPlugin() -> Plugin {
  return GameCenterPlugin()
}
