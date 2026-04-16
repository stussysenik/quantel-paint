// Brush stamp compute kernel
// Blends a soft circular brush stamp into the canvas storage texture.

@group(0) @binding(0) var canvas: texture_storage_2d<rgba8unorm, read_write>;

struct BrushUniforms {
    center: vec2<f32>,      // pixel coordinates
    radius: f32,
    hardness: f32,          // 0.0 = very soft, 1.0 = hard edge
    opacity: f32,
    color: vec4<f32>,       // premultiplied or straight alpha (we'll treat as straight)
    _pad: vec4<f32>,
};

@group(0) @binding(1) var<uniform> brush: BrushUniforms;

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let dims = textureDimensions(canvas);
    let px = vec2<i32>(i32(global_id.x), i32(global_id.y));

    // Bounds check
    if (px.x < 0 || px.y < 0 || px.x >= i32(dims.x) || px.y >= i32(dims.y)) {
        return;
    }

    let center = brush.center;
    let r = brush.radius;

    // Early-out bounding box (approximate)
    let min_x = i32(floor(center.x - r));
    let max_x = i32(ceil(center.x + r));
    let min_y = i32(floor(center.y - r));
    let max_y = i32(ceil(center.y + r));

    if (px.x < min_x || px.x > max_x || px.y < min_y || px.y > max_y) {
        return;
    }

    let dist = distance(vec2<f32>(f32(px.x), f32(px.y)), center);
    if (dist > r) {
        return;
    }

    // Compute brush alpha falloff
    let norm = dist / r;
    var alpha = 1.0 - pow(norm, max(0.01, 1.0 + brush.hardness * 4.0));
    alpha = clamp(alpha, 0.0, 1.0);
    alpha = alpha * brush.opacity;

    if (alpha <= 0.0) {
        return;
    }

    let src = brush.color;
    let dst = textureLoad(canvas, px);

    // Standard alpha-over blending (straight alpha)
    let out_alpha = src.a * alpha + dst.a * (1.0 - src.a * alpha);
    var out_rgb = vec3<f32>(0.0);
    if (out_alpha > 0.0) {
        out_rgb = (src.rgb * src.a * alpha + dst.rgb * dst.a * (1.0 - src.a * alpha)) / out_alpha;
    }

    textureStore(canvas, px, vec4<f32>(out_rgb, out_alpha));
}
