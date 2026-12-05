struct GlyphInstance {
    @location(0) origin_layer: vec4<f32>,
    @location(1) right_edge: vec4<f32>,
    @location(2) up: vec4<f32>,
    @location(3) bounds: vec4<f32>,
    @location(4) color: vec4<f32>,
}

struct GlyphFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) glyph_uv: vec2<f32>,
    @location(1) world_position: vec3<f32>,
    @location(2) @interpolate(flat) dimensions: vec2<f32>,
    @location(3) @interpolate(flat) layer_edge: vec2<f32>,
    @location(4) @interpolate(flat) color: vec3<f32>,
}

@group(1) @binding(0) var glyph_fields: texture_2d_array<f32>;
@group(1) @binding(1) var glyph_sampler: sampler;

const SDF_EXPONENT: f32 = 9.0;

fn glyph_distance(glyph_uv: vec2<f32>, layer: i32, dimensions: vec2<f32>) -> f32 {
    let field_value = textureSampleLevel(glyph_fields, glyph_sampler, glyph_uv, layer, 0.0).r;
    let encoded = select(field_value, 1.0 - field_value, field_value > 0.5);
    let distance = (1.0 - pow(2.0 * encoded, 1.0 / SDF_EXPONENT)) * max(dimensions.x, dimensions.y);

    return select(distance, -distance, field_value > 0.5);
}

fn edge_alpha(distance: f32, edge: f32, antialiasing: f32) -> f32 {
    let falloff = saturate((distance - (edge + antialiasing)) / (-2.0 * antialiasing));

    return falloff * falloff * (3.0 - 2.0 * falloff);
}

@vertex
fn vertex_main(@builtin(vertex_index) corner_index: u32, glyph: GlyphInstance) -> GlyphFragment {
    let corner = vec2(f32(corner_index & 1u), f32(corner_index >> 1u));
    let bounds = glyph.bounds;
    let edge = glyph.right_edge.w;
    let glyph_uv = (mix(bounds.xy - edge, bounds.zw + edge, corner) - bounds.xy) / (bounds.zw - bounds.xy);
    let local = mix(bounds.xy, bounds.zw, glyph_uv);
    let world_position = glyph.origin_layer.xyz + glyph.right_edge.xyz * local.x + glyph.up.xyz * local.y;

    return GlyphFragment(
        frame.view_projection * vec4(world_position, 1.0),
        glyph_uv,
        world_position,
        bounds.zw - bounds.xy,
        vec2(glyph.origin_layer.w, edge),
        glyph.color.rgb,
    );
}

@fragment
fn fragment_main(fragment: GlyphFragment) -> @location(0) vec4<f32> {
    let antialiasing = length(fwidth(fragment.glyph_uv * fragment.dimensions)) * 0.5;
    let margin = 0.5 / f32(textureDimensions(glyph_fields).x);
    let clamped = clamp(fragment.glyph_uv, vec2(margin), vec2(1.0 - margin));
    var distance = glyph_distance(clamped, i32(fragment.layer_edge.x + 0.5), fragment.dimensions);

    if any(clamped != fragment.glyph_uv) {
        distance += length((fragment.glyph_uv - clamped) * fragment.dimensions);
    }

    let alpha = edge_alpha(distance, fragment.layer_edge.y, antialiasing);

    if alpha == 0.0 {
        discard;
    }

    let fog_factor = fog_factor_of(fragment.world_position);

    if DISPLAY_REFERRED {
        let display = srgb_transfer(aces_filmic(fragment.color, frame.exposure.x));

        return vec4(mix(display, frame.fog_color.rgb, fog_factor), alpha);
    }

    return vec4(mix(fragment.color, frame.fog_color.rgb, fog_factor), alpha);
}
