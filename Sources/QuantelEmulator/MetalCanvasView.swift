import SwiftUI
import MetalKit

struct MetalCanvasView: NSViewRepresentable {
    let metalBridge: MetalComputeBridge
    
    func makeNSView(context: Context) -> MTKView {
        let mtkView = MTKView()
        mtkView.device = metalBridge.device
        mtkView.delegate = context.coordinator
        mtkView.framebufferOnly = false
        mtkView.clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 1)
        mtkView.drawableSize = CGSize(width: 720, height: 576)
        mtkView.enableSetNeedsDisplay = false // Use continuous rendering for emulator
        return mtkView
    }
    
    func updateNSView(_ nsView: MTKView, context: Context) {}
    
    func makeCoordinator() -> Coordinator {
        Coordinator(metalBridge: metalBridge)
    }
    
    class Coordinator: NSObject, MTKViewDelegate {
        let metalBridge: MetalComputeBridge
        let pipelineState: MTLRenderPipelineState?
        
        init(metalBridge: MetalComputeBridge) {
            self.metalBridge = metalBridge
            
            do {
                let url = URL(fileURLWithPath: "Sources/MetalShaders/Display.metal")
                let source = try String(contentsOf: url, encoding: .utf8)
                let library = try metalBridge.device.makeLibrary(source: source, options: nil)
                
                let descriptor = MTLRenderPipelineDescriptor()
                descriptor.label = "DisplayPipeline"
                descriptor.vertexFunction = library.makeFunction(name: "vertex_main")
                descriptor.fragmentFunction = library.makeFunction(name: "fragment_main")
                descriptor.colorAttachments[0].pixelFormat = .bgra8Unorm
                
                self.pipelineState = try metalBridge.device.makeRenderPipelineState(descriptor: descriptor)
            } catch {
                print("Failed to create display pipeline: \(error)")
                self.pipelineState = nil
            }
            
            super.init()
        }
        
        func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}
        
        func draw(in view: MTKView) {
            guard let drawable = view.currentDrawable,
                  let descriptor = view.currentRenderPassDescriptor,
                  let frameTexture = metalBridge.frameTexture,
                  let pipeline = pipelineState,
                  let commandBuffer = metalBridge.commandQueue.makeCommandBuffer() else {
                return
            }
            
            let encoder = commandBuffer.makeRenderCommandEncoder(descriptor: descriptor)
            encoder?.label = "CanvasDisplay"
            encoder?.setRenderPipelineState(pipeline)
            encoder?.setFragmentTexture(frameTexture, index: 0)
            encoder?.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4)
            encoder?.endEncoding()
            
            commandBuffer.present(drawable)
            commandBuffer.commit()
        }
    }
}
