import { generateIsland } from './island.mjs';

export const SIDE = 40;
export const TERRAINS = ['Water', 'Sand', 'Soil', 'Grass', 'Rock', 'Snow'];
export const DEFAULTS = {
  enabled: true, width: 0.3, noise: true, amplitude: 0.2, frequency: 1.6, octaves: 3, seed: 0,
};

// Use the same footprint for painting and for the cursor, including at map edges.
export function footprint({x, y}, diameter) {
  const cells = [];
  const r = Math.floor(diameter / 2);
  for (let j = Math.max(0, y - r); j <= Math.min(SIDE - 1, y + r); j++) {
    for (let i = Math.max(0, x - r); i <= Math.min(SIDE - 1, x + r); i++) {
      if (Math.hypot(i - x, j - y) < diameter / 2) cells.push(j * SIDE + i);
    }
  }
  return cells;
}

export function paint(tiles, start, end, diameter, terrain) {
  // Interpolate between pointer samples to avoid gaps during fast strokes.
  const dx = end.x - start.x, dy = end.y - start.y;
  const steps = Math.max(1, Math.abs(dx), Math.abs(dy));
  for (let i = 0; i <= steps; i++) {
    const x = start.x + Math.round(dx * i / steps);
    const y = start.y + Math.round(dy * i / steps);
    for (const index of footprint({x, y}, diameter)) tiles[index] = terrain;
  }
}

export function fill(tiles, {x, y}, terrain) {
  const first = y * SIDE + x;
  const original = tiles[first];
  if (original === terrain) return;

  const pending = [first];
  while (pending.length) {
    const i = pending.pop();
    if (tiles[i] !== original) continue;
    tiles[i] = terrain;
    if (i % SIDE > 0) pending.push(i - 1);
    if (i % SIDE < SIDE - 1) pending.push(i + 1);
    if (i >= SIDE) pending.push(i - SIDE);
    if (i < tiles.length - SIDE) pending.push(i + SIDE);
  }
}

// A map snapshot is 1,600 bytes. Keep each pointer stroke or regeneration as one edit.
export class Editor {
  past = [];
  future = [];

  constructor(seed) {
    this.seed = seed;
    this.tiles = generateIsland(seed, SIDE);
  }

  snapshot() {
    return { seed: this.seed, tiles: this.tiles.slice() };
  }

  commit(before) {
    if (before.seed === this.seed && before.tiles.every((id, i) => id === this.tiles[i])) return;
    this.past.push(before);
    if (this.past.length > 100) this.past.shift();
    this.future.length = 0;
  }

  regenerate(seed) {
    const before = this.snapshot();
    this.seed = seed;
    this.tiles = generateIsland(seed, SIDE);
    this.commit(before);
  }

  undo() {
    if (!this.past.length) return;
    this.future.push(this.snapshot());
    Object.assign(this, this.past.pop());
  }

  redo() {
    if (!this.future.length) return;
    this.past.push(this.snapshot());
    Object.assign(this, this.future.pop());
  }
}
