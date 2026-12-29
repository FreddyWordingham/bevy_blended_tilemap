fn lattice(cell: vec2<i32>, seed: u32) -> vec2<f32> {
    let xy = bitcast<vec2<u32>>(cell);

    var h = xy.x * 0x9e3779b9u + xy.y * 0x85ebca6bu + seed;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    h = h ^ (h >> 16u);

    let result = vec2<f32>(f32(h & 65535u), f32(h >> 16u));

    return result * (2.0 / 65535.0) - vec2<f32>(1.0);
}

fn value_noise(p: vec2<f32>, seed: u32) -> vec2<f32> {
    let c = vec2<i32>(floor(p));
    let t = fract(p);
    let s = t * t * (vec2<f32>(3.0) - 2.0 * t);

    let bottom_left = lattice(c, seed);
    let bottom_right = lattice(c + vec2<i32>(1, 0), seed);
    let top_left = lattice(c + vec2<i32>(0, 1), seed);
    let top_right = lattice(c + vec2<i32>(1, 1), seed);

    let bottom = mix(bottom_left, bottom_right, s.x);
    let top = mix(top_left, top_right, s.x);

    return mix(bottom, top, s.y);
}

fn displacement(world: vec2<f32>, frequency: f32, octaves: u32, seed: u32) -> vec2<f32> {
    var p = world * frequency;

    var offset = vec2<f32>(0.0);
    var strength = 1.0;
    var norm = 0.0;

    for(var i = 0u; i < octaves; i++) {
        offset += strength * value_noise(p, seed + i);
        norm += strength;
        strength *= 0.5;
        p = p * 2.0;
    }

    return offset / norm;
}
