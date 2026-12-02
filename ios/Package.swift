// swift-tools-version:5.5

import PackageDescription

let package = Package(
  name: "tauri-plugin-gamecenter",
  platforms: [
    .macOS(.v11),
    // GKLeaderboard.submitScore(_:context:player:leaderboardIDs:) and
    // GKGameCenterViewController(state:) need iOS 14.
    .iOS(.v14),
  ],
  products: [
    .library(
      name: "tauri-plugin-gamecenter",
      type: .static,
      targets: ["tauri-plugin-gamecenter"])
  ],
  dependencies: [
    // Copied in by the plugin's build script (tauri-plugin) from the Tauri crate.
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "tauri-plugin-gamecenter",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources",
      linkerSettings: [
        .linkedFramework("GameKit")
      ])
  ]
)
