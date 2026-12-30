// Each lattice point has one of eight unit gradients chosen by its coordinates and seed.
function gradient(x, y, seed, dx, dy) {
  let hash = Math.imul(x, 0x9e3779b9) + Math.imul(y, 0x85ebca6b) + seed;
  hash = Math.imul(hash ^ (hash >>> 16), 0x7feb352d);
  hash = Math.imul(hash ^ (hash >>> 15), 0x846ca68b);
  const a = hash & 0x80000000 ? dx : -dx;
  const b = hash & 0x40000000 ? dy : -dy;
  return hash & 0x20000000 ? (a + b) * Math.SQRT1_2 : (hash & 0x10000000 ? a : b);
}

const fade = t => t * t * t * (t * (t * 6 - 15) + 10);
const mix = (a, b, t) => a + (b - a) * t;

function perlin(x, y, seed) {
  const i = Math.floor(x), j = Math.floor(y);
  const u = x - i, v = y - j;
  const fx = fade(u);
  const top = mix(gradient(i, j, seed, u, v), gradient(i + 1, j, seed, u - 1, v), fx);
  const bottom = mix(
    gradient(i, j + 1, seed, u, v - 1),
    gradient(i + 1, j + 1, seed, u - 1, v - 1),
    fx
  );
  return mix(top, bottom, fade(v));
}

// Each octave adds smaller features at twice the frequency and half the amplitude.
function fbm(x, y, seed) {
  let value = 0;
  for (let i = 0; i < 4; i++) {
    value += perlin(x, y, seed + i) / (1 << i);
    x = x * 2 + 0.32;
    y = y * 2 + 0.71;
  }
  return value;
}

// Terrain IDs match atlas.png.
// Rows run from north to south.
export function generateIsland(seed, size) {
  const WATER = 0, SAND = 1, SOIL = 2, GRASS = 3, ROCK = 4, SNOW = 5;
  const tiles = new Uint8Array(size * size);

  // Shape the coast independently of the peaks so coves can cut across ridges.
  const land = [];
  for (let i = 0; i < tiles.length; i++) {
    const x = ((i % size) + 0.5) * 2 / size - 1;
    const y = (Math.floor(i / size) + 0.5) * 2 / size - 1;
    const radius = Math.hypot(x, y);
    const coast = fbm(1.9 * x + 0.37, 1.9 * y + 0.88, seed);
    const elevation = Math.min(0.92, 0.76 + 0.56 * coast) - radius;
    if (elevation <= 0) continue;

    tiles[i] = SAND;
    if (elevation > 0.11) {
      const hills = fbm(1.35 * x + 0.6, 1.35 * y + 0.35, seed ^ 0x5ab9f1e3);
      land.push({ i, height: 0.7 * elevation + hills - 0.55 * radius });
    }
  }

  // Remove isolated sand pixels and leave a beach along each exposed edge.
  for (let i = 0; i < tiles.length; i++) {
    if (tiles[i] && !(tiles[i - 1] || tiles[i + 1] || tiles[i - size] || tiles[i + size])) {
      tiles[i] = WATER;
    }
  }
  const inland = land.filter(({ i }) =>
    tiles[i - 1] && tiles[i + 1] && tiles[i - size] && tiles[i + size]
  );

  // Choose terrain by elevation rank so even a low island has a snowy summit.
  inland.sort((a, b) => b.height - a.height);
  inland.forEach(({ i }, rank) => {
    const level = rank / inland.length;
    if (level < 0.06) tiles[i] = SNOW;
    else if (level < 0.23) tiles[i] = ROCK;
    else if (level < 0.37) tiles[i] = SOIL;
    else tiles[i] = GRASS;
  });
  return tiles;
}
