import test from 'node:test';
import assert from 'node:assert/strict';
import { Editor, SIDE, fill, footprint, paint } from '../site/editor.mjs';

function empty() {
  return new Uint8Array(SIDE * SIDE);
}

test('brushes stay on the map, even at a corner', () => {
  const corner = { x: 0, y: 0 };
  assert.deepEqual(footprint(corner, 1), [0]);
  assert.deepEqual(footprint(corner, 3), [0, 1, SIDE, SIDE + 1]);
  const point = { x: SIDE - 1, y: SIDE - 1 };
  const tiles = empty();
  paint(tiles, point, point, 9, 4);
  assert.equal(tiles.at(-1), 4);
  assert.equal(tiles[(SIDE - 1) * SIDE], 0);
  assert.equal(tiles[0], 0);
});

test('one fast stroke paints through chunk borders without skipping tiles', () => {
  const tiles = empty();
  paint(tiles, { x: 39, y: 20 }, { x: 0, y: 20 }, 1, 1);
  const expected = empty();
  expected.fill(1, 20 * SIDE, 21 * SIDE);
  assert.deepEqual(tiles, expected);
  paint(tiles, { x: 2, y: 2 }, { x: 12, y: 12 }, 1, 5);
  for (let i = 2; i <= 12; i++) assert.equal(tiles[i * SIDE + i], 5);
});

test('flood fill respects coastlines, row boundaries, and diagonal gaps', () => {
  const tiles = empty();
  const first = { x: 0, y: 1 };
  for (const i of [SIDE - 1, SIDE, 2 * SIDE, 3 * SIDE + 1]) tiles[i] = 1;
  fill(tiles, first, 2);
  assert.equal(tiles[SIDE - 1], 1);
  assert.equal(tiles[SIDE], 2);
  assert.equal(tiles[2 * SIDE], 2);
  assert.equal(tiles[3 * SIDE + 1], 1);
  fill(tiles, first, 2);
  assert.equal(tiles.filter(tile => tile === 2).length, 2);
  fill(tiles, { x: 0, y: 0 }, 5);
  assert.equal(tiles.filter(tile => tile === 5).length, tiles.length - 4);
});

test('undo restores edits and island seed, and a new stroke clears redo', () => {
  const state = new Editor(42);
  const start = state.snapshot();
  const spot = { x: 1, y: 0 };
  paint(state.tiles, spot, spot, 1, 5);
  state.commit(start);
  const edited = state.snapshot();
  state.regenerate(100);
  const generated = state.snapshot();
  state.undo();
  assert.deepEqual(state.snapshot(), edited);
  state.undo();
  assert.deepEqual(state.snapshot(), start);
  state.commit(state.snapshot());
  assert.equal(state.future.length, 2);
  state.redo();
  assert.deepEqual(state.snapshot(), edited);
  state.redo();
  assert.deepEqual(state.snapshot(), generated);
  state.undo();
  const before = state.snapshot();
  fill(state.tiles, spot, 4);
  state.commit(before);
  assert.equal(state.future.length, 0);
  assert.equal(state.tiles[1], 4);
});
