struct SurfaceFinish {
    color: vec3<f32>,
    roughness: f32,
    clearcoat: f32,
    emissive: vec3<f32>,
}

fn geometry_roughness_of(view_normal: vec3<f32>) -> f32 {
    let normal_change = max(abs(dpdx(view_normal)), abs(dpdy(view_normal)));

    return max(max(normal_change.x, normal_change.y), normal_change.z);
}

fn environment_reflection(view_direction: vec3<f32>, normal: vec3<f32>, roughness: f32) -> vec3<f32> {
    let roughness_squared = roughness * roughness;

    return normalize(mix(reflect(-view_direction, normal), normal, roughness_squared * roughness_squared));
}

fn clearcoat_specular(
    light_direction: vec3<f32>,
    light_color: vec3<f32>,
    normal: vec3<f32>,
    view_direction: vec3<f32>,
    roughness: f32,
) -> vec3<f32> {
    let alpha = roughness * roughness;
    let half_direction = normalize(light_direction + view_direction);
    let dot_nl = saturate(dot(normal, light_direction));
    let dot_nv = saturate(dot(normal, view_direction));
    let dot_nh = saturate(dot(normal, half_direction));
    let dot_vh = saturate(dot(view_direction, half_direction));
    let fresnel = f_schlick(vec3(0.04), 1.0, dot_vh);

    return dot_nl * light_color * (fresnel * (v_ggx_smith_correlated(alpha, dot_nl, dot_nv) * d_ggx(alpha, dot_nh)));
}

fn sphere_illuminance(cos_theta: f32, sin_sigma_squared: f32) -> f32 {
    if cos_theta * cos_theta > sin_sigma_squared {
        return PI * sin_sigma_squared * saturate(cos_theta);
    }

    let sin_theta = max(sqrt(1.0 - cos_theta * cos_theta), 1e-4);
    let cot_sigma = sqrt(1.0 / sin_sigma_squared - 1.0);
    let horizon_cosine = clamp(-cot_sigma * cos_theta / sin_theta, -1.0, 1.0);
    let horizon_sine = sin_theta * sqrt(1.0 - horizon_cosine * horizon_cosine);

    return max(
        (cos_theta * acos(horizon_cosine) - cot_sigma * horizon_sine) * sin_sigma_squared + atan2(horizon_sine, cot_sigma),
        0.0,
    );
}

fn add_reaction_lights(position: vec3<f32>, normal: vec3<f32>, material: PhysicalMaterial, reflected: ptr<function, ReflectedLight>) {
    for (var index = 0u; index < u32(frame.reaction_light_count.x); index++) {
        let sphere = frame.reaction_light_spheres[index];
        let to_light = sphere.xyz - position;
        let distance_squared = max(dot(to_light, to_light), 1e-6);
        let sin_sigma_squared = min(sphere.w * sphere.w / distance_squared, 1.0);
        let cos_theta = dot(normal, to_light * inverseSqrt(distance_squared));

        (*reflected).direct_diffuse += frame.reaction_light_radiances[index].rgb
            * sphere_illuminance(cos_theta, sin_sigma_squared)
            * (RECIPROCAL_PI * material.diffuse_color);
    }
}

fn shaded_surface(
    position: vec3<f32>,
    normal: vec3<f32>,
    geometry_roughness: f32,
    finish: SurfaceFinish,
    pixel: vec2<f32>,
) -> vec3<f32> {
    let view_direction = normalize(frame.camera_position.xyz - position);
    let material = physical_material(finish.color, finish.roughness, 0.0, geometry_roughness);
    let key_radiance = frame.key_radiance.rgb * key_light_shadow(position, normal, pixel);
    let environment_intensity = frame.environment_intensity.x;
    var reflected = ReflectedLight(vec3(0.0), vec3(0.0), vec3(0.0), vec3(0.0));

    direct_physical(
        dfg_table,
        linear_sampler,
        frame.key_direction.xyz,
        key_radiance,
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
    let environment_radiance = texture_cube_uv(
        environment_atlas,
        linear_sampler,
        environment_reflection(view_direction, normal, material.roughness),
        material.roughness,
    ) * environment_intensity;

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

    add_reaction_lights(position, normal, material, &reflected);

    let total_diffuse = reflected.direct_diffuse + reflected.indirect_diffuse;
    let total_specular = reflected.direct_specular + reflected.indirect_specular;
    let outgoing = total_diffuse + total_specular + finish.emissive;

    if finish.clearcoat <= 0.0 {
        return outgoing;
    }

    let clearcoat_roughness = min(0.0525 + geometry_roughness, 1.0);
    let key_clearcoat =
        clearcoat_specular(frame.key_direction.xyz, key_radiance, normal, view_direction, clearcoat_roughness);
    let rim_clearcoat = clearcoat_specular(
        frame.rim_direction.xyz,
        frame.rim_radiance.rgb,
        normal,
        view_direction,
        clearcoat_roughness,
    );
    let direct = key_clearcoat + rim_clearcoat;
    let clearcoat_radiance = texture_cube_uv(
        environment_atlas,
        linear_sampler,
        environment_reflection(view_direction, normal, clearcoat_roughness),
        clearcoat_roughness,
    ) * environment_intensity;
    let dfg = dfg_terms(dfg_table, linear_sampler, clearcoat_roughness, saturate(dot(normal, view_direction)));
    let indirect = clearcoat_radiance * (vec3(0.04) * dfg.x + dfg.y);
    let clearcoat_fresnel = f_schlick(vec3(0.04), 1.0, saturate(dot(normal, view_direction)));

    return outgoing * (1.0 - finish.clearcoat * clearcoat_fresnel) + (direct + indirect) * finish.clearcoat;
}

fn lit_color(radiance: vec3<f32>, position: vec3<f32>) -> vec4<f32> {
    let fog_factor = fog_factor_of(position);

    if DISPLAY_REFERRED {
        return vec4(mix(srgb_transfer(aces_filmic(radiance, frame.exposure.x)), frame.fog_color.rgb, fog_factor), 1.0);
    }

    return vec4(mix(radiance, frame.fog_color.rgb, fog_factor), 1.0);
}
