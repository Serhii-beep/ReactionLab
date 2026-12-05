@group(0) @binding(2) var scalars: texture_3d<f32>;
@group(0) @binding(3) var incandescence_table: texture_2d<f32>;
@group(0) @binding(4) var<storage, read_write> cells: array<vec4<f32>>;

const CELL_VOXELS: i32 = 4;
const FLAME_BODY: f32 = 0.12;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let cells_per_side = u32(settings.grid.x) / u32(CELL_VOXELS);

    if any(invocation >= vec3(cells_per_side)) {
        return;
    }

    let cell = vec3<i32>(invocation);
    let voxel_size = settings.grid.z;
    var emission = vec3(0.0);
    var absorption = 0.0;

    for (var layer = 0; layer < CELL_VOXELS; layer++) {
        for (var row = 0; row < CELL_VOXELS; row++) {
            for (var column = 0; column < CELL_VOXELS; column++) {
                let scalars_value = fetch_voxel(scalars, cell * CELL_VOXELS + vec3(column, row, layer));
                let glow = incandescence(settings.mist.z + scalars_value.r);

                emission += settings.look.rgb * FLAME_BODY * (1.0 - exp(-scalars_value.b))
                    + scalars_value.a * settings.mist.w * glow;
                absorption += scalars_value.a * settings.mist.w * settings.look.w;
            }
        }
    }

    let index = (invocation.z * cells_per_side + invocation.y) * cells_per_side + invocation.x;

    cells[index] = vec4(emission, absorption) * (voxel_size * voxel_size * voxel_size);
}
