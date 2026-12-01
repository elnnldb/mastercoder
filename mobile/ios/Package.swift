// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "MasterCoderIOS",
    platforms: [.macOS(.v13)],
    products: [
        .library(name: "MasterCoderIOS", targets: ["MasterCoderIOS"]),
    ],
    targets: [
        .target(name: "MasterCoderIOS", path: "Sources/MasterCoderIOS"),
        .testTarget(
            name: "MasterCoderIOSTests",
            dependencies: ["MasterCoderIOS"],
            path: "Tests/MasterCoderIOSTests"
        ),
    ]
)
