import Foundation

/// Matches the Metal shader and C++ engine layout exactly.
struct TabletState {
    var x: UInt32
    var y: UInt32
    var pressure: UInt32
    var flags: UInt32
}
