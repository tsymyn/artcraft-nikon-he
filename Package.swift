// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "Mosaic",
    platforms: [.macOS(.v14)],
    targets: [
        .executableTarget(name: "Mosaic", path: "Mac"),
        .testTarget(name: "MosaicTests", dependencies: ["Mosaic"], path: "MacTests")
    ]
)
