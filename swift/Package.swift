// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathUncertain",
    products: [
        .library(name: "RiceMathUncertain", targets: ["RiceMathUncertain"]),
        .executable(name: "RiceMathUncertainExample", targets: ["RiceMathUncertainExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathUncertain"),
        .target(name: "RiceMathUncertain", dependencies: ["CRiceMathUncertain"]),
        .executableTarget(name: "RiceMathUncertainExample", dependencies: ["RiceMathUncertain"]),
        .testTarget(
            name: "RiceMathUncertainTests",
            dependencies: ["RiceMathUncertain"],
            path: "tests/RiceMathUncertainTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
