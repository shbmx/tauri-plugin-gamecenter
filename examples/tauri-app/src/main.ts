import {
  GameCenterError,
  authenticate,
  reportAchievement,
  showDashboard,
  submitScore
} from 'tauri-plugin-gamecenter-api'

// Replace with IDs you created in App Store Connect for your app.
const LEADERBOARD_ID = 'com.example.gamecenter.highscores'
const ACHIEVEMENT_ID = 'com.example.gamecenter.first_win'

const status = document.querySelector<HTMLParagraphElement>('#status')!
const log = document.querySelector<HTMLPreElement>('#log')!

function show(message: string): void {
  log.textContent = `${new Date().toLocaleTimeString()} ${message}\n${log.textContent ?? ''}`
}

function describe(error: unknown): string {
  const e = GameCenterError.from(error)
  return `${e.code}: ${e.message}`
}

async function signIn(interactive: boolean): Promise<boolean> {
  try {
    const { authenticated } = await authenticate({ interactive })
    status.textContent = authenticated ? 'Signed in to Game Center' : 'Not signed in'
    return authenticated
  } catch (error) {
    status.textContent = describe(error)
    return false
  }
}

function onClick(id: string, action: () => Promise<string>): void {
  document.querySelector(id)!.addEventListener('click', () => {
    action().then(show, (error) => show(describe(error)))
  })
}

// Quiet sign-in at start: never shows UI.
void signIn(false)

onClick('#sign-in', async () => ((await signIn(true)) ? 'signed in' : 'not signed in'))
onClick('#score', async () => {
  const score = Math.floor(Math.random() * 1000)
  await submitScore(LEADERBOARD_ID, score)
  return `submitted ${score}`
})
onClick('#achievement', async () => {
  await reportAchievement(ACHIEVEMENT_ID, 100)
  return 'achievement reported'
})
onClick('#dashboard', async () => {
  if (!(await signIn(true))) return 'sign in first'
  await showDashboard()
  return 'dashboard shown'
})
