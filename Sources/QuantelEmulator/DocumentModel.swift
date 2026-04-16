import Foundation
import QuantelCore

// MARK: - C-compatible bus callbacks (global, no captures)

private func docRead8(_ addr: UInt32, _ ctx: UnsafeMutableRawPointer?) -> UInt8 {
    let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
    return doc.memoryBus.read8(addr)
}

private func docRead16(_ addr: UInt32, _ ctx: UnsafeMutableRawPointer?) -> UInt16 {
    let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
    return doc.memoryBus.read16(addr)
}

private func docRead32(_ addr: UInt32, _ ctx: UnsafeMutableRawPointer?) -> UInt32 {
    let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
    return doc.memoryBus.read32(addr)
}

private func docWrite8(_ addr: UInt32, _ val: UInt8, _ ctx: UnsafeMutableRawPointer?) {
    let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
    doc.memoryBus.write8(addr, val)
}

private func docWrite16(_ addr: UInt32, _ val: UInt16, _ ctx: UnsafeMutableRawPointer?) {
    let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
    doc.memoryBus.write16(addr, val)
}

private func docWrite32(_ addr: UInt32, _ val: UInt32, _ ctx: UnsafeMutableRawPointer?) {
    let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
    doc.memoryBus.write32(addr, val)
}

// MARK: - Document

final class EmulatorDocument: ObservableObject {
    @Published var isRunning: Bool = false
    @Published var cycleCount: UInt64 = 0
    @Published var frameCount: UInt64 = 0
    @Published var lastCommandWord: UInt32 = 0
    
    var memoryBus = quantel.MemoryBus(0x200000)
    var cpu = quantel.Cpu68k()
    var logicEngine = quantel.LogicEngine()
    
    private var mmioCommandWord: UInt32 = 0
    private var mmioDataWord: UInt32 = 0
    
    init() {
        let zigOk = runZigBridgeSmokeTest()
        print("Zig bridge smoke test: \(zigOk ? "PASS" : "FAIL")")
        wireUpBus()
        cpu.reset(0x00000400)
        
        logicEngine.addCard(quantel.LogicCardConfig(
            threadCount: 720 * 576,
            gateCount: 256,
            inputBufferSize: 64,
            outputBufferSize: 64
        ))
        logicEngine.addCard(quantel.LogicCardConfig(
            threadCount: 720 * 576,
            gateCount: 128,
            inputBufferSize: 64,
            outputBufferSize: 64
        ))
    }
    
    private func wireUpBus() {
        let userData = Unmanaged.passUnretained(self).toOpaque()
        
        memoryBus.registerMMIO(
            0xF00000,
            0xF00FFF,
            { addr, ctx in
                let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
                return UInt32(doc.logicEngine.readStatus(addr))
            },
            { addr, val, ctx in
                let doc = Unmanaged<EmulatorDocument>.fromOpaque(ctx!).takeUnretainedValue()
                doc.logicEngine.writeCommand(addr, UInt16(val & 0xFFFF))
                doc.mmioCommandWord = UInt32(doc.logicEngine.buildParams().cpuCommandWord)
                doc.mmioDataWord = UInt32(doc.logicEngine.buildParams().cpuDataWord)
                Task { @MainActor in
                    doc.lastCommandWord = doc.mmioCommandWord
                }
            },
            userData
        )
        
        var bus = quantel.MemBus()
        bus.read8 = docRead8
        bus.read8UserData = userData
        bus.read16 = docRead16
        bus.read16UserData = userData
        bus.read32 = docRead32
        bus.read32UserData = userData
        bus.write8 = docWrite8
        bus.write8UserData = userData
        bus.write16 = docWrite16
        bus.write16UserData = userData
        bus.write32 = docWrite32
        bus.write32UserData = userData
        cpu.attachBus(bus)
    }
    
    func stepField(cyclesPerField: UInt32 = 500_000) {
        guard isRunning else { return }
        var cycles: UInt32 = 0
        while cycles < cyclesPerField {
            let c = cpu.step(cyclesPerField - cycles)
            cycles += c
        }
        cycleCount += UInt64(cycles)
        frameCount += 1
    }
    
    func injectTablet(x: UInt16, y: UInt16, pressure: UInt16, flags: UInt16) {
        logicEngine.injectTabletData(x, y, pressure, flags)
    }
}
