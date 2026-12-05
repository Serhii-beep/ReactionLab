fn pressure_at(voxel: vec3<i32>, center: f32) -> f32 {
    let last = i32(settings.grid.x) - 1;

    if voxel.y < 0 {
        return center;
    }

    if any(voxel < vec3(0)) || any(voxel > vec3(last)) {
        return 0.0;
    }

    return textureLoad(pressure, voxel, 0).r;
}
