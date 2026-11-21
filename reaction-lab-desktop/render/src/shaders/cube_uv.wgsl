const CUBE_UV_MIN_MIP: f32 = 4.0;
const CUBE_UV_MIN_TILE_SIZE: f32 = 16.0;
const CUBE_UV_MAX_MIP: f32 = 8.0;
const CUBE_UV_TEXEL_WIDTH: f32 = 1.0 / 768.0;
const CUBE_UV_TEXEL_HEIGHT: f32 = 1.0 / 1024.0;

fn cube_uv_face(direction: vec3<f32>) -> f32 {
    let absolute = abs(direction);

    if absolute.x > absolute.z {
        if absolute.x > absolute.y {
            return select(3.0, 0.0, direction.x > 0.0);
        }

        return select(4.0, 1.0, direction.y > 0.0);
    }

    if absolute.z > absolute.y {
        return select(5.0, 2.0, direction.z > 0.0);
    }

    return select(4.0, 1.0, direction.y > 0.0);
}

fn cube_uv_face_coordinates(direction: vec3<f32>, face: f32) -> vec2<f32> {
    var coordinates: vec2<f32>;

    if face == 0.0 {
        coordinates = vec2(direction.z, direction.y) / abs(direction.x);
    } else if face == 1.0 {
        coordinates = vec2(-direction.x, -direction.z) / abs(direction.y);
    } else if face == 2.0 {
        coordinates = vec2(-direction.x, direction.y) / abs(direction.z);
    } else if face == 3.0 {
        coordinates = vec2(-direction.z, direction.y) / abs(direction.x);
    } else if face == 4.0 {
        coordinates = vec2(-direction.x, direction.z) / abs(direction.y);
    } else {
        coordinates = vec2(direction.x, direction.y) / abs(direction.z);
    }

    return 0.5 * (coordinates + 1.0);
}

fn bilinear_cube_uv(atlas: texture_2d<f32>, atlas_sampler: sampler, direction: vec3<f32>, mip_level: f32) -> vec3<f32> {
    var face = cube_uv_face(direction);
    let filter_level = max(CUBE_UV_MIN_MIP - mip_level, 0.0);
    let mip = max(mip_level, CUBE_UV_MIN_MIP);
    let face_size = exp2(mip);
    var pixel = cube_uv_face_coordinates(direction, face) * (face_size - 2.0) + 1.0;

    if face > 2.0 {
        pixel.y += face_size;
        face -= 3.0;
    }

    pixel.x += face * face_size;
    pixel.x += filter_level * 3.0 * CUBE_UV_MIN_TILE_SIZE;
    pixel.y += 4.0 * (exp2(CUBE_UV_MAX_MIP) - face_size);

    let uv = vec2(pixel.x * CUBE_UV_TEXEL_WIDTH, 1.0 - pixel.y * CUBE_UV_TEXEL_HEIGHT);

    return textureSampleLevel(atlas, atlas_sampler, uv, 0.0).rgb;
}

fn roughness_to_mip(roughness: f32) -> f32 {
    if roughness >= 0.8 {
        return (1.0 - roughness) * (-1.0 + 2.0) / (1.0 - 0.8) - 2.0;
    }

    if roughness >= 0.4 {
        return (0.8 - roughness) * (2.0 + 1.0) / (0.8 - 0.4) - 1.0;
    }

    if roughness >= 0.305 {
        return (0.4 - roughness) * (3.0 - 2.0) / (0.4 - 0.305) + 2.0;
    }

    if roughness >= 0.21 {
        return (0.305 - roughness) * (4.0 - 3.0) / (0.305 - 0.21) + 3.0;
    }

    return -2.0 * log2(1.16 * roughness);
}

fn texture_cube_uv(atlas: texture_2d<f32>, atlas_sampler: sampler, direction: vec3<f32>, roughness: f32) -> vec3<f32> {
    let mip = clamp(roughness_to_mip(roughness), -2.0, CUBE_UV_MAX_MIP);
    let mip_fraction = fract(mip);
    let mip_level = floor(mip);
    let nearer = bilinear_cube_uv(atlas, atlas_sampler, direction, mip_level);

    if mip_fraction == 0.0 {
        return nearer;
    }

    let farther = bilinear_cube_uv(atlas, atlas_sampler, direction, mip_level + 1.0);

    return mix(nearer, farther, mip_fraction);
}
