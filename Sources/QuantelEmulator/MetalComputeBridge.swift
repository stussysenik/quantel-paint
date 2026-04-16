import Foundation
import Metal
import MetalKit
import QuantelCore

final class MetalComputeBridge {
    let device: MTLDevice
    let commandQueue: MTLCommandQueue
    var pipelineState: MTLComputePipelineState?
    var frameTexture: MTLTexture?
    
    /// Swift-side backing buffer for the frame store (avoids C++ interior-pointer issues).
    var frameBuffer: UnsafeMutablePointer<UInt8>?
    let frameBufferSize: Int = 720 * 576 * 4
    
    init?() {
        guard let dev = MTLCreateSystemDefaultDevice(),
              let queue = dev.makeCommandQueue() else {
            return nil
        }
        self.device = dev
        self.commandQueue = queue
        
        do {
            try loadShaders()
        } catch {
            print("Failed to load Metal shaders: \(error)")
            return nil
        }
    }
    
    private func loadShaders() throws {
        let url = URL(fileURLWithPath: "Sources/MetalShaders/LogicSimulation.metal")
        let source = try String(contentsOf: url, encoding: .utf8)
        let library = try device.makeLibrary(source: source, options: nil)
        guard let fn = library.makeFunction(name: "quantel_logic_tick") else {
            throw NSError(domain: "QuantelMetal", code: 1, userInfo: [NSLocalizedDescriptionKey: "Function not found"])
        }
        pipelineState = try device.makeComputePipelineState(function: fn)
    }
    
    func clearFrameStore(engine: inout quantel.LogicEngine) {
        guard let frameBuf = frameBuffer else { return }
        let count = frameBufferSize
        for i in 0..<count {
            frameBuf[i] = (i % 4 == 3) ? 255 : 26 // RGBA = 26,26,29,255
        }
        engine.frameStoreCopyIn(frameBuf)
        if let tex = frameTexture {
            tex.replace(
                region: MTLRegionMake2D(0, 0, 720, 576),
                mipmapLevel: 0,
                withBytes: frameBuf,
                bytesPerRow: 720 * 4
            )
        }
    }

    func prepareFrameStore(engine: quantel.LogicEngine) {
        let width = UInt32(720)
        let height = UInt32(576)
        
        let desc = MTLTextureDescriptor()
        desc.textureType = .type2D
        desc.pixelFormat = .rgba8Uint
        desc.width = Int(width)
        desc.height = Int(height)
        desc.usage = [.shaderRead, .shaderWrite]
        desc.storageMode = .shared
        
        guard let tex = device.makeTexture(descriptor: desc) else {
            fatalError("Could not create frame store texture")
        }
        
        // Allocate Swift-side buffer and seed from C++ engine
        if frameBuffer == nil {
            frameBuffer = .allocate(capacity: frameBufferSize)
        }
        engine.frameStoreCopyOut(frameBuffer)
        
        let bytesPerRow = Int(width) * 4
        tex.replace(
            region: MTLRegionMake2D(0, 0, Int(width), Int(height)),
            mipmapLevel: 0,
            withBytes: frameBuffer!,
            bytesPerRow: bytesPerRow
        )
        
        self.frameTexture = tex
    }
    
    func dispatchTick(
        params: quantel.LogicSimulationParams,
        tablet: TabletState,
        engine: inout quantel.LogicEngine
    ) {
        guard let pipe = pipelineState,
              let tex = frameTexture,
              let frameBuf = frameBuffer,
              let cmdBuf = commandQueue.makeCommandBuffer(),
              let enc = cmdBuf.makeComputeCommandEncoder() else {
            return
        }
        
        enc.setTexture(tex, index: 0)
        
        var p = params
        let paramsBuf = device.makeBuffer(
            bytes: &p,
            length: MemoryLayout<quantel.LogicSimulationParams>.size,
            options: .storageModeShared
        )
        enc.setBuffer(paramsBuf, offset: 0, index: 0)
        
        var t = tablet
        let tabletBuf = device.makeBuffer(
            bytes: &t,
            length: MemoryLayout<TabletState>.size,
            options: .storageModeShared
        )
        enc.setBuffer(tabletBuf, offset: 0, index: 1)
        
        enc.setComputePipelineState(pipe)
        
        let w = pipe.threadExecutionWidth
        let h = pipe.maxTotalThreadsPerThreadgroup / w
        let threadsPerThreadgroup = MTLSizeMake(w, h, 1)
        let threadgroups = MTLSizeMake(
            (Int(params.frameWidth) + w - 1) / w,
            (Int(params.frameHeight) + h - 1) / h,
            1
        )
        
        enc.dispatchThreadgroups(threadgroups, threadsPerThreadgroup: threadsPerThreadgroup)
        enc.endEncoding()
        cmdBuf.commit()
        cmdBuf.waitUntilCompleted()
        
        // Pull GPU results back into Swift buffer, then push to C++ engine
        let bytesPerRow = Int(params.frameWidth) * 4
        tex.getBytes(
            frameBuf,
            bytesPerRow: bytesPerRow,
            from: MTLRegionMake2D(0, 0, Int(params.frameWidth), Int(params.frameHeight)),
            mipmapLevel: 0
        )
        engine.frameStoreCopyIn(frameBuf)
    }
}
