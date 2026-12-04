@group(0) @binding(0) var multisampled_depth: texture_depth_multisampled_2d;
@group(0) @binding(1) var single_depth: texture_depth_2d;

@fragment
fn first_sample(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4(textureLoad(multisampled_depth, vec2<i32>(position.xy), 3), 0.0, 0.0, 1.0);
}

@fragment
fn only_sample(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4(textureLoad(single_depth, vec2<i32>(position.xy), 0), 0.0, 0.0, 1.0);
}
