struct SmaaSettings {
    resolution: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: SmaaSettings;
@group(0) @binding(1) var edges: texture_2d<f32>;
@group(0) @binding(2) var area_texture: texture_2d<f32>;
@group(0) @binding(3) var search_texture: texture_2d<f32>;
@group(0) @binding(4) var linear_sampler: sampler;
@group(0) @binding(5) var nearest_sampler: sampler;

const MAX_SEARCH_STEPS = 16;
const MAX_SEARCH_STEPS_DIAGONAL = 8;
const CORNER_ROUNDING = 0.25;
const AREA_MAX_DISTANCE = 16.0;
const AREA_MAX_DISTANCE_DIAGONAL = 20.0;
const AREA_PIXEL_SIZE = 1.0 / vec2(160.0, 560.0);
const AREA_SUBTEXTURE_SIZE = 1.0 / 7.0;
const SEARCH_SIZE = vec2(66.0, 33.0);
const SEARCH_PACKED_SIZE = vec2(64.0, 16.0);

fn texel_size() -> vec2<f32> {
    return 1.0 / settings.resolution.xy;
}

fn edge_at(coordinate: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(edges, linear_sampler, flipped(coordinate), 0.0);
}

fn edge_beside(coordinate: vec2<f32>, offset: vec2<f32>) -> vec4<f32> {
    return edge_at(coordinate + offset * texel_size());
}

fn decode_diagonal_access_2(value: vec2<f32>) -> vec2<f32> {
    var decoded = value;

    decoded.x = decoded.x * abs(5.0 * decoded.x - 5.0 * 0.75);

    return round(decoded);
}

fn decode_diagonal_access_4(value: vec4<f32>) -> vec4<f32> {
    var decoded = value;
    let red_blue = decoded.xz * abs(5.0 * decoded.xz - 5.0 * 0.75);

    decoded = vec4(red_blue.x, decoded.y, red_blue.y, decoded.w);

    return round(decoded);
}

fn search_diagonal_1(start: vec2<f32>, direction: vec2<f32>, end: ptr<function, vec2<f32>>) -> vec2<f32> {
    var coordinate = vec4(start, -1.0, 1.0);
    let advance = vec3(texel_size(), 1.0);

    for (var index = 0; index < MAX_SEARCH_STEPS; index++) {
        if !(coordinate.z < f32(MAX_SEARCH_STEPS_DIAGONAL - 1) && coordinate.w > 0.9) {
            break;
        }

        coordinate = vec4(advance * vec3(direction, 1.0) + coordinate.xyz, coordinate.w);
        *end = edge_at(coordinate.xy).rg;
        coordinate.w = dot(*end, vec2(0.5));
    }

    return coordinate.zw;
}

fn search_diagonal_2(start: vec2<f32>, direction: vec2<f32>, end: ptr<function, vec2<f32>>) -> vec2<f32> {
    var coordinate = vec4(start, -1.0, 1.0);
    let advance = vec3(texel_size(), 1.0);

    coordinate.x += 0.25 * texel_size().x;

    for (var index = 0; index < MAX_SEARCH_STEPS; index++) {
        if !(coordinate.z < f32(MAX_SEARCH_STEPS_DIAGONAL - 1) && coordinate.w > 0.9) {
            break;
        }

        coordinate = vec4(advance * vec3(direction, 1.0) + coordinate.xyz, coordinate.w);
        *end = decode_diagonal_access_2(edge_at(coordinate.xy).rg);
        coordinate.w = dot(*end, vec2(0.5));
    }

    return coordinate.zw;
}

fn area_diagonal(lengths: vec2<f32>, edge: vec2<f32>, offset: f32) -> vec2<f32> {
    var coordinate = vec2(AREA_MAX_DISTANCE_DIAGONAL, AREA_MAX_DISTANCE_DIAGONAL) * edge + lengths;

    coordinate = AREA_PIXEL_SIZE * coordinate + 0.5 * AREA_PIXEL_SIZE;
    coordinate.x += 0.5;
    coordinate.y += AREA_SUBTEXTURE_SIZE * offset;

    return textureSampleLevel(area_texture, linear_sampler, coordinate, 0.0).rg;
}

fn diagonal_weights(coordinate: vec2<f32>, edge: vec2<f32>) -> vec2<f32> {
    var weights = vec2(0.0);
    var distances = vec4(0.0);
    var end = vec2(0.0);

    if edge.r > 0.0 {
        let found = search_diagonal_1(coordinate, vec2(-1.0, 1.0), &end);

        distances = vec4(found.x + f32(end.y > 0.9), distances.y, found.y, distances.w);
    }

    let right = search_diagonal_1(coordinate, vec2(1.0, -1.0), &end);

    distances = vec4(distances.x, right.x, distances.z, right.y);

    if distances.x + distances.y > 2.0 {
        let coordinates = vec4(-distances.x + 0.25, distances.x, distances.y, -distances.y - 0.25)
            * texel_size().xyxy + coordinate.xyxy;
        var crossing = vec4(0.0);

        crossing = vec4(edge_beside(coordinates.xy, vec2(-1.0, 0.0)).rg, crossing.zw);
        crossing = vec4(crossing.xy, edge_beside(coordinates.zw, vec2(1.0, 0.0)).rg);

        let decoded = decode_diagonal_access_4(crossing);

        crossing = vec4(decoded.y, decoded.x, decoded.w, decoded.z);

        var pattern = vec2(2.0) * crossing.xz + crossing.yw;
        let ends = step(vec2(0.9), distances.zw) > vec2(0.0);

        pattern = select(pattern, vec2(0.0), ends);
        weights += area_diagonal(distances.xy, pattern, 0.0);
    }

    let left_down = search_diagonal_2(coordinate, vec2(-1.0, -1.0), &end);

    distances = vec4(left_down.x, distances.y, left_down.y, distances.w);

    if edge_beside(coordinate, vec2(1.0, 0.0)).r > 0.0 {
        let found = search_diagonal_2(coordinate, vec2(1.0), &end);

        distances = vec4(distances.x, found.x + f32(end.y > 0.9), distances.z, found.y);
    } else {
        distances = vec4(distances.x, 0.0, distances.z, 0.0);
    }

    if distances.x + distances.y > 2.0 {
        let coordinates = vec4(-distances.x, -distances.x, distances.y, distances.y) * texel_size().xyxy
            + coordinate.xyxy;
        var crossing = vec4(0.0);

        crossing.x = edge_beside(coordinates.xy, vec2(-1.0, 0.0)).g;
        crossing.y = edge_beside(coordinates.xy, vec2(0.0, -1.0)).r;

        let far_side = edge_beside(coordinates.zw, vec2(1.0, 0.0));

        crossing = vec4(crossing.xy, far_side.g, far_side.r);

        var pattern = vec2(2.0) * crossing.xz + crossing.yw;
        let ends = step(vec2(0.9), distances.zw) > vec2(0.0);

        pattern = select(pattern, vec2(0.0), ends);
        weights += area_diagonal(distances.xy, pattern, 0.0).gr;
    }

    return weights;
}

fn search_length(edge: vec2<f32>, offset: f32) -> f32 {
    var scale = SEARCH_SIZE * vec2(0.5, -1.0);
    var bias = SEARCH_SIZE * vec2(offset, 1.0);

    scale += vec2(-1.0, 1.0);
    bias += vec2(0.5, -0.5);
    scale *= 1.0 / SEARCH_PACKED_SIZE;
    bias *= 1.0 / SEARCH_PACKED_SIZE;

    return textureSampleLevel(search_texture, nearest_sampler, flipped(scale * edge + bias), 0.0).r;
}

fn search_x_left(start: vec2<f32>, end: f32) -> f32 {
    var coordinate = start;
    var edge = vec2(0.0, 1.0);

    for (var index = 0; index < MAX_SEARCH_STEPS; index++) {
        if !(coordinate.x > end && edge.g > 0.8281 && edge.r == 0.0) {
            break;
        }

        edge = edge_at(coordinate).rg;
        coordinate = vec2(-2.0, 0.0) * texel_size() + coordinate;
    }

    let offset = -(255.0 / 127.0) * search_length(edge, 0.0) + 3.25;

    return texel_size().x * offset + coordinate.x;
}

fn search_x_right(start: vec2<f32>, end: f32) -> f32 {
    var coordinate = start;
    var edge = vec2(0.0, 1.0);

    for (var index = 0; index < MAX_SEARCH_STEPS; index++) {
        if !(coordinate.x < end && edge.g > 0.8281 && edge.r == 0.0) {
            break;
        }

        edge = edge_at(coordinate).rg;
        coordinate = vec2(2.0, 0.0) * texel_size() + coordinate;
    }

    let offset = -(255.0 / 127.0) * search_length(edge, 0.5) + 3.25;

    return -texel_size().x * offset + coordinate.x;
}

fn search_y_up(start: vec2<f32>, end: f32) -> f32 {
    var coordinate = start;
    var edge = vec2(1.0, 0.0);

    for (var index = 0; index < MAX_SEARCH_STEPS; index++) {
        if !(coordinate.y > end && edge.r > 0.8281 && edge.g == 0.0) {
            break;
        }

        edge = edge_at(coordinate).rg;
        coordinate = -vec2(0.0, 2.0) * texel_size() + coordinate;
    }

    let offset = -(255.0 / 127.0) * search_length(edge.gr, 0.0) + 3.25;

    return texel_size().y * offset + coordinate.y;
}

fn search_y_down(start: vec2<f32>, end: f32) -> f32 {
    var coordinate = start;
    var edge = vec2(1.0, 0.0);

    for (var index = 0; index < MAX_SEARCH_STEPS; index++) {
        if !(coordinate.y < end && edge.r > 0.8281 && edge.g == 0.0) {
            break;
        }

        edge = edge_at(coordinate).rg;
        coordinate = vec2(0.0, 2.0) * texel_size() + coordinate;
    }

    let offset = -(255.0 / 127.0) * search_length(edge.gr, 0.5) + 3.25;

    return -texel_size().y * offset + coordinate.y;
}

fn area(lengths: vec2<f32>, first: f32, second: f32, offset: f32) -> vec2<f32> {
    var coordinate = vec2(AREA_MAX_DISTANCE) * round(4.0 * vec2(first, second)) + lengths;

    coordinate = AREA_PIXEL_SIZE * coordinate + 0.5 * AREA_PIXEL_SIZE;
    coordinate.y = AREA_SUBTEXTURE_SIZE * offset + coordinate.y;

    return textureSampleLevel(area_texture, linear_sampler, coordinate, 0.0).rg;
}

fn rounding_factors(distances: vec2<f32>) -> vec2<f32> {
    let left_right = step(distances.xy, distances.yx);
    let rounding = (1.0 - CORNER_ROUNDING) * left_right;

    return rounding / (left_right.x + left_right.y);
}

fn horizontal_corners(weights: vec2<f32>, coordinates: vec4<f32>, distances: vec2<f32>) -> vec2<f32> {
    let rounding = rounding_factors(distances);
    var factor = vec2(1.0);

    factor.x -= rounding.x * edge_beside(coordinates.xy, vec2(0.0, 1.0)).r;
    factor.x -= rounding.y * edge_beside(coordinates.zw, vec2(1.0, 1.0)).r;
    factor.y -= rounding.x * edge_beside(coordinates.xy, vec2(0.0, -2.0)).r;
    factor.y -= rounding.y * edge_beside(coordinates.zw, vec2(1.0, -2.0)).r;

    return weights * clamp(factor, vec2(0.0), vec2(1.0));
}

fn vertical_corners(weights: vec2<f32>, coordinates: vec4<f32>, distances: vec2<f32>) -> vec2<f32> {
    let rounding = rounding_factors(distances);
    var factor = vec2(1.0);

    factor.x -= rounding.x * edge_beside(coordinates.xy, vec2(1.0, 0.0)).g;
    factor.x -= rounding.y * edge_beside(coordinates.zw, vec2(1.0, 1.0)).g;
    factor.y -= rounding.x * edge_beside(coordinates.xy, vec2(-2.0, 0.0)).g;
    factor.y -= rounding.y * edge_beside(coordinates.zw, vec2(-2.0, 1.0)).g;

    return weights * clamp(factor, vec2(0.0), vec2(1.0));
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let resolution = settings.resolution.xy;
    let coordinate = webgl_fragment(position, resolution) / resolution;
    let pixel = coordinate * resolution;
    let size = texel_size();
    let offset_0 = coordinate.xyxy + size.xyxy * vec4(-0.25, -0.125, 1.25, -0.125);
    let offset_1 = coordinate.xyxy + size.xyxy * vec4(-0.125, -0.25, -0.125, 1.25);
    let offset_2 = vec4(offset_0.xz, offset_1.yw) + vec4(-2.0, 2.0, -2.0, 2.0) * size.xxyy * f32(MAX_SEARCH_STEPS);
    var weights = vec4(0.0);
    var edge = edge_at(coordinate).rg;

    if edge.g > 0.0 {
        let diagonal = diagonal_weights(coordinate, edge);

        weights = vec4(diagonal, weights.zw);

        if weights.r == -weights.g {
            var coordinates = vec3(search_x_left(offset_0.xy, offset_2.x), offset_1.y, 0.0);
            var distances = vec2(coordinates.x, 0.0);
            let first = edge_at(coordinates.xy).r;

            coordinates.z = search_x_right(offset_0.zw, offset_2.y);
            distances.y = coordinates.z;
            distances = round(resolution.xx * distances + -pixel.xx);

            let root = sqrt(abs(distances));
            let second = edge_beside(coordinates.zy, vec2(1.0, 0.0)).r;

            weights = vec4(area(root, first, second, 0.0), weights.zw);
            coordinates.y = coordinate.y;
            weights = vec4(horizontal_corners(weights.rg, coordinates.xyzy, distances), weights.zw);
        } else {
            edge.r = 0.0;
        }
    }

    if edge.r > 0.0 {
        var coordinates = vec3(offset_0.x, search_y_up(offset_1.xy, offset_2.z), 0.0);
        var distances = vec2(coordinates.y, 0.0);
        let first = edge_at(coordinates.xy).g;

        coordinates.z = search_y_down(offset_1.zw, offset_2.w);
        distances.y = coordinates.z;
        distances = round(resolution.yy * distances - pixel.yy);

        let root = sqrt(abs(distances));
        let second = edge_beside(coordinates.xz, vec2(0.0, 1.0)).g;

        weights = vec4(weights.rg, area(root, first, second, 0.0));
        coordinates.x = coordinate.x;
        weights = vec4(weights.rg, vertical_corners(weights.ba, coordinates.xyxz, distances));
    }

    return weights;
}
