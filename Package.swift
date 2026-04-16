// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "QuantelEmulator",
    platforms: [
        .macOS(.v14),
        .iOS(.v17),
    ],
    products: [
        .executable(
            name: "QuantelEmulator",
            targets: ["QuantelEmulator"]
        ),
    ],
    targets: [
        .target(
            name: "QuantelCore",
            dependencies: [],
            path: "Sources/QuantelCore",
            publicHeadersPath: "include",
            cxxSettings: [
                .headerSearchPath("include"),
                .headerSearchPath("../QuantelZig/include"),
                .unsafeFlags(["-std=c++20"]),
            ],
            linkerSettings: [
                .linkedLibrary("c++"),
                .linkedLibrary("quantelzig"),
                .linkedLibrary("quantelrust"),
                .unsafeFlags(["-L", "/Users/senik/Desktop/quantel-paint/lib/macos"]),
            ]
        ),
        .executableTarget(
            name: "QuantelEmulator",
            dependencies: [
                "QuantelCore",
            ],
            path: "Sources/QuantelEmulator",
            swiftSettings: [
                .interoperabilityMode(.Cxx),
            ],
            linkerSettings: [
                .linkedFramework("Metal"),
                .linkedFramework("MetalKit"),
                .linkedFramework("SwiftUI"),
                .linkedLibrary("quantelzig"),
                .linkedLibrary("quantelrust"),
                .unsafeFlags(["-L", "/Users/senik/Desktop/quantel-paint/lib/macos"]),
            ]
        ),
    ]
)
