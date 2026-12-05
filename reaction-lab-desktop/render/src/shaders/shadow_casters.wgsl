struct ShadowView {
    view: mat4x4<f32>,
    projection: mat4x4<f32>,
    depth_range: vec4<f32>,
}

struct SphereCaster {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) light_position: vec2<f32>,
    @location(1) @interpolate(flat) center_radius: vec4<f32>,
}

@group(0) @binding(0) var<uniform> light: ShadowView;

@vertex
fn sphere_vertex(@builtin(vertex_index) corner_index: u32, @location(0) center_radius: vec4<f32>) -> SphereCaster {
    let center = (light.view * vec4(center_radius.xyz, 1.0)).xyz;
    let corner = (vec2(f32(corner_index & 1u), f32(corner_index >> 1u)) * 2.0 - 1.0) * center_radius.w;
    let position = vec3(center.xy + corner, center.z);

    return SphereCaster(light.projection * vec4(position, 1.0), position.xy, vec4(center, center_radius.w));
}

@fragment
fn sphere_fragment(caster: SphereCaster) -> @builtin(frag_depth) f32 {
    let across = caster.light_position - caster.center_radius.xy;
    let across_squared = dot(across, across);
    let radius_squared = caster.center_radius.w * caster.center_radius.w;

    if across_squared > radius_squared {
        discard;
    }

    let far_side = caster.center_radius.z - sqrt(radius_squared - across_squared);

    return (-far_side - light.depth_range.x) / (light.depth_range.y - light.depth_range.x);
}

@vertex
fn cylinder_vertex(
    @location(0) position: vec3<f32>,
    @location(2) column_x: vec3<f32>,
    @location(3) column_y: vec3<f32>,
    @location(4) column_z: vec3<f32>,
    @location(5) translation: vec3<f32>,
) -> @builtin(position) vec4<f32> {
    let world_position = mat3x3(column_x, column_y, column_z) * position + translation;

    return light.projection * light.view * vec4(world_position, 1.0);
}
