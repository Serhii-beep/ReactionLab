struct ReduceSides {
    sides: vec4<u32>,
}

@group(0) @binding(0) var<uniform> reduce: ReduceSides;
@group(0) @binding(1) var<storage, read> source_cells: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> destination_cells: array<vec4<f32>>;

const MAX_SPAN: u32 = 4u;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let source_side = reduce.sides.x;
    let destination_side = reduce.sides.y;

    if any(invocation >= vec3(destination_side)) {
        return;
    }

    let span = source_side / destination_side;
    var total = vec4(0.0);

    for (var layer = 0u; layer < MAX_SPAN; layer++) {
        for (var row = 0u; row < MAX_SPAN; row++) {
            for (var column = 0u; column < MAX_SPAN; column++) {
                if max(max(column, row), layer) < span {
                    let source = invocation * span + vec3(column, row, layer);

                    total += source_cells[(source.z * source_side + source.y) * source_side + source.x];
                }
            }
        }
    }

    destination_cells[(invocation.z * destination_side + invocation.y) * destination_side + invocation.x] = total;
}
