import Foundation
import QuantelCore

/// Unified tablet event, regardless of source (Apple Pencil, Wacom, mouse)
struct TabletEvent {
    var x: CGFloat        // 0..canvasWidth
    var y: CGFloat        // 0..canvasHeight
    var pressure: CGFloat // 0.0..1.0
    var azimuth: CGFloat  // 0..2π
    var altitude: CGFloat // 0..π/2
    var isTipDown: Bool
    var source: TabletSource
}

enum TabletSource {
    case applePencil
    case wacomIntuos
    case mouse
}

/// Packs the event into an ID20-style serial word for the emulated 68k core.
struct ID20Packet {
    var x: UInt16
    var y: UInt16
    var pressure: UInt8
    var flags: UInt8
    
    func toWord() -> UInt32 {
        return (UInt32(flags) << 24) |
               (UInt32(pressure) << 16) |
               (UInt32(y) << 8) |
               UInt32(x)
    }
}

/// Interface for any tablet driver (Pencil, Wacom SDK, mouse fallback)
protocol TabletDriver {
    var onEvent: ((TabletEvent) -> Void)? { get set }
    func start()
    func stop()
}

/// Converts raw tablet events into Quantel ID20 packets with quantization and smoothing.
final class TabletInputHandler {
    var onPacket: ((ID20Packet) -> Void)?
    
    /// Canvas size in pixels (the Quantel framebuffer is 720×576)
    var canvasSize: CGSize = CGSize(width: 720, height: 576)
    
    /// Wacom Intuos L active area mapped to 4:3 with dead zones
    var wacomDeadZoneRatio: CGFloat = 0.05
    
    /// Bit-depth of the original Quantel ADC (8 or 10)
    var quantelBitDepth: UInt8 = 8
    
    /// Maximum pressure levels of the source device
    var maxPressureLevels: UInt16 = 8191 // Wacom Intuos L
    
    func handleEvent(_ event: TabletEvent) {
        let packet = quantize(event: event)
        onPacket?(packet)
    }
    
    private func quantize(event: TabletEvent) -> ID20Packet {
        // Map to canvas coordinates
        var canvasX = event.x
        var canvasY = event.y
        
        // Clamp
        canvasX = max(0, min(canvasSize.width - 1, canvasX))
        canvasY = max(0, min(canvasSize.height - 1, canvasY))
        
        // Pressure quantization
        let rawPressure = UInt16(clamping: Int(event.pressure * CGFloat(maxPressureLevels)))
        let quantPressure = quantizePressure(rawPressure)
        
        // Flags: tip-down bit + direction nibble from azimuth
        let directionNibble = UInt8((event.azimuth / (.pi * 2.0)) * 15.0) & 0x0F
        let flags: UInt8 = (event.isTipDown ? 0x10 : 0x00) | directionNibble
        
        return ID20Packet(
            x: UInt16(canvasX),
            y: UInt16(canvasY),
            pressure: quantPressure,
            flags: flags
        )
    }
    
    /// Maps Wacom (or other) high-resolution pressure to the Quantel ADC curve.
    private func quantizePressure(_ raw: UInt16) -> UInt8 {
        // Call into the Rust quantization engine
        let quantized = qr_quantize_pressure(raw, maxPressureLevels, quantelBitDepth)
        return UInt8(clamping: Int(quantized))
    }
}

// MARK: - Drivers

#if canImport(UIKit)
import UIKit

/// Apple Pencil driver using UITouch.
final class ApplePencilDriver: TabletDriver {
    var onEvent: ((TabletEvent) -> Void)?
    private weak var view: UIView?
    
    init(view: UIView) {
        self.view = view
    }
    
    func start() {}
    func stop() {}
    
    func handleTouch(_ touch: UITouch, in view: UIView) {
        let location = touch.location(in: view)
        let bounds = view.bounds
        
        var pressure: CGFloat
        if touch.force > 0 && touch.maximumPossibleForce > 0 {
            pressure = touch.force / touch.maximumPossibleForce
        } else {
            pressure = 1.0 - (touch.altitudeAngle / (.pi / 2.0))
        }
        
        let event = TabletEvent(
            x: location.x * (720 / max(bounds.width, 1)),
            y: location.y * (576 / max(bounds.height, 1)),
            pressure: pressure,
            azimuth: touch.azimuthAngle(in: view),
            altitude: touch.altitudeAngle,
            isTipDown: true,
            source: .applePencil
        )
        onEvent?(event)
    }
}

#else

import AppKit

final class ApplePencilDriver: TabletDriver {
    var onEvent: ((TabletEvent) -> Void)?
    func start() {}
    func stop() {}
}

#endif

/// Wacom Intuos L driver stub.
/// In production this will integrate the Wacom Ink SDK or parse HID descriptors.
final class WacomIntuosDriver: TabletDriver {
    var onEvent: ((TabletEvent) -> Void)?
    var isConnected: Bool = false
    
    func start() {
        // TODO: Initialize Wacom SDK, scan for PTH-860 model ID
        isConnected = false
    }
    
    func stop() {
        isConnected = false
    }
    
    /// Simulates a Wacom event for testing (maps full tablet area to canvas).
    func injectEvent(normalizedX: CGFloat, normalizedY: CGFloat, pressure: CGFloat) {
        // Apply dead zones (5% on each edge)
        let activeMin = wacomDeadZone
        let activeMax = 1.0 - wacomDeadZone
        let clampedX = max(activeMin, min(activeMax, normalizedX))
        let clampedY = max(activeMin, min(activeMax, normalizedY))
        let mappedX = (clampedX - activeMin) / (activeMax - activeMin)
        let mappedY = (clampedY - activeMin) / (activeMax - activeMin)
        
        let event = TabletEvent(
            x: mappedX * 720,
            y: mappedY * 576,
            pressure: pressure,
            azimuth: 0,
            altitude: .pi / 2,
            isTipDown: pressure > 0,
            source: .wacomIntuos
        )
        onEvent?(event)
    }
    
    private let wacomDeadZone: CGFloat = 0.05
}

// MARK: - Helpers

extension UInt8 {
    init(clamping value: Int) {
        if value < 0 { self = 0 }
        else if value > Int(UInt8.max) { self = UInt8.max }
        else { self = UInt8(value) }
    }
}

extension UInt16 {
    init(clamping value: Int) {
        if value < 0 { self = 0 }
        else if value > Int(UInt16.max) { self = UInt16.max }
        else { self = UInt16(value) }
    }
}
