import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import package::shaders::blending::blend_weights;
import package::shaders::noise::displacement;

struct NoiseUniform {
    seed: u32,
    amplitude: f32,
    frequency: f32,
    octaves: u32,
}

struct BlendedTilemapUniform {
    chunk_origin: vec2<f32>,
    alpha_cutoff: f32,
    blend_width: f32,
    noise: NoiseUniform,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var tileset: texture_2d_array<f32>;

@group(constants::MATERIAL_BIND_GROUP) @binding(1)
var tileset_sampler: sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(2)
var tile_data: texture_2d<u32>;

@group(constants::MATERIAL_BIND_GROUP) @binding(3)
var<uniform> params: BlendedTilemapUniform;

struct Artwork {
    uv: vec2<f32>,
    dx: vec2<f32>,
    dy: vec2<f32>,
}

fn terrain_id(tile: vec4<u32>) -> u32 {
    return select(65535u, tile.r, (tile.a & 1u) != 0u && tile.r < textureNumLayers(tileset));
}

fn sample_tile(tile: vec4<u32>, art: Artwork) -> vec4<f32> {
    let mirror = (vec2<u32>(tile.a) & vec2<u32>(8u, 4u)) != vec2<u32>(0u);

    let sign_uv = select(vec2<f32>(1.0), vec2<f32>(-1.0), mirror);

    var uv = select(art.uv, vec2<f32>(1.0) - art.uv, mirror);

    var dx = art.dx * sign_uv;
    var dy = art.dy * sign_uv;

    if (tile.a & 2u) != 0u {
        uv = uv.yx;
        dx = dx.yx;
        dy = dy.yx;
    }

    let tint = unpack4x8unorm(tile.g | (tile.b << 16u));

    return textureSampleGrad(tileset, tileset_sampler, uv, i32(tile.r), dx, dy) * tint;
}

fn splat(pos: vec2<f32>, owner: vec2<i32>, size: vec2<i32>, art: Artwork) -> vec4<f32> {
    // Disabled blending.
    if params.blend_width < 0.0 {
        let tile = textureLoad(tile_data, owner + vec2<i32>(1), 0);

        if terrain_id(tile) == 65535u {
            discard;
        }

        return sample_tile(tile, art);
    }

    // Convert from boundary coordinates to centre coordinates.
    var p = pos - vec2<f32>(0.5);

    // Displace the weight calculation.
    if params.noise.amplitude > 0.0 && params.noise.frequency > 0.0 {
        p += params.noise.amplitude * displacement(
                params.chunk_origin + pos,
                params.noise.frequency,
                params.noise.octaves,
                params.noise.seed,
            );
    }

    // Convert to padded texture coordinates.
    let base = clamp(vec2<i32>(floor(p)) + vec2<i32>(1), vec2<i32>(0), size);

    // Load the four surrounding tiles.
    let tiles = array<vec4<u32>, 4>(
            textureLoad(tile_data, base, 0),
            textureLoad(tile_data, base + vec2<i32>(1, 0), 0),
            textureLoad(tile_data, base + vec2<i32>(0, 1), 0),
            textureLoad(tile_data, base + vec2<i32>(1, 1), 0),
        );

    // Identify the original owning tile.
    let at = clamp(owner + vec2<i32>(1) - base, vec2<i32>(0), vec2<i32>(1));

    let current = tiles[at.x + 2 * at.y];

    if terrain_id(current) == 65535u {
        discard;
    }

    // Fast path for identical tiles.
    if all(tiles[0] == tiles[1]) && all(tiles[2] == tiles[3]) && all(tiles[0] == tiles[2]) {
        return sample_tile(current, art);
    }

    let ids = vec4<u32>(
            terrain_id(tiles[0]),
            terrain_id(tiles[1]),
            terrain_id(tiles[2]),
            terrain_id(tiles[3]),
        );

    let weights = blend_weights(ids, fract(p), params.blend_width);

    var color = vec4<f32>(0.0);

    for(var i = 0; i < 4; i++) {
        if weights[i] > 0.0 {
            color += weights[i] * sample_tile(tiles[i], art);
        }
    }

    return color;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(tile_data, 0)) - vec2<i32>(2);
    let uv = in.uv * vec2<f32>(size);

    let cell = clamp(vec2<i32>(floor(uv)), vec2<i32>(0), size - vec2<i32>(1));
    let art = Artwork(uv - vec2<f32>(cell), dpdx(uv), dpdy(uv));
    let pos = vec2<f32>(uv.x, f32(size.y) - uv.y);
    let owner = vec2<i32>(cell.x, size.y - 1 - cell.y);

    var color = splat(pos, owner, size, art);

    if color.a < 0.001 || color.a < params.alpha_cutoff {
        discard;
    }
    if params.alpha_cutoff >= 0.0 {
        color.a = 1.0;
    }

    return color;
}
