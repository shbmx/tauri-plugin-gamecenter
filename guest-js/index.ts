/**
 * Apple Game Center (GameKit) for Tauri apps: sign-in, leaderboard scores, achievements and the
 * Game Center dashboard.
 *
 * Supported on iOS 14+ and macOS 11+. On every other platform each function rejects with a
 * {@link GameCenterError} whose `code` is `"UNSUPPORTED"`.
 *
 * @module
 */

import { invoke } from '@tauri-apps/api/core'

/** The local player's Game Center sign-in state. */
export interface AuthState {
  /** `true` when the local player is signed in to Game Center. */
  authenticated: boolean
}

/** Options for {@link authenticate}. */
export interface AuthenticateOptions {
  /**
   * When `true`, the Game Center sign-in sheet may be shown and the promise settles once the
   * player closes it. When `false` (the default), no UI is ever shown.
   */
  interactive?: boolean
}

/** Options for {@link reportAchievement}. */
export interface ReportAchievementOptions {
  /** Show GameKit's banner when the achievement completes. Defaults to `true`. */
  showCompletionBanner?: boolean
}

/**
 * Why a call failed:
 *
 * - `UNSUPPORTED`: not running on iOS 14+ or macOS 11+.
 * - `NOT_AUTHENTICATED`: the local player is not signed in to Game Center.
 * - `NO_VIEW`: there was no view to present Game Center UI on.
 * - `GAMEKIT`: GameKit returned an error (unknown ID, network, sandbox, ...); see `message`.
 * - `INVALID_ARGUMENT`: an argument was rejected before reaching Game Center.
 * - `UNKNOWN`: anything else, e.g. the command is not allowed by the app's capabilities.
 */
export type GameCenterErrorCode =
  | 'UNSUPPORTED'
  | 'NOT_AUTHENTICATED'
  | 'NO_VIEW'
  | 'GAMEKIT'
  | 'INVALID_ARGUMENT'
  | 'UNKNOWN'

const KNOWN_CODES: readonly GameCenterErrorCode[] = [
  'UNSUPPORTED',
  'NOT_AUTHENTICATED',
  'NO_VIEW',
  'GAMEKIT',
  'INVALID_ARGUMENT'
]

/** The error every function in this module rejects with. */
export class GameCenterError extends Error {
  /** Machine-readable reason; see {@link GameCenterErrorCode}. */
  readonly code: GameCenterErrorCode

  constructor(code: GameCenterErrorCode, message: string) {
    super(message)
    this.name = 'GameCenterError'
    this.code = code
  }

  /** Normalizes whatever `invoke` rejected with (an object from Swift or Rust, or a string). */
  static from(error: unknown): GameCenterError {
    if (error instanceof GameCenterError) return error
    if (typeof error === 'object' && error !== null) {
      const { code, message } = error as { code?: unknown; message?: unknown }
      const known = KNOWN_CODES.find((value) => value === code)
      const text = typeof message === 'string' ? message : String(code ?? 'Game Center call failed')
      return new GameCenterError(known ?? 'UNKNOWN', text)
    }
    const text = typeof error === 'string' ? error : 'Game Center call failed'
    return new GameCenterError('UNKNOWN', text)
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(`plugin:gamecenter|${command}`, args)
  } catch (error) {
    throw GameCenterError.from(error)
  }
}

function invalid(message: string): GameCenterError {
  return new GameCenterError('INVALID_ARGUMENT', message)
}

/**
 * Signs the local player in to Game Center.
 *
 * Call it quietly (`interactive: false`) at app start: a player who is already signed in on the
 * device is signed in without any UI. Call it with `interactive: true` when the player asks for
 * Game Center (e.g. taps a leaderboard button) to show the sign-in sheet if one is needed.
 *
 * Declining or cancelling never rejects; it resolves `{ authenticated: false }`. GameKit only
 * offers its sign-in sheet once per app launch, so after the player dismisses it, further calls
 * resolve `{ authenticated: false }` until the app is restarted or the player signs in from the
 * Settings app.
 *
 * @example
 * ```ts
 * import { authenticate } from 'tauri-plugin-gamecenter-api'
 * const { authenticated } = await authenticate()
 * ```
 */
export async function authenticate(options: AuthenticateOptions = {}): Promise<AuthState> {
  return await call<AuthState>('authenticate', { interactive: options.interactive ?? false })
}

/** Whether the local player is signed in, without starting a sign-in. */
export async function isAuthenticated(): Promise<boolean> {
  const state = await call<AuthState>('is_authenticated')
  return state.authenticated
}

/**
 * Submits a score to a leaderboard. Rejects with `NOT_AUTHENTICATED` when signed out and with
 * `GAMEKIT` when, for example, the leaderboard ID does not exist in App Store Connect.
 *
 * @param leaderboardId The leaderboard ID as created in App Store Connect.
 * @param score An integer score.
 * @param context An optional integer stored with the score, opaque to Game Center.
 *
 * @example
 * ```ts
 * await submitScore('com.example.game.highscores', 1200)
 * ```
 */
export async function submitScore(leaderboardId: string, score: number, context = 0): Promise<void> {
  if (!leaderboardId) throw invalid('leaderboardId must not be empty')
  if (!Number.isSafeInteger(score)) throw invalid('score must be an integer')
  if (!Number.isSafeInteger(context)) throw invalid('context must be an integer')
  await call<unknown>('submit_score', { leaderboardId, score, context })
}

/**
 * Reports progress towards an achievement. Rejects with `NOT_AUTHENTICATED` when signed out and
 * with `GAMEKIT` when, for example, the achievement ID does not exist in App Store Connect.
 *
 * @param achievementId The achievement ID as created in App Store Connect.
 * @param percent Progress from `0` to `100` (default `100`, i.e. unlocked). Clamped to that range.
 *
 * @example
 * ```ts
 * await reportAchievement('first_win')
 * await reportAchievement('play_100_games', 37, { showCompletionBanner: false })
 * ```
 */
export async function reportAchievement(
  achievementId: string,
  percent = 100,
  options: ReportAchievementOptions = {}
): Promise<void> {
  if (!achievementId) throw invalid('achievementId must not be empty')
  if (!Number.isFinite(percent)) throw invalid('percent must be a finite number')
  await call<unknown>('report_achievement', {
    achievementId,
    percent: Math.min(100, Math.max(0, percent)),
    showCompletionBanner: options.showCompletionBanner ?? true
  })
}

/**
 * Opens the Game Center dashboard (leaderboards, achievements, profile). Resolves once it is on
 * screen. Rejects with `NOT_AUTHENTICATED` when signed out, so sign in interactively first:
 *
 * @example
 * ```ts
 * const { authenticated } = await authenticate({ interactive: true })
 * if (authenticated) await showDashboard()
 * ```
 */
export async function showDashboard(): Promise<void> {
  await call<unknown>('show_dashboard')
}
