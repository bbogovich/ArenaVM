// swift-tools-version:6.2
// ArenaVM Setup: the window that covers every game and takes the folder of the player's copy.
// Built by tools/build_bundle.py with `xcrun swift build -c release`; no dependencies.
import PackageDescription

let package = Package(
    name: "ArenaVMSetup",
    platforms: [.macOS(.v26)],
    targets: [
        .executableTarget(name: "ArenaVMSetup", path: "Sources/ArenaVMSetup")
    ]
)
