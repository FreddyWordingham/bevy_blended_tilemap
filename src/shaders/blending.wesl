fn total(id: u32, ids: vec4<u32>, weights: vec4<f32>) -> f32 {
    let matching = ids == vec4<u32>(id);
    let contributions = select(vec4<f32>(0.0), weights, matching);
    return dot(contributions, vec4<f32>(1.0));
}

fn blend_weights(ids: vec4<u32>, f: vec2<f32>, width: f32) -> vec4<f32> {
    // Ordinary bilinear interpolation.
    let x = vec2<f32>(1.0 - f.x, f.x);
    let bilinear = vec4<f32>(x * (1.0 - f.y), x * f.y);

    // Remove contributions from empty tiles.
    let w = select(bilinear, vec4<f32>(0.0), ids == vec4<u32>(65535u));

    // Calculate total terrain coverage for each sample.
    let coverage = vec4<f32>(
            total(ids.x, ids, w),
            total(ids.y, ids, w),
            total(ids.z, ids, w),
            total(ids.w, ids, w),
        );
    let peak = max(max(coverage.x, coverage.y), max(coverage.z, coverage.w));

    // All four samples are empty.
    if peak <= 0.0 {
        return vec4<f32>(0.0);
    }

    // Handle hard transitions explicitly.
    if width <= 0.0 {
        var winner = ids.w;

        if coverage.z == peak {
            winner = ids.z;
        }

        if coverage.y == peak {
            winner = ids.y;
        }

        if coverage.x == peak {
            winner = ids.x;
        }

        return select(vec4<f32>(0.0), w / peak, ids == vec4<u32>(winner));
    }

    // Sharpen the terrain coverage.
    let b = clamp(width, 0.0001, 1.0);
    let threshold = peak * (1.0 - b) / (1.0 + b);
    let sharp = max(coverage - vec4<f32>(threshold), vec4<f32>(0.0));

    // Restore each sample's share of its terrain.
    let contributions = sharp * sharp * (w / max(coverage, vec4<f32>(1e-20)));

    // Normalize.
    return contributions / dot(contributions, vec4<f32>(1.0));
}
