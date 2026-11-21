const PI: f32 = 3.141592653589793;
const RECIPROCAL_PI: f32 = 0.3183098861837907;
const EPSILON: f32 = 1e-6;

struct PhysicalMaterial {
    diffuse_color: vec3<f32>,
    diffuse_contribution: vec3<f32>,
    specular_color: vec3<f32>,
    specular_color_blended: vec3<f32>,
    roughness: f32,
    metalness: f32,
    specular_f90: f32,
}

struct ReflectedLight {
    direct_diffuse: vec3<f32>,
    direct_specular: vec3<f32>,
    indirect_diffuse: vec3<f32>,
    indirect_specular: vec3<f32>,
}

fn physical_material(color: vec3<f32>, roughness: f32, metalness: f32, geometry_roughness: f32) -> PhysicalMaterial {
    let specular_color = vec3(0.04);

    return PhysicalMaterial(
        color,
        color * (1.0 - metalness),
        specular_color,
        mix(specular_color, color, metalness),
        min(max(roughness, 0.0525) + geometry_roughness, 1.0),
        metalness,
        1.0,
    );
}

fn f_schlick(f0: vec3<f32>, f90: f32, dot_vh: f32) -> vec3<f32> {
    let fresnel = exp2((-5.55473 * dot_vh - 6.98316) * dot_vh);

    return f0 * (1.0 - fresnel) + (f90 * fresnel);
}

fn v_ggx_smith_correlated(alpha: f32, dot_nl: f32, dot_nv: f32) -> f32 {
    let alpha_squared = alpha * alpha;
    let view_term = dot_nl * sqrt(alpha_squared + (1.0 - alpha_squared) * (dot_nv * dot_nv));
    let light_term = dot_nv * sqrt(alpha_squared + (1.0 - alpha_squared) * (dot_nl * dot_nl));

    return 0.5 / max(view_term + light_term, EPSILON);
}

fn d_ggx(alpha: f32, dot_nh: f32) -> f32 {
    let alpha_squared = alpha * alpha;
    let denominator = dot_nh * dot_nh * (alpha_squared - 1.0) + 1.0;

    return RECIPROCAL_PI * alpha_squared / (denominator * denominator);
}

fn brdf_ggx(
    light_direction: vec3<f32>,
    view_direction: vec3<f32>,
    normal: vec3<f32>,
    material: PhysicalMaterial,
) -> vec3<f32> {
    let alpha = material.roughness * material.roughness;
    let half_direction = normalize(light_direction + view_direction);
    let dot_nl = saturate(dot(normal, light_direction));
    let dot_nv = saturate(dot(normal, view_direction));
    let dot_nh = saturate(dot(normal, half_direction));
    let dot_vh = saturate(dot(view_direction, half_direction));
    let fresnel = f_schlick(material.specular_color_blended, material.specular_f90, dot_vh);

    return fresnel * (v_ggx_smith_correlated(alpha, dot_nl, dot_nv) * d_ggx(alpha, dot_nh));
}

fn dfg_terms(dfg_table: texture_2d<f32>, dfg_sampler: sampler, roughness: f32, cosine: f32) -> vec2<f32> {
    return textureSampleLevel(dfg_table, dfg_sampler, vec2(roughness, cosine), 0.0).rg;
}

fn brdf_ggx_multiscatter(
    dfg_table: texture_2d<f32>,
    dfg_sampler: sampler,
    light_direction: vec3<f32>,
    view_direction: vec3<f32>,
    normal: vec3<f32>,
    material: PhysicalMaterial,
) -> vec3<f32> {
    let single_scatter = brdf_ggx(light_direction, view_direction, normal, material);
    let dot_nl = saturate(dot(normal, light_direction));
    let dot_nv = saturate(dot(normal, view_direction));
    let dfg_view = dfg_terms(dfg_table, dfg_sampler, material.roughness, dot_nv);
    let dfg_light = dfg_terms(dfg_table, dfg_sampler, material.roughness, dot_nl);
    let scattered_view = material.specular_color_blended * dfg_view.x + material.specular_f90 * dfg_view.y;
    let scattered_light = material.specular_color_blended * dfg_light.x + material.specular_f90 * dfg_light.y;
    let missed_view = 1.0 - (dfg_view.x + dfg_view.y);
    let missed_light = 1.0 - (dfg_light.x + dfg_light.y);
    let average_fresnel = material.specular_color_blended + (1.0 - material.specular_color_blended) * 0.047619;
    let multiple_fresnel = scattered_view * scattered_light * average_fresnel
        / (1.0 - missed_view * missed_light * average_fresnel + EPSILON);

    return single_scatter + multiple_fresnel * (missed_view * missed_light);
}

fn direct_physical(
    dfg_table: texture_2d<f32>,
    dfg_sampler: sampler,
    light_direction: vec3<f32>,
    light_color: vec3<f32>,
    normal: vec3<f32>,
    view_direction: vec3<f32>,
    material: PhysicalMaterial,
    reflected: ptr<function, ReflectedLight>,
) {
    let irradiance = saturate(dot(normal, light_direction)) * light_color;

    (*reflected).direct_specular += irradiance
        * brdf_ggx_multiscatter(dfg_table, dfg_sampler, light_direction, view_direction, normal, material);
    (*reflected).direct_diffuse += irradiance * (RECIPROCAL_PI * material.diffuse_contribution);
}

fn indirect_diffuse_physical(
    irradiance: vec3<f32>,
    material: PhysicalMaterial,
    reflected: ptr<function, ReflectedLight>,
) {
    (*reflected).indirect_diffuse += irradiance * (RECIPROCAL_PI * material.diffuse_contribution);
}

fn multiscattering(
    dfg_table: texture_2d<f32>,
    dfg_sampler: sampler,
    normal: vec3<f32>,
    view_direction: vec3<f32>,
    specular_color: vec3<f32>,
    specular_f90: f32,
    roughness: f32,
) -> array<vec3<f32>, 2> {
    let dfg = dfg_terms(dfg_table, dfg_sampler, roughness, saturate(dot(normal, view_direction)));
    let scattered = specular_color * dfg.x + specular_f90 * dfg.y;
    let missed = 1.0 - (dfg.x + dfg.y);
    let average_fresnel = specular_color + (1.0 - specular_color) * 0.047619;
    let multiple = scattered * average_fresnel / (1.0 - missed * average_fresnel);

    return array(scattered, multiple * missed);
}

fn indirect_specular_physical(
    dfg_table: texture_2d<f32>,
    dfg_sampler: sampler,
    radiance: vec3<f32>,
    irradiance: vec3<f32>,
    normal: vec3<f32>,
    view_direction: vec3<f32>,
    material: PhysicalMaterial,
    reflected: ptr<function, ReflectedLight>,
) {
    let dielectric = multiscattering(
        dfg_table,
        dfg_sampler,
        normal,
        view_direction,
        material.specular_color,
        material.specular_f90,
        material.roughness,
    );
    let metallic = multiscattering(
        dfg_table,
        dfg_sampler,
        normal,
        view_direction,
        material.diffuse_color,
        material.specular_f90,
        material.roughness,
    );
    let single_scattering = mix(dielectric[0], metallic[0], material.metalness);
    let multiple_scattering = mix(dielectric[1], metallic[1], material.metalness);
    let total_dielectric = dielectric[0] + dielectric[1];
    let diffuse = material.diffuse_contribution * (1.0 - total_dielectric);
    let cosine_weighted_irradiance = irradiance * RECIPROCAL_PI;

    (*reflected).indirect_specular += radiance * single_scattering + multiple_scattering * cosine_weighted_irradiance;
    (*reflected).indirect_diffuse += diffuse * cosine_weighted_irradiance;
}
