struct HullInstance {
    @location(2) column_x: vec3<f32>,
    @location(3) column_y: vec3<f32>,
    @location(4) column_z: vec3<f32>,
    @location(5) translation: vec3<f32>,
}

struct HullFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
}

@vertex
fn vertex_main(@location(0) position: vec3<f32>, instance: HullInstance) -> HullFragment {
    let model = mat3x3(instance.column_x, instance.column_y, instance.column_z);
    let world_position = model * position + instance.translation;

    return HullFragment(frame.view_projection * vec4(world_position, 1.0), world_position);
}

@fragment
fn fragment_main(fragment: HullFragment) -> @location(0) vec4<f32> {
    return outline_color(fragment.world_position);
}
