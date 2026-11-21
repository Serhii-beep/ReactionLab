struct FaceCamera {
    view_projection: mat4x4<f32>,
}

struct RoomObject {
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
    emission_normal_sign: vec4<f32>,
}

struct RoomScene {
    light_position: vec4<f32>,
    objects: array<RoomObject, 13>,
}

struct RoomFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) @interpolate(flat) emission: f32,
}

@group(0) @binding(0) var<uniform> face_camera: FaceCamera;
@group(0) @binding(1) var<uniform> room: RoomScene;
@group(0) @binding(2) var dfg_table: texture_2d<f32>;
@group(0) @binding(3) var linear_sampler: sampler;

const LIGHT_RADIANCE = 900.0;
const LIGHT_CUTOFF_DISTANCE = 28.0;

@vertex
fn vertex_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @builtin(instance_index) object_index: u32,
) -> RoomFragment {
    let object = room.objects[object_index];
    let world_position = (object.model * vec4(position, 1.0)).xyz;
    let world_normal = (object.normal_matrix * vec4(normal, 0.0)).xyz * object.emission_normal_sign.y;

    return RoomFragment(
        face_camera.view_projection * vec4(world_position, 1.0),
        world_position,
        world_normal,
        object.emission_normal_sign.x,
    );
}

fn distance_attenuation(light_distance: f32) -> f32 {
    let falloff = 1.0 / max(pow(light_distance, 2.0), 0.01);
    let ratio = light_distance / LIGHT_CUTOFF_DISTANCE;
    let ratio_squared = ratio * ratio;
    let window = saturate(1.0 - ratio_squared * ratio_squared);

    return falloff * (window * window);
}

@fragment
fn fragment_main(fragment: RoomFragment) -> @location(0) vec4<f32> {
    let normal = normalize(fragment.world_normal);
    let normal_change = max(abs(dpdx(normal)), abs(dpdy(normal)));
    let geometry_roughness = max(max(normal_change.x, normal_change.y), normal_change.z);

    if fragment.emission > 0.0 {
        return vec4(vec3(fragment.emission), 1.0);
    }

    let to_light = room.light_position.xyz - fragment.world_position;
    let light_distance = length(to_light);
    let light_color = vec3(LIGHT_RADIANCE) * distance_attenuation(light_distance);
    let view_direction = normalize(-fragment.world_position);
    let material = physical_material(vec3(1.0), 1.0, 0.0, geometry_roughness);
    var reflected = ReflectedLight(vec3(0.0), vec3(0.0), vec3(0.0), vec3(0.0));

    direct_physical(
        dfg_table,
        linear_sampler,
        normalize(to_light),
        light_color,
        normal,
        view_direction,
        material,
        &reflected,
    );

    return vec4(reflected.direct_diffuse + reflected.direct_specular, 1.0);
}
