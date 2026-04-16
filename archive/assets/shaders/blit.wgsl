// Full-screen blit: canvas texture -> swapchain

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) in_vertex_index: u32) -> VertexOutput {
    var out: VertexOutput;
    // Generate a full-screen triangle without any vertex buffer
    let x = f32(i32(in_vertex_index) % 2) * 2.0 - 1.0; // 0 -> -1, 1 -> 1
    let y = f32(i32(in_vertex_index) / 2) * 2.0 - 1.0; // 0 -> -1, 1 -> 1, 2 -> 1
    out.clip_position = vec4<f32>(x, y, 0.0, 1.0);
    // Map from clip-space [-1,1] to UV [0,1]
    out.uv = vec2<f32>(x * 0.5 + 0.5, -y * 0.5 + 0.5);
    return out;
}

@group(0) @binding(0) var canvas_tex: texture_2d<f32>;
@group(0) @binding(1) var canvas_sam: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(canvas_tex, canvas_sam, in.uv);
}
