fn webgl_fragment(position: vec4<f32>, resolution: vec2<f32>) -> vec2<f32> {
    return vec2(position.x, resolution.y - position.y);
}

fn flipped(coordinate: vec2<f32>) -> vec2<f32> {
    return vec2(coordinate.x, 1.0 - coordinate.y);
}

fn load_texel(texture: texture_2d<f32>, texel: vec2<i32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(texture));

    if any(texel < vec2(0)) || any(texel >= size) {
        return vec4(0.0);
    }

    return textureLoad(texture, vec2(texel.x, size.y - 1 - texel.y), 0);
}
