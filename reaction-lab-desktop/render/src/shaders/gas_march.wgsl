struct GasVolumeSettings {
    projection_inverse: mat4x4<f32>,
    camera_world: mat4x4<f32>,
    grid: vec4<f32>,
    origin: vec4<f32>,
    mist: vec4<f32>,
    light: vec4<f32>,
    camera: vec4<f32>,
    key_light: vec4<f32>,
    sky_light: vec4<f32>,
    flame_light: vec4<f32>,
    particle_albedo: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: GasVolumeSettings;
@group(0) @binding(1) var field_sampler: sampler;
@group(0) @binding(2) var noise_sampler: sampler;
@group(0) @binding(3) var scalars: texture_3d<f32>;
@group(0) @binding(4) var lighting: texture_3d<f32>;
@group(0) @binding(5) var coordinates_a: texture_3d<f32>;
@group(0) @binding(6) var coordinates_b: texture_3d<f32>;
@group(0) @binding(7) var noise: texture_3d<f32>;
@group(0) @binding(8) var depth: texture_2d<f32>;
@group(0) @binding(9) var incandescence_table: texture_2d<f32>;

const MAX_STEPS: i32 = 320;
const STEP_VOXELS: f32 = 1.5;
const EMPTY_STRIDE: f32 = 2.0;
const GAS_FLOOR: f32 = 0.001;
const SCATTER_ASYMMETRY: f32 = 0.35;
const FRONT_SHARPNESS: f32 = 0.28;
const FRONT_FULL_FLAME: f32 = 0.05;
const FLAME_BODY: f32 = 0.12;
const FLAME_GLOW_SHARE: f32 = 0.15;
const MIST_ONSET: f32 = 0.02;
const MIST_FULL: f32 = 0.2;
const MIST_EROSION: f32 = 0.4;
const COARSE_NOISE_SCALE: f32 = 0.3;
const FINE_NOISE_SCALE: f32 = 0.9;
const FINE_NOISE_OFFSET: f32 = 0.37;
const FIELD_B_OFFSET: vec3<f32> = vec3(0.53, 0.29, 0.71);

fn box_span(origin: vec3<f32>, direction: vec3<f32>) -> vec2<f32> {
    let inverse = 1.0 / direction;
    let low = (settings.origin.xyz - origin) * inverse;
    let high = (settings.origin.xyz + vec3(settings.grid.x * settings.grid.z) - origin) * inverse;
    let near = min(low, high);
    let far = max(low, high);

    return vec2(max(max(near.x, near.y), near.z), min(min(far.x, far.y), far.z));
}

fn depth_at(texel: vec2<i32>, size: vec2<i32>) -> f32 {
    return textureLoad(depth, vec2(texel.x, size.y - 1 - texel.y), 0).r;
}

fn scene_distance(uv: vec2<f32>, view_direction: vec3<f32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth));
    let last = size - 1;
    let corner = clamp(vec2<i32>(uv * vec2<f32>(size) - 0.5), vec2(0), last);
    let nearest_depth = min(
        min(depth_at(corner, size), depth_at(min(corner + vec2(1, 0), last), size)),
        min(depth_at(min(corner + vec2(0, 1), last), size), depth_at(min(corner + vec2(1), last), size)),
    );
    let near = settings.camera.x;
    let far = settings.camera.y;

    if nearest_depth >= 1.0 {
        return 1e9;
    }

    return (near * far) / ((far - near) * nearest_depth - far) / view_direction.z;
}

fn scatter_phase(cosine: f32) -> f32 {
    let squared = SCATTER_ASYMMETRY * SCATTER_ASYMMETRY;

    return (1.0 - squared) / pow(1.0 + squared - 2.0 * SCATTER_ASYMMETRY * cosine, 1.5);
}

fn wall_fade(voxel: vec3<f32>) -> f32 {
    return smoothstep(1.0, 0.2 * settings.grid.x, distance_to_walls(voxel));
}

fn noise_at(place: vec3<f32>) -> vec4<f32> {
    return textureSampleLevel(noise, noise_sampler, place, 0.0);
}

fn flame_at(carried_a: vec3<f32>, carried_b: vec3<f32>, flame: f32, front_gradient: f32) -> f32 {
    let fine_b = noise_at(carried_b * FINE_NOISE_SCALE + FINE_NOISE_OFFSET);
    let fine_a = noise_at(carried_a * FINE_NOISE_SCALE + FINE_NOISE_OFFSET);
    let fine = mix(fine_b, fine_a, settings.origin.w);
    let tongue = fine.r * 0.6 + fine.b * 0.4;
    let sharpness = FRONT_SHARPNESS * mix(0.3, 2.2, tongue);
    let front = (1.0 - exp(-front_gradient / settings.grid.z * sharpness)) * smoothstep(0.2, 0.7, tongue)
        * smoothstep(0.0, FRONT_FULL_FLAME, flame);

    return front + FLAME_BODY * (1.0 - exp(-flame * mix(0.25, 1.9, tongue)));
}

fn mist_at(carried_a: vec3<f32>, carried_b: vec3<f32>, vapor: f32) -> f32 {
    let coarse_b = noise_at(carried_b * COARSE_NOISE_SCALE);
    let coarse_a = noise_at(carried_a * COARSE_NOISE_SCALE);
    let coarse = mix(coarse_b, coarse_a, settings.origin.w);

    return vapor * smoothstep(MIST_ONSET, MIST_FULL, vapor)
        * mix(1.0 - MIST_EROSION, 1.0 + MIST_EROSION, coarse.g * 0.7 + coarse.r * 0.3);
}

fn shade(voxel: vec3<f32>, scalars_value: vec4<f32>, fade: f32, segment: f32, phase: f32, light: ptr<function, vec4<f32>>) {
    let home = settings.origin.xyz + voxel * settings.grid.z;
    let displaced_a = sample_grid(coordinates_a, voxel);
    let displaced_b = sample_grid(coordinates_b, voxel);
    let carried_a = home + displaced_a.xyz;
    let carried_b = home + displaced_b.xyz + FIELD_B_OFFSET;
    let lighting_value = sample_grid(lighting, voxel);
    let vapor = visible_vapor(scalars_value) * fade;
    let particles = scalars_value.a * fade;
    let scattering = vapor + particles;
    var particle_share = 0.0;
    var glow = 0.0;
    var mist = 0.0;

    if scattering > 0.0 {
        particle_share = particles / scattering;
    }

    if scalars_value.b * fade > GAS_FLOOR {
        glow = fade * flame_at(carried_a, carried_b, scalars_value.b, lighting_value.b);
    }

    if scattering > MIST_ONSET {
        mist = mist_at(carried_a, carried_b, scattering);
    }

    let step_transmittance = exp(-mist * settings.mist.w * segment);
    let albedo = mix(vec3(1.0), settings.particle_albedo.rgb, particle_share);
    let inscatter = (settings.key_light.rgb * lighting_value.r * phase + settings.sky_light.rgb * lighting_value.a) * albedo
        + settings.flame_light.rgb * lighting_value.g * FLAME_GLOW_SHARE;
    let particle_glow = particle_share * incandescence(settings.mist.z + scalars_value.r);
    let emitted = settings.flame_light.rgb * glow * segment + (inscatter + particle_glow) * (1.0 - step_transmittance);

    *light = vec4((*light).rgb + (*light).a * emitted, (*light).a * step_transmittance);
}

@fragment
fn march_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let size = settings.camera.zw;
    let fragment = webgl_fragment(position, size);
    let uv = fragment / size;
    let view = settings.projection_inverse * vec4(uv * 2.0 - 1.0, 1.0, 1.0);
    let view_direction = normalize(view.xyz / view.w);
    let direction = normalize((settings.camera_world * vec4(view_direction, 0.0)).xyz);
    let origin = settings.camera_world[3].xyz;
    let span = box_span(origin, direction);
    let near = max(span.x, 0.0);
    let far = min(span.y, scene_distance(uv, view_direction));
    let step_length = STEP_VOXELS * settings.grid.z;
    let phase = scatter_phase(dot(direction, settings.light.xyz));
    var t = near + step_length * fract(52.9829189 * fract(dot(fragment, vec2(0.06711056, 0.00583715))));
    var light = vec4(0.0, 0.0, 0.0, 1.0);

    for (var index = 0; index < MAX_STEPS; index++) {
        if t >= far || light.a < 0.01 {
            break;
        }

        let segment = min(step_length, far - t);
        let voxel = (origin + direction * (t + 0.5 * segment) - settings.origin.xyz) / settings.grid.z;
        let scalars_value = sample_grid(scalars, voxel);
        let fade = wall_fade(voxel);

        if scalars_value.b * fade > GAS_FLOOR || scattering_of(scalars_value) * fade > MIST_ONSET {
            shade(voxel, scalars_value, fade, segment, phase, &light);
            t += segment;
        } else {
            t += segment * EMPTY_STRIDE;
        }
    }

    return vec4(light.rgb, 1.0 - light.a) * settings.light.w;
}
