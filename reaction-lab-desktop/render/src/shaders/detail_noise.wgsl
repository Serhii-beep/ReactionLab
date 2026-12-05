@group(0) @binding(0) var noise_out: texture_storage_3d<rgba8unorm, write>;

const NOISE_SIZE: f32 = 64.0;

fn wrapped_cell(cell: vec3<f32>, cells: f32) -> vec3<u32> {
    return vec3<u32>(cell - cells * floor(cell / cells));
}

fn hash_of(cell: vec3<f32>, cells: f32, seed: u32) -> f32 {
    let wrapped = wrapped_cell(cell, cells);
    var hash = (wrapped.x * 374761393u) ^ (wrapped.y * 668265263u) ^ (wrapped.z * 2147483647u) ^ (seed * 1274126177u);

    hash = (hash ^ (hash >> 13u)) * 1103515245u;
    hash ^= hash >> 16u;

    return f32(hash) / 4294967296.0;
}

fn worley(place: vec3<f32>, cells: f32, seed: u32) -> f32 {
    let scaled = place * cells;
    let base = floor(scaled);
    var nearest = 9.0;

    for (var neighbor = 0; neighbor < 27; neighbor++) {
        let cell = base + vec3(f32(neighbor % 3), f32((neighbor / 3) % 3), f32(neighbor / 9)) - 1.0;
        let feature = cell + vec3(hash_of(cell, cells, seed), hash_of(cell, cells, seed + 1u), hash_of(cell, cells, seed + 2u));

        nearest = min(nearest, distance(feature, scaled));
    }

    return max(0.0, 1.0 - nearest);
}

fn gradient_at(corner: vec3<f32>, offset: vec3<f32>, cells: f32, seed: u32) -> f32 {
    let turn = 6.2831853 * hash_of(corner, cells, seed);
    let height = 2.0 * hash_of(corner, cells, seed + 7u) - 1.0;
    let ring = sqrt(1.0 - height * height);

    return dot(vec3(ring * cos(turn), ring * sin(turn), height), offset);
}

fn perlin(place: vec3<f32>, cells: f32, seed: u32) -> f32 {
    let scaled = place * cells;
    let base = floor(scaled);
    let fraction = scaled - base;
    let fade = fraction * fraction * fraction * (fraction * (fraction * 6.0 - 15.0) + 10.0);
    var corners: array<f32, 8>;

    for (var corner = 0; corner < 8; corner++) {
        let offset = vec3(f32(corner & 1), f32((corner >> 1u) & 1), f32(corner >> 2u));

        corners[corner] = gradient_at(base + offset, fraction - offset, cells, seed);
    }

    return 1.4 * mix(
        mix(mix(corners[0], corners[1], fade.x), mix(corners[2], corners[3], fade.x), fade.y),
        mix(mix(corners[4], corners[5], fade.x), mix(corners[6], corners[7], fade.x), fade.y),
        fade.z,
    );
}

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let place = (vec3<f32>(invocation) + 0.5) / NOISE_SIZE;
    let fbm = 0.5 * perlin(place, 4.0, 11u) + 0.25 * perlin(place, 8.0, 12u) + 0.125 * perlin(place, 16.0, 13u)
        + 0.0625 * perlin(place, 32.0, 14u);
    let cellular = 0.625 * worley(place, 4.0, 21u) + 0.25 * worley(place, 8.0, 22u) + 0.125 * worley(place, 16.0, 23u);
    let detail = 0.625 * worley(place, 8.0, 31u) + 0.25 * worley(place, 16.0, 32u) + 0.125 * worley(place, 32.0, 33u);
    let fine = 0.625 * worley(place, 16.0, 41u) + 0.375 * worley(place, 32.0, 42u);
    let texel = vec4((fbm * 0.5 + 0.5) * 0.55 + cellular * 0.65 - 0.12, detail, fine, fbm * 0.5 + 0.5);

    textureStore(noise_out, vec3<i32>(invocation), clamp(texel, vec4(0.0), vec4(1.0)));
}
