fn backtrace(place: vec3<f32>, step_seconds: f32) -> vec3<f32> {
    let start = fetch_voxel(velocity, vec3<i32>(floor(place)));
    let middle = place - 0.5 * step_seconds * start.xyz;
    let halfway = sample_grid(velocity, middle);

    return place - step_seconds * halfway.xyz;
}
