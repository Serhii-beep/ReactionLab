struct BlurSettings {
    weights: array<vec4<f32>, 5>,
    pole_axis: vec4<f32>,
    sample_count_latitudinal_angle_mip: vec4<f32>,
}

struct GgxSettings {
    roughness_mip: vec4<f32>,
}

struct PlaneFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) output_direction: vec3<f32>,
}

@group(0) @binding(0) var source_atlas: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(1) @binding(0) var<uniform> blur: BlurSettings;
@group(1) @binding(1) var<uniform> ggx: GgxSettings;

const GGX_SAMPLES: u32 = 256u;
const MAX_BLUR_SAMPLES: i32 = 20;

fn face_direction(uv: vec2<f32>, face: f32) -> vec3<f32> {
    let centered = 2.0 * uv - 1.0;
    var direction = vec3(centered, 1.0);

    if face == 0.0 {
        direction = direction.zyx;
    } else if face == 1.0 {
        direction = direction.xzy;
        direction = vec3(-direction.x, direction.y, -direction.z);
    } else if face == 2.0 {
        direction.x = -direction.x;
    } else if face == 3.0 {
        direction = direction.zyx;
        direction = vec3(-direction.x, direction.y, -direction.z);
    } else if face == 4.0 {
        direction = direction.xzy;
        direction = vec3(-direction.x, -direction.y, direction.z);
    } else if face == 5.0 {
        direction.z = -direction.z;
    }

    return direction;
}

@vertex
fn vertex_main(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) face: f32) -> PlaneFragment {
    return PlaneFragment(vec4(position, 1.0), face_direction(uv, face));
}

fn blur_weight(index: i32) -> f32 {
    return blur.weights[index / 4][index % 4];
}

fn rotated_sample(theta: f32, axis: vec3<f32>, direction: vec3<f32>, mip: f32) -> vec3<f32> {
    let cos_theta = cos(theta);
    let sample_direction = direction * cos_theta
        + cross(axis, direction) * sin(theta)
        + axis * dot(axis, direction) * (1.0 - cos_theta);

    return bilinear_cube_uv(source_atlas, linear_sampler, sample_direction, mip);
}

@fragment
fn blur_main(fragment: PlaneFragment) -> @location(0) vec4<f32> {
    let settings = blur.sample_count_latitudinal_angle_mip;
    let direction = fragment.output_direction;
    let sample_count = i32(settings.x);
    var axis = select(cross(blur.pole_axis.xyz, direction), blur.pole_axis.xyz, settings.y > 0.5);

    if all(axis == vec3(0.0)) {
        axis = vec3(direction.z, 0.0, -direction.x);
    }

    axis = normalize(axis);

    var color = blur_weight(0) * rotated_sample(0.0, axis, direction, settings.w);

    for (var index = 1; index < MAX_BLUR_SAMPLES; index++) {
        if index >= sample_count {
            break;
        }

        let theta = settings.z * f32(index);

        color += blur_weight(index) * rotated_sample(-1.0 * theta, axis, direction, settings.w);
        color += blur_weight(index) * rotated_sample(theta, axis, direction, settings.w);
    }

    return vec4(color, 1.0);
}

fn radical_inverse(index: u32) -> f32 {
    var bits = (index << 16u) | (index >> 16u);
    bits = ((bits & 0x55555555u) << 1u) | ((bits & 0xAAAAAAAAu) >> 1u);
    bits = ((bits & 0x33333333u) << 2u) | ((bits & 0xCCCCCCCCu) >> 2u);
    bits = ((bits & 0x0F0F0F0Fu) << 4u) | ((bits & 0xF0F0F0F0u) >> 4u);
    bits = ((bits & 0x00FF00FFu) << 8u) | ((bits & 0xFF00FF00u) >> 8u);

    return f32(bits) * 2.3283064365386963e-10;
}

fn hammersley(index: u32, count: u32) -> vec2<f32> {
    return vec2(f32(index) / f32(count), radical_inverse(index));
}

fn importance_sample_ggx_vndf(random: vec2<f32>, view: vec3<f32>, roughness: f32) -> vec3<f32> {
    let alpha = roughness * roughness;
    let first_tangent = vec3(1.0, 0.0, 0.0);
    let second_tangent = cross(view, first_tangent);
    let radius = sqrt(random.x);
    let phi = 2.0 * 3.14159265359 * random.y;
    let disk_x = radius * cos(phi);
    var disk_y = radius * sin(phi);
    let blend = 0.5 * (1.0 + view.z);
    disk_y = (1.0 - blend) * sqrt(1.0 - disk_x * disk_x) + blend * disk_y;

    let half_vector = disk_x * first_tangent
        + disk_y * second_tangent
        + sqrt(max(0.0, 1.0 - disk_x * disk_x - disk_y * disk_y)) * view;

    return normalize(vec3(alpha * half_vector.x, alpha * half_vector.y, max(0.0, half_vector.z)));
}

@fragment
fn ggx_main(fragment: PlaneFragment) -> @location(0) vec4<f32> {
    let normal = normalize(fragment.output_direction);
    let roughness = ggx.roughness_mip.x;
    let mip = ggx.roughness_mip.y;

    if roughness < 0.001 {
        return vec4(bilinear_cube_uv(source_atlas, linear_sampler, normal, mip), 1.0);
    }

    let up = select(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), abs(normal.z) < 0.999);
    let tangent = normalize(cross(up, normal));
    let bitangent = cross(normal, tangent);
    var prefiltered = vec3(0.0);
    var total_weight = 0.0;

    for (var index = 0u; index < GGX_SAMPLES; index++) {
        let random = hammersley(index, GGX_SAMPLES);
        let tangent_half = importance_sample_ggx_vndf(random, vec3(0.0, 0.0, 1.0), roughness);
        let half_vector = normalize(tangent * tangent_half.x + bitangent * tangent_half.y + normal * tangent_half.z);
        let light = normalize(2.0 * dot(normal, half_vector) * half_vector - normal);
        let dot_nl = max(dot(normal, light), 0.0);

        if dot_nl > 0.0 {
            prefiltered += bilinear_cube_uv(source_atlas, linear_sampler, light, mip) * dot_nl;
            total_weight += dot_nl;
        }
    }

    if total_weight > 0.0 {
        prefiltered = prefiltered / total_weight;
    }

    return vec4(prefiltered, 1.0);
}
