import assert from "node:assert/strict";
import test from "node:test";
import { generateIsland } from "../site/island.mjs";

test("a map seed reproduces the same terrain after editing", () => {
  const original = generateIsland(1234, 40);
  const edited = generateIsland(1234, 40);
  assert.deepEqual(edited, original);
  edited.fill(0);
  assert.notDeepEqual(edited, original);
  assert.deepEqual(generateIsland(1234, 40), original);
  assert.notDeepEqual(generateIsland(1235, 40), original);
});

test("generated islands use all six atlas layers and leave open water on every side", () => {
  for (const size of [40, 48]) {
    for (const seed of [0, 1, 42, 100, 7813, 0x80000000, 0xffffffff]) {
      const tiles = generateIsland(seed, size);
      assert.ok(tiles instanceof Uint8Array);
      assert.equal(tiles.length, size * size);
      assert.deepEqual(new Set(tiles), new Set([0, 1, 2, 3, 4, 5]));
      assert.notEqual(tiles[(size / 2) * size + size / 2], 0);
      for (let i = 0; i < size; i++) {
        assert.equal(tiles[i], 0);
        assert.equal(tiles[tiles.length - size + i], 0);
        assert.equal(tiles[i * size], 0);
        assert.equal(tiles[i * size + size - 1], 0);
      }
    }
  }
});

test("exposed coastlines are sandy and there are no isolated land pixels", () => {
  const size = 40;
  const tiles = generateIsland(219, size);
  tiles.forEach((tile, i) => {
    if (tile === 0) return;
    const adjacent = [i - 1, i + 1, i - size, i + size];
    assert.ok(adjacent.some(j => tiles[j] !== 0));
    if (adjacent.some(j => tiles[j] === 0)) assert.equal(tile, 1);
  });
});
