@group(1) @binding(0) var<uniform> streak_size: vec4<f32>;
@group(1) @binding(1) var<storage, read> states: array<SparkState>;
@group(1) @binding(2) var<storage, read> launches: array<SparkLaunch>;
@group(1) @binding(3) var incandescence_table: texture_2d<f32>;

struct StreakFragment {
    @builtin(position) clip: vec4<f32>,
    @location(0) radiance: vec3<f32>,
    @location(1) across: f32,
    @location(2) along: f32,
}

const NEAREST_CLIP_W: f32 = 0.05;
const FADE_IN_SECONDS: f32 = 0.03;
const FADE_OUT_LIFE_SHARE: f32 = 0.75;
const BLUR_SPREAD_SHARE: f32 = 0.55;
const SHUTTER_SECONDS: f32 = 1.0 / 45.0;
const SPARK_BRIGHTNESS: f32 = 2.2;
const TAIL_SHARE: f32 = 0.25;
const HEAD_START: f32 = 0.6;

@vertex
fn vertex_main(@builtin(vertex_index) vertex: u32, @builtin(instance_index) spark: u32) -> StreakFragment {
    var corners = array(vec2(-0.5, 0.0), vec2(0.5, 0.0), vec2(0.5, 1.0), vec2(-0.5, 0.0), vec2(0.5, 1.0), vec2(-0.5, 1.0));
    let corner = corners[vertex];
    let place = states[spark].place;
    let motion = states[spark].motion;
    let clip_head = frame.view_projection * vec4(place.xyz, 1.0);
    let clip_tail = frame.view_projection * vec4(place.xyz - motion.xyz * SHUTTER_SECONDS, 1.0);
    var fragment: StreakFragment;

    fragment.radiance = vec3(0.0);
    fragment.across = 0.0;
    fragment.along = 0.0;

    if place.w < 0.0 || motion.w <= INCANDESCENCE_LOWEST_KELVIN || min(clip_head.w, clip_tail.w) < NEAREST_CLIP_W {
        fragment.clip = vec4(0.0, 0.0, 2.0, 1.0);

        return fragment;
    }

    let traits = launches[spark].traits;
    let resolution = streak_size.xy;
    let head = clip_head.xy / clip_head.w * 0.5 * resolution;
    let tail = clip_tail.xy / clip_tail.w * 0.5 * resolution;
    let streak = length(head - tail);
    var along = vec2(0.0, 1.0);

    if streak > 1e-3 {
        along = (head - tail) / streak;
    }

    let across = vec2(-along.y, along.x);
    let width = traits.w * streak_size.z;
    let screen = mix(tail - along * width * 0.5, head + along * width * 0.5, corner.y) + across * corner.x * width;
    let clip_w = mix(clip_tail.w, clip_head.w, corner.y);
    let life = traits.z * LIFE_PER_COOLING;
    let fade = smoothstep(0.0, FADE_IN_SECONDS, place.w) * (1.0 - smoothstep(FADE_OUT_LIFE_SHARE * life, life, place.w));
    let spread = mix(1.0, width / (streak + width), BLUR_SPREAD_SHARE);

    fragment.clip = vec4(screen / (0.5 * resolution) * clip_w, mix(clip_tail.z, clip_head.z, corner.y), clip_w);
    fragment.radiance = incandescence(motion.w) * SPARK_BRIGHTNESS * fade * spread;
    fragment.across = corner.x * 2.0;
    fragment.along = corner.y;

    return fragment;
}

@fragment
fn fragment_main(fragment: StreakFragment) -> @location(0) vec4<f32> {
    let core = 1.0 - fragment.across * fragment.across;
    let radiance = fragment.radiance * core * core * mix(TAIL_SHARE, 1.0, smoothstep(0.0, HEAD_START, fragment.along));

    if DISPLAY_REFERRED {
        return vec4(srgb_transfer(aces_filmic(radiance, frame.exposure.x)), 1.0);
    }

    return vec4(radiance, 1.0);
}
