// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "NativeUI",
    platforms: [.macOS(.v14)],
    products: [.library(name: "NativeUI", targets: ["NativeUI"])],
    targets: [.target(name: "NativeUI", path: "macos/Sources/NativeUI")]
)
