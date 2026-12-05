struct IconInput {
    @location(0) rect: vec4<f32>,
    @location(1) atlas_origin: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) clip: vec4<f32>,
}

struct IconFragment {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) rect: vec4<f32>,
    @location(1) @interpolate(flat) atlas_origin: vec4<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) clip: vec4<f32>,
}

@vertex
fn vertex_main(@builtin(vertex_index) vertex: u32, instance: IconInput) -> IconFragment {
    var fragment: IconFragment;

    fragment.position = device_position(instance.rect.xy + quad_corner(vertex) * instance.rect.zw);
    fragment.rect = instance.rect;
    fragment.atlas_origin = instance.atlas_origin;
    fragment.color = instance.color;
    fragment.clip = instance.clip;

    return fragment;
}

@fragment
fn fragment_main(fragment: IconFragment) -> @location(0) vec4<f32> {
    let point = fragment.position.xy;

    if outside_clip(point, fragment.clip) {
        discard;
    }

    let texel = vec2<i32>(floor(point - fragment.rect.xy)) + vec2<i32>(fragment.atlas_origin.xy);
    let coverage = pow(textureLoad(icon_atlas, texel, 0).r, fragment.atlas_origin.z);
    let alpha = fragment.color.a * coverage;

    return vec4(fragment.color.rgb * alpha, alpha);
}
