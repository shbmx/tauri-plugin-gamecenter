# tauri-plugin-gamecenter example

A minimal Vite + TypeScript app that signs in quietly at launch and has buttons for interactive
sign-in, submitting a score, unlocking an achievement and opening the dashboard.

## iOS

```sh
cd examples/tauri-app
pnpm install
pnpm tauri ios init
# Add the Game Center entitlement (see the main README), set your Apple team and bundle ID,
# create the leaderboard and achievement in App Store Connect and put their IDs in src/main.ts.
pnpm tauri ios dev
```

## macOS

```sh
cd examples/tauri-app
pnpm install
pnpm tauri dev
```

`src-tauri/Entitlements.plist` holds the Game Center entitlement and `tauri.conf.json` points
`bundle.macOS.entitlements` at it. GameKit only honours it in a build signed with your team and a
provisioning profile that includes Game Center (see the main README), so change `identifier` to your
bundle ID and build a signed bundle (`pnpm tauri build`) to sign in for real. An unsigned
`pnpm tauri dev` build runs fine, but sign-in resolves "Not signed in" and the other buttons report
`NOT_AUTHENTICATED`.

On Windows, Linux and Android the app runs, but every call reports `UNSUPPORTED`.
