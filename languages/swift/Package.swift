// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "MasterCoderSwift",
    platforms: [.macOS(.v13)],
    products: [
        .library(name: "MasterCoderSwift", targets: ["MasterCoderSwift"]),
    ],
    targets: [
        .target(name: "MasterCoderSwift", path: "Sources/MasterCoderSwift"),
        .testTarget(name: "MasterCoderSwiftTests", dependencies: ["MasterCoderSwift"], path: "Tests/MasterCoderSwiftTests"),
    ]
)
