#include <metal_stdlib>
using namespace metal;

// This kernel simulates one tick of the custom Quantel graphics pipeline.
// Each thread corresponds to one pixel (or small tile) in the frame store.
// The "logic" is a simplified model of PAL combinatorial arrays updating
// the video memory based on CPU command words and tablet input state.

struct LogicSimulationParams {
    uint frameWidth;
    uint frameHeight;
    uint activeCards;
    uint cpuCommandWord;
    uint cpuDataWord;
    float gateDelayNs;
};

// Tablet packet injected by CPU DMA simulation
struct TabletState {
    uint x;
    uint y;
    uint pressure;
    uint flags;
};

// Simulated 74-series PAL-like combinational function
// Returns an 8-bit output given a 16-bit input state vector.
inline uint8_t pal_lookup(uint cardId, uint inputWord, uint gateIdx) {
    // Simplified: XOR-folding to mimic a scrambled PAL AND-OR array
    uint mixed = (inputWord ^ 0xA5A5) + gateIdx * 37 + cardId * 251;
    uint folded = (mixed ^ (mixed >> 8)) & 0xFF;
    return static_cast<uint8_t>(folded);
}

kernel void quantel_logic_tick(
    texture2d<uint, access::read_write> frameStore   [[texture(0)]],
    constant LogicSimulationParams& params           [[buffer(0)]],
    constant TabletState& tablet                     [[buffer(1)]],
    uint2 gid                                        [[thread_position_in_grid]]
)
{
    if (gid.x >= params.frameWidth || gid.y >= params.frameHeight) {
        return;
    }

    // Read current pixel (packed as RGBA8, but we treat it as YAKB-ish)
    uint4 pixel = frameStore.read(gid);

    // ---- Card 0: Brush Stamp Engine (simplified) ----
    if ((params.activeCards & 0x1) != 0) {
        // CPU command word encodes brush mode and color index
        uint brushMode = (params.cpuCommandWord >> 12) & 0xF;
        uint colorIdx  = (params.cpuCommandWord >> 8) & 0xFF;
        uint radius    = (params.cpuDataWord >> 8) & 0xFF;

        if (brushMode != 0 && radius > 0) {
            float dx = float(gid.x) - float(tablet.x);
            float dy = float(gid.y) - float(tablet.y);
            float dist = sqrt(dx * dx + dy * dy);

            if (dist < float(radius)) {
                float alpha = 1.0 - (dist / float(radius));
                alpha *= float(tablet.pressure) / 255.0;
                alpha = saturate(alpha);

                // Fake "PAL" color generation: use gateIdx to scramble colorIdx
                // Prototype: use a bright cyan brush. PAL truth tables will replace this later.
                uint4 brushColor = uint4(0, 212, 255, 255);
                float4 pixelF = float4(pixel);
                float4 brushF = float4(brushColor);
                pixel = uint4(mix(pixelF, brushF, alpha));
            }
        }
    }

    // ---- Card 1: Filter/Combiner (pass-through placeholder) ----
    if ((params.activeCards & 0x2) != 0) {
        // In the full emulator this would read neighbor pixels and apply
        // the actual Quantel filter kernel via additional texture samples.
        uint gateOut = pal_lookup(1, pixel.r | (pixel.g << 8), gid.x % 16);
        pixel.g = max(pixel.g, gateOut);
    }

    // Write back with simulated gate-delay jitter based on thread position
    float jitter = params.gateDelayNs * 0.001f;
    (void)jitter; // consumed in a full timing model

    frameStore.write(pixel, gid);
}
