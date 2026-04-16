import SwiftUI

@main
struct QuantelEmulatorApp: App {
    var body: some Scene {
        WindowGroup {
            EmulatorView()
        }
        .defaultSize(width: 640, height: 480)
    }
}
