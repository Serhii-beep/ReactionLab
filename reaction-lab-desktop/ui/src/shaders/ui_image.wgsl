@group(1) @binding(0) var image: texture_2d<f32>;

struct ImageInput {
    @location(0) rect: vec4<f32>,
    @location(1) clip: vec4<f32>,
    @location(2) tint: vec4<f32>,
}

struct ImageFragment {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) rect: vec4<f32>,
    @location(1) @interpolate(flat) clip: vec4<f32>,
    @location(2) @interpolate(flat) tint: vec4<f32>,
}

@vertex
fn vertex_main(@builtin(vertex_index) vertex: u32, instance: ImageInput) -> ImageFragment {
    var fragment: ImageFragment;

    fragment.position = device_position(instance.rect.xy + quad_corner(vertex) * instance.rect.zw);
    fragment.rect = instance.rect;
    fragment.clip = instance.clip;
    fragment.tint = instance.tint;

    return fragment;
}

@fragment
fn fragment_main(fragment: ImageFragment) -> @location(0) vec4<f32> {
    let point = fragment.position.xy;

    if outside_clip(point, fragment.clip) {
        discard;
    }

    let texel = vec2<i32>(floor(point - fragment.rect.xy));

    return textureLoad(image, texel, 0) * fragment.tint.a;
}
