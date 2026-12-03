// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "OlloMac",
    platforms: [
        .macOS(.v13),
    ],
    products: [
        .executable(name: "OlloMac", targets: ["OlloMac"]),
    ],
    targets: [
        .executableTarget(
            name: "OlloMac",
            path: "Sources/OlloMac"
        ),
    ]
)
