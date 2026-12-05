struct DepthOfFieldSettings {
    inverse_projection: mat4x4<f32>,
    sizes: vec4<f32>,
    texel: vec4<f32>,
    focus: vec4<f32>,
    kernel64: array<vec4<f32>, 32>,
    kernel16: array<vec4<f32>, 8>,
}

struct DepthOfFieldPass {
    target_size_kernel: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: DepthOfFieldSettings;
@group(0) @binding(1) var input_buffer: texture_2d<f32>;
@group(0) @binding(2) var coc_buffer: texture_2d<f32>;
@group(0) @binding(3) var near_color_buffer: texture_2d<f32>;
@group(0) @binding(4) var far_color_buffer: texture_2d<f32>;
@group(0) @binding(5) var far_coc_buffer: texture_2d<f32>;
@group(0) @binding(6) var linear_sampler: sampler;
@group(0) @binding(7) var depth_buffer: texture_2d<f32>;
@group(0) @binding(8) var<uniform> pass_settings: DepthOfFieldPass;

override FOREGROUND: bool = false;
override FILL: bool = false;

fn pass_uv(position: vec4<f32>) -> vec2<f32> {
    let size = pass_settings.target_size_kernel.xy;

    return webgl_fragment(position, size) / size;
}

fn sampled(texture: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(texture, linear_sampler, flipped(uv), 0.0);
}

@fragment
fn coc_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pass_uv(position);
    let depth = textureLoad(depth_buffer, vec2<i32>(position.xy), 0).r;
    let view = settings.inverse_projection * vec4(uv * 2.0 - 1.0, depth, 1.0);
    let distance = length(view.xyz / view.w);
    let signed_distance = distance - settings.focus.x;
    let magnitude = smoothstep(0.0, settings.focus.y, abs(signed_distance));

    return vec4(magnitude * vec2(step(signed_distance, 0.0), step(0.0, signed_distance)), 0.0, 1.0);
}

@fragment
fn kawase_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pass_uv(position);
    let offset = settings.texel.xy * vec2(pass_settings.target_size_kernel.z) + settings.texel.zw;
    var sum = sampled(input_buffer, vec2(uv.x - offset.x, uv.y + offset.y));

    sum += sampled(input_buffer, vec2(uv.x + offset.x, uv.y + offset.y));
    sum += sampled(input_buffer, vec2(uv.x + offset.x, uv.y - offset.y));
    sum += sampled(input_buffer, vec2(uv.x - offset.x, uv.y - offset.y));

    return sum * 0.25;
}

@fragment
fn copy_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return sampled(input_buffer, pass_uv(position));
}

@fragment
fn mask_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pass_uv(position);
    let mask = clamp(sampled(coc_buffer, uv).g * settings.focus.z, 0.0, 1.0);
    let texel = sampled(input_buffer, uv);

    return vec4(mask * texel.rgb, texel.a);
}

@fragment
fn bokeh_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pass_uv(position);
    let scale = settings.focus.z;
    var coc: f32;
    var spread: f32;

    if FOREGROUND {
        let near_far = sampled(coc_buffer, uv).rg * scale;

        coc = near_far.x;
        spread = max(near_far.x, near_far.y);
    } else {
        coc = sampled(coc_buffer, uv).g * scale;
        spread = coc;
    }

    if coc == 0.0 {
        return sampled(input_buffer, uv);
    }

    let step_size = settings.texel.xy * spread;

    if FILL {
        var largest = sampled(input_buffer, uv);

        for (var index = 0; index < 8; index++) {
            let kernel = settings.kernel16[index];

            largest = max(sampled(input_buffer, step_size * kernel.xy + uv), largest);
            largest = max(sampled(input_buffer, step_size * kernel.zw + uv), largest);
        }

        return largest;
    }

    var sum = vec4(0.0);

    for (var index = 0; index < 32; index++) {
        let kernel = settings.kernel64[index];

        sum += sampled(input_buffer, step_size * kernel.xy + uv);
        sum += sampled(input_buffer, step_size * kernel.zw + uv);
    }

    return sum / 64.0;
}

@fragment
fn composite_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pass_uv(position);
    let input_color = sampled(input_buffer, uv);
    let near_color = sampled(near_color_buffer, uv);
    var far_color = sampled(far_color_buffer, uv);
    let coc_near_far = min(vec2(sampled(coc_buffer, uv).r, sampled(far_coc_buffer, uv).g) * settings.focus.z, vec2(1.0));

    far_color.a *= coc_near_far.y;

    let result = input_color * (1.0 - coc_near_far.y) + far_color;

    return mix(result, near_color, coc_near_far.x);
}
