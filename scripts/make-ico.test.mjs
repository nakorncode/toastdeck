import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { buildIco } from './make-ico.mjs';

const SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256];
const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function pngPath(size) {
  return new URL(`../assets/icons/png/toastdeck-${size}.png`, import.meta.url);
}

function minimalPngHeader(width, height) {
  const buf = Buffer.alloc(24);
  PNG_SIGNATURE.copy(buf, 0);
  buf.writeUInt32BE(13, 8);
  buf.write('IHDR', 12, 'latin1');
  buf.writeUInt32BE(width, 16);
  buf.writeUInt32BE(height, 20);
  return buf;
}

test('builds the committed ico', async () => {
  const pngs = [];
  for (const size of SIZES) {
    pngs.push(await readFile(pngPath(size)));
  }
  const built = buildIco(pngs);
  const committed = await readFile(new URL('../assets/icons/toastdeck.ico', import.meta.url));
  assert.ok(built.equals(committed));

  assert.equal(built.readUInt16LE(0), 0);
  assert.equal(built.readUInt16LE(2), 1);
  assert.equal(built.readUInt16LE(4), SIZES.length);

  const widths = [];
  const offsets = [];
  for (let i = 0; i < SIZES.length; i++) {
    const entry = 6 + 16 * i;
    widths.push(built[entry]);
    offsets.push(built.readUInt32LE(entry + 12));
  }
  assert.deepEqual(widths, [16, 20, 24, 32, 40, 48, 64, 128, 0]);
  for (const offset of offsets) {
    assert.ok(built.subarray(offset, offset + 8).equals(PNG_SIGNATURE));
  }
  for (let i = 1; i < offsets.length; i++) {
    assert.ok(offsets[i] > offsets[i - 1]);
  }
});

test('rejects a non PNG buffer', () => {
  assert.throws(() => buildIco([Buffer.from('hello')]), /not a PNG/);
});

test('rejects a non square PNG', () => {
  assert.throws(() => buildIco([minimalPngHeader(16, 32)]), (err) => {
    assert.ok(err instanceof Error);
    assert.match(err.message, /square/);
    return true;
  });
});
