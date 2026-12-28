// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathLindblad",
    products: [
        .library(name: "RiceMathLindblad", targets: ["RiceMathLindblad"]),
        .executable(name: "RiceMathLindbladExample", targets: ["RiceMathLindbladExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathLindblad", path: "Sources/CRiceMathLindblad"),
        .target(name: "RiceMathLindblad", dependencies: ["CRiceMathLindblad"]),
        .executableTarget(
            name: "RiceMathLindbladExample",
            dependencies: ["RiceMathLindblad"]
        ),
        .testTarget(
            name: "RiceMathLindbladTests",
            dependencies: ["RiceMathLindblad"],
            path: "tests/RiceMathLindbladTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
