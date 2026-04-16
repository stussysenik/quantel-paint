import SwiftUI
import QuantelCore

enum DisplayMode: String, CaseIterable {
    case hybrid = "Hybrid"
    case fullScreenCanvas = "Canvas"
}

struct EmulatorView: View {
    @StateObject private var doc = EmulatorDocument()
    @State private var metalBridge: MetalComputeBridge?
    @State private var timer: Timer? = nil
    @State private var brushSize: CGFloat = 30.0
    @State private var displayMode: DisplayMode = .hybrid
    @State private var useWacom: Bool = false
    @State private var tabletHandler = TabletInputHandler()
    @State private var wacomDriver = WacomIntuosDriver()
    
    var body: some View {
        Group {
            if displayMode == .fullScreenCanvas {
                fullScreenCanvas
            } else {
                hybridLayout
            }
        }
        .onAppear {
            setupTabletPipeline()
        }
        .onDisappear {
            timer?.invalidate()
            doc.isRunning = false
            wacomDriver.stop()
        }
    }
    
    // MARK: - Hybrid Mode (controls + canvas)
    private var hybridLayout: some View {
        VStack(spacing: 10) {
            headerBar
            statBar
            controlBar
            brushControl
            canvasArea
            Spacer(minLength: 0)
        }
        .padding()
    }
    
    // MARK: - Full-Screen Canvas Mode (iPad is just a monitor)
    private var fullScreenCanvas: some View {
        ZStack {
            if let bridge = metalBridge {
                GeometryReader { geo in
                    MetalCanvasView(metalBridge: bridge)
                        .background(Color.black)
                        .ignoresSafeArea()
                        .contentShape(Rectangle())
                        .gesture(
                            DragGesture(minimumDistance: 0, coordinateSpace: .local)
                                .onChanged { value in
                                    handlePaintAt(normalizedX: value.location.x / geo.size.width,
                                                  normalizedY: value.location.y / geo.size.height)
                                }
                        )
                }
            }
            
            VStack {
                HStack {
                    Spacer()
                    Button("Exit Fullscreen") {
                        displayMode = .hybrid
                    }
                    .padding(8)
                    .background(.ultraThinMaterial)
                    .cornerRadius(8)
                    .padding()
                }
                Spacer()
            }
        }
    }
    
    private var headerBar: some View {
        HStack {
            Text("Q-LEGACY // DPB-7001")
                .font(.system(.headline, design: .monospaced))
            Spacer()
            Picker("Mode", selection: $displayMode) {
                ForEach(DisplayMode.allCases, id: \.self) { mode in
                    Text(mode.rawValue).tag(mode)
                }
            }
            .pickerStyle(.segmented)
            .frame(width: 160)
        }
    }
    
    private var statBar: some View {
        HStack(spacing: 16) {
            StatBox(label: "Cycles", value: formatCount(doc.cycleCount))
            StatBox(label: "Fields", value: formatCount(doc.frameCount))
            StatBox(label: "CMD", value: String(format: "%04X", doc.lastCommandWord))
        }
    }
    
    private var controlBar: some View {
        HStack(spacing: 8) {
            Button(doc.isRunning ? "Pause" : "Run") {
                doc.isRunning.toggle()
                if doc.isRunning { startTicking() } else { timer?.invalidate(); timer = nil }
            }
            .frame(minWidth: 64)
            
            Button("Step") { performTick() }
                .frame(minWidth: 64)
            
            Button("Clear") {
                if let bridge = metalBridge { bridge.clearFrameStore(engine: &doc.logicEngine) }
            }
            .frame(minWidth: 64)
            
            Toggle("Wacom", isOn: $useWacom)
                .toggleStyle(.switch)
                .frame(width: 100)
                .onChange(of: useWacom) { old, new in
                    if new { wacomDriver.start() } else { wacomDriver.stop() }
                }
            
            Button("Test Wacom") {
                wacomDriver.injectEvent(normalizedX: 0.5, normalizedY: 0.5, pressure: 0.75)
            }
            .disabled(!useWacom)
            .frame(minWidth: 80)
        }
    }
    
    private var brushControl: some View {
        HStack {
            Text("Brush")
                .font(.caption)
            Slider(value: $brushSize, in: 5...100)
                .frame(maxWidth: 160)
            Text("\(Int(brushSize))px")
                .font(.system(.caption, design: .monospaced))
                .frame(width: 40, alignment: .leading)
        }
    }
    
    private var canvasArea: some View {
        Group {
            if let bridge = metalBridge {
                GeometryReader { geo in
                    MetalCanvasView(metalBridge: bridge)
                        .background(Color.black)
                        .aspectRatio(720.0 / 576.0, contentMode: .fit)
                        .contentShape(Rectangle())
                        .gesture(
                            DragGesture(minimumDistance: 0, coordinateSpace: .local)
                                .onChanged { value in
                                    let packetX = mapToCanvas(value: value.location.x, viewSize: geo.size.width)
                                    let packetY = mapToCanvas(value: value.location.y, viewSize: geo.size.height, canvasSize: 576)
                                    dispatchBrush(x: packetX, y: packetY)
                                }
                        )
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                Text("Metal pipeline initializing…")
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
    }
    
    // MARK: - Tablet Pipeline
    
    private func setupTabletPipeline() {
        metalBridge = MetalComputeBridge()
        if let bridge = metalBridge {
            bridge.prepareFrameStore(engine: doc.logicEngine)
        }
        
        tabletHandler.onPacket = { packet in
            doc.injectTablet(x: packet.x, y: packet.y, pressure: UInt16(packet.pressure), flags: UInt16(packet.flags))
            let tab = TabletState(x: UInt32(packet.x), y: UInt32(packet.y), pressure: UInt32(packet.pressure), flags: UInt32(packet.flags))
            let params = doc.logicEngine.buildParams()
            metalBridge?.dispatchTick(params: params, tablet: tab, engine: &doc.logicEngine)
        }
        
        wacomDriver.onEvent = { event in
            tabletHandler.handleEvent(event)
        }
        
        if useWacom {
            wacomDriver.start()
        }
    }
    
    private func handlePaintAt(normalizedX: CGFloat, normalizedY: CGFloat) {
        if useWacom {
            wacomDriver.injectEvent(normalizedX: normalizedX, normalizedY: normalizedY, pressure: 0.8)
        } else {
            let x = max(0, min(719, Int(normalizedX * 720)))
            let y = max(0, min(575, Int(normalizedY * 576)))
            dispatchBrush(x: UInt16(x), y: UInt16(y))
        }
    }
    
    private func dispatchBrush(x: UInt16, y: UInt16) {
        doc.logicEngine.writeCommand(0xF00000, 0x1000)
        doc.logicEngine.writeCommand(0xF00002, UInt16(brushSize) << 8)
        doc.injectTablet(x: x, y: y, pressure: 200, flags: 0x11)
        let tab = TabletState(x: UInt32(x), y: UInt32(y), pressure: 200, flags: 0x11)
        let params = doc.logicEngine.buildParams()
        metalBridge?.dispatchTick(params: params, tablet: tab, engine: &doc.logicEngine)
    }
    
    private func startTicking() {
        timer = Timer.scheduledTimer(withTimeInterval: 1.0 / 60.0, repeats: true) { _ in
            Task { @MainActor in performTick() }
        }
    }
    
    private func performTick() {
        doc.stepField(cyclesPerField: 500_000)
        let params = doc.logicEngine.buildParams()
        let tablet = TabletState(x: 0, y: 0, pressure: 0, flags: 0)
        metalBridge?.dispatchTick(params: params, tablet: tablet, engine: &doc.logicEngine)
    }
    
    private func mapToCanvas(value: CGFloat, viewSize: CGFloat, canvasSize: CGFloat = 720) -> UInt16 {
        let scaled = value * (canvasSize / max(viewSize, 1))
        return UInt16(clamping: Int(scaled))
    }
    
    private func formatCount(_ value: UInt64) -> String {
        if value >= 1_000_000 { return String(format: "%.1fM", Double(value) / 1_000_000) }
        else if value >= 1_000 { return String(format: "%.1fK", Double(value) / 1_000) }
        return "\(value)"
    }
}

struct StatBox: View {
    let label: String
    let value: String
    var body: some View {
        VStack {
            Text(label).font(.caption).foregroundStyle(.secondary)
            Text(value).font(.system(.body, design: .monospaced))
        }
        .frame(minWidth: 64)
    }
}
