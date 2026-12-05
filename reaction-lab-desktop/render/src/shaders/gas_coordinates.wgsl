@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var coordinates: texture_3d<f32>;
@group(0) @binding(4) var coordinates_out: texture_storage_3d<rgba16float, write>;

override SECOND_FIELD: bool = false;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let place = vec3<f32>(voxel) + 0.5;
    var reset = settings.flow.x;

    if SECOND_FIELD {
        reset = settings.flow.y;
    }

    if reset > 0.5 {
        textureStore(coordinates_out, voxel, vec4(0.0, 0.0, 0.0, 1.0));

        return;
    }

    let back = backtrace(place, settings.grid.y);
    let displaced = sample_grid(coordinates, back);

    textureStore(coordinates_out, voxel, vec4(displaced.xyz + (back - place) * settings.grid.z, 1.0));
}
