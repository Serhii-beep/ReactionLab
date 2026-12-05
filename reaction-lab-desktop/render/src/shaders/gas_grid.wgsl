fn fetch_voxel(field: texture_3d<f32>, voxel: vec3<i32>) -> vec4<f32> {
    let last = i32(settings.grid.x) - 1;

    return textureLoad(field, clamp(voxel, vec3(0), vec3(last)), 0);
}

fn sample_grid(field: texture_3d<f32>, place: vec3<f32>) -> vec4<f32> {
    let side = settings.grid.x;

    return textureSampleLevel(field, field_sampler, clamp(place, vec3(0.5), vec3(side - 0.5)) / side, 0.0);
}

fn distance_to_walls(place: vec3<f32>) -> f32 {
    let side = settings.grid.x;

    return min(side - place.y, 0.5 * side - length(place.xz - 0.5 * side));
}
