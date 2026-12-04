struct BenchFrame {
    view_projection: mat4x4<f32>,
    camera_position: vec4<f32>,
    camera_forward: vec4<f32>,
    key_direction: vec4<f32>,
    key_radiance: vec4<f32>,
    rim_direction: vec4<f32>,
    rim_radiance: vec4<f32>,
    fill_sky_radiance: vec4<f32>,
    fill_ground_radiance: vec4<f32>,
    fog_color: vec4<f32>,
    fog_near_far: vec4<f32>,
    environment_intensity: vec4<f32>,
    stage_scale: vec4<f32>,
    exposure: vec4<f32>,
}

struct GroundMaterial {
    color: vec4<f32>,
    roughness: vec4<f32>,
}

struct GroundFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
}

@group(0) @binding(0) var<uniform> frame: BenchFrame;
@group(0) @binding(1) var environment_atlas: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var dfg_table: texture_2d<f32>;
@group(1) @binding(0) var<uniform> ground: GroundMaterial;

override DISPLAY_REFERRED: bool = false;

@vertex
fn vertex_main(@location(0) position: vec3<f32>, @location(1) normal: vec3<f32>) -> GroundFragment {
    let world_position = position * frame.stage_scale.x;

    return GroundFragment(frame.view_projection * vec4(world_position, 1.0), world_position, normal);
}

@fragment
fn fragment_main(fragment: GroundFragment) -> @location(0) vec4<f32> {
    let normal = normalize(fragment.world_normal);
    let normal_change = max(abs(dpdx(normal)), abs(dpdy(normal)));
    let geometry_roughness = max(max(normal_change.x, normal_change.y), normal_change.z);
    let view_direction = normalize(frame.camera_position.xyz - fragment.world_position);
    let material = physical_material(ground.color.rgb, ground.roughness.x, 0.0, geometry_roughness);
    let environment_intensity = frame.environment_intensity.x;
    var reflected = ReflectedLight(vec3(0.0), vec3(0.0), vec3(0.0), vec3(0.0));

    direct_physical(
        dfg_table,
        linear_sampler,
        frame.key_direction.xyz,
        frame.key_radiance.rgb,
        normal,
        view_direction,
        material,
        &reflected,
    );
    direct_physical(
        dfg_table,
        linear_sampler,
        frame.rim_direction.xyz,
        frame.rim_radiance.rgb,
        normal,
        view_direction,
        material,
        &reflected,
    );

    let hemisphere_weight = 0.5 * dot(normal, vec3(0.0, 1.0, 0.0)) + 0.5;
    let fill = mix(frame.fill_ground_radiance.rgb, frame.fill_sky_radiance.rgb, hemisphere_weight);

    indirect_diffuse_physical(fill, material, &reflected);

    let environment_irradiance =
        PI * texture_cube_uv(environment_atlas, linear_sampler, normal, 1.0) * environment_intensity;
    let roughness_squared = material.roughness * material.roughness;
    let roughness_fourth = roughness_squared * roughness_squared;
    let reflection = normalize(mix(reflect(-view_direction, normal), normal, roughness_fourth));
    let environment_radiance =
        texture_cube_uv(environment_atlas, linear_sampler, reflection, material.roughness) * environment_intensity;

    indirect_specular_physical(
        dfg_table,
        linear_sampler,
        environment_radiance,
        environment_irradiance,
        normal,
        view_direction,
        material,
        &reflected,
    );

    let total_diffuse = reflected.direct_diffuse + reflected.indirect_diffuse;
    let total_specular = reflected.direct_specular + reflected.indirect_specular;
    let outgoing = total_diffuse + total_specular;
    let fog_depth = dot(fragment.world_position - frame.camera_position.xyz, frame.camera_forward.xyz);
    let fog_factor = smoothstep(frame.fog_near_far.x, frame.fog_near_far.y, fog_depth);

    if DISPLAY_REFERRED {
        let display = srgb_transfer(aces_filmic(outgoing, frame.exposure.x));

        return vec4(mix(display, frame.fog_color.rgb, fog_factor), 1.0);
    }

    return vec4(mix(outgoing, frame.fog_color.rgb, fog_factor), 1.0);
}
