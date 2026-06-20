struct Uniforms {
    view_proj: mat4x4<f32>,
    point_size_px: f32,
    color_mode: u32,
    near_meters: f32,
    far_meters: f32,
    viewport_size: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexIn {
    @location(0) corner: vec2<f32>,
    @location(1) position: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) id: u32,
};

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) local: vec2<f32>,
    @location(2) depth_norm: f32,
    @location(3) id_color: vec3<f32>,
};

@vertex
fn vs_main(input: VertexIn) -> VertexOut {
    let clip = uniforms.view_proj * vec4<f32>(input.position, 1.0);
    let safe_viewport = max(uniforms.viewport_size, vec2<f32>(1.0, 1.0));
    let ndc_per_pixel = vec2<f32>(2.0 / safe_viewport.x, 2.0 / safe_viewport.y);
    let footprint = max(uniforms.point_size_px, 1.0);

    var output: VertexOut;
    let clip_offset = input.corner * footprint * ndc_per_pixel * clip.w;
    output.clip_position = vec4<f32>(
        clip.x + clip_offset.x,
        clip.y + clip_offset.y,
        clip.z,
        clip.w,
    );
    output.color = input.color;
    output.local = input.corner * 2.0;

    let depth_meters = -input.position.z;
    let depth_span = max(uniforms.far_meters - uniforms.near_meters, 0.001);
    output.depth_norm = clamp((depth_meters - uniforms.near_meters) / depth_span, 0.0, 1.0);

    let id_f = f32(input.id);
    output.id_color = fract(vec3<f32>(id_f * 0.013, id_f * 0.021, id_f * 0.034));

    return output;
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    let radius = length(input.local);
    if (radius > 1.0) {
        discard;
    }

    let soft_alpha = smoothstep(1.0, 0.2, radius);
    var rgb = input.color.rgb;

    if (uniforms.color_mode == 1u) {
        rgb = mix(vec3<f32>(0.04, 0.13, 0.30), vec3<f32>(0.78, 1.0, 0.92), input.depth_norm);
    } else if (uniforms.color_mode == 2u) {
        rgb = input.id_color;
    }

    return vec4<f32>(rgb, input.color.a * soft_alpha);
}
