#include <metal_stdlib>
using namespace metal;

struct VertexOut {
    float4 position [[position]];
    float2 texCoord;
};

vertex VertexOut vertex_main(uint vertexID [[vertex_id]]) {
    VertexOut out;
    
    // Full-screen quad as a triangle strip
    const float2 positions[4] = {
        float2(-1.0, -1.0),
        float2( 1.0, -1.0),
        float2(-1.0,  1.0),
        float2( 1.0,  1.0)
    };
    
    const float2 texCoords[4] = {
        float2(0.0, 1.0),
        float2(1.0, 1.0),
        float2(0.0, 0.0),
        float2(1.0, 0.0)
    };
    
    out.position = float4(positions[vertexID], 0.0, 1.0);
    out.texCoord = texCoords[vertexID];
    return out;
}

fragment float4 fragment_main(VertexOut in [[stage_in]],
                               texture2d<uint> frameTexture [[texture(0)]]) {
    constexpr sampler texSampler(mag_filter::linear, min_filter::linear);
    
    // The compute shader writes rgba8uint; sample it and normalize to float4
    uint4 pixel = frameTexture.sample(texSampler, in.texCoord);
    
    // Optional: apply a slight gamma curve to make the 1981-era limited-range
    // RGB values look more authentic on a modern wide-gamut display.
    float3 color = float3(pixel.rgb) / 255.0;
    color = pow(color, 1.2); // 1.2 gamma to match CRT phosphor response
    
    return float4(color, 1.0);
}
