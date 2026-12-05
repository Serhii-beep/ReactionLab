@group(0) @binding(0) var field_out: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    textureStore(field_out, vec3<i32>(invocation), vec4(0.0));
}
