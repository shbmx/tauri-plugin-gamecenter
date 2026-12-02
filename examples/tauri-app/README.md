# tauri-plugin-gamecenter example

A minimal Vite + TypeScript app that signs in quietly at launch and has buttons for interactive
sign-in, submitting a score, unlocking an achievement and opening the dashboard.

```sh
cd examples/tauri-app
pnpm install
pnpm tauri ios init
# Add the Game Center entitlement (see the main README), set your Apple team and bundle ID,
# create the leaderboard and achievement in App Store Connect and put their IDs in src/main.ts.
pnpm tauri ios dev
```

On desktop (`pnpm tauri dev`) the app runs, but every call reports `UNSUPPORTED`.
